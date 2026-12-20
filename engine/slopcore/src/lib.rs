//! slopcore: the slopTranslate brain. Pure, synchronous, no network.
//!
//! JSON in, JSON out. See `include/slopcore.h` for the C ABI.

pub mod guard;
pub mod intent;
pub mod pack;
pub mod router;
pub mod score;

mod ffi;
pub use ffi::{slop_build_request, slop_check, slop_free, slop_score, slop_terms_added};
pub use intent::{AntiSlop, Recent, ReqKind};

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
            Mode::Sharpen => "Mode: sharpen (default). Use the vocabulary as a menu where it fits this subject, follow the kind's shape, keep it as short as the request allows, and add no scope.",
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
    /// Optional: force the request kind (fix | create | question | message | agent).
    #[serde(default)]
    pub kind: Option<String>,
    /// Last 2-3 requests in the same app within ~10 min, newest first or with `age_s`.
    #[serde(default)]
    pub recent: Vec<Recent>,
    /// Tier (b) anti-slop line for new creative builds with the look left open. Default true.
    #[serde(default)]
    pub anti_slop_open_builds: Option<bool>,
}

/// Per-request switches that shape the end of the system prompt.
#[derive(Debug, Clone)]
pub struct PromptOpts {
    pub kind: ReqKind,
    pub kind_confident: bool,
    pub precision: bool,
    pub anti_slop: AntiSlop,
    /// Example words the user hedged ("like morph or something").
    pub hedged: Vec<String>,
}

