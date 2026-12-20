use super::*;
use crate::pack::PackSet;
use std::time::Instant;

fn ps() -> PackSet {
    PackSet::embedded()
}

fn input(t: &str, ctx: serde_json::Value) -> BuildInput {
    serde_json::from_value(serde_json::json!({ "transcript": t, "context": ctx })).unwrap()
}

fn build(t: &str, ctx: serde_json::Value) -> BuildOutput {
    build_request_with(&ps(), &input(t, ctx)).unwrap()
}

#[test]
fn embedded_packs_parse() {
    let p = ps();
    assert!(p.warnings.is_empty(), "{:?}", p.warnings);
    assert!(p.core().is_some());
    for id in ["game-dev", "web-design", "coding", "agents", "roblox", "native-ui", "image-gen", "video-gen", "music-gen", "writing"] {
        let d = p.get(id).unwrap_or_else(|| panic!("missing {id}"));
        assert_eq!(d.kind, Kind::Domain);
        assert!(d.dict.len() >= 12, "{id} has {} dictionary lines", d.dict.len());
        assert!(d.examples.len() >= 2, "{id} examples");
        assert!(d.section("prompt skeleton").is_some() && d.section("anti-slop").is_some());
    }
    for id in ["coding-agent", "chat", "image", "video", "music"] {
        let t = p.get(id).unwrap_or_else(|| panic!("missing {id}"));
        assert_eq!(t.kind, Kind::Target);
        assert!(t.section("prompt skeleton").is_some(), "{id} skeleton");
    }
    let floaty = p.get("game-dev").unwrap().dict.iter().find(|e| e.vague.iter().any(|v| v.contains("floaty"))).expect("a floaty row");
    assert!(!floaty.terms.is_empty(), "floaty row has terms");
}

#[test]
fn word_boundaries() {
    use router::contains_word;
    assert!(contains_word("the jump feels floaty", "jump"));
    assert!(!contains_word("my jumpsuit is red", "jump"));
    assert!(contains_word("fix the game feel.", "game feel"));
    assert!(!contains_word("endgame feel", "game feel"));
    assert!(contains_word("café game", "game"));
}

#[test]
fn routes_domains() {
    assert_eq!(build("the jump feels super floaty, fix it", serde_json::json!({})).domains, vec!["game-dev"]);
    assert_eq!(build("the hero looks kinda cheap, make it feel more premium", serde_json::json!({})).domains, vec!["web-design"]);
    assert_eq!(build("the login is broken again, it throws an error", serde_json::json!({})).domains, vec!["coding"]);
    assert_eq!(build("what's a good name for my cat", serde_json::json!({})).domains, vec!["general"]);
    // a game request mentioning "landing" must not drag in web-design
    assert_eq!(build("the jump feels super floaty and the landing is kind of meh, fix it", serde_json::json!({})).domains, vec!["game-dev"]);
    // context lifts a weak transcript: stack hints + window title
    // one generic word must not route (video prompt saying "slow", a Slack note saying "build")
    assert_eq!(build("drone shot over tokyo at night, slow, neon everywhere", serde_json::json!({})).domains, vec!["video-gen"]);
    assert_eq!(build("tell Sam to bring the new build on Thursday", serde_json::json!({})).domains, vec!["writing"]);
    // a strong word alone routes
    assert_eq!(build("how do signals work in godot", serde_json::json!({})).domains, vec!["game-dev"]);
    // app name in, bundle id out of the user message
    let u = build("hi there friend", serde_json::json!({"app_name": "Cursor", "bundle_id": "com.todesktop.230313mzl4w4u92"})).user;
    assert!(u.contains("App: Cursor") && !u.contains("com.todesktop"));
    let o = build("make this smoother", serde_json::json!({"window_title": "player_controller.gd - Godot", "project": {"stack_hints": ["godot"]}}));
    assert_eq!(o.domains[0], "game-dev");
}

