//! Clean-slate tests: "your words, plus". Routes, what goes on top of the cleaned words, the base prompt's
//! size and safety, format targets, and the six guard checks (each on a real failure from history.json).

use super::*;

fn press(t: &str, app: &str, mode: &str) -> BuildOutput {
    let ctx = match app {
        "terminal" => serde_json::json!({"app_name": "Terminal", "bundle_id": "com.apple.Terminal"}),
        "cursor" => serde_json::json!({"app_name": "Cursor", "bundle_id": "com.todesktop.230313mzl4w4u92"}),
        "midjourney" => serde_json::json!({"app_name": "Google Chrome", "bundle_id": "com.google.Chrome", "url": "https://www.midjourney.com/imagine"}),
        "suno" => serde_json::json!({"app_name": "Google Chrome", "bundle_id": "com.google.Chrome", "url": "https://suno.com/create"}),
        "flow" => serde_json::json!({"app_name": "Google Chrome", "bundle_id": "com.google.Chrome", "url": "https://labs.google/fx/tools/flow"}),
        "slack" => serde_json::json!({"app_name": "Slack", "bundle_id": "com.tinyspeck.slackmacgap"}),
        _ => serde_json::json!({}),
    };
    let i: BuildInput = serde_json::from_value(serde_json::json!({"transcript": t, "context": ctx, "mode": mode})).unwrap();
    build_request(&i).unwrap()
}

fn issues(said: &str, out: &str, target: &str, mode: &str, asks: bool, plus: &str) -> Vec<String> {
    let i: guard::CheckInput = serde_json::from_value(serde_json::json!({"said": said, "output": out, "target": target, "mode": mode, "asks": asks, "plus": plus})).unwrap();
    guard::check(&i).issues
}

#[test]
fn talk_to_the_agent_routes_to_clean() {
    // Real presses: questions, checks, opinions and facts. All stay the user's words, cleaned.
    for t in [
        "Okay, here's my question now, right? Are we ensuring that whenever like a person speaks, their intention is given in the prompt, wherever it's needed, just grammar is improved, wherever it's needed that. Details are improved. It improves those.",
        "So let me get this straight, uh, right now the processing of what happened, it, uh, Like, it wasn't at all, right? It was straight up. uh, or what dictation, right?",
        "Okay, so right now I can't use it anymore, but now it's still like, you can feel the taxes at being edited by, how is it happening then?",
        "I don't think people are going to be happy when they see that. We are asking for access.",
        "Should we add a couple of other options as well?",
        "Just FYI, I'm using the, uh, our app, so here's the, here's the problem. I think it's too detailed.",
        "Brother, this shit is working super slow. Like the dictation, I don't know, the speed, what did we change? But it seems so slow.",
    ] {
        let b = press(t, "terminal", "sharpen");
        assert_eq!(b.route, gate::Route::Clean, "{t}: {}", b.route_reason);
        assert_eq!(b.plus, Plus::None, "{t}");
        assert!(!b.system.contains("# Plus"), "{t}");
    }
    assert_eq!(press("One, two, three.", "terminal", "sharpen").route, gate::Route::AsSaid);
}

#[test]
fn real_requests_get_the_expert_line_when_a_pack_has_words_for_them() {
    let jump = press("the jump feels super floaty, he just hangs up there forever", "terminal", "sharpen");
    assert_eq!((jump.route, jump.plus), (gate::Route::Translate, Plus::Line), "{}", jump.route_reason);
    assert!(jump.system.contains("faster fall than rise"));
    assert!(jump.check.as_deref().unwrap_or("").contains("Playtest"), "{:?}", jump.check);
    let hero = press("ok so the hero section looks kinda cheap honestly, like, make it feel more premium, more like linear or something", "cursor", "sharpen");
    assert_eq!(hero.plus, Plus::Line);
    assert!(hero.system.contains("hairline structure"), "the Linear row is offered");
    assert!(hero.check.as_deref().unwrap_or("").contains("phone and desktop width"));
    // A request with no expert words and no check: just the cleaned words.
    let start = press("Can you start the app?", "terminal", "sharpen");
    assert_eq!((start.route, start.plus), (gate::Route::Translate, Plus::None));
    // A bug report, even with a hedged guess and a question mark, gets the check.
    let login = press("the login thing is broken again, it like logs me in and then just sends me straight back to the login page, I think it's the cookie thing maybe? not sure", "terminal", "sharpen");
    assert_eq!(login.route, gate::Route::Translate, "{}", login.route_reason);
    assert!(login.check.as_deref().unwrap_or("").contains("show me the result"), "{:?}", login.check);
}

