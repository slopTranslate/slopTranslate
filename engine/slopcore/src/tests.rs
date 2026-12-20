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
    for id in ["game-dev", "web-design", "coding"] {
        let d = p.get(id).unwrap_or_else(|| panic!("missing {id}"));
        assert_eq!(d.kind, Kind::Domain);
        assert!(d.dict.len() >= 20, "{id} has {} dictionary lines", d.dict.len());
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
    let b = build("enemies need more hitstop, the jump is weird", serde_json::json!({"bundle_id": "com.googlecode.iterm2", "window_title": "other", "selected_text": "fn jump()"}));
    assert_eq!((a.target.as_str(), &a.domains), (b.target.as_str(), &b.domains));
    assert_eq!(a.system, b.system, "system prompt must not depend on transcript or context");
    assert!(!a.system.contains("zsh 1") && !a.system.contains("floaty\n</transcript>"));
    assert!(a.user.contains("Window: zsh 1") && a.user.contains("<transcript>\nthe jump feels floaty\n</transcript>"));
    assert!(a.system.contains("Vibe dictionary") && a.system.contains("coyote time") && a.system.contains("Mode: sharpen"));
    assert!(a.system.contains("Target: Coding agent"));
    // domain order in the system prompt is by id, not by score
    let ps = ps();
    let x = system_prompt(&ps, "chat", &["web-design".into(), "coding".into()], Mode::Sharpen);
    let y = system_prompt(&ps, "chat", &["coding".into(), "web-design".into()], Mode::Sharpen);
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
    let call = |f: unsafe extern "C" fn(*const std::ffi::c_char) -> *mut std::ffi::c_char, s: Option<&str>| -> String {
        let c = s.map(|s| CString::new(s).unwrap());
        let ptr = unsafe { f(c.as_ref().map_or(std::ptr::null(), |c| c.as_ptr())) };
        assert!(!ptr.is_null());
        let out = unsafe { CStr::from_ptr(ptr) }.to_str().unwrap().to_string();
        unsafe { slop_free(ptr) };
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
    unsafe { slop_free(std::ptr::null_mut()) };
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