impl Default for PromptOpts {
    fn default() -> Self {
        PromptOpts { kind: ReqKind::Create, kind_confident: false, precision: false, anti_slop: AntiSlop::None, hedged: vec![] }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct BuildOutput {
    pub system: String,
    pub user: String,
    pub domains: Vec<String>,
    pub target: String,
    pub mode: Mode,
    pub max_tokens: u32,
    /// Detected request kind (the model may overrule it).
    pub kind: ReqKind,
    /// The user asked for values: dictionary numbers were injected.
    pub precision: bool,
    pub anti_slop: AntiSlop,
    /// The transcript reads as a follow-up to `recent[..]`: domains stuck, previous request included.
    pub follow_up: bool,
    /// Example words the user hedged ("like morph or something" -> ["morph"]).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub hedged: Vec<String>,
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

static CACHE: Mutex<Option<(Option<PathBuf>, pack::DirSig, Arc<PackSet>)>> = Mutex::new(None);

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
pub fn system_prompt(ps: &PackSet, target: &str, domains: &[String], mode: Mode, o: &PromptOpts, subject: &str) -> String {
    let mut s = String::with_capacity(12_000);
    if let Some(core) = ps.core() {
        s.push_str(core.body.trim());
        s.push_str("\n\n");
    }
    s.push_str("The user message holds an optional <context> block, an optional <previous> block (the request just before this one, for follow-ups) and the <transcript> of what the user said. Rewrite the transcript; use the rest only to make it specific.\n\n");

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
        if !p.dict.is_empty() {
            s.push_str(if o.precision {
                "## Vocabulary (vague -> expert words; a menu, pick only what fits; the user asked for values, so starting values are fine)\n"
            } else {
                "## Vocabulary (vague -> expert words; a menu, pick only what fits)\n"
            });
            for r in injected_rows(p, subject, o.precision) {
                s.push_str(&r);
                s.push('\n');
            }
            s.push('\n');
        }
        if let Some(x) = p.section("prompt skeleton") {
            s.push_str("## Shape\n");
            s.push_str(x);
            s.push_str("\n\n");
        }
        if o.anti_slop != AntiSlop::None {
            if let Some(x) = p.section("anti-slop") {
                s.push_str("## Default patterns to avoid (name only the few that fit)\n");
                s.push_str(x);
                s.push_str("\n\n");
            }
        }
        if !p.examples.is_empty() {
            s.push_str("## Examples (voice reference only: never copy their content or wording)\n");
            for e in p.examples.iter().take(2) {
                s.push_str(e);
                s.push_str("\n\n");
            }
        }
    }
    // Volatile switches last, so everything above stays byte-identical for prompt caching.
    s.push_str("# This request\n");
    if mode != Mode::Literal {
        s.push_str(&format!(
            "Kind: {}{}. {}\n",
            o.kind.as_str(),
            if o.kind_confident { " (detected; if the transcript is clearly another kind, use that kind's shape)" } else { " (a guess; judge the kind yourself)" },
            match o.kind {
                ReqKind::Fix => "Be precise: the symptom or goal, what to leave alone, one check. Ask for the root cause only when something is broken; a feel tweak gets the feel wanted and the fitting options instead.",
                ReqKind::Create => "A brief of one to four sentences. Name what stays only when the thing already exists.",
                ReqKind::Question => "Keep it a question that asks for an explanation. No fixes, refactors or edits.",
                ReqKind::Message => "Output the message itself, cleaned up and ready to send.",
                ReqKind::Agent => "Directions for how the agent works. Invent no tasks.",
            }
        ));
        if !o.hedged.is_empty() {
            s.push_str(&format!(
                "Hedged: the user said {} as an example of what they mean, not as a requirement. Work out the want behind it and name the options that fit this subject. Keep a product name as a reference, but don't make a technique the default.\n",
                o.hedged.iter().map(|h| format!("\"{h}\"")).collect::<Vec<_>>().join(" and ")
            ));
        }
        s.push_str(match o.anti_slop {
            AntiSlop::Explicit => "Anti-slop: the user asked for it not to look generic or AI-made. In one sentence, name 2-4 specific default patterns from the domain's avoid list that fit this request.\n",
            AntiSlop::OpenBuild => "Anti-slop: a new build with the look left open. Add one short sentence naming 2-3 defaults to avoid, from the domain's avoid list.\n",
            AntiSlop::None => "Anti-slop: none for this request. Don't add a list of things to avoid.\n",
        });
        if o.precision {
            s.push_str("Values: the user asked for numbers, so concrete starting values are welcome.\n");
        }
    }
    s.push_str(mode.instruction());
    s.push('\n');
    s
}

const STOP_EDGE: &[&str] = &["at", "to", "of", "under", "over", "around", "about", "by", "from", "with", "per", "max", "min", "start", "~", "e.g.", "eg", "x", "and", "or", "plus", "at least", "up"];
const UNIT_WORDS: &[&str] = &["ms", "px", "s", "%", "x", "deg", "frames", "frame", "fps", "bpm", "sec", "seconds", "em", "rem", "pt"];

/// One dictionary item without numbers (unless precise) and without implementation-level names.
fn clean_item(item: &str, precise: bool) -> Option<String> {
    // parentheticals: drop the ones with digits (unless precise) or code; keep plain-word notes
    let mut out = String::new();
    let mut depth = 0;
    let mut buf = String::new();
    for c in item.chars() {
        match c {
            '(' => {
                if depth == 0 {
                    buf.clear();
                }
                depth += 1;
                buf.push(c);
            }
            ')' if depth > 0 => {
                depth -= 1;
                buf.push(c);
                if depth == 0 {
                    let has_num = buf.chars().any(|c| c.is_ascii_digit());
                    if (precise || !has_num) && guard::impl_tokens(&buf).is_empty() {
                        out.push_str(&buf);
                    }
                    buf.clear();
                }
            }
            _ if depth > 0 => buf.push(c),
            _ => out.push(c),
        }
    }
    if !guard::impl_tokens(&out).is_empty() {
        return None;
    }
    let had_num = out.chars().any(|c| c.is_ascii_digit());
    let mut words: Vec<&str> = out.split_whitespace().collect();
    if !precise && had_num {
        let mut kept: Vec<&str> = Vec::new();
        let mut prev_num = false;
        for w in words {
            let bare = w.trim_matches(|c: char| matches!(c, ',' | ';' | '.' | '~'));
            if bare.chars().any(|c| c.is_ascii_digit()) {
                prev_num = true;
                continue;
            }
            if prev_num && UNIT_WORDS.contains(&bare.to_lowercase().as_str()) {
                continue;
            }
            prev_num = false;
            kept.push(w);
        }
        words = kept;
        while words.first().map(|w| STOP_EDGE.contains(&w.to_lowercase().as_str())).unwrap_or(false) {
            words.remove(0);
        }
        while words.last().map(|w| STOP_EDGE.contains(&w.to_lowercase().trim_end_matches(',')).then_some(()).is_some()).unwrap_or(false) {
            words.pop();
        }
    }
    let r = words.join(" ").trim().trim_matches(|c: char| matches!(c, ',' | ';' | ':' | '-' | ' ')).to_string();
    let alnum = r.chars().filter(|c| c.is_alphanumeric()).count();
    if alnum < 3 || (had_num && !precise && r.split_whitespace().count() < 2 && alnum < 6) {
        return None;
    }
    Some(r)
}

/// Which rows of a pack's dictionary apply to this subject (lowercased transcript + context text).
pub fn applicable_rows<'a>(p: &'a pack::Pack, subject: &str) -> Vec<&'a pack::DictEntry> {
    let matches = |e: &pack::DictEntry| e.subjects.iter().any(|k| k != "default" && router::contains_word(subject, k));
    let shares_want = |a: &pack::DictEntry, b: &pack::DictEntry| a.vague.iter().any(|v| b.vague.contains(v));
    p.dict
        .iter()
        .filter(|e| {
            if e.subjects.is_empty() {
                return true;
            }
            if matches(e) {
                return true;
            }
            e.subjects.iter().any(|k| k == "default") && !p.dict.iter().any(|o| !std::ptr::eq(o, *e) && !o.subjects.is_empty() && shares_want(o, e) && matches(o))
        })
        .collect()
}