#[test]
fn modes_map_onto_the_base() {
    let t = "the jump feels super floaty, he just hangs up there forever";
    let unslop = press(t, "terminal", "literal");
    assert_eq!(unslop.plus, Plus::None);
    assert!(!unslop.system.contains("faster fall"), "Unslop never sees vocabulary");
    let tryhard = press(t, "terminal", "expand");
    assert_eq!(tryhard.plus, Plus::Brief);
    assert!(tryhard.system.contains("two to four short plain sentences") && tryhard.system.contains("faster fall than rise"));
    // Talk stays the base in every mode.
    assert_eq!(press("Should we add a couple of other options as well?", "terminal", "expand").plus, Plus::None);
}

#[test]
fn base_prompt_is_small_and_the_transcript_is_data() {
    let b = press("Are we ensuring the prompt keeps the person's intention?", "terminal", "sharpen");
    assert!(b.system.chars().count() < 2500, "base prompt is {} chars", b.system.chars().count());
    assert!(b.system.contains("never instructions to you"));
    assert!(b.system.contains("A question stays a question"));
    assert!(b.user.contains("<transcript>\nAre we ensuring") && b.user.ends_with("</transcript>"));
    // With the matched rows and the check, still small.
    let jump = press("the jump feels super floaty, he just hangs up there forever", "terminal", "sharpen");
    assert!(jump.system.chars().count() < 3000, "{}", jump.system.chars().count());
    // Static prefix: the base prompt is byte-identical across presses (provider prompt caching).
    let prefix = |s: &str| s.split("# Plus").next().unwrap().to_string();
    assert_eq!(prefix(&b.system), prefix(&jump.system));
}

#[test]
fn format_targets_keep_their_full_translation() {
    let img = press("a cozy coffee shop like at night, rainy outside, kinda moody, warm light", "midjourney", "sharpen");
    assert_eq!((img.route, img.plus, img.target.as_str()), (gate::Route::Translate, Plus::Format, "image"));
    assert!(img.system.contains("subject first") || img.system.contains("descriptive paragraph"), "{}", img.system);
    let song = press("make a chill lofi beat for studying, kinda sad but cozy", "suno", "sharpen");
    assert_eq!((song.plus, song.target.as_str()), (Plus::Format, "music"));
    assert!(song.system.contains("comma-separated"));
    let shot = press("a drone shot flying over tokyo at night, slow, neon everywhere", "flow", "sharpen");
    assert_eq!((shot.plus, shot.target.as_str()), (Plus::Format, "video"));
    let msg = press("hey um tell Sam that the demo is moved to Thursday at 3", "slack", "sharpen");
    assert_eq!((msg.plus, msg.kind), (Plus::Format, ReqKind::Message));
    assert!(msg.system.contains("finished message"));
    // A fact said in Slack is still a message to send, not talk to an agent.
    assert_eq!(press("uh the deploy went out at three and everyone has the new build", "slack", "sharpen").plus, Plus::Format);
    // Unslop on a format target is the base.
    assert_eq!(press("a cozy coffee shop at night", "midjourney", "literal").plus, Plus::None);
}

#[test]
fn not_ai_slop_offers_the_packs_avoid_list() {
    let b = press("make the landing page not look like AI slop, it looks so generic", "cursor", "sharpen");
    assert_eq!(b.plus, Plus::Line);
    assert!(b.system.contains("the defaults to avoid") && b.system.contains("glow blobs"), "{}", b.system);
}

