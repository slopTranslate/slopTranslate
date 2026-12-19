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
  slop eval <cases.jsonl> [--out results.md] [--mode M] [--delay ms between cases, for rate limits]

OPTIONS:
  --mode <literal|sharpen|expand>   default sharpen
  --app <app>        bundle id, URL, or shorthand: cursor vscode terminal iterm ghostty warp zed
                     xcode claude claude.ai chatgpt midjourney flow suno notes slack
  --target <id>      force a target: coding-agent chat image video music
  --url <url>  --window <title>  --selected <text>  --stack <a,b>  --root <path>
  --no-context       don't auto-detect the terminal app and project in the current folder
  --json             print one JSON object (prompt, domains, target, terms, timings)
  --dry-run          print the built request; no API call
  --model <name>     default gpt-oss-120b      (env SLOP_MODEL)
  --base-url <url>   default https://api.cerebras.ai/v1   (env SLOP_BASE_URL)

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
    let home = std::env::var_os("HOME").map(PathBuf::from);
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
    let path = std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config/sloptranslate/key"));
    match path.and_then(|p| std::fs::read_to_string(p).ok()) {
        Some(k) if !k.trim().is_empty() => k.trim().to_string(),
        _ => die("no API key: set SLOP_API_KEY or write it to ~/.config/sloptranslate/key"),
    }
}

struct Llm {
    agent: ureq::Agent,
    base: String,
    model: String,
    key: String,
    retries: u32,
}

#[derive(Default)]
struct Answer {
    text: String,
    first_token_ms: Option<f64>,
    total_ms: f64,
    usage: Option<Value>,
}

impl Llm {
    fn new(base: String, model: String) -> Llm {
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .http_status_as_error(false)
            .timeout_global(Some(Duration::from_secs(60)))
            .user_agent("slop/0.1")
            .build()
            .into();
        Llm { agent, base: base.trim_end_matches('/').to_string(), model, key: read_key(), retries: 4 }
    }

    /// Stream a chat completion; `on_text` gets each content delta. Errors never include the key.
    fn stream(&self, req: &Value, mut on_text: impl FnMut(&str)) -> Result<Answer, String> {
        let body = json!({
            "model": self.model,
            "messages": [
                {"role": "system", "content": req["system"]},
                {"role": "user", "content": req["user"]},
            ],
            "stream": true,
            "reasoning_effort": "low",
            "max_completion_tokens": req["max_tokens"],
        })
        .to_string();
        // Rate limits (429) and overload (503): honor Retry-After, else back off 2, 4, 8, 16 s. Timing restarts per try.
        let mut attempt = 0u32;
        let (t0, reader) = loop {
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
            let retry_after = resp.headers().get("retry-after").and_then(|v| v.to_str().ok()).and_then(|v| v.trim().parse::<f64>().ok());
            let mut reader = resp.into_body().into_reader();
            if status == 200 {
                break (t0, reader);
            }
            let mut buf = String::new();
            let _ = reader.by_ref().take(2000).read_to_string(&mut buf);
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
            if let Some(piece) = v["choices"][0]["delta"]["content"].as_str() {
                let piece = if ans.text.is_empty() { piece.trim_start() } else { piece };
                if piece.is_empty() {
                    continue;
                }
                if ans.first_token_ms.is_none() {
                    ans.first_token_ms = Some(t0.elapsed().as_secs_f64() * 1000.0);
                }
                ans.text.push_str(piece);
                on_text(piece);
            }
        }
        ans.total_ms = t0.elapsed().as_secs_f64() * 1000.0;
        ans.text = ans.text.trim_end().to_string();
        if ans.text.is_empty() {
            return Err("model returned no text (try a higher max_tokens or another model)".into());
        }
        Ok(ans)
    }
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
    model: Option<String>,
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
            "--base-url" => o.base = Some(val(&mut i, a)),
            "--out" | "-o" => o.out = Some(val(&mut i, a)),
            "--delay" => o.delay_ms = val(&mut i, a).parse().unwrap_or_else(|_| die("--delay needs milliseconds")),
            "--no-context" => o.no_context = true,
            "--json" => o.json = true,
            "--dry-run" => o.dry_run = true,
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
    let model = o.model.clone().or_else(|| std::env::var("SLOP_MODEL").ok()).unwrap_or_else(|| DEFAULT_MODEL.into());
    Llm::new(base, model)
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
    eprintln!("[slop] domains: {}  target: {}  mode: {}  (engine {:.2} ms)", domains_str(&req["domains"]), req["target"].as_str().unwrap_or("?"), req["mode"].as_str().unwrap_or("?"), build_ms);
    if o.dry_run {
        println!("{}", serde_json::to_string_pretty(&req).unwrap());
        return;
    }

    let client = llm(&o);
    let mut stdout = std::io::stdout();
    let streaming = !o.json;
    let ans = client
        .stream(&req, |piece| {
            if streaming {
                let _ = stdout.write_all(piece.as_bytes());
                let _ = stdout.flush();
            }
        })
        .unwrap_or_else(|e| die(&e));
    let t = terms(&text, &ans.text, &req["domains"]);
    if o.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&json!({
                "prompt": ans.text, "domains": req["domains"], "target": req["target"], "mode": req["mode"],
                "terms_added": t, "engine_ms": build_ms, "first_token_ms": ans.first_token_ms, "total_ms": ans.total_ms,
                "usage": ans.usage,
            }))
            .unwrap()
        );
    } else {
        println!();
    }
    eprintln!("[slop] first token {:.0} ms, total {:.0} ms  {}", ans.first_token_ms.unwrap_or(0.0), ans.total_ms, usage_str(&ans.usage));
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

