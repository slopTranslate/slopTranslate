//! slop: sloppy request in, expert prompt out.
//!
//!   echo "make the jump less floaty" | slop
//!   slop --app cursor --mode expand "the login thing is broken again"
//!   slop eval evals/cases.jsonl --out evals/results.md

use serde_json::{json, Value};
use std::io::{BufRead, BufReader, IsTerminal, Read, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const DEFAULT_BASE: &str = "https://api.cerebras.ai/v1";
const DEFAULT_MODEL: &str = "gpt-oss-120b";

const USAGE: &str = "slop: say it sloppy, get the expert prompt.

USAGE:
  slop [OPTIONS] [TEXT...]          (reads stdin when TEXT is absent)
  slop eval <cases.jsonl> [--out results.md] [--html page.html] [--models m1,m2:medium] [--mode M] [--delay ms]
  slop learn <PASTED> <NOW>          word fixes the person made to a paste: {fixes:[{heard, meant}]}
  slop score <TEXT>                  slop score of what was said: {score, fillers, removed_words, spans}
  slop check                         reads JSON lines {said, output, kind, mode} on stdin, prints {ok, issues}
  slop tidy                          reads JSON lines {text, target?, plus?} on stdin, prints {text} (the post-model tidy)

OPTIONS:
  --mode <literal|sharpen|expand>   default sharpen
  --app <app>        bundle id, URL, or shorthand: cursor vscode terminal iterm ghostty warp zed
                     xcode claude claude.ai chatgpt midjourney flow suno notes slack
  --target <id>      force a target: coding-agent chat image video music
  --url <url>  --window <title>  --selected <text>  --stack <a,b>  --root <path>
  --no-context       don't auto-detect the terminal app and project in the current folder
  --json             print one JSON object (prompt, domains, target, terms, timings)
  --dry-run          print the built request; no API call
  --no-guard         skip the pre-paste guard's one retry
  --no-gate          always translate (skip the as_said / clean route gate)
  --route <r>        eval: only cases whose expected route is r (as_said | clean | translate)
                     eval --dry-run prints each case's route against its expected `route` (default translate)
  --model <name>     default gpt-oss-120b      (env SLOP_MODEL)
  --base-url <url>   default https://api.cerebras.ai/v1   (env SLOP_BASE_URL)
  --small-model <m>  cheaper model for cleanup-only jobs (clean route, literal mode); its answer must pass
                     the guard, else the main model redoes it   (env SLOP_SMALL_MODEL)
  --fallback <a,b>   models to switch to when the main one is rate limited   (env SLOP_FALLBACK)

KEY: env SLOP_API_KEY, else the file ~/.config/sloptranslate/key
USER PACKS: ~/.config/sloptranslate/packs/*.md (same id replaces a built-in)";

fn die(msg: &str) -> ! {
    eprintln!("slop: {msg}");
    std::process::exit(1)
}

// ---------- app shorthands and terminal/project detection ----------

/// shorthand -> (app name, bundle id, url)
fn app_shorthand(s: &str) -> Option<(&'static str, Option<&'static str>, Option<&'static str>)> {
    Some(match s.to_ascii_lowercase().as_str() {
        "cursor" => ("Cursor", Some("com.todesktop.230313mzl4w4u92"), None),
        "vscode" | "code" => ("Visual Studio Code", Some("com.microsoft.VSCode"), None),
        "terminal" => ("Terminal", Some("com.apple.Terminal"), None),
        "iterm" | "iterm2" => ("iTerm2", Some("com.googlecode.iterm2"), None),
        "ghostty" => ("Ghostty", Some("com.mitchellh.ghostty"), None),
        "warp" => ("Warp", Some("dev.warp.Warp-Stable"), None),
        "zed" => ("Zed", Some("dev.zed.Zed"), None),
        "xcode" => ("Xcode", Some("com.apple.dt.Xcode"), None),
        "claude" => ("Claude", Some("com.anthropic.claudefordesktop"), None),
        "claude.ai" => ("Google Chrome", Some("com.google.Chrome"), Some("https://claude.ai/new")),
        "chatgpt" => ("Google Chrome", Some("com.google.Chrome"), Some("https://chatgpt.com/")),
        "midjourney" => ("Google Chrome", Some("com.google.Chrome"), Some("https://www.midjourney.com/imagine")),
        "flow" => ("Google Chrome", Some("com.google.Chrome"), Some("https://labs.google/fx/tools/flow")),
        "suno" => ("Google Chrome", Some("com.google.Chrome"), Some("https://suno.com/create")),
        "notes" => ("Notes", Some("com.apple.Notes"), None),
        "slack" => ("Slack", Some("com.tinyspeck.slackmacgap"), None),
        _ => return None,
    })
}

/// Fill app fields of a context JSON from an `--app` value.
fn apply_app(ctx: &mut Value, app: &str) {
    if let Some((name, bundle, url)) = app_shorthand(app) {
        ctx["app_name"] = json!(name);
        if let Some(b) = bundle {
            ctx["bundle_id"] = json!(b);
        }
        if let Some(u) = url {
            ctx["url"] = json!(u);
        }
    } else if app.starts_with("http") || app.contains('/') {
        ctx["url"] = json!(app);
    } else {
        ctx["bundle_id"] = json!(app);
    }
}

fn terminal_bundle() -> (&'static str, &'static str) {
    match std::env::var("TERM_PROGRAM").unwrap_or_default().as_str() {
        "iTerm.app" => ("iTerm2", "com.googlecode.iterm2"),
        "ghostty" => ("Ghostty", "com.mitchellh.ghostty"),
        "WarpTerminal" => ("Warp", "dev.warp.Warp-Stable"),
        "vscode" => ("VS Code / Cursor terminal", "com.microsoft.VSCode"),
        "zed" => ("Zed", "dev.zed.Zed"),
        "WezTerm" => ("WezTerm", "com.github.wez.wezterm"),
        _ => ("Terminal", "com.apple.Terminal"),
    }
}

/// Walk up from cwd to a project root; derive stack hints from its manifest files.
fn detect_project() -> Option<(PathBuf, Vec<String>)> {
    const MARKERS: &[&str] = &["package.json", "Cargo.toml", "pyproject.toml", "go.mod", "project.godot", "Package.swift", ".git"];
    let home = slopcore::home_dir();
    let mut dir = std::env::current_dir().ok()?;
    loop {
        if Some(&dir) == home.as_ref() {
            return None;
        }
        if MARKERS.iter().any(|m| dir.join(m).exists()) {
            break;
        }
        if !dir.pop() {
            return None;
        }
    }
    let mut hints: Vec<String> = Vec::new();
    fn add(hints: &mut Vec<String>, h: &str) {
        if !hints.iter().any(|x| x == h) {
            hints.push(h.to_string())
        }
    }
    if let Ok(pj) = std::fs::read_to_string(dir.join("package.json")) {
        let v: Value = serde_json::from_str(&pj).unwrap_or(Value::Null);
        let has = |name: &str| ["dependencies", "devDependencies"].iter().any(|k| v[k].get(name).is_some());
        for (dep, hint) in [("next", "next"), ("react", "react"), ("vue", "vue"), ("svelte", "svelte"), ("tailwindcss", "tailwind"), ("typescript", "typescript"), ("express", "express"), ("three", "three.js"), ("phaser", "phaser"), ("prisma", "prisma"), ("drizzle-orm", "drizzle"), ("vite", "vite"), ("electron", "electron"), ("expo", "expo"), ("remotion", "remotion")] {
            if has(dep) {
                add(&mut hints, hint);
            }
        }
        if hints.is_empty() {
            add(&mut hints, "node");
        }
    }
    for (file, hint) in [("Cargo.toml", "rust"), ("pyproject.toml", "python"), ("go.mod", "go"), ("project.godot", "godot"), ("Package.swift", "swift"), ("ProjectSettings/ProjectVersion.txt", "unity")] {
        if dir.join(file).exists() {
            add(&mut hints, hint);
        }
    }
    Some((dir, hints))
}

// ---------- key, HTTP streaming ----------

fn read_key() -> String {
    if let Ok(k) = std::env::var("SLOP_API_KEY") {
        if !k.trim().is_empty() {
            return k.trim().to_string();
        }
    }
    let path = slopcore::home_dir().map(|h| h.join(".config/sloptranslate/key"));
    match path.and_then(|p| std::fs::read_to_string(p).ok()) {
        Some(k) if !k.trim().is_empty() => k.trim().to_string(),
        _ => die("no API key: set SLOP_API_KEY or write it to ~/.config/sloptranslate/key"),
    }
}

struct Llm {
    agent: ureq::Agent,
    base: String,
    /// Models to try in order, each with its reasoning_effort (None = omit the parameter).
    /// A rate limit (429) on one moves to the next at once; the last one waits and retries as before.
    chain: Vec<(String, Option<String>)>,
    /// Index in `chain` of the model in use; it only moves forward, so a retry turn stays on a working model.
    at: std::cell::Cell<usize>,
    key: String,
    retries: u32,
    /// Rate-limit headers from the last response: the next request waits on them (shared free-tier quota).
    quota: std::cell::Cell<Quota>,
}

/// What the last response said about the request quota (Cerebras `x-ratelimit-*` headers).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Quota {
    minute_left: Option<u64>,
    hour_left: Option<u64>,
    /// Seconds until the minute / hour window resets, when the provider says.
    minute_reset_s: Option<f64>,
    hour_reset_s: Option<f64>,
}

/// Keep at least this many requests per minute and per hour for the founder's app, which shares the key.
const QUOTA_MINUTE_FLOOR: u64 = 2;
const QUOTA_HOUR_FLOOR: u64 = 40;

/// How long to pause before the next call, and why. Pure, so it is unit tested.
/// Minute count below 2: wait for the minute window (its reset header, else 60 s).
/// Hour count below 40: wait for the hour window (its reset header, else 15 min, then re-check on the next answer).
fn quota_wait(q: &Quota) -> Option<(f64, &'static str)> {
    if q.hour_left.map(|n| n < QUOTA_HOUR_FLOOR).unwrap_or(false) {
        return Some((q.hour_reset_s.unwrap_or(900.0).clamp(30.0, 3600.0) + 2.0, "hour"));
    }
    if q.minute_left.map(|n| n < QUOTA_MINUTE_FLOOR).unwrap_or(false) {
        return Some((q.minute_reset_s.unwrap_or(60.0).clamp(1.0, 65.0) + 1.0, "minute"));
    }
    None
}

/// Reset headers come as seconds ("33.1") or durations ("33s", "1m2s"); unknown shapes are ignored.
fn parse_reset(v: &str) -> Option<f64> {
    let v = v.trim();
    if let Ok(x) = v.parse::<f64>() {
        return Some(x);
    }
    let (mut total, mut num) = (0.0, String::new());
    for c in v.chars() {
        match c {
            '0'..='9' | '.' => num.push(c),
            'h' | 'm' | 's' => {
                let n: f64 = num.parse().ok()?;
                total += n * match c { 'h' => 3600.0, 'm' => 60.0, _ => 1.0 };
                num.clear();
            }
            _ => return None,
        }
    }
    if num.is_empty() { Some(total) } else { None }
}

fn quota_from(headers: &ureq::http::HeaderMap) -> Quota {
    let get = |k: &str| headers.get(k).and_then(|v| v.to_str().ok()).map(str::to_string);
    let num = |k: &str| get(k).and_then(|v| v.trim().parse::<u64>().ok());
    Quota {
        minute_left: num("x-ratelimit-remaining-requests-minute"),
        hour_left: num("x-ratelimit-remaining-requests-hour"),
        minute_reset_s: get("x-ratelimit-reset-requests-minute").and_then(|v| parse_reset(&v)),
        hour_reset_s: get("x-ratelimit-reset-requests-hour").and_then(|v| parse_reset(&v)),
    }
}

#[derive(Default)]
struct Answer {
    text: String,
    first_token_ms: Option<f64>,
    total_ms: f64,
    usage: Option<Value>,
    /// finish_reason was "length": the answer was cut off.
    cut_off: bool,
}

impl Llm {
    fn new(base: String, model: String) -> Llm {
        Llm::with_chain(base, &[model])
    }

    /// "model:effort" picks the reasoning effort; gpt-oss defaults to low; others omit it.
    fn spec(model: &str) -> (String, Option<String>) {
        match model.rsplit_once(':') {
            Some((m, e)) if matches!(e, "low" | "medium" | "high" | "none") => (m.to_string(), if e == "none" { None } else { Some(e.to_string()) }),
            _ => {
                let gpt_oss = model.rsplit('/').next().unwrap_or(model).starts_with("gpt-oss");
                (model.to_string(), if gpt_oss { Some("low".to_string()) } else { None })
            }
        }
    }

    fn with_chain(base: String, models: &[String]) -> Llm {
        let mut chain: Vec<(String, Option<String>)> = Vec::new();
        for m in models.iter().filter(|m| !m.trim().is_empty()) {
            let sp = Llm::spec(m.trim());
            if !chain.iter().any(|c| c.0 == sp.0) {
                chain.push(sp);
            }
        }
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .http_status_as_error(false)
            .timeout_global(Some(Duration::from_secs(60)))
            .user_agent("slop/0.1")
            .build()
            .into();
        Llm { agent, base: base.trim_end_matches('/').to_string(), chain, at: std::cell::Cell::new(0), key: read_key(), retries: 4, quota: std::cell::Cell::new(Quota::default()) }
    }

    fn current(&self) -> &(String, Option<String>) {
        &self.chain[self.at.get().min(self.chain.len() - 1)]
    }

    fn label(&self) -> String {
        let (model, reasoning) = self.current();
        match reasoning {
            Some(r) => format!("{model} ({r})"),
            None => model.clone(),
        }
    }

    /// Stream a chat completion; `on_text` gets each content delta. Errors never include the key.
    fn stream(&self, req: &Value, on_text: impl FnMut(&str)) -> Result<Answer, String> {
        let messages = json!([
            {"role": "system", "content": req["system"]},
            {"role": "user", "content": req["user"]},
        ]);
        self.stream_messages(&messages, &req["max_tokens"], on_text)
    }

    fn stream_messages(&self, messages: &Value, max_tokens: &Value, mut on_text: impl FnMut(&str)) -> Result<Answer, String> {
        let body_for = |(model, reasoning): &(String, Option<String>)| {
            let mut body = json!({
                "model": model,
                "messages": messages,
                "stream": true,
                "max_completion_tokens": max_tokens,
            });
            if let Some(r) = reasoning {
                body["reasoning_effort"] = json!(r);
            } else {
                // models without reasoning control still think out loud: give them room
                body["max_completion_tokens"] = json!(max_tokens.as_u64().unwrap_or(1200) * 3);
            }
            body.to_string()
        };
        // Rate limits (429) and overload (503): honor Retry-After, else back off 2, 4, 8, 16 s. Timing restarts per try.
        let mut attempt = 0u32;
        let (t0, reader) = loop {
            if let Some((wait, window)) = quota_wait(&self.quota.get()) {
                let q = self.quota.get();
                eprintln!("[slop] quota guard: {} requests left this minute, {} this hour; pausing {wait:.0} s for the {window} window", q.minute_left.map(|n| n.to_string()).unwrap_or("?".into()), q.hour_left.map(|n| n.to_string()).unwrap_or("?".into()));
                std::thread::sleep(Duration::from_secs_f64(wait));
                // The window has moved on: forget the old counts until the next answer reports fresh ones.
                self.quota.set(Quota::default());
            }
            let body = body_for(self.current());
            let t0 = Instant::now();
            let resp = self
                .agent
                .post(&format!("{}/chat/completions", self.base))
                .header("Authorization", &format!("Bearer {}", self.key))
                .header("Content-Type", "application/json")
                .header("Accept", "text/event-stream")
                .send(body.as_str())
                .map_err(|e| format!("request failed: {e}"))?;
            let status = resp.status().as_u16();
            let q = quota_from(resp.headers());
            if std::env::var("SLOP_QUOTA_LOG").is_ok() {
                for (k, v) in resp.headers().iter().filter(|(k, _)| k.as_str().starts_with("x-ratelimit")) {
                    eprintln!("[slop]   {k}: {}", v.to_str().unwrap_or("?"));
                }
                eprintln!("[slop] quota: minute left {:?}, hour left {:?}, resets {:?} / {:?} s", q.minute_left, q.hour_left, q.minute_reset_s, q.hour_reset_s);
            }
            self.quota.set(q);
            let retry_after = resp.headers().get("retry-after").and_then(|v| v.to_str().ok()).and_then(|v| v.trim().parse::<f64>().ok());
            let mut reader = resp.into_body().into_reader();
            if status == 200 {
                break (t0, reader);
            }
            let mut buf = String::new();
            let _ = reader.by_ref().take(2000).read_to_string(&mut buf);
            if status == 429 && self.at.get() + 1 < self.chain.len() {
                // Rate limited (often the free tier's daily cap): the next model has its own limit, so no waiting.
                eprintln!("[slop] HTTP 429 on {}, falling back to {}", self.current().0, self.chain[self.at.get() + 1].0);
                self.at.set(self.at.get() + 1);
                self.quota.set(Quota::default());
                continue;
            }
            if status == 429 && retry_after.map(|w| w > 30.0).unwrap_or(false) {
                // A long wait (a daily cap) is not worth blocking a paste for: fail now, the app pastes the words.
                return Err(format!("rate limited on {} (try again in {:.0} s): {}", self.current().0, retry_after.unwrap_or(0.0), buf.trim()));
            }
            if (status == 429 || status == 503) && attempt < self.retries {
                let wait = retry_after.unwrap_or(2f64.powi(attempt as i32 + 1)).clamp(1.0, 65.0);
                eprintln!("[slop] HTTP {status} (rate limited), retrying in {wait:.0} s");
                std::thread::sleep(Duration::from_secs_f64(wait));
                attempt += 1;
                continue;
            }
            return Err(format!("HTTP {status}: {}", buf.trim()));
        };
        let mut ans = Answer::default();
        let mut reasoning_chars = 0usize;
        // Some models stream their thinking inside the content as <think>...</think>: hold it back.
        let mut raw = String::new();
        let mut shown = 0usize;
        for line in BufReader::new(reader).lines() {
            let line = line.map_err(|e| format!("stream read failed: {e}"))?;
            let Some(data) = line.strip_prefix("data:") else { continue };
            let data = data.trim();
            if data == "[DONE]" {
                break;
            }
            let v: Value = match serde_json::from_str(data) {
                Ok(v) => v,
                Err(_) => continue,
            };
            if let Some(err) = v.get("error") {
                return Err(format!("API error: {}", err.get("message").unwrap_or(err)));
            }
            if v.get("usage").map(|u| !u.is_null()).unwrap_or(false) {
                ans.usage = Some(v["usage"].clone());
            }
            if v["choices"][0]["finish_reason"].as_str() == Some("length") {
                ans.cut_off = true;
            }
            let d = &v["choices"][0]["delta"];
            for f in ["reasoning", "reasoning_content"] {
                reasoning_chars += d[f].as_str().map(|x| x.len()).unwrap_or(0);
            }
            if let Some(piece) = d["content"].as_str() {
                raw.push_str(piece);
                let visible = visible_text(&raw);
                if visible.len() > shown {
                    let new = visible[shown..].to_string();
                    shown = visible.len();
                    let new = if ans.text.is_empty() { new.trim_start().to_string() } else { new };
                    if new.is_empty() {
                        continue;
                    }
                    if ans.first_token_ms.is_none() {
                        ans.first_token_ms = Some(t0.elapsed().as_secs_f64() * 1000.0);
                    }
                    ans.text.push_str(&new);
                    on_text(&new);
                }
            }
        }
        ans.total_ms = t0.elapsed().as_secs_f64() * 1000.0;
        ans.text = ans.text.trim_end().to_string();
        if ans.text.is_empty() {
            return Err(if reasoning_chars > 0 {
                format!("model spent its tokens reasoning ({reasoning_chars} chars) and returned no answer text")
            } else {
                "model returned no text (try a higher max_tokens or another model)".into()
            });
        }
        Ok(ans)
    }
}

/// Content minus any <think>...</think> block (an unclosed one hides everything after it).
fn visible_text(raw: &str) -> String {
    let mut out = String::new();
    let mut rest = raw;
    loop {
        match rest.find("<think>") {
            Some(i) => {
                out.push_str(&rest[..i]);
                match rest[i..].find("</think>") {
                    Some(j) => rest = &rest[i + j + 8..],
                    None => return out,
                }
            }
            None => {
                // hold back a partial "<think" tag at the end
                let keep = (1..=6).find(|k| rest.len() >= *k && rest.is_char_boundary(rest.len() - k) && "<think>".starts_with(&rest[rest.len() - k..])).unwrap_or(0);
                out.push_str(&rest[..rest.len() - keep]);
                return out;
            }
        }
    }
}

/// One translation with the pre-paste guard: on failure, one retry with the issues as a correction turn.
struct Translated {
    text: String,
    first_token_ms: f64,
    total_ms: f64,
    retry_ms: f64,
    first_issues: Vec<String>,
    final_issues: Vec<String>,
    usage: Option<Value>,
}

fn guard(said: &str, output: &str, req: &Value, context: &str) -> Vec<String> {
    let inp = json!({"said": said, "output": output, "kind": req["kind"], "mode": req["mode"], "precision": req["precision"], "context": context, "target": req["target"], "asks": req["asks"], "plus": req["plus"]});
    let v: Value = serde_json::from_str(&slopcore::check_json(&inp.to_string())).unwrap_or(Value::Null);
    v["issues"].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default()
}

fn context_text(ctx: &Value) -> String {
    ["selected_text", "window_title", "url"].iter().filter_map(|k| ctx[*k].as_str()).collect::<Vec<_>>().join("\n")
}

fn translate_guarded(client: &Llm, req: &Value, said: &str, ctx: &Value, retry: bool, on_text: impl FnMut(&str)) -> Result<Translated, String> {
    let a = client.stream(req, on_text)?;
    let mut first_issues = guard(said, &a.text, req, &context_text(ctx));
    if a.cut_off {
        first_issues.insert(0, "Your answer was cut off. Write the complete prompt, shorter.".into());
    }
    let mut t = Translated {
        text: a.text.clone(),
        first_token_ms: a.first_token_ms.unwrap_or(0.0),
        total_ms: a.total_ms,
        retry_ms: 0.0,
        final_issues: first_issues.clone(),
        first_issues,
        usage: a.usage,
    };
    if retry && !t.first_issues.is_empty() {
        let messages = json!([
            {"role": "system", "content": req["system"]},
            {"role": "user", "content": req["user"]},
            {"role": "assistant", "content": a.text},
            {"role": "user", "content": format!("Revise that text: {} Output only the revised text.", t.first_issues.join(" "))},
        ]);
        let b = client.stream_messages(&messages, &req["max_tokens"], |_| {})?;
        t.retry_ms = b.total_ms;
        t.final_issues = guard(said, &b.text, req, &context_text(ctx));
        if b.cut_off {
            t.final_issues.insert(0, "Still cut off.".into());
        }
        t.text = b.text;
    }
    Ok(t)
}

/// The route decides: as_said = no call, clean = literal (already in `req`), translate = guarded rewrite.
/// A translate answer that still invents a request after the retry falls back to the clean route.
fn translate_routed(client: &Llm, input: &Value, req: &Value, said: &str, ctx: &Value, retry: bool) -> Result<(Translated, &'static str), String> {
    if req["route"] == "as_said" {
        let text = req["as_said"].as_str().unwrap_or(said).to_string();
        return Ok((Translated { text, first_token_ms: 0.0, total_ms: 0.0, retry_ms: 0.0, first_issues: vec![], final_issues: vec![], usage: None }, "as_said"));
    }
    let t = translate_guarded(client, req, said, ctx, retry, |_| {})?;
    let route = if req["route"] == "clean" { "clean" } else { "translate" };
    if route == "translate" && t.final_issues.iter().any(|i| i.starts_with(slopcore::guard::NO_ASK_ISSUE)) {
        let mut lit = input.clone();
        lit["mode"] = json!("literal");
        lit["gate"] = json!(false);
        let (lreq, _) = build(&lit);
        let mut c = translate_guarded(client, &lreq, said, ctx, false, |_| {})?;
        c.first_issues = t.first_issues;
        c.retry_ms += t.total_ms + t.retry_ms;
        return Ok((tidied(c, &lreq), "clean (guard fallback)"));
    }
    // Clean already is the base: if the meaning still changed after the retry, paste the local cleanup.
    if route == "clean" && t.final_issues.iter().any(|i| i.starts_with(slopcore::guard::MEANING_ISSUE)) {
        let mut c = t;
        c.text = slopcore::gate::as_said_text(said);
        return Ok((c, "clean (local fallback)"));
    }
    Ok((tidied(t, req), route))
}

/// The deterministic tidy runs on every answer that came from the model (as_said text is already local).
fn tidied(mut t: Translated, req: &Value) -> Translated {
    let inp = json!({"text": t.text, "target": req["target"], "plus": req["plus"]});
    if let Ok(v) = serde_json::from_str::<Value>(&slopcore::tidy_json(&inp.to_string())) {
        if let Some(s) = v["text"].as_str() {
            t.text = s.to_string();
        }
    }
    if let Some(a) = req["answer"].as_str() {
        if !t.text.contains("In your answer") {
            t.text = format!("{}\n\n{a}", t.text.trim_end());
        }
    }
    t
}

fn build(input: &Value) -> (Value, f64) {
    let t = Instant::now();
    let out = slopcore::build_request_json(&input.to_string());
    let ms = t.elapsed().as_secs_f64() * 1000.0;
    let v: Value = serde_json::from_str(&out).unwrap_or_else(|e| die(&format!("engine returned bad json: {e}")));
    if let Some(e) = v.get("error") {
        die(&format!("engine: {}", e.as_str().unwrap_or("?")));
    }
    (v, ms)
}

fn terms(said: &str, output: &str, domains: &Value) -> Vec<String> {
    let out = slopcore::terms_added_json(&json!({"said": said, "output": output, "domains": domains}).to_string());
    let v: Value = serde_json::from_str(&out).unwrap_or(Value::Null);
    v["terms"].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default()
}

fn domains_str(v: &Value) -> String {
    v.as_array().map(|a| a.iter().filter_map(|x| x.as_str()).collect::<Vec<_>>().join(", ")).unwrap_or_default()
}

fn usage_str(u: &Option<Value>) -> String {
    let Some(u) = u else { return String::new() };
    let mut s = format!("tokens in {} / out {}", u["prompt_tokens"], u["completion_tokens"]);
    if let Some(c) = u["prompt_tokens_details"]["cached_tokens"].as_u64() {
        s.push_str(&format!(" (cached in {c})"));
    }
    s
}

// ---------- arg parsing ----------

#[derive(Default)]
struct Opts {
    mode: Option<String>,
    app: Option<String>,
    target: Option<String>,
    url: Option<String>,
    window: Option<String>,
    selected: Option<String>,
    stack: Option<String>,
    root: Option<String>,
    no_context: bool,
    json: bool,
    dry_run: bool,
    no_guard: bool,
    no_gate: bool,
    route_filter: Option<String>,
    html: Option<String>,
    jsonl: Option<String>,
    models: Option<String>,
    model: Option<String>,
    small_model: Option<String>,
    fallback: Option<String>,
    base: Option<String>,
    out: Option<String>,
    delay_ms: u64,
    rest: Vec<String>,
}

fn parse_args(args: &[String]) -> Opts {
    let mut o = Opts::default();
    let mut i = 0;
    let val = |i: &mut usize, name: &str| -> String {
        *i += 1;
        args.get(*i).cloned().unwrap_or_else(|| die(&format!("{name} needs a value")))
    };
    while i < args.len() {
        let a = args[i].as_str();
        match a {
            "-h" | "--help" => {
                println!("{USAGE}");
                std::process::exit(0)
            }
            "--mode" | "-m" => o.mode = Some(val(&mut i, a)),
            "--app" | "-a" => o.app = Some(val(&mut i, a)),
            "--target" | "-t" => o.target = Some(val(&mut i, a)),
            "--url" => o.url = Some(val(&mut i, a)),
            "--window" => o.window = Some(val(&mut i, a)),
            "--selected" => o.selected = Some(val(&mut i, a)),
            "--stack" => o.stack = Some(val(&mut i, a)),
            "--root" => o.root = Some(val(&mut i, a)),
            "--model" => o.model = Some(val(&mut i, a)),
            "--small-model" => o.small_model = Some(val(&mut i, a)),
            "--fallback" => o.fallback = Some(val(&mut i, a)),
            "--base-url" => o.base = Some(val(&mut i, a)),
            "--out" | "-o" => o.out = Some(val(&mut i, a)),
            "--delay" => o.delay_ms = val(&mut i, a).parse().unwrap_or_else(|_| die("--delay needs milliseconds")),
            "--no-context" => o.no_context = true,
            "--json" => o.json = true,
            "--dry-run" => o.dry_run = true,
            "--no-guard" => o.no_guard = true,
            "--no-gate" => o.no_gate = true,
            "--route" => o.route_filter = Some(val(&mut i, a)),
            "--html" => o.html = Some(val(&mut i, a)),
            "--jsonl" => o.jsonl = Some(val(&mut i, a)),
            "--models" => o.models = Some(val(&mut i, a)),
            "--" => {
                o.rest.extend(args[i + 1..].iter().cloned());
                break;
            }
            s if s.starts_with("--") => die(&format!("unknown option {s} (see slop --help)")),
            _ => o.rest.push(args[i].clone()),
        }
        i += 1;
    }
    o
}

fn llm(o: &Opts) -> Llm {
    let base = o.base.clone().or_else(|| std::env::var("SLOP_BASE_URL").ok()).unwrap_or_else(|| DEFAULT_BASE.into());
    Llm::with_chain(base, &main_chain(o))
}

/// The main model, then the fallbacks.
fn main_chain(o: &Opts) -> Vec<String> {
    let model = o.model.clone().or_else(|| std::env::var("SLOP_MODEL").ok()).unwrap_or_else(|| DEFAULT_MODEL.into());
    let fallback = o.fallback.clone().or_else(|| std::env::var("SLOP_FALLBACK").ok()).unwrap_or_default();
    std::iter::once(model).chain(split_list(&fallback)).collect()
}

/// The small model for cleanup-only jobs, falling back to the main chain when it is rate limited.
fn small_llm(o: &Opts) -> Option<Llm> {
    let small = o.small_model.clone().or_else(|| std::env::var("SLOP_SMALL_MODEL").ok()).filter(|m| !m.trim().is_empty())?;
    let base = o.base.clone().or_else(|| std::env::var("SLOP_BASE_URL").ok()).unwrap_or_else(|| DEFAULT_BASE.into());
    Some(Llm::with_chain(base, &std::iter::once(small).chain(main_chain(o)).collect::<Vec<_>>()))
}

/// Cleanup-only jobs need no expert knowledge: the gate already chose the clean route, or the mode is literal.
fn small_job(req: &Value) -> bool {
    req["route"] == "clean" || req["mode"] == "literal"
}

fn split_list(s: &str) -> Vec<String> {
    s.split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect()
}

// ---------- translate ----------

fn run_translate(o: Opts) {
    let text = if !o.rest.is_empty() {
        o.rest.join(" ")
    } else if !std::io::stdin().is_terminal() {
        let mut s = String::new();
        std::io::stdin().read_to_string(&mut s).unwrap_or_else(|e| die(&format!("stdin: {e}")));
        s
    } else {
        eprintln!("{USAGE}");
        std::process::exit(2)
    };
    if text.trim().is_empty() {
        die("nothing to translate");
    }

    let mut ctx = json!({});
    match &o.app {
        Some(app) => apply_app(&mut ctx, app),
        None if !o.no_context => {
            let (name, bundle) = terminal_bundle();
            ctx["app_name"] = json!(name);
            ctx["bundle_id"] = json!(bundle);
        }
        None => {}
    }
    if let Some(u) = &o.url {
        ctx["url"] = json!(u);
    }
    if let Some(w) = &o.window {
        ctx["window_title"] = json!(w);
    }
    if let Some(s) = &o.selected {
        ctx["selected_text"] = json!(s);
    }
    let mut project = json!({});
    if o.app.is_none() && !o.no_context {
        if let Some((root, hints)) = detect_project() {
            project["root"] = json!(root.display().to_string());
            project["stack_hints"] = json!(hints);
        }
    }
    if let Some(r) = &o.root {
        project["root"] = json!(r);
    }
    if let Some(s) = &o.stack {
        project["stack_hints"] = json!(split_list(s));
    }
    if project.as_object().map(|m| !m.is_empty()).unwrap_or(false) {
        ctx["project"] = project;
    }

    let mut input = json!({"transcript": text, "context": ctx});
    if let Some(m) = &o.mode {
        input["mode"] = json!(m);
    }
    if let Some(t) = &o.target {
        input["target"] = json!(t);
    }
    let (req, build_ms) = build(&input);
    eprintln!("[slop] route: {} ({})  domains: {}  target: {}  mode: {}  (engine {:.2} ms)", req["route"].as_str().unwrap_or("?"), req["route_reason"].as_str().unwrap_or(""), domains_str(&req["domains"]), req["target"].as_str().unwrap_or("?"), req["mode"].as_str().unwrap_or("?"), build_ms);
    if o.dry_run {
        println!("{}", serde_json::to_string_pretty(&req).unwrap());
        return;
    }

    let client = llm(&o);
    // The guard needs the whole text, so output is printed after the check (the app pastes only then, too).
    // Cleanup-only jobs try the small model first; an answer that fails the guard is redone by the main model.
    let small = if req["route"] != "as_said" && small_job(&req) { small_llm(&o) } else { None };
    let (ans, route, used) = match small.as_ref().map(|s| (s, translate_routed(s, &input, &req, &text, &ctx, false))) {
        Some((s, Ok((t, r)))) if t.final_issues.is_empty() => (t, r.to_string(), s.label()),
        other => {
            if let Some((s, r)) = &other {
                let why = match r {
                    Ok((t, _)) => t.final_issues.join(" "),
                    Err(e) => e.clone(),
                };
                eprintln!("[slop] small model {} not used ({why}); main model redoes it", s.label());
            }
            let (t, r) = translate_routed(&client, &input, &req, &text, &ctx, !o.no_guard).unwrap_or_else(|e| die(&e));
            (t, r.to_string(), client.label())
        }
    };
    eprintln!("[slop] pasted via {route} ({used})");
    let t = terms(&text, &ans.text, &req["domains"]);
    if o.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&json!({
                "prompt": ans.text, "domains": req["domains"], "target": req["target"], "mode": req["mode"], "kind": req["kind"],
                "route": route, "model": used,
                "terms_added": t, "engine_ms": build_ms, "first_token_ms": ans.first_token_ms, "total_ms": ans.total_ms,
                "retried": !ans.first_issues.is_empty() && !o.no_guard, "guard_issues": ans.final_issues, "usage": ans.usage,
            }))
            .unwrap()
        );
    } else {
        println!("{}", ans.text);
    }
    if !ans.first_issues.is_empty() {
        eprintln!("[slop] guard: {}{}", ans.first_issues.join(" "), if o.no_guard { "" } else { "  -> retried once" });
        if !o.no_guard && !ans.final_issues.is_empty() {
            eprintln!("[slop] still: {}", ans.final_issues.join(" "));
        }
    }
    eprintln!("[slop] kind {}  first token {:.0} ms, total {:.0} ms{}  {}", req["kind"].as_str().unwrap_or("?"), ans.first_token_ms, ans.total_ms, if ans.retry_ms > 0.0 { format!(" + retry {:.0} ms", ans.retry_ms) } else { String::new() }, usage_str(&ans.usage));
    if !t.is_empty() {
        eprintln!("[slop] {}", t.iter().map(|x| format!("+ {x}")).collect::<Vec<_>>().join("  "));
    }
}

// ---------- eval ----------

fn today_utc() -> String {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0) as i64;
    let z = secs.div_euclid(86_400) + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    format!("{y:04}-{m:02}-{d:02}")
}

fn median(v: &mut [f64]) -> f64 {
    if v.is_empty() {
        return 0.0;
    }
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let n = v.len();
    if n % 2 == 1 {
        v[n / 2]
    } else {
        (v[n / 2 - 1] + v[n / 2]) / 2.0
    }
}

struct Run {
    text: String,
    error: Option<String>,
    first_ms: f64,
    total_ms: f64,
    retry_ms: f64,
    first_issues: Vec<String>,
    final_issues: Vec<String>,
    terms: Vec<String>,
    usage: Option<Value>,
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn case_context(c: &Value) -> Value {
    let mut ctx = json!({});
    if let Some(app) = c["app"].as_str().filter(|a| !a.is_empty()) {
        apply_app(&mut ctx, app);
    }
    for k in ["dictionary", "unsure"] {
        if let Some(d) = c.get(k) {
            ctx[k] = d.clone();
        }
    }
    for (k, field) in [("window", "window_title"), ("selected", "selected_text"), ("url", "url")] {
        if let Some(v) = c[k].as_str() {
            ctx[field] = json!(v);
        }
    }
    if let Some(s) = c.get("stack") {
        let hints: Vec<String> = match s {
            Value::Array(a) => a.iter().filter_map(|x| x.as_str().map(String::from)).collect(),
            Value::String(s) => split_list(s),
            _ => vec![],
        };
        ctx["project"] = json!({"stack_hints": hints});
    }
    ctx
}

fn run_check() {
    let mut s = String::new();
    std::io::stdin().read_to_string(&mut s).unwrap_or_else(|e| die(&format!("stdin: {e}")));
    for l in s.lines().filter(|l| !l.trim().is_empty()) {
        println!("{}", slopcore::check_json(l));
    }
}

fn run_tidy() {
    let mut s = String::new();
    std::io::stdin().read_to_string(&mut s).unwrap_or_else(|e| die(&format!("stdin: {e}")));
    for l in s.lines().filter(|l| !l.trim().is_empty()) {
        println!("{}", slopcore::tidy_json(l));
    }
}

/// `slop eval cases.jsonl --dry-run`: the route per case (a case's `route`, default translate, is the expectation).
/// Prints a markdown table, then the mismatches. Exit code 1 on any mismatch.
fn eval_routes(cases: &[Value], o: &Opts) {
    println!("| # | note | app | said | expected | got | reason | kind | pasted as said |");
    println!("|---|---|---|---|---|---|---|---|---|");
    let mut bad = Vec::new();
    let mut ms = Vec::new();
    for (i, c) in cases.iter().enumerate() {
        let said = c["said"].as_str().unwrap_or("");
        let mode = c["mode"].as_str().or(o.mode.as_deref()).unwrap_or("sharpen");
        let mut input = json!({"transcript": said, "context": case_context(c), "mode": mode});
        if o.no_gate {
            input["gate"] = json!(false);
        }
        let (req, t) = build(&input);
        ms.push(t);
        let want = c["route"].as_str().unwrap_or("translate");
        let got = req["route"].as_str().unwrap_or("?");
        let mark = if want == got { "" } else { " **MISMATCH**" };
        let cell = |s: &str| s.replace('|', "\\|");
        println!(
            "| {} | {} | {} | {} | {} | {}{} | {} | {} | {} |",
            i + 1, cell(c["note"].as_str().unwrap_or("")), c["app"].as_str().unwrap_or(""), cell(said), want, got, mark,
            cell(req["route_reason"].as_str().unwrap_or("")), req["kind"].as_str().unwrap_or(""), cell(req["as_said"].as_str().unwrap_or(""))
        );
        if want != got {
            bad.push(format!("{}. {} ({want} -> {got}): {said}", i + 1, c["note"].as_str().unwrap_or("")));
        }
    }
    let mut m = ms.clone();
    let mut max = 0f64;
    for x in &ms {
        max = max.max(*x);
    }
    eprintln!("[slop] routes: {}/{} as expected, engine median {:.2} ms, max {:.2} ms", cases.len() - bad.len(), cases.len(), median(&mut m), max);
    for b in &bad {
        eprintln!("[slop] mismatch {b}");
    }
    if !bad.is_empty() {
        std::process::exit(1);
    }
}

fn run_eval(o: Opts) {
    let path = o.rest.first().unwrap_or_else(|| die("usage: slop eval <cases.jsonl> [--out results.md] [--html page.html] [--models a,b]"));
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| die(&format!("{path}: {e}")));
    let cases: Vec<Value> = text
        .lines()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty() && !l.trim_start().starts_with("//"))
        .map(|(n, l)| serde_json::from_str(l).unwrap_or_else(|e| die(&format!("{path}:{}: {e}", n + 1))))
        .collect();
    let cases: Vec<Value> = match &o.route_filter {
        Some(r) => cases.into_iter().filter(|c| c["route"].as_str().unwrap_or("translate") == r).collect(),
        None => cases,
    };
    if o.dry_run {
        eval_routes(&cases, &o);
        return;
    }
    let base = o.base.clone().or_else(|| std::env::var("SLOP_BASE_URL").ok()).unwrap_or_else(|| DEFAULT_BASE.into());
    let model_specs: Vec<String> = match (&o.models, &o.model) {
        (Some(m), _) => split_list(m),
        (None, Some(m)) => vec![m.clone()],
        (None, None) => vec![std::env::var("SLOP_MODEL").unwrap_or_else(|_| DEFAULT_MODEL.into())],
    };
    let clients: Vec<Llm> = model_specs.iter().map(|m| Llm::new(base.clone(), m.clone())).collect();
    let n_models = clients.len();
    // runs[case][model]
    let mut runs: Vec<Vec<Run>> = Vec::new();
    let mut reqs: Vec<Value> = Vec::new();
    let mut engines: Vec<f64> = Vec::new();
    // per model: the previous case's (said, output, domains, kind) for follow-up cases
    let mut prev: Vec<Option<Value>> = vec![None; n_models];
    let mut calls = 0usize;

    for (i, c) in cases.iter().enumerate() {
        let said = c["said"].as_str().unwrap_or("");
        let note = c["note"].as_str().unwrap_or("");
        let ctx = case_context(c);
        let mode = c["mode"].as_str().or(o.mode.as_deref()).unwrap_or("sharpen");
        let mut row = Vec::new();
        let mut shown_req = Value::Null;
        for (m, client) in clients.iter().enumerate() {
            let mut input = json!({"transcript": said, "context": ctx, "mode": mode});
            if o.no_gate {
                input["gate"] = json!(false);
            }
            if c["after"].as_bool().unwrap_or(false) {
                if let Some(p) = &prev[m] {
                    input["recent"] = json!([p]);
                }
            }
            let (req, build_ms) = build(&input);
            if m == 0 {
                engines.push(build_ms);
                shown_req = req.clone();
            }
            if calls > 0 && o.delay_ms > 0 && req["route"] != "as_said" {
                std::thread::sleep(Duration::from_millis(o.delay_ms));
            }
            if req["route"] != "as_said" {
                calls += 1;
            }
            eprint!("[{}/{}] {} | {} -> {} / {} / {} ... ", i + 1, cases.len(), client.label(), note, domains_str(&req["domains"]), req["target"].as_str().unwrap_or("?"), req["kind"].as_str().unwrap_or("?"));
            let _ = std::io::stderr().flush();
            let run = match translate_routed(client, &input, &req, said, &ctx, !o.no_guard) {
                Ok((t, route)) => {
                    eprint!("[{route}] ");
                    eprintln!("{:.0} / {:.0} ms{}", t.first_token_ms, t.total_ms, if t.first_issues.is_empty() { String::new() } else { format!(" (guard retry {:.0} ms, {})", t.retry_ms, if t.final_issues.is_empty() { "fixed" } else { "still failing" }) });
                    prev[m] = Some(json!({"said": said, "output": t.text, "domains": req["domains"], "kind": req["kind"], "age_s": 30}));
                    Run {
                        terms: terms(said, &t.text, &req["domains"]),
                        text: t.text,
                        error: None,
                        first_ms: t.first_token_ms,
                        total_ms: t.total_ms,
                        retry_ms: t.retry_ms,
                        first_issues: t.first_issues,
                        final_issues: t.final_issues,
                        usage: t.usage,
                    }
                }
                Err(e) => {
                    eprintln!("FAILED: {e}");
                    Run { text: String::new(), error: Some(e), first_ms: 0.0, total_ms: 0.0, retry_ms: 0.0, first_issues: vec![], final_issues: vec![], terms: vec![], usage: None }
                }
            };
            row.push(run);
        }
        reqs.push(shown_req);
        runs.push(row);
    }

    // ---- summary per model ----
    struct Sum {
        label: String,
        ok: usize,
        errors: usize,
        med_chars: f64,
        med_first: f64,
        med_total: f64,
        med_with_retry: f64,
        p90_with_retry: f64,
        guard_first: usize,
        guard_final: usize,
    }
    let mut sums = Vec::new();
    for (m, client) in clients.iter().enumerate() {
        let ok: Vec<&Run> = runs.iter().map(|r| &r[m]).filter(|r| r.error.is_none()).collect();
        let mut chars: Vec<f64> = ok.iter().map(|r| r.text.chars().count() as f64).collect();
        let mut first: Vec<f64> = ok.iter().map(|r| r.first_ms).collect();
        let mut total: Vec<f64> = ok.iter().map(|r| r.total_ms).collect();
        let mut with_retry: Vec<f64> = ok.iter().map(|r| r.total_ms + r.retry_ms).collect();
        let p90 = {
            let mut v = with_retry.clone();
            v.sort_by(|a, b| a.partial_cmp(b).unwrap());
            v.get(((v.len() as f64) * 0.9).ceil() as usize - 1).copied().unwrap_or(0.0)
        };
        sums.push(Sum {
            label: client.label(),
            ok: ok.len(),
            errors: runs.len() - ok.len(),
            med_chars: median(&mut chars),
            med_first: median(&mut first),
            med_total: median(&mut total),
            med_with_retry: median(&mut with_retry),
            p90_with_retry: p90,
            guard_first: ok.iter().filter(|r| !r.first_issues.is_empty()).count(),
            guard_final: ok.iter().filter(|r| !r.final_issues.is_empty()).count(),
        });
    }
    for s in &sums {
        eprintln!(
            "[slop] {}: {} ok, {} errors | median chars {:.0} | first {:.0} ms, total {:.0} ms, with retry {:.0} ms (p90 {:.0}) | guard fail first pass {}/{}, after retry {}/{}",
            s.label, s.ok, s.errors, s.med_chars, s.med_first, s.med_total, s.med_with_retry, s.p90_with_retry, s.guard_first, s.ok, s.guard_final, s.ok
        );
    }
    let mut eng = engines.clone();
    let med_engine = median(&mut eng);

    // ---- jsonl (first model): one record per case, for A/B tooling ----
    if let Some(out) = &o.jsonl {
        let mut lines = String::new();
        for (i, c) in cases.iter().enumerate() {
            let req = &reqs[i];
            let r = &runs[i][0];
            let rec = json!({
                "n": i + 1, "note": c["note"], "said": c["said"], "kind": req["kind"], "domains": req["domains"], "target": req["target"],
                "sys_chars": req["system"].as_str().map(|s| s.chars().count()).unwrap_or(0),
                "prompt_tokens": r.usage.as_ref().map(|u| u["prompt_tokens"].clone()).unwrap_or(Value::Null),
                "cached_tokens": r.usage.as_ref().map(|u| u["prompt_tokens_details"]["cached_tokens"].clone()).unwrap_or(Value::Null),
                "prompt": r.text, "chars": r.text.chars().count(), "error": r.error,
                "first_ms": r.first_ms, "total_ms": r.total_ms, "retry_ms": r.retry_ms,
                "first_issues": r.first_issues, "final_issues": r.final_issues,
            });
            lines.push_str(&rec.to_string());
            lines.push('\n');
        }
        std::fs::write(out, lines).unwrap_or_else(|e| die(&format!("{out}: {e}")));
        eprintln!("[slop] wrote {out}");
    }

    // ---- markdown (first model) ----
    if let Some(out) = &o.out {
        let mut md = format!("# slop eval: {}\n\nRun {} (UTC). Median engine {:.2} ms.\n\n", Path::new(path).file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default(), today_utc(), med_engine);
        for s in &sums {
            md.push_str(&format!(
                "- `{}`: {} ok, {} errors, median {:.0} chars, first token {:.0} ms, total {:.0} ms ({:.0} ms incl. guard retries, p90 {:.0}), guard failed on first pass {}/{}, after one retry {}/{}\n",
                s.label, s.ok, s.errors, s.med_chars, s.med_first, s.med_total, s.med_with_retry, s.p90_with_retry, s.guard_first, s.ok, s.guard_final, s.ok
            ));
        }
        for (i, c) in cases.iter().enumerate() {
            let req = &reqs[i];
            md.push_str(&format!(
                "\n## {}. {}\n\n> {}\n\n`{}` / `{}` / kind `{}`{}\n",
                i + 1,
                c["note"].as_str().unwrap_or(""),
                c["said"].as_str().unwrap_or("").replace('\n', "\n> "),
                domains_str(&req["domains"]),
                req["target"].as_str().unwrap_or("?"),
                req["kind"].as_str().unwrap_or("?"),
                if req["follow_up"].as_bool().unwrap_or(false) { " / follow-up" } else { "" }
            ));
            for (m, r) in runs[i].iter().enumerate() {
                match &r.error {
                    Some(e) => md.push_str(&format!("\n**{}** FAILED: {e}\n", sums[m].label)),
                    None => md.push_str(&format!(
                        "\n**{}** ({} chars, {:.0}/{:.0} ms{}):\n\n```text\n{}\n```\n{}",
                        sums[m].label,
                        r.text.chars().count(),
                        r.first_ms,
                        r.total_ms,
                        if r.first_issues.is_empty() { String::new() } else { format!(", guard retry {:.0} ms", r.retry_ms) },
                        r.text.replace("```", "'''"),
                        if r.first_issues.is_empty() { String::new() } else { format!("\nGuard (first pass): {}\n{}", r.first_issues.join(" "), if r.final_issues.is_empty() { "After retry: ok\n".to_string() } else { format!("After retry: {}\n", r.final_issues.join(" ")) }) }
                    )),
                }
            }
        }
        std::fs::write(out, md).unwrap_or_else(|e| die(&format!("{out}: {e}")));
        eprintln!("[slop] wrote {out}");
    }

    // ---- html: black and white, side by side ----
    if let Some(out) = &o.html {
        let mut h = String::from(
            "<!doctype html><meta charset=utf-8><title>slop eval</title><style>\
             body{font:14px/1.45 -apple-system,system-ui,sans-serif;background:#fff;color:#000;margin:32px;max-width:none}\
             h1{font-size:20px;margin:0 0 4px}p.sub{color:#555;margin:0 0 20px}\
             table{border-collapse:collapse;width:100%}th,td{border:1px solid #000;padding:8px 10px;vertical-align:top;text-align:left}\
             th{background:#000;color:#fff;font-weight:600}td.said{width:22%;color:#333}td.said b{color:#000}\
             .p{white-space:pre-wrap;font:13px/1.5 ui-monospace,Menlo,monospace}.m{color:#555;font-size:12px;margin-top:6px}\
             .bad{background:#000;color:#fff;padding:0 4px}.ok{border:1px solid #000;padding:0 4px}.iss{font-size:12px;margin-top:4px}\
             table.sum td,table.sum th{font-size:13px}.sum{margin-bottom:28px}\
             </style>",
        );
        h.push_str(&format!(
            "<h1>slop eval: {}</h1><p class=sub>{} cases, run {} (UTC), median engine {:.2} ms. Times are wall clock from this machine. Guard = pre-paste check; one retry on failure.</p>",
            esc(&Path::new(path).file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default()),
            cases.len(),
            today_utc(),
            med_engine
        ));
        h.push_str("<table class=sum><tr><th>model</th><th>ok</th><th>errors</th><th>median chars</th><th>first token</th><th>total</th><th>total incl. retry</th><th>p90 incl. retry</th><th>guard fail, first pass</th><th>guard fail, after retry</th></tr>");
        for s in &sums {
            h.push_str(&format!(
                "<tr><td>{}</td><td>{}</td><td>{}</td><td>{:.0}</td><td>{:.0} ms</td><td>{:.0} ms</td><td>{:.0} ms</td><td>{:.0} ms</td><td>{}/{}</td><td>{}/{}</td></tr>",
                esc(&s.label), s.ok, s.errors, s.med_chars, s.med_first, s.med_total, s.med_with_retry, s.p90_with_retry, s.guard_first, s.ok, s.guard_final, s.ok
            ));
        }
        h.push_str("</table><table><tr><th>said</th>");
        for s in &sums {
            h.push_str(&format!("<th>{}</th>", esc(&s.label)));
        }
        h.push_str("</tr>");
        for (i, c) in cases.iter().enumerate() {
            let req = &reqs[i];
            let mut ctxbits = Vec::new();
            for k in ["app", "window", "stack", "group"] {
                match &c[k] {
                    Value::String(v) => ctxbits.push(format!("{k}: {}", esc(v))),
                    Value::Array(a) => ctxbits.push(format!("{k}: {}", esc(&a.iter().filter_map(|x| x.as_str()).collect::<Vec<_>>().join(", ")))),
                    _ => {}
                }
            }
            if c["selected"].is_string() {
                ctxbits.push("selection".into());
            }
            h.push_str(&format!(
                "<tr><td class=said><b>{}. {}</b><br>{}<div class=m>{}<br>kind <b>{}</b> · {} · {}{}</div></td>",
                i + 1,
                esc(c["note"].as_str().unwrap_or("")),
                esc(c["said"].as_str().unwrap_or("")),
                ctxbits.join(" · "),
                esc(req["kind"].as_str().unwrap_or("?")),
                esc(&domains_str(&req["domains"])),
                esc(req["target"].as_str().unwrap_or("?")),
                if req["follow_up"].as_bool().unwrap_or(false) { " · follow-up" } else { "" }
            ));
            for r in &runs[i] {
                match &r.error {
                    Some(e) => h.push_str(&format!("<td><span class=bad>error</span> {}</td>", esc(e))),
                    None => {
                        let g = if r.first_issues.is_empty() {
                            "<span class=ok>guard ok</span>".to_string()
                        } else if r.final_issues.is_empty() {
                            format!("<span class=ok>guard ok after retry</span><div class=iss>first pass: {}</div>", esc(&r.first_issues.join(" ")))
                        } else {
                            format!("<span class=bad>guard fail</span><div class=iss>{}</div>", esc(&r.final_issues.join(" ")))
                        };
                        h.push_str(&format!(
                            "<td><div class=p>{}</div><div class=m>{} chars · first {:.0} ms · total {:.0} ms{}{}</div><div class=m>{}</div></td>",
                            esc(&r.text),
                            r.text.chars().count(),
                            r.first_ms,
                            r.total_ms,
                            if r.retry_ms > 0.0 { format!(" · retry {:.0} ms", r.retry_ms) } else { String::new() },
                            if r.terms.is_empty() { String::new() } else { format!(" · {}", esc(&r.terms.iter().map(|t| format!("+ {t}")).collect::<Vec<_>>().join(" "))) },
                            g
                        ));
                    }
                }
            }
            h.push_str("</tr>");
        }
        h.push_str("</table>");
        std::fs::write(out, h).unwrap_or_else(|e| die(&format!("{out}: {e}")));
        eprintln!("[slop] wrote {out}");
    }
    if o.out.is_none() && o.html.is_none() && o.jsonl.is_none() {
        eprintln!("[slop] no --out or --html given; summary only");
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(|a| a.as_str()) {
        Some("eval") => run_eval(parse_args(&args[1..])),
        Some("check") => run_check(),
        Some("tidy") => run_tidy(),
        Some("learn") if args.len() >= 3 => println!("{}", slopcore::learn_json(&json!({"pasted": args[1], "now": args[2]}).to_string())),
        Some("score") => println!("{}", slopcore::score_json(&json!({"said": args[1..].join(" ")}).to_string())),
        _ => run_translate(parse_args(&args)),
    }
}

#[cfg(test)]
mod quota_tests {
    use super::*;

    fn q(m: Option<u64>, h: Option<u64>) -> Quota {
        Quota { minute_left: m, hour_left: h, minute_reset_s: None, hour_reset_s: None }
    }

    #[test]
    fn plenty_left_means_no_pause() {
        assert_eq!(quota_wait(&q(Some(4), Some(140))), None);
        assert_eq!(quota_wait(&q(Some(2), Some(40))), None);
        // No headers (another provider): never pause.
        assert_eq!(quota_wait(&Quota::default()), None);
    }

    #[test]
    fn minute_below_two_waits_for_the_minute_window() {
        assert_eq!(quota_wait(&q(Some(1), Some(120))).map(|x| x.1), Some("minute"));
        let mut x = q(Some(0), Some(120));
        x.minute_reset_s = Some(12.5);
        assert_eq!(quota_wait(&x), Some((13.5, "minute")));
        // Default when the provider gives no reset: a full minute.
        assert_eq!(quota_wait(&q(Some(1), None)).map(|x| x.0), Some(61.0));
    }

    #[test]
    fn hour_below_forty_waits_for_the_hour_window_first() {
        let mut x = q(Some(0), Some(39));
        x.hour_reset_s = Some(600.0);
        assert_eq!(quota_wait(&x), Some((602.0, "hour")));
        assert_eq!(quota_wait(&q(Some(4), Some(10))).map(|x| x.0), Some(902.0));
        // Bounded: never more than an hour.
        x.hour_reset_s = Some(99_999.0);
        assert_eq!(quota_wait(&x).map(|x| x.0), Some(3602.0));
    }

    #[test]
    fn reset_headers_parse_as_seconds_or_durations() {
        assert_eq!(parse_reset("33.1"), Some(33.1));
        assert_eq!(parse_reset("1m2s"), Some(62.0));
        assert_eq!(parse_reset("45s"), Some(45.0));
        assert_eq!(parse_reset("soon"), None);
    }
}