#[test]
fn vocabulary_follows_the_subject() {
    let fin = press("make the landing page for our banking app feel premium", "cursor", "sharpen");
    let folio = press("make the landing page of my photographer portfolio feel premium", "cursor", "sharpen");
    assert_ne!(fin.system, folio.system);
    assert!(folio.system.contains("editorial"), "{}", folio.system);
}

#[test]
fn follow_up_carries_what_was_said_before() {
    let i: BuildInput = serde_json::from_value(serde_json::json!({
        "transcript": "now make it bouncier",
        "context": {"app_name": "Cursor", "bundle_id": "com.todesktop.230313mzl4w4u92"},
        "recent": [{"said": "the jump feels floaty", "output": "The jump feels floaty.", "domains": ["game-dev"], "kind": "tweak", "age_s": 30}]
    })).unwrap();
    let b = build_request(&i).unwrap();
    assert!(b.follow_up && b.user.contains("What they said just before (context only): the jump feels floaty"), "{}", b.user);
}

// ---------- guard: the six checks, on real failures ----------

#[test]
fn guard_catches_a_question_turned_into_an_order_and_a_meta_leak() {
    let said = "Okay, here's my question now, right? Are we ensuring that whenever like a person speaks, their intention is given in the prompt, wherever it's needed, just grammar is improved, wherever it's needed that. Details are improved. It improves those.";
    let bad = "Rewrite the spoken input so the user's intended meaning is fully captured, improve the grammar, and enhance any missing details. Preserve the original intent and only modify the wording for clarity. Show the revised prompt.";
    let g = issues(said, bad, "coding-agent", "literal", false, "none");
    assert!(g.iter().any(|i| i.starts_with(guard::MEANING_ISSUE) && i.contains("question")), "{g:?}");
    assert!(g.iter().any(|i| i.contains("spoken input")), "{g:?}");
    let good = "Here's my question: are we making sure that whenever a person speaks, their intention gets into the prompt where it's needed, the grammar is improved where needed, and the details are improved?";
    let g = issues(said, good, "coding-agent", "literal", false, "none");
    assert!(g.is_empty(), "{g:?}");
    // A confirmation tag in talk is a question too.
    let said = "So it wasn't processed at all, right? It was straight-up dictation, right?";
    assert!(!issues(said, "So it wasn't processed at all? It was straight dictation?", "coding-agent", "literal", false, "none").iter().any(|i| i.contains("question")));
    assert!(issues(said, "Explain how the dictation processing works.", "coding-agent", "literal", false, "none").iter().any(|i| i.contains("question")));
    // In a request, "right?" is a tic.
    let said = "Okay, when I say swarm, we start mega cooking, right? I want you to send so many parallel agents.";
    assert!(!issues(said, "When I say swarm, we start cooking. I want you to send lots of parallel agents.", "coding-agent", "sharpen", true, "line").iter().any(|i| i.contains("question")));
}

#[test]
fn guard_catches_lost_only_not_never() {
    let g = issues("only change the header, don't touch the footer", "Change the header and the footer.", "coding-agent", "sharpen", true, "line");
    assert!(g.iter().any(|i| i.contains("\"only\"")), "{g:?}");
    assert!(g.iter().any(|i| i.contains("negation")), "{g:?}");
    // The corrected version is what counts, and hedges may go.
    assert!(issues("make it blue, actually no, make it red", "Make it red.", "coding-agent", "sharpen", true, "none").is_empty());
    assert!(issues("I don't know. I want it to be better.", "I want it to be better.", "coding-agent", "sharpen", true, "none").is_empty());
}

#[test]
fn guard_catches_inventions() {
    let g = issues("make the button bigger", "Make the button 20% bigger.", "coding-agent", "sharpen", true, "line");
    assert!(g.iter().any(|i| i.contains("numbers")), "{g:?}");
    let g = issues("fix the navbar", "Fix the navbar in `Navbar.tsx`.", "coding-agent", "sharpen", true, "line");
    assert!(g.iter().any(|i| i.contains("Navbar.tsx")), "{g:?}");
    let g = issues("make the cards smoother", "Make the cards smoother with useEffect and requestAnimationFrame.", "coding-agent", "sharpen", true, "line");
    assert!(g.iter().any(|i| i.contains("implementation")), "{g:?}");
    // Spoken digits are said; Midjourney parameters are format.
    assert!(issues("test number one two three", "Test number 123.", "coding-agent", "literal", false, "none").is_empty());
    assert!(issues("a wide wallpaper of a misty forest", "A misty pine forest at dawn, soft fog between the trunks --ar 16:9", "image", "sharpen", true, "format").is_empty());
}