/// The dictionary as injected for this subject: subject-matched rows, numbers and code names stripped.
pub fn injected_rows(p: &pack::Pack, subject: &str, precise: bool) -> Vec<String> {
    applicable_rows(p, subject).into_iter().filter_map(|e| render_row(e, precise)).collect()
}

/// Lowercased text the subject keywords are matched against: transcript, window, URL, stack, root, selection head.
pub fn subject_text(transcript: &str, ctx: &Context) -> String {
    let mut s = transcript.to_lowercase();
    for x in [&ctx.window_title, &ctx.url] {
        if let Some(v) = nonempty(x) {
            s.push('\n');
            s.push_str(&v.to_lowercase());
        }
    }
    if let Some(p) = &ctx.project {
        if let Some(r) = nonempty(&p.root) {
            s.push('\n');
            s.push_str(&r.to_lowercase().replace(['/', '-', '_'], " "));
        }
        for h in p.stack_hints.iter().flatten() {
            s.push('\n');
            s.push_str(&h.to_lowercase());
        }
    }
    if let Some(sel) = nonempty(&ctx.selected_text) {
        s.push('\n');
        s.push_str(&truncate_chars(sel, 500).0.to_lowercase());
    }
    s
}

/// A dictionary row as injected: `- "vague" / "vague" -> term, term`.
pub fn render_row(e: &pack::DictEntry, precise: bool) -> Option<String> {
    let rhs = e.line.split_once("->").or_else(|| e.line.split_once('\u{2192}')).map(|(_, r)| r).unwrap_or("");
    let lhs = e.line.split_once("->").or_else(|| e.line.split_once('\u{2192}')).map(|(l, _)| l.trim()).unwrap_or("");
    let lhs = match lhs.rfind('[') {
        Some(i) if lhs.ends_with(']') => lhs[..i].trim_end(),
        _ => lhs,
    };
    let items: Vec<String> = pack::split_top_pub(rhs, ',').iter().filter_map(|i| clean_item(i.trim(), precise)).collect();
    if items.is_empty() {
        return None;
    }
    Some(format!("- {lhs} -> {}", items.join(", ")))
}