fn run_eval(o: Opts) {
    let path = o.rest.first().unwrap_or_else(|| die("usage: slop eval <cases.jsonl> [--out results.md]"));
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| die(&format!("{path}: {e}")));
    let cases: Vec<Value> = text
        .lines()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty() && !l.trim_start().starts_with("//"))
        .map(|(n, l)| serde_json::from_str(l).unwrap_or_else(|e| die(&format!("{path}:{}: {e}", n + 1))))
        .collect();
    let client = llm(&o);
    let mut rows = Vec::new();
    let mut sections = Vec::new();
    let (mut firsts, mut totals, mut engines) = (Vec::new(), Vec::new(), Vec::new());
    let mut failures = 0;

    for (i, c) in cases.iter().enumerate() {
        let n = i + 1;
        if i > 0 && o.delay_ms > 0 {
            std::thread::sleep(Duration::from_millis(o.delay_ms));
        }
        let said = c["said"].as_str().unwrap_or("");
        let note = c["note"].as_str().unwrap_or("");
        let app = c["app"].as_str().unwrap_or("");
        let mut ctx = json!({});
        if !app.is_empty() {
            apply_app(&mut ctx, app);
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
        let mode = c["mode"].as_str().or(o.mode.as_deref()).unwrap_or("sharpen");
        let input = json!({"transcript": said, "context": ctx, "mode": mode});
        let (req, build_ms) = build(&input);
        engines.push(build_ms);
        let domains = domains_str(&req["domains"]);
        let target = req["target"].as_str().unwrap_or("?").to_string();
        eprint!("[{n}/{}] {note} -> {domains} / {target} ... ", cases.len());
        let _ = std::io::stderr().flush();
        let (body, ft, tot) = match client.stream(&req, |_| {}) {
            Ok(a) => {
                let ft = a.first_token_ms.unwrap_or(0.0);
                eprintln!("{:.0} ms / {:.0} ms", ft, a.total_ms);
                firsts.push(ft);
                totals.push(a.total_ms);
                let t = terms(said, &a.text, &req["domains"]);
                let flash = if t.is_empty() { "(none)".to_string() } else { t.iter().map(|x| format!("+ {x}")).collect::<Vec<_>>().join(", ") };
                (
                    format!(
                        "**Translated prompt** ({} chars):\n\n```text\n{}\n```\n\n**Terms flash:** {}\n\n**Timings:** engine {:.2} ms, first token {:.0} ms, total {:.0} ms. {}",
                        a.text.chars().count(),
                        a.text.replace("```", "'''"),
                        flash,
                        build_ms,
                        ft,
                        a.total_ms,
                        usage_str(&a.usage)
                    ),
                    format!("{ft:.0}"),
                    format!("{:.0}", a.total_ms),
                )
            }
            Err(e) => {
                failures += 1;
                eprintln!("FAILED: {e}");
                (format!("**FAILED:** {e}"), "-".into(), "-".into())
            }
        };
        rows.push(format!("| {n} | {} | {} | {} | {} | {} | {} |", note.replace('|', "/"), if app.is_empty() { "-" } else { app }, domains, target, ft, tot));
        sections.push(format!(
            "## {n}. {note}\n\n**Said** (app: {}, mode: {mode}):\n\n> {}\n\n**Picked:** domains `{domains}`, target `{target}`\n\n{body}\n",
            if app.is_empty() { "none" } else { app },
            said.replace('\n', "\n> ")
        ));
    }

    let model = &client.model;
    let host = client.base.split("://").nth(1).unwrap_or(&client.base).split('/').next().unwrap_or("");
    let mut md = format!(
        "# slop eval: {}\n\n{} cases, {} failed. Model `{model}` at `{host}`, reasoning low, streaming. Run {} (UTC).\n\n\
         Median first token **{:.0} ms**, median total **{:.0} ms**, median engine {:.2} ms. \
         Timings are wall clock from this machine, one connection reused across cases (case 1 includes the TLS handshake).\n\n\
         | # | note | app | domains | target | first token ms | total ms |\n|---|---|---|---|---|---|---|\n",
        Path::new(path).file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default(),
        cases.len(),
        failures,
        today_utc(),
        median(&mut firsts),
        median(&mut totals),
        median(&mut engines)
    );
    md.push_str(&rows.join("\n"));
    md.push_str("\n\n");
    md.push_str(&sections.join("\n"));
    match &o.out {
        Some(out) => {
            std::fs::write(out, md).unwrap_or_else(|e| die(&format!("{out}: {e}")));
            eprintln!("[slop] wrote {out}");
        }
        None => print!("{md}"),
    }
    if failures > 0 {
        std::process::exit(1);
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(|a| a == "eval").unwrap_or(false) {
        run_eval(parse_args(&args[1..]));
    } else {
        run_translate(parse_args(&args));
    }
}