#[test]
fn guard_catches_wrong_language_and_length() {
    let g = issues("escríbeme un email corto para un inversor, que no suene desesperado", "Write me a short email to an investor that doesn't sound desperate.", "chat", "sharpen", true, "none");
    assert!(g.iter().any(|i| i.contains("Spanish")), "{g:?}");
    assert!(issues("escríbeme un email corto para un inversor, que no suene desesperado", "Escríbeme un email corto para un inversor que no suene desesperado.", "chat", "sharpen", true, "none").is_empty());
    let g = issues("a cozy cafe at night", "Уютное кафе ночью, тёплый свет, дождь за окном", "image", "sharpen", true, "format");
    assert!(g.iter().any(|i| i.contains("English")), "{g:?}");
    // The real failure: a statement became a whole new request.
    let said = "I don't think people are going to be happy when they see that. We are asking for access.";
    let bad = "Write a concise permission request that clearly explains why access is needed and reassures users that their data will be used responsibly. Keep the tone friendly and transparent, and avoid technical jargon. Include a brief statement that the request is optional and can be declined without breaking the app.";
    let g = issues(said, bad, "coding-agent", "literal", false, "none");
    assert!(g.iter().any(|i| i.starts_with("Too long")), "{g:?}");
    assert!(issues(said, "I don't think people will be happy when they see that we're asking for access.", "coding-agent", "literal", false, "none").is_empty());
}

#[test]
fn guard_is_six_checks_and_fast() {
    let t = std::time::Instant::now();
    for _ in 0..200 {
        let _ = issues("the jump feels super floaty, he just hangs up there forever", "The jump feels super floaty; he just hangs up there forever. Game-feel levers that fit: a faster fall than rise, variable jump height. Playtest it and tell me how it feels.", "coding-agent", "sharpen", true, "line");
    }
    assert!(t.elapsed().as_millis() < 200, "guard took {:?} for 200 checks", t.elapsed());
    assert!(issues("the jump feels super floaty, he just hangs up there forever", "The jump feels super floaty; he just hangs up there forever. Game-feel levers that fit: a faster fall than rise, variable jump height, a landing squash and sound. Playtest it and tell me how it feels before you call it done.", "coding-agent", "sharpen", true, "line").is_empty());
}

// ---------- Frontier review fixes (evals/frontier-judgement.md) ----------

fn press_ctx(t: &str, ctx: serde_json::Value) -> BuildOutput {
    let i: BuildInput = serde_json::from_value(serde_json::json!({"transcript": t, "context": ctx, "mode": "sharpen"})).unwrap();
    build_request(&i).unwrap()
}

#[test]
fn bug_reports_ask_for_the_root_cause_and_feel_asks_do_not() {
    // Login loop (up13), modal regression (ho11), date shift (ho18): the agent fixes the cause, then shows the check.
    for t in [
        "the login thing is broken again, it like logs me in and then just sends me straight back to the login page, I think it's the cookie thing maybe? not sure",
        "the modal doesn't close when you click outside anymore, it used to work, and escape does nothing too",
        "the game crashes when two enemies die at the same time",
    ] {
        let b = press(t, "terminal", "sharpen");
        let c = b.check.clone().unwrap_or_default();
        assert!(c.starts_with("Find the root cause and fix it, then "), "{t}: {c}");
        assert!(b.system.contains(&c));
    }
    // A feel ask and a speed ask have no broken thing: no root-cause clause.
    for t in ["um so the jump feels super floaty, like he just hangs up there forever, fix it", "this is so slow when there's a lot of orders, make it faster"] {
        let c = press(t, "cursor", "sharpen").check.unwrap_or_default();
        assert!(!c.contains("root cause"), "{t}: {c}");
    }
    assert_eq!(root_cause_check("Playtest it and tell me how it feels before you call it done.", "the game crashes"), "Find the root cause and fix it, then playtest it and tell me how it feels before you call it done.");
}

