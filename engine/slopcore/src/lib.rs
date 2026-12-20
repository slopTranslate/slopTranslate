//! slopcore: the slopTranslate brain. Pure, synchronous, no network.
//!
//! JSON in, JSON out. See `include/slopcore.h` for the C ABI.

pub mod pack;
pub mod router;

mod ffi;
pub use ffi::{slop_build_request, slop_free, slop_terms_added};

use pack::{Kind, PackSet};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

pub const SELECTED_TEXT_MAX: usize = 2000;

#[derive(Debug, Clone, Default, Deserialize)]
pub struct Project {
    pub root: Option<String>,
    pub stack_hints: Option<Vec<String>>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct Context {
    pub app_name: Option<String>,
    pub bundle_id: Option<String>,
    pub window_title: Option<String>,
    pub url: Option<String>,
    pub selected_text: Option<String>,
    pub project: Option<Project>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Literal,
    #[default]
    Sharpen,
    Expand,
}

impl Mode {
    pub fn parse(s: &str) -> Option<Mode> {
        match s.trim().to_ascii_lowercase().as_str() {
            "literal" => Some(Mode::Literal),
            "sharpen" | "" => Some(Mode::Sharpen),
            "expand" => Some(Mode::Expand),
            _ => None,
        }
    }
    fn instruction(self) -> &'static str {
        match self {
            Mode::Literal => "Mode: literal. Clean up only: fix grammar and punctuation, remove filler words, false starts and repeats, keep only the final version of self-corrections. Keep the user's own words, order and structure. Do not add expert terms, headings, bullets, requirements or an assumption line. Output the cleaned request.",
            Mode::Sharpen => "Mode: sharpen (default). Translate vague words into the precise expert terms from the vibe dictionaries where they clearly fit what the user described, and shape the result with the target's skeleton. Keep it as short as the request allows. Never add features or scope.",
            Mode::Expand => "Mode: expand. Everything in sharpen, plus: spell out acceptance criteria, the relevant edge cases and how to verify the result, all strictly inside the scope the user stated. Still no new features. Mark anything you inferred in the assumption line.",
        }
    }
    fn max_tokens(self) -> u32 {
        // Includes headroom for the model's (low) reasoning tokens.
        match self {
            Mode::Literal => 600,
            Mode::Sharpen => 1200,
            Mode::Expand => 2000,
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct BuildInput {
    pub transcript: String,
    #[serde(default)]
    pub mode: Option<String>,
    #[serde(default)]
    pub context: Option<Context>,
    /// Optional: force a target pack id instead of routing by app.
    #[serde(default)]
    pub target: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct BuildOutput {
    pub system: String,
    pub user: String,
    pub domains: Vec<String>,
    pub target: String,
    pub mode: Mode,
    pub max_tokens: u32,
    /// Domain scores, for debugging and evals.
    pub scores: Vec<(String, f32)>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TermsInput {
    pub said: String,
    pub output: String,
    #[serde(default)]
    pub domains: Vec<String>,
}

// ---------- pack set cache (built-ins + ~/.config/sloptranslate/packs overrides) ----------

/// Override directory: `$SLOPTRANSLATE_PACKS_DIR`, else `~/.config/sloptranslate/packs`.
pub fn override_dir() -> Option<PathBuf> {
    if let Ok(d) = std::env::var("SLOPTRANSLATE_PACKS_DIR") {
        return if d.is_empty() { None } else { Some(PathBuf::from(d)) };
    }
    std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config/sloptranslate/packs"))
}

type CachedPacks = (Option<PathBuf>, pack::DirSig, Arc<PackSet>);
static CACHE: Mutex<Option<CachedPacks>> = Mutex::new(None);

/// The active pack set. Re-parsed only when the override directory's files change (path, mtime, size).
pub fn packs() -> Arc<PackSet> {
    let dir = override_dir();
    let sig = dir.as_deref().map(pack::scan_dir).unwrap_or_default();
    let mut guard = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((d, s, ps)) = guard.as_ref() {
        if *d == dir && *s == sig {
            return ps.clone();
        }
    }
    let ps = Arc::new(if sig.is_empty() { PackSet::embedded() } else { PackSet::load(dir.as_deref()) });
    *guard = Some((dir, sig, ps.clone()));
    ps
}

// ---------- prompt assembly ----------

fn nonempty(s: &Option<String>) -> Option<&str> {
    s.as_deref().map(str::trim).filter(|s| !s.is_empty())
}

fn truncate_chars(s: &str, max: usize) -> (String, bool) {
    match s.char_indices().nth(max) {
        Some((i, _)) => (s[..i].to_string(), true),
        None => (s.to_string(), false),
    }
}

/// Stable system prompt: depends only on (pack contents, target, domain set, mode).
pub fn system_prompt(ps: &PackSet, target: &str, domains: &[String], mode: Mode) -> String {
    let mut s = String::with_capacity(12_000);
    if let Some(core) = ps.core() {
        s.push_str(core.body.trim());
        s.push_str("\n\n");
    }
    s.push_str("The user message holds an optional <context> block and the <transcript> of what the user said. Rewrite the transcript; use the context only to make it specific.\n\n");

    if let Some(t) = ps.get(target) {
        s.push_str(&format!("# Target: {}\n\n", t.name));
        if let Some(sk) = t.section("prompt skeleton") {
            s.push_str("## Output skeleton\n");
            s.push_str(sk);
            s.push_str("\n\n");
        }
        if let Some(a) = t.section("anti-slop") {
            s.push_str("## Avoid\n");
            s.push_str(a);
            s.push_str("\n\n");
        }
    }

    // Sorted by id so the same domain set always yields the same bytes (provider prompt caching).
    let mut ds: Vec<&String> = domains.iter().collect();
    ds.sort();
    ds.dedup();
    for d in ds {
        let Some(p) = ps.get(d).filter(|p| p.kind == Kind::Domain) else { continue };
        s.push_str(&format!("# Domain: {}\n\n", p.name));
        if let Some(x) = p.section("vibe dictionary") {
            s.push_str("## Vibe dictionary (vague -> precise)\n");
            s.push_str(x);
            s.push_str("\n\n");
        }
        if let Some(x) = p.section("prompt skeleton") {
            s.push_str("## A strong prompt here covers\n");
            s.push_str(x);
            s.push_str("\n\n");
        }
        if let Some(x) = p.section("anti-slop") {
            s.push_str("## Anti-slop\n");
            s.push_str(x);
            s.push_str("\n\n");
        }
        if !p.examples.is_empty() {
            s.push_str("## Examples (style reference only: never copy their content, numbers or wording)\n");
            for e in p.examples.iter().take(2) {
                s.push_str(e);
                s.push_str("\n\n");
            }
        }
    }
    s.push_str("# ");
    s.push_str(mode.instruction());
    s.push('\n');
    s
}

/// Volatile part: context block + transcript.
pub fn user_message(transcript: &str, ctx: &Context) -> String {
    let mut lines: Vec<String> = Vec::new();
    // App name only: the bundle id already chose the target and models tend to echo it.
    if let Some(a) = nonempty(&ctx.app_name) {
        lines.push(format!("App: {a} (only decides the format; never mention it)"));
    }
    if let Some(w) = nonempty(&ctx.window_title) {
        lines.push(format!("Window: {}", truncate_chars(w, 200).0));
    }
    if let Some(u) = nonempty(&ctx.url) {
        lines.push(format!("URL: {}", truncate_chars(u, 300).0));
    }
    if let Some(p) = &ctx.project {
        if let Some(r) = nonempty(&p.root) {
            lines.push(format!("Project: {r}"));
        }
        if let Some(h) = &p.stack_hints {
            let h: Vec<&str> = h.iter().map(|x| x.trim()).filter(|x| !x.is_empty()).collect();
            if !h.is_empty() {
                lines.push(format!("Stack: {}", h.join(", ")));
            }
        }
    }
    if let Some(sel) = nonempty(&ctx.selected_text) {
        let (t, cut) = truncate_chars(sel, SELECTED_TEXT_MAX);
        lines.push(format!("Selected text{}:\n\"\"\"\n{}\n\"\"\"", if cut { " (truncated)" } else { "" }, t));
    }
    let mut u = String::new();
    if !lines.is_empty() {
        u.push_str("<context>\n");
        u.push_str(&lines.join("\n"));
        u.push_str("\n</context>\n\n");
    }
    u.push_str("<transcript>\n");
    u.push_str(transcript.trim());
    u.push_str("\n</transcript>");
    u
}

pub fn build_request_with(ps: &PackSet, input: &BuildInput) -> Result<BuildOutput, String> {
    let transcript = input.transcript.trim();
    if transcript.is_empty() {
        return Err("empty transcript".into());
    }
    let mode = match input.mode.as_deref() {
        None => Mode::Sharpen,
        Some(m) => Mode::parse(m).ok_or_else(|| format!("unknown mode '{m}' (literal|sharpen|expand)"))?,
    };
    let ctx = input.context.clone().unwrap_or_default();
    let scores = router::score_domains(ps, transcript, &ctx);
    let domains = router::pick_domains(&scores);
    let target = match input.target.as_deref().map(str::trim).filter(|t| !t.is_empty()) {
        Some(t) if ps.get(t).map(|p| p.kind == Kind::Target).unwrap_or(false) => t.to_string(),
        Some(t) => return Err(format!("unknown target '{t}'")),
        None => router::pick_target(ps, &ctx, &domains),
    };
    Ok(BuildOutput {
        system: system_prompt(ps, &target, &domains, mode),
        user: user_message(transcript, &ctx),
        domains,
        target,
        mode,
        max_tokens: mode.max_tokens(),
        scores: scores.into_iter().filter(|(_, s)| *s > 0.0).take(4).map(|(i, s)| (i, (s * 100.0).round() / 100.0)).collect(),
        warnings: ps.warnings.clone(),
    })
}

pub fn build_request(input: &BuildInput) -> Result<BuildOutput, String> {
    build_request_with(&packs(), input)
}

// ---------- terms added (the "+ coyote time" flash) ----------

pub fn terms_added_with(ps: &PackSet, input: &TermsInput) -> Vec<String> {
    let said = input.said.to_lowercase();
    let out = input.output.to_lowercase();
    // Only the packs that were routed: for "general" there is nothing to teach.
    let packs: Vec<&pack::Pack> = input.domains.iter().filter_map(|d| ps.get(d)).filter(|p| p.kind == Kind::Domain).collect();
    // (relevant: the entry's vague phrase was said, words, chars, display)
    let mut cands: Vec<(bool, usize, usize, String)> = Vec::new();
    for p in packs {
        for e in &p.dict {
            let relevant = e.vague.iter().any(|v| router::contains_word(&said, v));
            for term in &e.terms {
                let tl = term.to_lowercase();
                if tl.chars().filter(|c| c.is_alphanumeric()).count() < 3 {
                    continue;
                }
                if router::contains_word(&out, &tl) && !router::contains_word(&said, &tl) {
                    cands.push((relevant, tl.split_whitespace().count(), tl.chars().count(), term.clone()));
                }
            }
        }
    }
    cands.sort_by(|a, b| b.0.cmp(&a.0).then(b.1.cmp(&a.1)).then(b.2.cmp(&a.2)).then(a.3.cmp(&b.3)));
    let mut picked: Vec<String> = Vec::new();
    for (_, _, _, t) in cands {
        let tl = t.to_lowercase();
        // skip duplicates and terms contained in (or containing) one already picked
        if picked.iter().any(|p| {
            let pl = p.to_lowercase();
            router::contains_word(&pl, &tl) || router::contains_word(&tl, &pl)
        }) {
            continue;
        }
        picked.push(t);
        if picked.len() == 4 {
            break;
        }
    }
    picked
}

pub fn terms_added(input: &TermsInput) -> Vec<String> {
    terms_added_with(&packs(), input)
}

// ---------- JSON entry points (used by the FFI and the CLI) ----------

fn err_json(msg: &str) -> String {
    serde_json::json!({ "error": msg }).to_string()
}

pub fn build_request_json(input: &str) -> String {
    match serde_json::from_str::<BuildInput>(input) {
        Err(e) => err_json(&format!("bad input json: {e}")),
        Ok(i) => match build_request(&i) {
            Ok(o) => serde_json::to_string(&o).unwrap_or_else(|e| err_json(&e.to_string())),
            Err(e) => err_json(&e),
        },
    }
}

pub fn terms_added_json(input: &str) -> String {
    match serde_json::from_str::<TermsInput>(input) {
        Err(e) => err_json(&format!("bad input json: {e}")),
        Ok(i) => serde_json::json!({ "terms": terms_added(&i) }).to_string(),
    }
}

#[cfg(test)]
mod tests;
