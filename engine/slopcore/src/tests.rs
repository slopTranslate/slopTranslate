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
fn system_prompt_is_stable_and_user_has_the_volatile_parts() {
    let a = build("the jump feels floaty", serde_json::json!({"bundle_id": "com.apple.Terminal", "window_title": "zsh 1"}));
    let b = build("the jump feels weird, fix it", serde_json::json!({"bundle_id": "com.googlecode.iterm2", "window_title": "other", "selected_text": "fn jump()"}));
    assert_eq!((a.target.as_str(), &a.domains), (b.target.as_str(), &b.domains));
    let head = |x: &str| x[..x.find("# This request").unwrap()].to_string();
    assert_eq!(head(&a.system), head(&b.system), "the static prefix must not depend on transcript or context");
    assert!(!a.system.contains("zsh 1") && !a.system.contains("floaty\n</transcript>"));
    assert!(a.user.contains("Window: zsh 1") && a.user.contains("<transcript>\nthe jump feels floaty\n</transcript>"));
    assert!(a.system.contains("vocabulary for the words used") && a.system.contains("coyote time") && a.system.contains("Mode: sharpen"));
    assert!(a.system.contains("Target: Coding agent"));
    // domain order in the system prompt is by id, not by score
    let ps = ps();
    let x = system_prompt(&ps, "chat", &["web-design".into(), "coding".into()], Mode::Sharpen, &PromptOpts::default(), "");
    let y = system_prompt(&ps, "chat", &["coding".into(), "web-design".into()], Mode::Sharpen, &PromptOpts::default(), "");
    assert_eq!(x, y);
}