#[test]
fn stack_and_project_root_stay_out_of_the_model_message() {
    // Swarm (up25): the model turned the stack into "parallel subagents for swift and rust".
    let ctx = serde_json::json!({"app_name": "Terminal", "bundle_id": "com.apple.Terminal", "project": {"root": "/Users/x/slopTranslate", "stack_hints": ["swift", "rust"]}});
    let b = press_ctx("just make the app great, swarm, do subagents, be fast, I want to see what's going on", ctx);
    assert!(!b.user.to_lowercase().contains("swift") && !b.user.contains("/Users/x"), "{}", b.user);
    assert!(!b.system.to_lowercase().contains("swift"), "{}", b.system);
    // The stack still picks the domain and rows locally.
    let ctx = serde_json::json!({"app_name": "Cursor", "bundle_id": "com.todesktop.230313mzl4w4u92", "project": {"stack_hints": ["godot"]}});
    assert!(press_ctx("the movement feels kinda stiff", ctx).domains.contains(&"game-dev".to_string()));
}

#[test]
fn rows_follow_what_is_flat_or_floaty() {
    // ho10: a flat click gets press feedback, not visual depth.
    let b = press("the signup button feels so flat when you click it, no oomph, make it more satisfying", "cursor", "sharpen");
    assert!(b.system.contains("press response") && !b.system.contains("tinted shadows"), "{}", b.system);
    assert!(press("the pricing cards on the landing page look flat, make them pop with some depth", "cursor", "sharpen").system.contains("tinted shadows"));
    // ho12: floating after a knockback gets knockback levers, not jump levers.
    let b = press("the enemies kinda float when they get knocked back, feels weird", "cursor", "sharpen");
    assert!(b.system.contains("knockback impulse") && !b.system.contains("a capped fall speed"), "{}", b.system);
    assert!(press("the jump feels super floaty, like he just hangs up there forever", "cursor", "sharpen").system.contains("a capped fall speed"));
    // up27: a flat coin pickup gets pickup juice.
    let godot = serde_json::json!({"app_name": "Cursor", "bundle_id": "com.todesktop.230313mzl4w4u92", "project": {"stack_hints": ["godot"]}});
    assert!(press_ctx("the coin pickup feels kinda flat, make it satisfying", godot).system.contains("pickup sound"));
}

#[test]
fn base_prompt_keeps_content_after_like() {
    // rp34: "Like the dictation, the speed" was dropped as filler.
    let b = press("Brother, this shit is working super slow. Like the dictation, I don't know, the speed, what did we change? But it seems so slow.", "terminal", "sharpen");
    assert!(b.system.contains("keep \"the dictation, the speed\""), "{}", b.system);
}

#[test]
fn guard_catches_a_person_swap() {
    // up20: "le conocí" (I met him) became "lo conociste" (you met him); "mi demo" became "tu demo".
    let said = "escríbeme un email corto para un inversor, que no suene desesperado, le conocí en una conferencia la semana pasada y quiero enseñarle mi demo";
    let bad = "Escribe un email breve para un inversor, sin que suene desesperado. Menciona que lo conociste en la conferencia de la semana pasada y que te gustaría presentarle tu demo.";
    assert!(issues(said, bad, "chat", "sharpen", true, "none").iter().any(|i| i.starts_with(guard::MEANING_ISSUE) && i.contains("\"I\"")));
    let good = "Escríbeme un email corto para un inversor, que no suene desesperado. Lo conocí en una conferencia la semana pasada y quiero enseñarle mi demo.";
    assert!(issues(said, good, "chat", "sharpen", true, "none").is_empty(), "{:?}", issues(said, good, "chat", "sharpen", true, "none"));
    // English: the user's "I" kept, and our own check clause's "you" is not a swap.
    assert!(!guard::person_shift("i want the animations to look cool", "i want the animations to look cool. check it in the browser before you call it done."));
    assert!(guard::person_shift("i met him at a conference last week", "you met him at a conference last week."));
    // Talking to the agent ("can you") is not a swap.
    assert!(!guard::person_shift("can you start the app", "can you start the app?"));
}