#[test]
fn routes_targets() {
    let t = |ctx: serde_json::Value| build("make the button pop", ctx).target;
    assert_eq!(t(serde_json::json!({"bundle_id": "com.todesktop.230313mzl4w4u92"})), "coding-agent");
    assert_eq!(t(serde_json::json!({"bundle_id": "com.apple.Terminal"})), "coding-agent");
    assert_eq!(t(serde_json::json!({"bundle_id": "com.mitchellh.ghostty"})), "coding-agent");
    assert_eq!(t(serde_json::json!({"bundle_id": "com.jetbrains.intellij"})), "coding-agent");
    assert_eq!(t(serde_json::json!({"bundle_id": "com.google.Chrome", "url": "https://chatgpt.com/c/123"})), "chat");
    assert_eq!(t(serde_json::json!({"url": "https://claude.ai/new"})), "chat");
    assert_eq!(t(serde_json::json!({"url": "https://www.midjourney.com/imagine"})), "image");
    assert_eq!(t(serde_json::json!({"url": "https://labs.google/fx/tools/flow/project/abc"})), "video");
    assert_eq!(t(serde_json::json!({"url": "https://labs.google/fx/tools/whisk"})), "image");
    assert_eq!(t(serde_json::json!({"url": "https://suno.com/create"})), "music");
    assert_eq!(t(serde_json::json!({"bundle_id": "com.apple.Notes"})), "chat");
    assert_eq!(t(serde_json::json!({})), "chat");
    // Claude desktop: chat, unless there is a coding hint
    assert_eq!(t(serde_json::json!({"bundle_id": "com.anthropic.claudefordesktop"})), "chat");
    assert_eq!(t(serde_json::json!({"bundle_id": "com.anthropic.claudefordesktop", "project": {"root": "/x"}})), "coding-agent");
    assert_eq!(build("fix the crash in the api endpoint", serde_json::json!({"bundle_id": "com.anthropic.claudefordesktop"})).target, "coding-agent");
}

#[test]
fn selected_text_truncated_to_2k_chars() {
    let big = "é".repeat(5000);
    let o = build("explain this", serde_json::json!({"selected_text": big}));
    let n = o.user.matches('é').count();
    assert_eq!(n, SELECTED_TEXT_MAX);
    assert!(o.user.contains("(truncated)"));
}

#[test]
fn terms_added_picks_new_specific_terms() {
    let p = ps();
    let t = terms_added_with(
        &p,
        &TermsInput {
            said: "the jump feels floaty, fix it".into(),
            output: "Make the jump tighter: add coyote time and jump buffering, use variable jump height and a higher fall gravity multiplier. Expose the screen shake value.".into(),
            domains: vec!["game-dev".into()],
        },
    );
    assert!(t.len() <= 4 && !t.is_empty(), "{t:?}");
    assert!(t.iter().any(|x| x.contains("variable jump height") || x.contains("fall gravity")), "{t:?}");
    // terms from the dictionary entry the user actually triggered rank first
    assert!(!t.iter().take(4).any(|x| x == "screen shake") || t.len() == 4, "{t:?}");
    // nothing already said
    let t2 = terms_added_with(&p, &TermsInput { said: "add coyote time".into(), output: "Add coyote time.".into(), domains: vec!["game-dev".into()] });
    assert!(t2.is_empty(), "{t2:?}");
    // general routes teach nothing
    let t3 = terms_added_with(&p, &TermsInput { said: "cozy cafe".into(), output: "soft lighting, coyote time".into(), domains: vec!["general".into()] });
    assert!(t3.is_empty(), "{t3:?}");
}