#[test]
fn modes_and_errors() {
    let p = ps();
    let lit = build_request_with(&p, &serde_json::from_str(r#"{"transcript":"hi there","mode":"literal"}"#).unwrap()).unwrap();
    assert!(lit.system.contains("Mode: literal") && lit.max_tokens < 1000);
    assert!(build_request_with(&p, &serde_json::from_str(r#"{"transcript":"  "}"#).unwrap()).is_err());
    assert!(build_request_with(&p, &serde_json::from_str(r#"{"transcript":"x","mode":"loud"}"#).unwrap()).is_err());
    assert!(build_request_json("not json").contains("\"error\""));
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
fn injection_is_number_free_and_code_free_unless_asked() {
    let line = r#"- "like linear" -> hairline borders (white at 6-10%), 13-14px UI text, fast motion (150-250ms), `workspace:Raycast`, ease (cubic-bezier(0.2,0,0,1)), fall gravity, start at 2x, contrast 4.5:1"#;
    let e = pack::parse_pack(&format!("---\nid: t\nkind: domain\nname: T\n---\n## Vibe dictionary\n{line}\n"), "t.md").unwrap().dict.remove(0);
    let plain = render_row(&e, false).unwrap();
    assert!(!plain.chars().any(|c| c.is_ascii_digit()), "{plain}");
    assert!(plain.contains("hairline borders") && plain.contains("UI text") && plain.contains("fast motion") && plain.contains("fall gravity"), "{plain}");
    assert!(!plain.contains("Raycast") && !plain.contains("cubic-bezier") && !plain.contains("start at"), "{plain}");
    let precise = render_row(&e, true).unwrap();
    assert!(precise.contains("150-250ms") && precise.contains("13-14px"), "{precise}");
    assert!(!precise.contains("Raycast"), "code names never go in: {precise}");

    // every built-in pack, as injected: no digits in vocabulary rows without a precision ask
    let p = ps();
    for t in ["make it pop", "the jump feels floaty", "make a lofi beat", "drone shot over tokyo", "the sword feels bad in roblox", "make the app ui clean like wispr flow"] {
        let o = build(t, serde_json::json!({}));
        for l in vocab_lines(&o.system) {
            let rhs = l.split_once("->").map(|x| x.1).unwrap_or("");
            assert!(!rhs.chars().any(|c| c.is_ascii_digit()), "{t}: number injected: {l}");
            assert!(guard::impl_tokens(rhs).is_empty(), "{t}: implementation term injected: {l} {:?}", guard::impl_tokens(rhs));
        }
    }
    let tuned = build("tune the jump values, it feels floaty", serde_json::json!({}));
    assert!(tuned.precision && tuned.system.contains("Values: the user asked for numbers"));
    assert!(!build("the jump feels floaty", serde_json::json!({})).precision);
    let _ = p;
}

#[test]
fn request_kinds() {
    let k = |t: &str, ctx: serde_json::Value| build(t, ctx).kind;
    assert_eq!(k("the login is broken again, it sends me back to the login page", serde_json::json!({})), ReqKind::Fix);
    assert_eq!(k("make the morph animation smoother", serde_json::json!({})), ReqKind::Tweak, "round 2: a feel tweak is not a fix");
    assert_eq!(k("why is this so slow", serde_json::json!({})), ReqKind::Question);
    assert_eq!(k("um so how does the jump buffer work", serde_json::json!({})), ReqKind::Question);
    assert_eq!(k("can you make the hero feel premium", serde_json::json!({})), ReqKind::Tweak);
    assert_eq!(k("build me a landing page for my coffee subscription", serde_json::json!({})), ReqKind::Build);
    assert_eq!(k("build me a landing page for my coffee subscription thing", serde_json::json!({})), ReqKind::Build);
    assert_eq!(k("make the navbar sticky and blurry, actually no not blurry, just solid black when you scroll down", serde_json::json!({})), ReqKind::Tweak);
    assert_eq!(k("ok so the hero section looks kinda cheap honestly, make it feel more premium", serde_json::json!({})), ReqKind::Redesign);
    assert_eq!(k("make the landing page not look like AI slop, it looks so generic", serde_json::json!({})), ReqKind::Redesign);
    assert_eq!(k("this settings screen is so boring, redo it", serde_json::json!({})), ReqKind::Redesign);
    assert_eq!(k("make it pop", serde_json::json!({})), ReqKind::Tweak);
    assert_eq!(k("the checkout page looks generic and the button is broken", serde_json::json!({})), ReqKind::Fix);
    assert_eq!(ReqKind::parse("create"), Some(ReqKind::Tweak), "old stored kind still parses");
    let b = build("build me a landing page for my coffee subscription thing", serde_json::json!({}));
    assert!(b.system.contains("Kind: build") && b.system.contains("nothing to keep") && !b.system.contains("Kind: tweak"));
    let r = build("the hero looks cheap", serde_json::json!({}));
    assert!(r.system.contains("Kind: redesign") && !r.system.contains("Nothing exists yet"));
    let j = build_request_json(r#"{"transcript": "build me a site for my band"}"#);
    assert!(j.contains("\"kind\":\"build\""), "{j}");
    assert_eq!(k("hey Sam the demo moved to Thursday at 3", serde_json::json!({"bundle_id": "com.tinyspeck.slackmacgap"})), ReqKind::Message);
    assert_eq!(
        k("just make the app great, swarm, do subagents, your job is to execute the code, be fast, I want to see what's going on", serde_json::json!({})),
        ReqKind::Agent
    );
    assert_eq!(k("cozy cafe at night", serde_json::json!({"url": "https://www.midjourney.com/imagine"})), ReqKind::Build);
    let o = build("why is this slow", serde_json::json!({}));
    assert!(o.system.contains("Kind: question"), "kind goes in the last lines");
    let forced: BuildInput = serde_json::from_value(serde_json::json!({"transcript": "make it pop", "kind": "fix"})).unwrap();
    assert_eq!(build_request_with(&ps(), &forced).unwrap().kind, ReqKind::Fix);
}

#[test]
fn anti_slop_tiers_and_flag() {
    let open = build("build me a landing page for my coffee subscription", serde_json::json!({}));
    assert_eq!(open.anti_slop, AntiSlop::OpenBuild);
    assert!(open.system.contains("Default patterns to avoid") && open.system.contains("look left open"));
    let off: BuildInput = serde_json::from_value(serde_json::json!({"transcript": "build me a landing page for my coffee subscription", "anti_slop_open_builds": false})).unwrap();
    let off = build_request_with(&ps(), &off).unwrap();
    assert_eq!(off.anti_slop, AntiSlop::None);
    assert!(!off.system.contains("Default patterns to avoid"));
    let explicit = build("make the landing page not look like AI slop", serde_json::json!({}));
    assert_eq!(explicit.anti_slop, AntiSlop::Explicit);
    let styled = build("build me a dark brutalist landing page for my band", serde_json::json!({}));
    assert_eq!(styled.anti_slop, AntiSlop::None, "look given -> no tier (b)");
    let fix = build("the buttons are misaligned on the pricing page", serde_json::json!({}));
    assert_eq!(fix.anti_slop, AntiSlop::None);
    assert!(fix.system.contains("Anti-slop: none") && !fix.system.contains("Default patterns to avoid"));
}

#[test]
fn guard_checks() {
    let c = |said: &str, out: &str, kind: &str| guard::check(&guard::CheckInput { said: said.into(), output: out.into(), kind: Some(kind.into()), ..Default::default() });
    assert!(c("make the jump less floaty", "Make the jump feel snappy and weighty. Use the tools that fit: faster fall, coyote time.", "fix").ok);
    // invented numbers
    let r = c("the cards jump in weird", "Make the cards reveal over 150-250 ms with a 0.35 s fade.", "fix");
    assert!(!r.ok && r.issues.iter().any(|i| i.contains("150") && i.contains("0.35")), "{:?}", r.issues);
    // numbers the user said must survive, and may appear
    let r = c("move the demo to 3 pm thursday", "Move the demo to Thursday afternoon.", "message");
    assert!(!r.ok && r.issues[0].contains("3"), "{:?}", r.issues);
    assert!(c("make the gap 24px", "Set the gap to 24px.", "fix").ok);
    // files, quoted text, backticks
    let r = c("fix the bug in PlayerController.cs where \"Game Over\" shows twice", "Fix the double game over screen.", "fix");
    assert!(!r.ok && r.issues.iter().any(|i| i.contains("PlayerController.cs") && i.contains("Game Over")), "{:?}", r.issues);
    // labels, persona, preamble
    assert!(!c("make it pop", "Goal: make it pop.\nDone when: it pops.", "create").ok);
    assert!(!c("make it pop", "You are an expert designer. Make it pop.", "create").ok);
    assert!(!c("make it pop", "Here's the prompt: make it pop.", "create").ok);
    // voice slips and precision false positives
    assert!(!c("the hero looks cheap", "Make the hero premium. Let the agent choose the approach.", "create").ok);
    assert!(!c("the hero looks cheap", "Make the hero premium. Ask you to show a screenshot.", "create").ok);
    assert!(!intent::wants_precision("make it clear, intuitive, conveys value"));
    assert!(intent::wants_precision("tune the jump, give me the exact values"));
    // short asks stay short
    let r = c("make it pop", "One. Two. Three. Four. Five.", "create");
    assert!(!r.ok && r.issues.iter().any(|i| i.contains("three sentences")), "{:?}", r.issues);
    // implementation names the user didn't say
    let r = c("the sword hits do nothing", "Use `workspace:GetPartBoundsInBox` and AnimationTrack:AdjustSpeed(0) for hit-stop.", "fix");
    assert!(!r.ok && r.issues.iter().any(|i| i.contains("implementation")), "{:?}", r.issues);
    let r = c("the cards jump", "Animate only transform and opacity with will-change and translateY.", "fix");
    assert!(!r.ok, "CSS property names are the how");
    // ...unless the user said or selected them
    let sel = guard::check(&guard::CheckInput { said: "this is slow".into(), output: "The loop calls `findUnique` once per order; make it fast.".into(), kind: Some("fix".into()), context: Some("db.customer.findUnique(...)".into()), ..Default::default() });
    assert!(sel.ok, "{:?}", sel.issues);
    // brand names are not code
    assert!(c("make it like the macOS settings", "Make it feel like macOS settings in SwiftUI.", "create").ok);
    assert!(c("make the saas page premium", "Make the SaaS page feel native-macOS calm, not like an iOS port.", "create").ok);
    assert!(!c("make it fade", "Use useEffect to fade it.", "create").ok, "camel case code still caught");
    // aspect ratios and fix-kind status codes are fine; precision lets numbers through
    assert!(c("cozy cafe wallpaper", "Cozy cafe at night, rain on the window --ar 16:9", "create").ok);
    assert!(guard::check(&guard::CheckInput { said: "tune the jump".into(), output: "Start fall gravity at 2x.".into(), precision: Some(true), ..Default::default() }).ok);
    // fast
    let t = Instant::now();
    for _ in 0..100 {
        let _ = c("the cards jump in weird when I scroll", &"Make the cards reveal smoothly and calmly as they enter. ".repeat(8), "fix");
    }
    assert!(t.elapsed().as_micros() / 100 < 1000, "guard must stay under 1 ms");
    // JSON + FFI
    let j = crate::check_json(r#"{"said":"make it pop","output":"Make it pop.","kind":"create","mode":"sharpen"}"#);
    assert!(j.contains("\"ok\":true"), "{j}");
    let cs = std::ffi::CString::new(r#"{"said":"x","output":""}"#).unwrap();
    let r = crate::slop_check(cs.as_ptr());
    let back = unsafe { std::ffi::CStr::from_ptr(r) }.to_string_lossy().to_string();
    crate::slop_free(r);
    assert!(back.contains("\"ok\":false"), "{back}");
}

#[test]
fn short_term_memory() {
    let first = build("the jump feels floaty, fix it", serde_json::json!({}));
    assert_eq!(first.domains, vec!["game-dev"]);
    let recent = serde_json::json!([{"said": "the jump feels floaty, fix it", "output": "Make the jump feel tight.", "domains": ["game-dev"], "kind": "fix", "age_s": 40}]);
    let mk = |t: &str, recent: &serde_json::Value| -> BuildOutput {
        build_request_with(&ps(), &serde_json::from_value(serde_json::json!({"transcript": t, "recent": recent})).unwrap()).unwrap()
    };
    let f = mk("make it bouncier", &recent);
    assert!(f.follow_up && f.domains == vec!["game-dev"], "{:?}", f.domains);
    assert!(f.user.contains("Previous request: the jump feels floaty") && f.user.contains("Previous prompt: Make the jump feel tight."));
    assert!(f.user.find("<previous>").unwrap() < f.user.find("<transcript>").unwrap());
    let g = mk("now the other one", &recent);
    assert!(g.follow_up && g.domains == vec!["game-dev"] && g.kind == ReqKind::Fix, "{:?} {:?}", g.domains, g.kind);
    // a new, self-contained request is not a follow-up
    let h = mk("write an email to my landlord about the broken heater", &recent);
    assert!(!h.follow_up && !h.user.contains("<previous>"));
    // stale memory is ignored
    let stale = serde_json::json!([{"said": "the jump feels floaty", "domains": ["game-dev"], "age_s": 3600}]);
    let s = mk("make it bouncier", &stale);
    assert!(!s.follow_up && !s.user.contains("<previous>"));
    // no recent -> no follow-up
    assert!(!build("make it bouncier", serde_json::json!({})).follow_up);
}

#[test]
fn same_vague_ask_gets_different_vocabulary_per_subject() {
    let said = "make it look premium and smooth, like morph or something";
    let ctxs = [
        serde_json::json!({"window_title": "Ledger - fintech dashboard", "project": {"stack_hints": ["next", "tailwind"]}}),
        serde_json::json!({"window_title": "Starfall - game landing page", "project": {"stack_hints": ["next", "tailwind"]}}),
        serde_json::json!({"window_title": "my portfolio site - home", "project": {"stack_hints": ["next", "tailwind"]}}),
    ];
    let p = ps();
    let web = p.get("web-design").unwrap();
    let said_l = said.to_lowercase();
    let mut sets: Vec<std::collections::BTreeSet<String>> = Vec::new();
    for c in &ctxs {
        let o = build(said, c.clone());
        assert!(o.domains.contains(&"web-design".to_string()), "{:?}", o.domains);
        let ctx: Context = serde_json::from_value(c.clone()).unwrap();
        let subj = subject_text(said, &ctx);
        // terms from the rows that answer this ask's wants
        let set: std::collections::BTreeSet<String> = applicable_rows(web, &subj)
            .into_iter()
            .filter(|e| e.vague.iter().any(|v| router::contains_word(&said_l, v)))
            .flat_map(|e| e.terms.iter().map(|t| t.to_lowercase()))
            .collect();
        assert!(set.len() >= 4, "too few options for {c}: {set:?}");
        sets.push(set);
    }
    let common: Vec<&String> = sets[0].iter().filter(|t| sets[1].contains(*t) && sets[2].contains(*t)).collect();
    assert!(common.is_empty(), "a term was injected for every subject: {common:?}");
    assert!(sets[0] != sets[1] && sets[1] != sets[2]);
    let o = build(said, ctxs[0].clone());
    assert_eq!(o.hedged, vec!["morph"]);
    assert!(o.system.contains("Hedged: the user said \"morph\""));
    assert_eq!(intent::hedged_words("more like linear or something, and kinda like a bounce, you know"), vec!["bounce", "linear"]);
    assert!(intent::hedged_words("add a morph transition between these two screens").is_empty());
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

#[test]
fn only_matching_vocabulary_rows_are_sent_after_the_static_prefix() {
    let ctx = serde_json::json!({"bundle_id": "com.todesktop.230313mzl4w4u92", "project": {"stack_hints": ["next", "tailwind"]}});
    let a = build("the hero looks kinda cheap and the buttons are all over the place", ctx.clone());
    let rows = vocab_lines(&a.system);
    assert!(rows.iter().any(|r| r.contains("\"looks cheap\"")), "{rows:?}");
    assert!(rows.iter().any(|r| r.contains("misaligned")), "two content words (buttons, place): {rows:?}");
    assert!(rows.len() <= 4, "only the matching rows: {rows:?}");
    assert!(!a.system.contains("like stripe"), "an unrelated row leaked");
    // stems: "jumps"/"jumpy" meet "jump"; "phone" + "broken" meet the mobile row
    let b = build("the cards jump in weird when I scroll, so janky", ctx.clone());
    assert!(vocab_lines(&b.system).iter().any(|r| r.contains("janky")), "{:?}", vocab_lines(&b.system));
    let c = build("on my phone the pricing page is totally broken", ctx.clone());
    assert!(vocab_lines(&c.system).iter().any(|r| r.contains("broken on mobile")), "{:?}", vocab_lines(&c.system));
    // nothing vague said: no vocabulary block at all
    let d = build("build me a landing page for my coffee subscription thing", ctx.clone());
    assert!(vocab_lines(&d.system).is_empty(), "{:?}", vocab_lines(&d.system));
    // vocabulary sits below the static prefix; the prefix is byte-identical across requests
    let i = a.system.find("# This request").unwrap();
    assert!(a.system.find("vocabulary for the words used").unwrap() > i);
    assert_eq!(&a.system[..i], &d.system[..d.system.find("# This request").unwrap()]);
    // the examples are static (first two, in the cached prefix); literal mode gets no vocabulary
    assert_eq!(a.system[..i].matches("Said:").count(), 2);
    assert_eq!(a.system[i..].matches("Said:").count(), 0);
    let lit: BuildInput = serde_json::from_value(serde_json::json!({"transcript": "the hero looks cheap", "mode": "literal"})).unwrap();
    assert!(vocab_lines(&build_request_with(&ps(), &lit).unwrap().system).is_empty());
    assert_eq!(stem("bouncier"), stem("bouncy"));
    assert_eq!(stem("jumps"), stem("jumpy"));
}

#[test]
fn guard_new_checks_files_meta_rootcause_keep() {
    let g = |said: &str, out: &str, kind: &str, ctx: &str| guard::check(&guard::CheckInput { said: said.into(), output: out.into(), kind: Some(kind.into()), context: Some(ctx.into()), ..Default::default() });
    // a file from the window title is not "said"
    let r = g("make the navbar sticky", "Make the navbar in Navbar.tsx sticky.", "tweak", "Navbar.tsx — portfolio");
    assert!(!r.ok && r.issues.iter().any(|i| i.contains("Navbar.tsx") && i.contains("by its role")), "{:?}", r.issues);
    assert!(g("fix the jump in PlayerController.cs", "Fix the jump in PlayerController.cs so it feels tight.", "fix", "").ok, "a file the user said may stay");
    assert!(g("make the navbar sticky", "Make the navbar stick to the top when you scroll, and keep the rest of the page as it is.", "tweak", "Navbar.tsx — portfolio").ok);
    // meta leaks
    for out in ["Ask it to preview the hero.", "Let the tool choose the motion.", "The agent should check the result.", "Ask to preview it first.", "Make it pop; the tool decides."] {
        let r = g("make it pop", out, "tweak", "");
        assert!(!r.ok && r.issues.iter().any(|i| i.contains("Fix the voice")), "{out}: {:?}", r.issues);
    }
    assert!(g("make it pop", "Use the tools that fit: one strong focal point.", "tweak", "").ok, "\"the tools\" is not \"the tool\"");
    assert!(g("tell sam the tool is ready", "Hey Sam, the tool is ready.", "message", "").ok, "messages may talk about tools");
    // root cause only for broken things
    let r = g("make the navbar sticky and solid black", "Find the root cause of the current non-sticky behavior and make it solid black.", "tweak", "");
    assert!(!r.ok && r.issues.iter().any(|i| i.contains("root cause")), "{:?}", r.issues);
    assert!(!g("the hero looks cheap", "Identify why the hero looks cheap, then make it premium.", "redesign", "").ok);
    assert!(g("the login is broken", "Login sends me back to the login page. Find the root cause, fix it and show how you checked.", "fix", "").ok);
    // nothing to keep on a new build
    let r = g("build me a landing page for my coffee subscription thing", "Build a landing page for my coffee subscription. Keep the hero image unchanged.", "build", "");
    assert!(!r.ok && r.issues.iter().any(|i| i.contains("new build")), "{:?}", r.issues);
    assert!(!g("build me a landing page", "Build a landing page and leave the existing footer as is.", "build", "").ok);
    assert!(g("build me a landing page", "Build a landing page that keeps the copy short and warm.", "build", "").ok);
    assert!(g("make the hero premium", "Make the hero premium and keep the copy unchanged.", "tweak", "").ok, "keeping is right on a tweak");
    // the window line warns the model about its file
    let o = build("make the navbar sticky", serde_json::json!({"window_title": "Navbar.tsx — portfolio"}));
    assert!(o.user.contains("never name its file"), "{}", o.user);
    assert!(!build("make it sticky", serde_json::json!({"window_title": "portfolio — Chrome"})).user.contains("never name its file"));
}

#[test]
fn unconfident_tweak_gets_a_neutral_line_and_writing_is_a_build() {
    let o = build("when you click a project i want it to like morph into the page or something", serde_json::json!({}));
    assert_eq!(o.kind, ReqKind::Tweak);
    assert!(o.system.contains("a guess") && o.system.contains("there is nothing to keep") && !o.system.contains("that the rest stays as it is"));
    assert_eq!(build("write me a short email to an investor I met last week", serde_json::json!({})).kind, ReqKind::Build);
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
fn reference_is_the_goal_in_the_prompt_and_not_a_hedge() {
    let b = build("make the hero look premium, more like linear or something", serde_json::json!({"app_name": "Cursor"}));
    assert!(b.system.contains("Reference: the user named Linear as the goal"), "{}", b.system);
    assert!(b.system.contains("don't offer alternative directions"));
    assert!(!b.hedged.iter().any(|h| h == "linear"), "Linear is a reference, not a hedge: {:?}", b.hedged);
    let m = build("a song kinda like daft punk, french house, robot vocals", serde_json::json!({"url": "https://suno.com/create"}));
    assert!(m.system.contains("Music tools refuse artist names"), "{}", m.system);
}

#[test]
fn guard_keeps_named_references() {
    let said = "make it feel more premium, more like linear or something";
    let lost = guard_issues(said, "Make the hero feel premium: dark, dense, precise small type.", "redesign", "sharpen", "coding-agent");
    assert!(lost.iter().any(|i| i.contains("\"Linear\"")), "{lost:?}");
    let kept = guard_issues(said, "Make the hero feel premium the way Linear does: dark, dense, precise small type.", "redesign", "sharpen", "coding-agent");
    assert!(!kept.iter().any(|i| i.contains("Linear")), "{kept:?}");
    let dirs = guard_issues(said, "Make the hero feel like Linear. Offer two or three directions.", "redesign", "sharpen", "coding-agent");
    assert!(dirs.iter().any(|i| i.contains("two or three directions")), "{dirs:?}");
    let music = guard_issues("a song kinda like daft punk", "French house, vocoder vocals, like Daft Punk, upbeat", "build", "sharpen", "music");
    assert!(music.iter().any(|i| i.contains("refuse artist names")), "{music:?}");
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
fn non_english_writing_is_a_build_and_asks_for_the_language() {
    let b = build("escríbeme un email corto para un inversor, que no suene desesperado, le conocí en una conferencia", serde_json::json!({"app_name": "ChatGPT"}));
    assert_eq!(b.kind, ReqKind::Build, "{:?}", b.kind);
    assert!(b.domains.iter().any(|d| d == "writing"), "{:?}", b.domains);
    assert!(b.system.contains("ask for it in Spanish"), "{}", b.system);
    for (t, k) in [("напиши короткий пост в телеграм про запуск", ReqKind::Build), ("schreib mir eine kurze email an einen kunden", ReqKind::Build), ("écris une réponse à un client fâché", ReqKind::Build)] {
        assert_eq!(build(t, serde_json::json!({"app_name": "ChatGPT"})).kind, k, "{t}");
    }
    let g = guard_issues("escríbeme un email corto para un inversor, que no suene desesperado", "Write a short email to an investor I met last week.", "build", "sharpen", "chat");
    assert!(g.iter().any(|i| i.contains("in Spanish")), "{g:?}");
    let ok = guard_issues("escríbeme un email corto para un inversor, que no suene desesperado", "Write a short email in Spanish to an investor I met last week.", "build", "sharpen", "chat");
    assert!(!ok.iter().any(|i| i.contains("Spanish")), "{ok:?}");
}

#[test]
fn one_check_line_per_prompt() {
    assert_eq!(guard::check_lines("Fix it. Show how you verified the fix. Run the failing case or the tests and show me the result before you call it done."), 2);
    let g = guard_issues("the login is broken", "Find the root cause and fix it, and show how you verified the fix. Run the tests and show me the result before you call it done.", "fix", "sharpen", "coding-agent");
    assert!(g.iter().any(|i| i.contains("exactly one check")), "{g:?}");
    let one = guard_issues("the login is broken", "Find the root cause and fix it. Run the tests and show me the result before you call it done.", "fix", "sharpen", "coding-agent");
    assert!(!one.iter().any(|i| i.contains("check line")), "{one:?}");
    let b = build("the login thing is broken again, it sends me back to the login page", serde_json::json!({"bundle_id": "com.apple.Terminal"}));
    assert!(b.system.contains("It is the only check line"));
    assert!(!b.system.contains("show how it checked"), "no second check instruction in the packs");
}

#[test]
fn expand_mode_is_prose_without_labels() {
    let b = build_request_with(&ps(), &serde_json::from_value(serde_json::json!({"transcript": "the camera lags behind and snaps", "mode": "expand", "context": {"app_name": "Zed"}})).unwrap()).unwrap();
    assert!(b.system.contains("plain prose paragraphs") && !b.system.contains("spell out acceptance criteria"), "{}", b.system);
    let out = "Make the camera follow smoothly.\n\nAcceptance criteria:\n- no snapping\n\nEdge cases: wall corners.\n**Verification:** playtest it.";
    let g = guard_issues("the camera lags behind and snaps", out, "tweak", "expand", "coding-agent");
    assert!(g.iter().any(|i| i.contains("Acceptance criteria:") && i.contains("Edge cases:")), "{g:?}");
    let bullets = guard_issues("the camera lags", "Make the camera smooth.\n- no snapping\n- look ahead", "tweak", "expand", "coding-agent");
    assert!(bullets.iter().any(|i| i.contains("bullet list")), "{bullets:?}");
    let prose = guard_issues("the camera lags", "Make the camera follow smoothly with a little look-ahead.\n\nIt is done when running right shows what's coming.", "tweak", "expand", "coding-agent");
    assert!(prose.is_empty(), "{prose:?}");
    let email = guard::check(&guard::CheckInput { said: "hey tell sam the demo moved".into(), output: "Subject: Demo moved\n\nHey Sam, the demo moved.".into(), kind: Some("message".into()), ..Default::default() });
    assert!(email.issues.iter().all(|i| !i.contains("labelled")), "{:?}", email.issues);
}

#[test]
fn feel_tweaks_are_not_bugs_unless_something_is_broken() {
    let k = |t: &str| build(t, serde_json::json!({"app_name": "Cursor"})).kind;
    assert_eq!(k("the cards when you scroll they jump in weird and it feels janky, make it smoother"), ReqKind::Tweak);
    assert_eq!(k("um so the jump feels super floaty, like he just hangs up there forever, fix it"), ReqKind::Tweak);
    assert_eq!(k("make the morph animation smoother"), ReqKind::Tweak);
    assert_eq!(k("the signup button feels so flat when you click it, no oomph"), ReqKind::Tweak);
    assert_eq!(k("the modal doesn't close when you click outside anymore"), ReqKind::Fix);
    let mixed = build("when I hit the enemies there's no oomph, and sometimes I die and I wasn't even touching him", serde_json::json!({"app_name": "Cursor", "project": {"stack_hints": ["godot"]}}));
    assert_eq!(mixed.kind, ReqKind::Fix);
    assert!(mixed.system.contains("Only the broken part (\"wasn't even touching\")") && mixed.system.contains("\"no oomph\""), "{}", mixed.system);
}

#[test]
fn types_rows_are_sent_only_when_the_type_matches() {
    let sub = build("build me a landing page for my coffee subscription thing", serde_json::json!({"app_name": "Cursor"}));
    assert!(sub.system.contains("what a professional knows this type needs") && sub.system.contains("pausing, skipping and cancelling"), "{}", sub.system);
    let plain = build("build me a landing page for my design studio", serde_json::json!({"app_name": "Cursor"}));
    assert!(plain.system.contains("outcome-first headline") && !plain.system.contains("pausing"), "{}", plain.system);
    let none = build("make the navbar sticky and solid black on scroll", serde_json::json!({"app_name": "Cursor"}));
    assert!(!none.system.contains("this type needs"));
    let fix = build("the pricing page is broken on my phone, the table goes off the screen", serde_json::json!({"app_name": "Cursor"}));
    assert!(!fix.system.contains("this type needs"), "a fix gets no type menu");
    let mail = build("write a cold email to an investor I met, short, mention the demo", serde_json::json!({"app_name": "ChatGPT"}));
    assert!(mail.system.contains("one reason to reply"), "{}", mail.system);
    let ps = ps();
    assert!(ps.get("web-design").unwrap().types.len() >= 7 && ps.get("writing").unwrap().types.len() >= 6);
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

#[test]
fn image_parameters_need_two_hyphens_not_a_dash() {
    let up16 = "A cozy coffee shop interior at night with rain on the windows, composed for a wide desktop wallpaper \u{2013}ar 16:9";
    let i = guard_issues("a cozy coffee shop at night for my desktop wallpaper", up16, "build", "sharpen", "image");
    assert!(i.iter().any(|x| x.contains("two plain hyphens") && x.contains("\"--ar\"")), "{i:?}");
    let em = guard_issues("a cat", "A cat on a windowsill \u{2014}v 6 \u{2014}style raw", "build", "sharpen", "video");
    assert!(em.iter().any(|x| x.contains("\"--v\"") && x.contains("\"--style\"")), "{em:?}");
    // two hyphens pass; prose dashes ("cafe\u{2014}no people", "rain \u{2014} soft light") pass; coding targets are untouched
    for ok in ["A cozy cafe at night --ar 16:9 --v 6", "A quiet cafe\u{2014}no people, just rain", "Rain on glass \u{2014} soft light, a still street"] {
        assert!(!guard_issues("a cafe", ok, "build", "sharpen", "image").iter().any(|x| x.contains("hyphens")), "{ok}");
    }
    assert!(!guard_issues("a cafe", "Rain \u{2013}ar 16:9", "build", "sharpen", "coding-agent").iter().any(|x| x.contains("hyphens")));
}

#[test]
fn keep_lines_name_content_and_function_not_the_stack() {
    let ho1 = "Make the pricing page feel clean and in the spirit of Stripe. Keep all existing content, layout, and Tailwind classes unchanged.";
    let i = guard_issues("make the pricing page feel more like stripe", ho1, "redesign", "sharpen", "coding-agent");
    assert!(i.iter().any(|x| x.contains("\"tailwind\"") && x.contains("what this page shows or does")), "{i:?}");
    let up32 = "Make the Starfall landing page feel premium. Keep the existing content, layout, and Tailwind styling unchanged.";
    assert!(guard_issues("make it look premium and smooth", up32, "tweak", "sharpen", "coding-agent").iter().any(|x| x.contains("how it's built")));
    assert!(guard_issues("restyle the cards", "Restyle the cards. Leave the components and props as they are.", "tweak", "sharpen", "coding-agent").iter().any(|x| x.contains("how it's built")));
    // content and function keeps pass; the user's own words pass; literal mode keeps the user's words
    assert!(guard_issues("redesign the hero", "Redesign the hero. Keep the existing styling.", "redesign", "sharpen", "coding-agent").iter().any(|x| x.contains("how it's built")));
    // a scope fence on a small tweak passes ("keep all other styles", "existing styling" on a button tweak)
    assert!(!guard_issues("make the navbar sticky", "Make the navbar sticky. Keep all other styles and content unchanged.", "tweak", "sharpen", "coding-agent").iter().any(|x| x.contains("how it's built")));
    assert!(!guard_issues("redesign the hero", "Redesign the hero. Keep all other styling as it is.", "redesign", "sharpen", "coding-agent").iter().any(|x| x.contains("how it's built")));
    let fine = "Make the hero feel premium. Keep the existing copy, links and sign-up working.";
    assert!(!guard_issues("make the hero premium", fine, "redesign", "sharpen", "coding-agent").iter().any(|x| x.contains("how it's built")));
    let said = "redesign the navbar but keep the tailwind classes";
    assert!(!guard_issues(said, "Redesign the navbar and keep the Tailwind classes.", "redesign", "sharpen", "coding-agent").iter().any(|x| x.contains("how it's built")));
    assert!(!guard_issues("restyle it keep the css", "Restyle it, keep the CSS.", "tweak", "literal", "coding-agent").iter().any(|x| x.contains("how it's built")));
}

#[test]
fn picking_from_options_is_the_users_voice() {
    let up3 = "Create a landing page for my coffee subscription. Offer two to three visual directions\u{2014}clean minimalist or warm handcrafted\u{2014}and let you pick the best fit.";
    let i = guard_issues("build me a landing page for my coffee subscription thing", up3, "build", "sharpen", "coding-agent");
    assert!(i.iter().any(|x| x.contains("\"let you pick\"") && x.contains("so I can pick")), "{i:?}");
    for leak in ["Show me three directions and you can pick one.", "Sketch two options for you to choose from.", "Give me a few variants, you can choose the strongest."] {
        assert!(guard_issues("make a logo", leak, "build", "sharpen", "coding-agent").iter().any(|x| x.contains("Fix the voice")), "{leak}");
    }
    // the user's own voice passes, and so does handing a real choice to the tool
    for ok in ["Show me two or three directions and let me pick.", "Offer three options so I can pick one.", "Add caching; you can pick the library."] {
        assert!(!guard_issues("make a logo", ok, "build", "sharpen", "coding-agent").iter().any(|x| x.contains("Fix the voice")), "{ok}");
    }
}

#[test]
fn literal_mode_keeps_the_corrected_part_word_for_word() {
    let said = "uh the checkout test is flaky it like passes and then fails, no wait, it fails only on CI, figure out why";
    let lost = guard_issues(said, "The checkout test is flaky; it passes and then fails on CI. Figure out why.", "fix", "literal", "coding-agent");
    assert!(lost.iter().any(|x| x.contains("correction word for word") && x.contains("\"only\"")), "{lost:?}");
    let kept = guard_issues(said, "The checkout test is flaky; it fails only on CI. Figure out why.", "fix", "literal", "coding-agent");
    assert!(!kept.iter().any(|x| x.contains("correction")), "{kept:?}");
    // "not" survives as a contraction; words before the correction don't count; sharpen mode is untouched
    let s2 = "make the header blue, actually do not make it blue, make it green";
    assert!(!guard_issues(s2, "Don't make the header blue; make it green.", "tweak", "literal", "coding-agent").iter().any(|x| x.contains("correction")));
    assert!(guard_issues(s2, "Make the header green.", "tweak", "literal", "coding-agent").iter().any(|x| x.contains("\"not\"")));
    assert!(!guard_issues("it only fails sometimes, actually it fails on CI", "It fails on CI.", "fix", "literal", "coding-agent").iter().any(|x| x.contains("correction")));
    assert!(!guard_issues(said, "Find why the checkout test fails on CI.", "fix", "sharpen", "coding-agent").iter().any(|x| x.contains("correction")));
    let mut li = input(said, serde_json::json!({}));
    li.mode = Some("literal".into());
    let sys = crate::build_request_with(&ps(), &li).unwrap().system;
    assert!(sys.contains("final version word for word"), "the literal instruction asks for the correction verbatim");
}

// ---------- route gate ----------

/// Every case in evals/passthrough-cases.jsonl routes as its `route` says (as_said, clean, translate).
#[test]
fn gate_passthrough_cases() {
    let text = include_str!("../../../evals/passthrough-cases.jsonl");
    let p = ps();
    let mut bad = Vec::new();
    let mut n = 0;
    for line in text.lines().filter(|l| !l.trim().is_empty()) {
        let c: serde_json::Value = serde_json::from_str(line).unwrap();
        let said = c["said"].as_str().unwrap();
        let out = build_request_with(&p, &input(said, serde_json::json!({}))).unwrap();
        let want = c["route"].as_str().unwrap();
        if out.route.as_str() != want {
            bad.push(format!("{said:?}: want {want}, got {} ({})", out.route.as_str(), out.route_reason));
        }
        n += 1;
    }
    assert!(n >= 45, "only {n} cases");
    assert!(bad.is_empty(), "{bad:#?}");
}

/// Existing suites never leave translate: a missed ask is worse than a missed downgrade.
#[test]
fn gate_keeps_existing_suites_on_translate() {
    let p = ps();
    let mut bad = Vec::new();
    for text in [
        include_str!("../../../evals/upgrades-cases.jsonl"),
        include_str!("../../../evals/round2-holdout.jsonl"),
        include_str!("../../../evals/web-cases.jsonl"),
        include_str!("../../../evals/round2-blind.jsonl"),
        include_str!("../../../evals/ab-cases.jsonl"),
        include_str!("../../../evals/cases.jsonl"),
    ] {
        for line in text.lines().filter(|l| !l.trim().is_empty() && !l.trim_start().starts_with("//")) {
            let c: serde_json::Value = serde_json::from_str(line).unwrap();
            let said = c["said"].as_str().unwrap_or("");
            if said.is_empty() {
                continue;
            }
            let out = build_request_with(&p, &input(said, serde_json::json!({}))).unwrap();
            if out.route != gate::Route::Translate {
                bad.push(format!("{said:?} -> {} ({})", out.route.as_str(), out.route_reason));
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn gate_near_misses_translate() {
    for s in [
        "make it pop", "it's broken again", "why is this slow", "two buttons are misaligned", "option B but make it darker",
        "yes and also fix the header", "the jump feels floaty", "this is so slow", "the modal doesn't close", "it crashed",
        "the score is always zero", "there's a typo in the title", "the login takes forever", "and the footer", "bigger", "dark mode",
        "refactor", "dockerize it", "header sticky", "the page is blank", "users get logged out randomly", "it froze",
        "the agent stopped halfway", "option 3 but smaller", "go with B and add a test", "yes but not the footer",
    ] {
        let g = gate::route(s, 0.0);
        assert_eq!(g.route, gate::Route::Translate, "{s:?}: {}", g.reason);
    }
}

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
fn gate_clean_forces_literal_and_is_reported() {
    let p = ps();
    let mut i = input("we're on Postgres 16 and it's deployed on Fly", serde_json::json!({}));
    i.mode = Some("expand".into());
    let out = build_request_with(&p, &i).unwrap();
    assert_eq!(out.route, gate::Route::Clean);
    assert_eq!(out.mode, Mode::Literal);
    assert!(out.system.contains("Mode: literal"));
    assert!(!out.asks);
    let v: serde_json::Value = serde_json::from_str(&build_request_json(r#"{"transcript":"1, 2, 3"}"#)).unwrap();
    assert_eq!(v["route"], "as_said");
    assert_eq!(v["as_said"], "1, 2, 3");
    // gate off, or a forced kind: always translate
    let v: serde_json::Value = serde_json::from_str(&build_request_json(r#"{"transcript":"1, 2, 3","gate":false}"#)).unwrap();
    assert_eq!(v["route"], "translate");
    let v: serde_json::Value = serde_json::from_str(&build_request_json(r#"{"transcript":"yes","kind":"question"}"#)).unwrap();
    assert_eq!(v["route"], "translate");
    // the window title naming a game does not make a statement an ask
    let out = build("the user is logged out at that point", serde_json::json!({"window_title": "PlayerController.cs - MyGame"}));
    assert_eq!(out.route, gate::Route::Clean, "{}", out.route_reason);
}

#[test]
fn guard_rejects_invented_requests() {
    let chk = |said: &str, output: &str, asks: Option<bool>| {
        guard::check(&guard::CheckInput { said: said.into(), output: output.into(), asks, ..Default::default() })
    };
    let said = "staging database prod replica";
    let r = chk(said, "What does the sequence 'staging database prod replica' refer to, and how should it be interpreted?", Some(false));
    assert!(r.issues.iter().any(|i| i.starts_with(guard::NO_ASK_ISSUE)), "{:?}", r.issues);
    let r = chk(said, "Please make sure the staging database uses the prod replica.", Some(false));
    assert!(r.issues.iter().any(|i| i.starts_with(guard::NO_ASK_ISSUE)), "{:?}", r.issues);
    let long = "Staging database and prod replica. ".repeat(6);
    let r = chk(said, &long, Some(false));
    assert!(r.issues.iter().any(|i| i.starts_with(guard::NO_ASK_ISSUE) && i.contains("long")), "{:?}", r.issues);
    assert!(chk(said, "Staging database, prod replica.", Some(false)).ok);
    // default (asks unknown) and real asks: unchanged
    assert!(!chk(said, "Can you explain the staging database prod replica?", None).issues.iter().any(|i| i.starts_with(guard::NO_ASK_ISSUE)));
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