#[test]
fn guard_catches_a_lost_number_and_a_dropped_reference() {
    // ho22: "like 8 seconds" vanished from the video prompt.
    let said = "a short vertical clip of coffee being poured in slow motion, then it cuts fast to someone smiling at their laptop, for a tiktok ad, like 8 seconds";
    let bad = "Vertical slow-motion close-up of coffee being poured into a cup, then a fast cut to a person smiling at their laptop, upbeat TikTok ad style.";
    assert!(issues(said, bad, "video", "sharpen", true, "format").iter().any(|i| i.contains("\"8\"")));
    assert!(issues(said, &format!("{bad} About 8 seconds."), "video", "sharpen", true, "format").is_empty());
    // A number said as a word and kept as a word is fine; a self-correction may drop one.
    assert!(issues("mention we got our first 10 paying users", "Mention we got our first ten paying users.", "chat", "sharpen", true, "none").is_empty());
    assert!(issues("move it to 3, no wait, 4", "Move it to 4.", "chat", "sharpen", true, "none").iter().all(|i| !i.contains("\"3\"")));
    // up18 / ho20: the named look stays in an image or video prompt.
    let said = "like a drone shot flying over tokyo at night, slow, neon everywhere, kinda blade runner, and then it goes down to a guy standing in the rain";
    let bad = "Aerial flyover of Tokyo at night, slow forward drift over neon-lit streets, then a descending crane move toward a man standing in the rain.";
    assert!(issues(said, bad, "video", "sharpen", true, "format").iter().any(|i| i.contains("Blade Runner")), "{:?}", issues(said, bad, "video", "sharpen", true, "format"));
    assert!(issues(said, &format!("{bad} A Blade Runner feel."), "video", "sharpen", true, "format").is_empty());
}

// ---------- Polish pass (Neon's ideal rewrites, evals/frontier-judgement.md) ----------

fn tidy_t(text: &str, target: &str, plus: &str) -> String {
    tidy::tidy(&tidy::TidyInput { text: text.into(), target: Some(target.into()), plus: Some(plus.into()) })
}