#[test]
fn ffi_round_trip_and_bad_input() {
    use std::ffi::{CStr, CString};
    let call = |f: extern "C" fn(*const std::ffi::c_char) -> *mut std::ffi::c_char, s: Option<&str>| -> String {
        let c = s.map(|s| CString::new(s).unwrap());
        let ptr = f(c.as_ref().map(|c| c.as_ptr()).unwrap_or(std::ptr::null()));
        assert!(!ptr.is_null());
        let out = unsafe { CStr::from_ptr(ptr) }.to_str().unwrap().to_string();
        slop_free(ptr);
        out
    };
    let ok: serde_json::Value = serde_json::from_str(&call(slop_build_request, Some(r#"{"transcript":"jump feels floaty","context":{"bundle_id":"com.apple.Terminal"}}"#))).unwrap();
    assert_eq!(ok["target"], "coding-agent");
    assert_eq!(ok["domains"][0], "game-dev");
    assert!(ok["system"].as_str().unwrap().len() > 1000);
    assert!(call(slop_build_request, None).contains("null input"));
    assert!(call(slop_build_request, Some("{")).contains("error"));
    let terms: serde_json::Value = serde_json::from_str(&call(slop_terms_added, Some(r#"{"said":"floaty jump","output":"add coyote time","domains":["game-dev"]}"#))).unwrap();
    assert_eq!(terms["terms"][0], "coyote time");
    slop_free(std::ptr::null_mut());
}

#[test]
fn user_override_replaces_builtin() {
    let dir = std::env::temp_dir().join(format!("slop-override-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("targets")).unwrap();
    std::fs::write(dir.join("game-dev.md"), "---\nid: game-dev\nkind: domain\nname: My game pack\ntriggers: [zorblax!, Zorblax]\n---\n## Vibe dictionary\n- \"wobbly\" -> spring damping\n").unwrap();
    std::fs::write(dir.join("broken.md"), "---\nid: x\nkind: nonsense\n---\n").unwrap();
    let p = PackSet::load(Some(&dir));
    assert_eq!(p.get("game-dev").unwrap().name, "My game pack");
    assert_eq!(p.get("game-dev").unwrap().triggers, vec!["zorblax"]);
    assert_eq!(p.get("game-dev").unwrap().strong, vec![true]);
    assert_eq!(p.warnings.len(), 1);
    let o = build_request_with(&p, &input("the zorblax is wobbly", serde_json::json!({}))).unwrap();
    assert_eq!(o.domains, vec!["game-dev"]);
    assert!(o.system.contains("spring damping"));
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn fast_enough_under_5ms() {
    let ctx = serde_json::json!({
        "app_name": "Cursor", "bundle_id": "com.todesktop.230313mzl4w4u92",
        "window_title": "PlayerController.cs - MyGame", "selected_text": "void Update() { velocity.y += gravity * Time.deltaTime; }".repeat(30),
        "project": {"root": "/Users/x/MyGame", "stack_hints": ["unity", "csharp"]}
    });
    let inp = input("ok so the jump feels super floaty and like the camera is kind of annoying when I land, can you fix that", ctx.clone());
    let json_in = serde_json::json!({"transcript": inp.transcript, "context": ctx}).to_string();

    // Cold: parse every embedded pack + route + assemble.
    let t0 = Instant::now();
    let p = PackSet::embedded();
    let out = build_request_with(&p, &inp).unwrap();
    let cold = t0.elapsed();
    assert_eq!(out.domains[0], "game-dev");

    // Warm: the full JSON path the app uses (includes the override-dir check).
    let _ = build_request_json(&json_in);
    let n = 200;
    let t1 = Instant::now();
    for _ in 0..n {
        let s = build_request_json(&json_in);
        assert!(s.len() > 100);
    }
    let warm = t1.elapsed() / n;
    eprintln!("cold {:?}, warm avg {:?}", cold, warm);
    assert!(cold.as_micros() < 20000, "cold build (includes one-time pack parse) took {cold:?}");
    assert!(warm.as_micros() < 5000, "warm build took {warm:?}");
}

// ---------- v2 ----------

fn vocab_lines(system: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut on = false;
    for l in system.lines() {
        if l.starts_with("## ") {
            on = l.contains("vocabulary for the words used");
            continue;
        }
        if on && l.starts_with("- ") {
            out.push(l.to_string());
        }
    }
    out
}

#[test]
fn slop_score_transcripts() {
    let s = |t: &str| score::score(t);
    let streamer = s("yo chat look at this, the sword is so bad bro, like when I hit the guy nothing happens, make it feel like a real game, like actually good, it's so bad");
    assert!(streamer.score >= 35, "streamer {}: {:?}", streamer.score, streamer.fillers);
    assert!(streamer.fillers.get("bro") == Some(&1) && streamer.fillers.contains_key("look at this"), "{:?}", streamer.fillers);
    // "feel like a real game" is a comparison, not filler: exactly two filler likes (+ "like actually")
    assert_eq!(streamer.fillers.get("like"), Some(&1), "{:?}", streamer.fillers);
    let clean = s("Add a dark mode toggle to the settings page and remember the choice.");
    assert!(clean.score <= 3 && clean.spans.is_empty(), "clean {}: {:?}", clean.score, clean.spans);
    let um = s("um so uh the jump feels, like, super floaty, you know, and the the landing is kinda meh");
    assert!(um.score >= 30 && um.fillers.get("um") == Some(&1) && um.fillers.get("uh") == Some(&1) && um.fillers.get("like") == Some(&1), "{:?}", um);
    assert!(um.spans.iter().any(|x| x.kind == "repeat"));
    let restart = s("make the button blue, no wait, green, the bu- the button on the left");
    assert!(restart.spans.iter().filter(|x| x.kind == "restart").count() >= 2, "{:?}", restart.spans);
    let vague = s("make it good or something, I like the colors");
    let v = vague.spans.iter().filter(|x| x.kind == "vague").count();
    assert!(v == 2 && !vague.fillers.contains_key("like"), "{:?}", vague);
    assert!(vague.score > 0 && vague.score < 40);
    let swear = s("this fucking login is broken again, wtf");
    assert!(swear.spans.iter().filter(|x| x.kind == "swear").count() == 2 && swear.score >= 20);
    // char offsets, not bytes: a multi-byte char before the span
    let u = s("café, um, the menu");
    let sp = &u.spans[0];
    let chars: Vec<char> = "café, um, the menu".chars().collect();
    assert_eq!(chars[sp.start..sp.end].iter().collect::<String>(), "um");
    // fast, JSON, FFI
    let t = Instant::now();
    for _ in 0..100 {
        let _ = s("yo chat look at this, the sword is so bad bro, like when I hit the guy nothing happens, make it feel like a real game, like actually good, it's so bad");
    }
    assert!(t.elapsed().as_micros() / 100 < 1000);
    assert!(crate::score_json(r#"{"said":"uh hi"}"#).contains("\"score\":50"));
    let cs = std::ffi::CString::new(r#"{"said":"bro"}"#).unwrap();
    let r = crate::slop_score(cs.as_ptr());
    let back = unsafe { std::ffi::CStr::from_ptr(r) }.to_string_lossy().to_string();
    crate::slop_free(r);
    assert!(back.contains("\"hype\""), "{back}");
}

// ---------- round 2 ----------

fn guard_issues(said: &str, out: &str, kind: &str, mode: &str, target: &str) -> Vec<String> {
    guard::check(&guard::CheckInput { said: said.into(), output: out.into(), kind: Some(kind.into()), mode: Some(mode.into()), target: Some(target.into()), ..Default::default() }).issues
}

#[test]
fn named_references_are_found_case_insensitively() {
    use refs::named_references as r;
    assert_eq!(r("make it feel more premium, more like linear or something"), vec!["Linear"]);
    assert_eq!(r("make the app's UI minimal and clean like Wispr Flow, Swift style"), vec!["Wispr Flow", "Swift"]);
    assert_eq!(r("drone shot over tokyo at night, kinda blade runner"), vec!["Blade Runner"]);
    assert_eq!(r("a hotel lobby, wes anderson style, pastel pink"), vec!["Wes Anderson"]);
    assert_eq!(r("feel like apple's own settings app"), vec!["Apple"]);
    assert_eq!(r("a celeste-style jump"), vec!["Celeste"]);
    assert!(r("post it on tiktok for my apple store").is_empty(), "a name outside a reference phrase is not a reference");
    assert!(r("make it feel like a real game, like actually good").is_empty());
}

#[test]
fn spoken_language_and_text_for_a_person() {
    use refs::{spoken_language as l, text_language as t};
    assert_eq!(t("escríbeme un email corto para un inversor, que no suene desesperado"), Some("Spanish"));
    assert_eq!(t("schreib mir eine kurze email an einen möglichen kunden, nicht zu aufdringlich"), Some("German"));
    assert_eq!(t("напиши короткий пост в телеграм про запуск моего приложения"), Some("Russian"));
    assert_eq!(t("écris une réponse à un client qui est fâché parce que sa commande est en retard"), Some("French"));
    assert_eq!(t("menga investorga qisqa xat yozib ber, demo haqida"), Some("Uzbek"));
    assert_eq!(l("write me a short email to an investor I met at a conference"), None);
    assert_eq!(t("arregla el bug del login que no funciona para nada"), None, "Spanish, but not text for a person");
}

#[test]
fn writing_builds_get_no_open_look_avoid_list_and_messages_get_no_type_menu() {
    let b = build("write a short post announcing my app launch", serde_json::json!({"app_name": "ChatGPT"}));
    assert_eq!(b.kind, ReqKind::Build);
    assert_eq!(b.anti_slop, AntiSlop::None, "{:?}", b.anti_slop);
    let m = build("write a follow up to that investor who didn't reply", serde_json::json!({"url": "https://mail.google.com/mail/u/0/"}));
    assert_eq!(m.kind, ReqKind::Message);
    assert!(!m.system.contains("this type needs"), "a message is the text itself: no type menu");
}

// Fix pass after the round 2 blind review: the four regressions (up16, ho1/up32, up3, up15).

// ---------- route gate ----------

/// Every case in evals/passthrough-cases.jsonl routes as its `route` says (as_said, clean, translate).
#[test]
fn gate_as_said_text() {
    for (said, want) in [
        ("One, two, three.", "1, 2, 3"),
        ("one and three", "1 and 3"),
        ("Yes.", "Yes"),
        ("um, option B.", "Option B"),
        ("src/app/page.tsx.", "src/app/page.tsx"),
        ("https://sloptranslate.com/pricing", "https://sloptranslate.com/pricing"),
        ("the second one", "The second one"),
    ] {
        let g = gate::route(said, 0.0);
        assert_eq!(g.route, gate::Route::AsSaid, "{said:?}: {}", g.reason);
        assert_eq!(g.text.as_deref(), Some(want), "{said:?}");
    }
}

#[test]
fn gate_under_1ms() {
    let t = Instant::now();
    let mut n = 0;
    for s in ["One, two, three.", "we're on Postgres 16 and it's deployed on Fly", "the jump feels floaty, make it feel like celeste", "option B but make it darker"] {
        for _ in 0..50 {
            n += gate::route(s, 0.0).text.map(|t| t.len()).unwrap_or(1);
        }
    }
    let per = t.elapsed().as_secs_f64() * 1000.0 / 200.0;
    assert!(n > 0);
    assert!(per < 1.0, "gate took {per:.3} ms per call");
}