/// Volatile part: context block + transcript.
pub fn user_message(transcript: &str, ctx: &Context, previous: Option<&Recent>) -> String {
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
    if let Some(p) = previous {
        u.push_str("<previous>\nPrevious request: ");
        u.push_str(truncate_chars(p.said.trim(), 600).0.as_str());
        if !p.output.trim().is_empty() {
            u.push_str("\nPrevious prompt: ");
            u.push_str(truncate_chars(p.output.trim(), 1200).0.as_str());
        }
        u.push_str("\n</previous>\n\n");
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
    let mut domains = router::pick_domains(&scores);
    let top = scores.first().map(|x| x.1).unwrap_or(0.0);
    let previous = intent::follow_up(transcript, &input.recent, top);
    if let Some(p) = previous {
        // Sticky domains: a follow-up keeps the previous domains; a strong new domain of its own leads.
        let prev: Vec<String> = p.domains.iter().filter(|d| d.as_str() != "general" && ps.get(d).is_some()).cloned().collect();
        if !prev.is_empty() {
            let mut d: Vec<String> = if top >= router::TOP_THRESHOLD { domains.iter().filter(|x| x.as_str() != "general").take(1).cloned().collect() } else { vec![] };
            for x in prev {
                if d.len() < 2 && !d.contains(&x) {
                    d.push(x);
                }
            }
            domains = d;
        }
    }
    let target = match input.target.as_deref().map(str::trim).filter(|t| !t.is_empty()) {
        Some(t) if ps.get(t).map(|p| p.kind == Kind::Target).unwrap_or(false) => t.to_string(),
        Some(t) => return Err(format!("unknown target '{t}'")),
        None => router::pick_target(ps, &ctx, &domains),
    };
    let (mut kind, mut confident) = intent::detect_kind(transcript, &ctx, &domains, &target);
    if let Some(p) = previous {
        if !confident {
            if let Some(k) = p.kind.as_deref().and_then(ReqKind::parse) {
                kind = k;
                confident = true;
            }
        }
    }
    if let Some(k) = input.kind.as_deref().filter(|k| !k.trim().is_empty()) {
        kind = ReqKind::parse(k).ok_or_else(|| format!("unknown kind '{k}' (fix|create|question|message|agent)"))?;
        confident = true;
    }
    let precision = intent::wants_precision(transcript);
    let anti_slop = intent::anti_slop_tier(transcript, kind, input.anti_slop_open_builds.unwrap_or(true));
    let opts = PromptOpts { kind, kind_confident: confident, precision, anti_slop, hedged: intent::hedged_words(transcript) };
    Ok(BuildOutput {
        system: system_prompt(ps, &target, &domains, mode, &opts, &{
            let mut subj = subject_text(transcript, &ctx);
            if let Some(p) = previous {
                subj.push('\n');
                subj.push_str(&p.said.to_lowercase());
            }
            subj
        }),
        user: user_message(transcript, &ctx, previous),
        domains,
        target,
        mode,
        max_tokens: mode.max_tokens(),
        kind,
        precision,
        anti_slop,
        follow_up: previous.is_some(),
        hedged: opts.hedged.clone(),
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
                if tl.chars().filter(|c| c.is_alphanumeric()).count() < 3 || !guard::impl_tokens(term).is_empty() {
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

pub fn score_json(input: &str) -> String {
    score::score_json(input)
}

pub fn check_json(input: &str) -> String {
    guard::check_json(input)
}

pub fn terms_added_json(input: &str) -> String {
    match serde_json::from_str::<TermsInput>(input) {
        Err(e) => err_json(&format!("bad input json: {e}")),
        Ok(i) => serde_json::json!({ "terms": terms_added(&i) }).to_string(),
    }
}

#[cfg(test)]
mod tests;