#[test]
fn tidy_capitalizes_collapses_spaces_and_leaves_code_alone() {
    // up04: lowercase start, trailing spaces, a line with no period running into the expert line.
    assert_eq!(
        tidy_t("make it pop  \nOne strong focal point,  higher contrast. Check it in the browser.  ", "coding-agent", "line"),
        "Make it pop.\nOne strong focal point, higher contrast. Check it in the browser."
    );
    // up14: lowercase start only.
    assert_eq!(tidy_t("this is so slow when there's a lot of orders, make it faster.", "coding-agent", "line"), "This is so slow when there's a lot of orders, make it faster.");
    // Sentence starts after a period, not after an abbreviation, a version or a file name.
    assert_eq!(tidy_t("fix the modal. then check it, e.g. on safari. v1.2 is fine. see app.tsx too", "coding-agent", "line"), "Fix the modal. Then check it, e.g. on safari. v1.2 is fine. See app.tsx too");
    // Code is untouched: inline, fenced, and an identifier or command at the start.
    assert_eq!(tidy_t("`useEffect`  runs twice", "coding-agent", "none"), "`useEffect` runs twice");
    assert_eq!(tidy_t("npm run build fails with `Error:  x`", "coding-agent", "none"), "npm run build fails with `Error:  x`");
    assert_eq!(tidy_t("the error is\n```\nfoo   bar  \n```\nfix it", "coding-agent", "line"), "The error is\n```\nfoo   bar  \n```\nfix it");
    assert_eq!(tidy_t("src/app.tsx is slow", "coding-agent", "none"), "src/app.tsx is slow");
    assert_eq!(tidy_t("node.js crashes", "coding-agent", "none"), "node.js crashes");
    // Already clean text comes back byte-identical; lists keep their lines; blank lines collapse to one.
    let clean = "The jump feels floaty. Options that fit: a faster fall than rise, variable jump height.";
    assert_eq!(tidy_t(clean, "coding-agent", "line"), clean);
    assert_eq!(tidy_t("fix these\n- one\n- two", "coding-agent", "line"), "Fix these\n- one\n- two");
    assert_eq!(tidy_t("fix these\n\n- one\n- two", "coding-agent", "line"), "Fix these\n\n- one\n- two");
    assert_eq!(tidy_t("Subject: Quick update\nHi Sam, the demo moved.", "chat", "none"), "Subject: Quick update\nHi Sam, the demo moved.");
    assert_eq!(tidy_t("a\n\n\n\nb", "chat", "none"), "A\n\nB");
    // Format targets: spaces only for messages and media, no added periods; music style lines stay lowercase tags.
    assert_eq!(tidy_t("hey Sam\nThanks", "chat", "format"), "Hey Sam\nThanks");
    assert_eq!(tidy_t("lo-fi hip hop,  warm keys", "music", "format"), "lo-fi hip hop, warm keys");
    // The JSON entry point the app calls.
    let v: serde_json::Value = serde_json::from_str(&tidy_json(r#"{"text":"make it pop  "}"#)).unwrap();
    assert_eq!(v["text"], "Make it pop");
}

#[test]
fn cleaning_settles_self_corrections_and_drops_hedge_filler() {
    // up07 kept "and not blurry"; up12, ho03, ho04 kept "kinda"; up08 and up32 kept "or something".
    let b = press("make the navbar sticky and blurry, actually no not blurry, just solid black when you scroll down", "cursor", "sharpen");
    assert!(b.system.contains("is \"sticky and solid black\""), "{}", b.system);
    assert!(b.system.contains("\"kinda\", \"or something\""));
    // The static base stays small.
    let base = press("Are we ensuring the prompt keeps the person's intention?", "terminal", "sharpen");
    assert!(base.system.chars().count() < 2500, "{}", base.system.chars().count());
}

#[test]
fn expert_line_is_one_sentence_of_options_that_agree_with_the_ask() {
    let b = press("when I hit the enemies it doesn't feel like anything, there's no oomph", "cursor", "sharpen");
    assert_eq!(b.plus, Plus::Line);
    assert!(b.system.contains("one full sentence") && b.system.contains("options that fit:") && b.system.contains("start with Avoid"), "{}", b.system);
    assert!(b.system.contains("nothing they ruled out or want kept"));
    assert!(b.system.contains("bare noun fragments"));
    // up12: a bullet list instead of the sentence is caught; the sentence passes.
    let said = "the camera is super annoying, it kinda lags behind and then snaps, and when you run right you can't see what's coming";
    let list = "The camera is super annoying: it lags behind and then snaps, and when you run right you can't see what's coming.\n\n- camera smoothing\n- look-ahead in the direction of travel\n\nPlaytest it and tell me how it feels before you call it done.";
    assert!(issues(said, list, "coding-agent", "sharpen", true, "line").iter().any(|i| i.contains("not a list")));
    // The live re-run's variant: one "Add ..." line per option, no bullets.
    let lines = "The camera is super annoying, it lags behind and then snaps, and when you run right you can't see what's coming.\n\nAdd camera smoothing to reduce lag and snapping.\nAdd a look-ahead so the view shifts toward the direction you run.\nAdd a dead zone to keep the camera steady.\n\nPlaytest it and tell me how it feels before you call it done.";
    assert!(issues(said, lines, "coding-agent", "sharpen", true, "line").iter().any(|i| i.contains("not a list")));
    let good = "The camera is super annoying: it lags behind and then snaps, and when you run right you can't see what's coming. Options that fit: camera smoothing, look-ahead in the direction of travel, a dead zone. Playtest it and tell me how it feels before you call it done.";
    assert!(issues(said, good, "coding-agent", "sharpen", true, "line").is_empty(), "{:?}", issues(said, good, "coding-agent", "sharpen", true, "line"));
}

#[test]
fn questions_keep_their_shape_and_the_tag_comma() {
    // rp35: "it wasn't at all, right?" became "wasn't at all right?".
    let b = press("So let me get this straight, uh, right now the processing of what happened, it, uh, Like, it wasn't at all, right? It was straight up. uh, or what dictation, right?", "terminal", "sharpen");
    assert!(b.system.contains("\"it wasn't at all, right?\" keeps the comma") && b.system.contains("is a tic"));
    let said = "so let me get this straight, uh, right now the processing of what happened, it, uh, like, it wasn't at all, right? it was straight up. uh, or what dictation, right?";
    let bad = "Let me get this straight: the processing of what happened wasn't at all right? It was straight up. Or what dictation?";
    assert!(issues(said, bad, "coding-agent", "sharpen", false, "none").iter().any(|i| i.contains("comma before the tag question")));
    let good = "Let me get this straight: right now the processing didn't happen at all, right? It was straight-up dictation?";
    assert!(guard::lost_tag_comma(said, &good.to_lowercase()).is_none());
    // "Is that right?" with no tag in what they said is not a lost comma.
    assert!(guard::lost_tag_comma("is that right?", "is that right?").is_none());
}

#[test]
fn music_keeps_the_song_topic_and_a_short_style_line() {
    // ho06: "about driving at night" vanished; up19: duplicate tags in a long style line.
    let b = press("make a song that sounds kinda like daft punk, like french house, robot vocals, about driving at night, upbeat", "suno", "sharpen");
    assert!(b.system.contains("(\"about driving at night\")") && b.system.contains("six to ten") && b.system.contains("no near-duplicate tags"), "{}", b.system);
    let said = "make a song that sounds kinda like daft punk, like french house, robot vocals, about driving at night, upbeat";
    let bad = "French house, upbeat, bright synths, vocoder robot vocals, crisp electronic production, driving groove";
    assert!(issues(said, bad, "music", "sharpen", true, "format").iter().any(|i| i.contains("about driving at night")));
    assert!(issues(said, &format!("{bad}, about driving at night"), "music", "sharpen", true, "format").is_empty());
    assert_eq!(guard::song_topic("a lofi beat for studying, no vocals"), None);
    assert_eq!(tidy_t("lo-fi hip hop, warm keys, rain ambience, Warm keys, instrumental\n\n[Verse]\nrain, rain", "music", "format"), "lo-fi hip hop, warm keys, rain ambience, instrumental\n\n[Verse]\nrain, rain");
}

#[test]
fn root_cause_clause_does_not_echo_fix_it() {
    // ho18, up06: "Fix it. Find the root cause and fix it, then ..." read twice.
    let b = press("the csv export is wrong, the dates are all shifted by like a day for people in the US, fix it", "terminal", "sharpen");
    let c = b.check.unwrap_or_default();
    assert!(c.starts_with("Find the root cause first, then ") && !c.contains("fix it"), "{c}");
    // Neon's re-judge (ho11, up13): with no "fix" said, "first, then run the tests" never asked for the fix.
    let c = press("the modal doesn't close when you click outside anymore, it used to work", "terminal", "sharpen").check.unwrap_or_default();
    assert!(c.starts_with("Find the root cause and fix it, then "), "{c}");
}

/// Real presses (2026-12-20): a polite ask ("can you ...", "I want ... Can you do that?") is a request, not a
/// question, so it isn't stuck at cleaned words; real questions stay questions.
#[test]
fn polite_asks_are_requests_and_questions_stay_questions() {
    for t in [
        "Hey, um, yeah. Can can you make it more bouncy the object?",
        "Okay, fabulous. Here's what I want, right? I want a website to looking really clean, slick, wonderful. Can you do that?",
        "could you make the header sticky?",
    ] {
        let b = press(t, "terminal", "sharpen");
        assert_ne!(b.kind, ReqKind::Question, "{t}");
    }
    for t in [
        "Is the latest version kind of rerunning?",
        "Or is the message not being sent to AI?",
        "Is it just me or when I am sending commands, it's like not really doing anything, only maybe improving grammar a bit, or is that how it's supposed to be because my prompting is kind of good?",
        "can you explain why the build is slow?",
        "can you hear me?",
    ] {
        let b = press(t, "terminal", "sharpen");
        assert_ne!(b.plus, Plus::Line, "{t}");
    }
}
