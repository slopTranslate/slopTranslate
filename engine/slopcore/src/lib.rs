//! slopcore: the slopTranslate brain. Pure, synchronous, no network.
//!
//! JSON in, JSON out. See `include/slopcore.h` for the C ABI.

pub mod gate;
pub mod guard;
pub mod intent;
pub mod learn;
pub mod pack;
pub mod refs;
pub mod router;
pub mod score;
pub mod tidy;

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
    /// Their dictionary: words speech-to-text got wrong that they fixed, and terms they spell their way.
    /// Only the entries that matter for the transcript reach the model (`learn::relevant`).
    #[serde(default)]
    pub dictionary: Vec<learn::DictFix>,
    /// Stretches the speech engine wasn't sure of, with what else it heard (from its alternatives).
    #[serde(default)]
    pub unsure: Vec<learn::Unsure>,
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
}

/// What goes on top of the user's cleaned words. Decided locally: no extra model call.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Plus {
    /// Their words, cleaned. Unslop, and every press that is talk rather than a request.
    #[default]
    None,
    /// Cracked on a real request: plus at most one short expert line (a menu of the matched vocabulary) and,
    /// for coding agents on a build or fix, a short check clause.
    Line,
    /// Tryhard on a real build job: their words first, then a few plain sentences of expert options.
    Brief,
    /// Image, video, music and messages to people: the format is the point, so a full translation.
    Format,
}

impl Plus {
    pub fn as_str(self) -> &'static str {
        match self {
            Plus::None => "none",
            Plus::Line => "line",
            Plus::Brief => "brief",
            Plus::Format => "format",
        }
    }
    /// Includes headroom for the model's (low) reasoning tokens.
    fn max_tokens(self) -> u32 {
        match self {
            Plus::None => 1000,
            Plus::Line => 1200,
            Plus::Brief => 1800,
            Plus::Format => 1400,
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
    /// Optional: force the request kind (fix | tweak | redesign | build | question | message | agent; "create" = tweak).
    #[serde(default)]
    pub kind: Option<String>,
    /// Last 2-3 requests in the same app within ~10 min, newest first or with `age_s`.
    #[serde(default)]
    pub recent: Vec<Recent>,
    /// Tier (b) anti-slop line for new creative builds with the look left open. Default true.
    #[serde(default)]
    pub anti_slop_open_builds: Option<bool>,
    /// Route gate (as_said / clean / translate). Default true; false or a forced `kind` always translates.
    #[serde(default)]
    pub gate: Option<bool>,
}

/// Per-request switches that shape the end of the system prompt.
#[derive(Debug, Clone, Default)]
pub struct PromptOpts {
    pub plus: Plus,
    pub kind: ReqKind,
    /// The user asked for values: dictionary numbers stay in the rows.
    pub precision: bool,
    /// What was said (plus the previous request on a follow-up): dictionary rows are matched against it.
    pub said: String,
    /// The one check clause for a coding agent on a build or fix (from the top domain's `## Check`).
    pub check: Option<String>,
    /// Named references the user gave as the goal ("Linear", "Blade Runner"); music describes them instead.
    pub references: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct BuildOutput {
    /// Asked for an answer (explain, compare, check, improve): appended after the model's text, so it never drifts.
    pub answer: Option<String>,
    pub system: String,
    pub user: String,
    pub domains: Vec<String>,
    pub target: String,
    pub mode: Mode,
    /// What is added on top of the cleaned words: none | line | brief | format.
    pub plus: Plus,
    /// The check clause offered to a coding agent, if any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub check: Option<String>,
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
    /// as_said = paste `as_said` with no model call; clean = literal (grammar only); translate = as before.
    pub route: gate::Route,
    /// Why the gate picked the route ("reply", "statement", "ask: verb \"make\"").
    pub route_reason: String,
    /// The text to paste on as_said.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub as_said: Option<String>,
    /// An explicit ask was heard. False: the guard rejects outputs that turn the words into a request.
    pub asks: bool,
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
    home_dir().map(|h| h.join(".config/sloptranslate/packs"))
}

/// The home folder: `$HOME`, else `%USERPROFILE%` (Windows sets no HOME outside Git Bash).
pub fn home_dir() -> Option<PathBuf> {
    ["HOME", "USERPROFILE"]
        .iter()
        .filter_map(|k| std::env::var_os(k))
        .find(|v| !v.is_empty())
        .map(PathBuf::from)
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

/// The domain packs for a request, sorted by id so the same set always yields the same bytes (prompt caching).
fn domain_packs<'a>(ps: &'a PackSet, domains: &[String]) -> Vec<&'a pack::Pack> {
    let mut ds: Vec<&String> = domains.iter().collect();
    ds.sort();
    ds.dedup();
    ds.iter().filter_map(|d| ps.get(d)).filter(|p| p.kind == Kind::Domain).collect()
}

/// Matched vocabulary rows per routed domain: (pack name, rows). Empty when nothing said has expert words.
pub fn vocab_rows(ps: &PackSet, domains: &[String], said: &str, subject: &str, precise: bool) -> Vec<(String, Vec<String>)> {
    let said_l = said.to_lowercase();
    // "Not AI slop" / "not generic": the pack's own list of default patterns becomes one more menu row.
    let slop = intent::explicit_anti_slop(&said_l);
    domain_packs(ps, domains)
        .into_iter()
        // Coding rows name causes and fixes (batching, indexes, regressions): the agent that sees the code owns those.
        // Asks rows become a fixed "In your answer" line (see `answer_line`), not a menu the model may skip.
        .filter(|p| p.id != "coding" && p.id != "asks")
        .filter_map(|p| {
            let mut r = matched_rows(p, subject, &said_l, precise);
            if slop {
                if let Some(a) = p.section("anti-slop") {
                    let items: Vec<&str> = a.lines().map(|l| l.trim().trim_start_matches("- ").trim()).filter(|l| !l.is_empty()).take(5).collect();
                    if !items.is_empty() {
                        r.push(format!("- \"AI slop\" / \"generic\" -> the defaults to avoid (say them as things to avoid): {}", items.join("; ")));
                    }
                }
            }
            (!r.is_empty()).then(|| (p.name.clone(), r))
        })
        .collect()
}

fn push_rows(s: &mut String, rows: &[(String, Vec<String>)]) {
    for (name, rs) in rows {
        s.push_str(&format!("{name} (what they said -> expert words):\n"));
        for r in rs {
            s.push_str(r);
            s.push('\n');
        }
    }
}

/// The system prompt. Static part first (the base prompt and target), the volatile part last.
pub fn system_prompt(ps: &PackSet, target: &str, domains: &[String], _mode: Mode, o: &PromptOpts, subject: &str) -> String {
    let core = ps.core();
    let sec = |n: &str| core.and_then(|c| c.section(n)).unwrap_or("").trim().to_string();
    let rows = if o.plus == Plus::None { vec![] } else { vocab_rows(ps, domains, &o.said, subject, o.precision) };
    let mut s = String::with_capacity(4000);
    if o.plus != Plus::Format {
        s.push_str(&sec("clean"));
        s.push_str("\n\n");
        match o.plus {
            Plus::Line => {
                if !rows.is_empty() {
                    s.push_str("# Plus one line\nTheir vague words have expert equivalents. After their cleaned words, add one full sentence that offers the options below that fit this subject as choices, starting with what the options are for, for example: \"Jump-feel options that fit: a faster fall than rise, variable jump height.\" Things to avoid start with Avoid: \"Avoid the usual AI defaults: purple gradients, glow blobs, identical rounded cards.\" Offer only options that agree with what they said: nothing they ruled out or want kept. Name the what, never the how: no code, file names, numbers, lists or bare noun fragments. If none fit, add nothing.\n");
                    push_rows(&mut s, &rows);
                }
                if let Some(c) = &o.check {
                    s.push_str(&format!("# Check\nEnd with this check, in a few of their words, inside the last sentence or as a short one: {c}\n"));
                }
            }
            Plus::Brief => {
                s.push_str("# Plus a short brief\nThis is a bigger build job. After their cleaned words, add two to four short plain sentences: the expert options below that fit, offered as a menu, and what done looks like in their terms. Name what, never how: no code, file names, numbers, headings, lists or checklists, and nothing they didn't ask for.\n");
                push_rows(&mut s, &rows);
                if let Some(c) = &o.check {
                    s.push_str(&format!("End with this check: {c}\n"));
                }
            }
            _ => {}
        }
        return s;
    }
    // Format: the text itself is the deliverable (image, video, music prompt, or a message to a person).
    s.push_str(&sec("format"));
    s.push_str("\n\n");
    if o.kind == ReqKind::Message || !matches!(target, "image" | "video" | "music") {
        s.push_str(&sec("message"));
        s.push_str("\n");
        return s;
    }
    if let Some(t) = ps.get(target) {
        if let Some(sk) = t.section("prompt skeleton") {
            s.push_str(&format!("# {}\n{}\n", t.name, sk.trim()));
        }
        if let Some(a) = t.section("anti-slop") {
            s.push_str(&format!("Avoid:\n{}\n", a.trim()));
        }
    }
    for p in domain_packs(ps, domains) {
        if let Some(e) = p.examples.first() {
            s.push_str(&format!("\nExample (voice only, never copy its content):\n{}\n", e.trim()));
        }
    }
    if !rows.is_empty() {
        s.push_str("\n# Vocabulary for the words used (a menu: use only what fits)\n");
        push_rows(&mut s, &rows);
    }
    if !o.references.is_empty() {
        let names = o.references.join(" and ");
        if target == "music" {
            s.push_str(&format!("They named {names} as the sound they want. Music tools refuse artist names: describe that sound (genre, era, instruments, vocals, production) instead of writing the name.\n"));
        } else {
            s.push_str(&format!("They named {names} as the goal: keep the name and describe in a few concrete words what it means here.\n"));
        }
    }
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

/// Words that don't make a vague phrase specific ("looks cheap" is about "cheap").
const VAGUE_STOP: &[&str] = &[
    "a", "an", "the", "it", "its", "it's", "is", "are", "to", "of", "on", "in", "at", "for", "and", "or", "too", "so", "very", "like", "make",
    "look", "looks", "feel", "feels", "kind", "kinda", "more", "less", "all", "over", "into", "from", "with", "my", "this", "that", "thing",
    "things", "not", "no", "be", "get", "gets", "up", "out", "one", "just", "really", "same", "way", "something", "i", "me", "you",
    "he", "him", "she", "her", "they", "them", "we", "can't", "doesn't", "don't", "isn't", "won't", "didn't", "wasn't", "even", "sometimes",
    "work", "works", "when", "what", "there", "there's", "real", "every", "everything", "whole",
];

/// Subject nouns: they complete a phrase ("buttons all over the place") but two of them alone ("page" + "screen") are no match.
const WEAK_NOUNS: &[&str] = &["page", "screen", "button", "text", "app", "site", "card", "section", "game", "hit", "jump", "sound", "light", "shot"];

/// Crude stem so "jumps", "jumpy", "jumping" and "jump" meet, and "bouncier" meets "bouncy" and "bounce".
pub fn stem(w: &str) -> String {
    let mut w: String = w.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase();
    for (suf, rep) in [("iest", "y"), ("ier", "y"), ("ies", "y"), ("ing", ""), ("ed", ""), ("er", ""), ("es", ""), ("s", "")] {
        if w.len() > suf.len() + 3 && w.ends_with(suf) && !(suf == "s" && w.ends_with("ss")) {
            w.truncate(w.len() - suf.len());
            w.push_str(rep);
            break;
        }
    }
    while w.len() > 4 && (w.ends_with('y') || w.ends_with('e')) {
        w.pop();
    }
    w
}

fn stems(s: &str) -> std::collections::HashSet<String> {
    s.split(|c: char| !c.is_alphanumeric() && c != '\'').filter(|w| !w.is_empty()).map(stem).collect()
}

fn content_stems(phrase: &str) -> Vec<String> {
    phrase
        .split(|c: char| !c.is_alphanumeric() && c != '\'')
        .filter(|w| !w.is_empty() && !VAGUE_STOP.contains(&w.to_lowercase().as_str()))
        .map(stem)
        .collect()
}

/// A row matches what was said when one of its vague phrases appears (word match, or all its content words
/// by stem), or when two distinct content words of its phrases were said ("broken" + "phone").
pub fn row_matches(e: &pack::DictEntry, said_l: &str, said_stems: &std::collections::HashSet<String>) -> bool {
    let mut hit: std::collections::HashSet<String> = std::collections::HashSet::new();
    for v in &e.vague {
        if router::contains_word(said_l, v) {
            return true;
        }
        let cs = content_stems(v);
        let weak = |c: &String| WEAK_NOUNS.iter().any(|w| stem(w) == *c);
        if !cs.is_empty() && cs.iter().all(|c| said_stems.contains(c)) && !cs.iter().all(weak) {
            return true;
        }
        hit.extend(cs.into_iter().filter(|c| said_stems.contains(c) && !WEAK_NOUNS.iter().any(|w| stem(w) == *c)));
    }
    hit.len() >= 2
}

/// The rows sent for this request: subject-applicable rows whose vague words were said. Empty when none matched.
pub fn matched_rows(p: &pack::Pack, subject: &str, said_l: &str, precise: bool) -> Vec<String> {
    let st = stems(said_l);
    applicable_rows(p, subject).into_iter().filter(|e| row_matches(e, said_l, &st)).filter_map(|e| render_row(e, precise)).collect()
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
        lines.push(format!("Window: {} (a hint only)", truncate_chars(w, 200).0));
    }
    if let Some(u) = nonempty(&ctx.url) {
        lines.push(format!("URL: {}", truncate_chars(u, 300).0));
    }
    // Project root and stack stay local (they pick the domain and rows): the agent reads them from the repo,
    // and a model that sees them writes them back in ("parallel subagents for swift and rust", a project path).
    if let Some(sel) = nonempty(&ctx.selected_text) {
        let (t, cut) = truncate_chars(sel, SELECTED_TEXT_MAX);
        lines.push(format!("Selected text{}:\n\"\"\"\n{}\n\"\"\"", if cut { " (truncated)" } else { "" }, t));
    }
    if let Some(h) = learn::hint_line(&learn::relevant(&ctx.dictionary, transcript)) {
        lines.push(h);
    }
    let (heard, unsure_note) = learn::mark_unsure(transcript.trim(), &ctx.unsure);
    if let Some(h) = unsure_note {
        lines.push(h);
    }
    let mut u = String::new();
    if !lines.is_empty() {
        u.push_str("<context>\n");
        u.push_str(&lines.join("\n"));
        u.push_str("\n</context>\n\n");
    }
    if let Some(p) = previous {
        u.push_str("<previous>\nWhat they said just before (context only): ");
        u.push_str(truncate_chars(p.said.trim(), 600).0.as_str());
        if !p.output.trim().is_empty() {
            u.push_str("\nWhat was pasted: ");
            u.push_str(truncate_chars(p.output.trim(), 1200).0.as_str());
        }
        u.push_str("\n</previous>\n\n");
    }
    u.push_str("<transcript>\n");
    u.push_str(&heard);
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
    // The engine reads what they meant (their own fixes applied); the model gets the
    // words as heard plus the dictionary hint, and makes the fix in the text itself.
    let dict = learn::relevant(&ctx.dictionary, transcript);
    let read = learn::reading_text(transcript, &dict);
    let scores = router::score_domains(ps, &read, &ctx);
    // Route gate: only what was said counts (a window title naming a game is not an ask).
    let said_top = router::score_domains(ps, &read, &Context::default()).first().map(|x| x.1).unwrap_or(0.0);
    let forced_kind = input.kind.as_deref().map(|k| !k.trim().is_empty()).unwrap_or(false);
    let mut g = if input.gate.unwrap_or(true) && !forced_kind {
        let mut g = gate::route(&read, said_top);
        // The no-model paste stays their words; only fixed names and brands are swapped in.
        if g.text.is_some() {
            g.text = Some(learn::apply_names(&gate::as_said_text(transcript), &dict));
        }
        g
    } else {
        gate::Gate { route: gate::Route::Translate, reason: "gate off".into(), text: None, asks: true }
    };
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
    let (mut kind, mut confident) = intent::detect_kind(&read, &ctx, &domains, &target);
    if let Some(p) = previous {
        if !confident {
            if let Some(k) = p.kind.as_deref().and_then(ReqKind::parse) {
                kind = k;
                confident = true;
            }
        }
    }
    if let Some(k) = input.kind.as_deref().filter(|k| !k.trim().is_empty()) {
        kind = ReqKind::parse(k).ok_or_else(|| format!("unknown kind '{k}' (fix|tweak|redesign|build|question|message|agent)"))?;
        confident = true;
    }
    let format = matches!(target.as_str(), "image" | "video" | "music") || kind == ReqKind::Message;
    // The format is the point: an image, shot, song or message is always written out (replies still paste as said).
    if format && g.route == gate::Route::Clean {
        g.route = gate::Route::Translate;
        g.reason = format!("format target ({})", g.reason);
    }
    let precision = intent::wants_precision(transcript);
    let mut said = transcript.to_string();
    if let Some(p) = previous {
        said.push('\n');
        said.push_str(&p.said);
    }
    let mut subject = subject_text(transcript, &ctx);
    if let Some(p) = previous {
        subject.push('\n');
        subject.push_str(&p.said.to_lowercase());
    }
    let has_rows = !vocab_rows(ps, &domains, &said, &subject, precision).is_empty();
    // A statement that uses a pack's vague words ("two buttons are misaligned") is a request in disguise.
    if g.route == gate::Route::Clean && g.reason == "talk" && has_rows {
        g.route = gate::Route::Translate;
        g.reason = "talk with expert words".into();
        g.asks = true;
    }
    // A build, fix or redesign (or a confident tweak) in a field with a check: the coding agent gets one check clause.
    let buildish = matches!(kind, ReqKind::Fix | ReqKind::Redesign | ReqKind::Build) || (kind == ReqKind::Tweak && confident);
    let check = (target == "coding-agent" && buildish)
        .then(|| {
            let domain_check = domains.iter().filter_map(|d| ps.get(d)).filter(|p| p.kind == Kind::Domain).find_map(|p| p.section("check"));
            // A bug outside any pack with a check still gets the coding check: show how you checked.
            domain_check.or_else(|| (kind == ReqKind::Fix).then(|| ps.get("coding").and_then(|p| p.section("check"))).flatten()).map(|c| c.trim().to_string())
        })
        .flatten();
    // A bug report (something is broken, not a feel ask): the agent fixes the cause, not the symptom we can see.
    let check = match check {
        Some(c) if kind == ReqKind::Fix && intent::broken_hit(&transcript.to_lowercase()).is_some() => Some(root_cause_check(&c, transcript)),
        c => c,
    };
    let plus = match (g.route, mode) {
        (gate::Route::AsSaid, _) | (_, Mode::Literal) | (gate::Route::Clean, _) => Plus::None,
        _ if format => Plus::Format,
        (_, Mode::Expand) if has_rows || check.is_some() => Plus::Brief,
        _ if has_rows || check.is_some() => Plus::Line,
        _ => Plus::None,
    };
    let check = if matches!(plus, Plus::Line | Plus::Brief) { check } else { None };
    let references = if plus == Plus::Format { refs::named_references(transcript) } else { vec![] };
    let opts = PromptOpts { plus, kind, precision, said, check: check.clone(), references };
    let answer = answer_line(ps, &target, kind, &domains, &subject, &opts.said, precision);
    Ok(BuildOutput {
        answer,
        system: system_prompt(ps, &target, &domains, mode, &opts, &subject),
        user: user_message(transcript, &ctx, previous),
        domains,
        target,
        mode,
        plus,
        check,
        max_tokens: plus.max_tokens(),
        kind,
        precision,
        anti_slop: AntiSlop::None,
        follow_up: previous.is_some(),
        hedged: vec![],
        scores: scores.into_iter().filter(|(_, s)| *s > 0.0).take(4).map(|(i, s)| (i, (s * 100.0).round() / 100.0)).collect(),
        warnings: ps.warnings.clone(),
        route: g.route,
        route_reason: g.reason,
        as_said: g.text,
        asks: g.asks,
    })
}

/// What a great answer holds, from the asks pack's matched rows: "In your answer: plain words, ...; the actual numbers."
/// Only for an agent (coding agent or chat), never a message to a person.
pub fn answer_line(ps: &PackSet, target: &str, kind: ReqKind, domains: &[String], subject: &str, said: &str, precise: bool) -> Option<String> {
    if !matches!(target, "coding-agent" | "chat") || kind == ReqKind::Message || !domains.iter().any(|d| d == "asks") {
        return None;
    }
    // Exact phrases only: this line is pasted as is, so a loose stem match ("better to" ~ "make it better") would mislead.
    let said_l = said.to_lowercase();
    let wants: Vec<String> = applicable_rows(ps.get("asks")?, subject)
        .into_iter()
        .filter(|e| e.vague.iter().any(|v| router::contains_word(&said_l, v)))
        .filter_map(|e| render_row(e, precise))
        .collect::<Vec<_>>()
        .iter()
        .filter_map(|r| r.split_once(" -> ").map(|(_, w)| w.trim().to_string()))
        .take(3)
        .collect();
    (!wants.is_empty()).then(|| format!("In your answer: {}.", wants.join("; ")))
}

/// The root-cause clause from a pack's check. When they already said "fix it", it doesn't say it again
/// ("Find the root cause first, then run the failing case..."); otherwise it asks for the fix too.
pub fn root_cause_check(check: &str, said: &str) -> String {
    let c = check.trim();
    let mut cs = c.chars();
    let rest = match cs.next() {
        Some(f) => f.to_lowercase().collect::<String>() + cs.as_str(),
        None => String::new(),
    };
    let said_fix = said.to_lowercase().split(|ch: char| !ch.is_alphanumeric()).any(|w| w == "fix" || w == "fixed" || w == "fixing");
    if said_fix {
        format!("Find the root cause first, then {rest}")
    } else {
        format!("Find the root cause and fix it, then {rest}")
    }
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

/// Deterministic tidy after the model: {"text","target"?,"plus"?} -> {"text"}.
pub fn tidy_json(input: &str) -> String {
    tidy::tidy_json(input)
}

pub fn learn_json(input: &str) -> String {
    learn::learn_json(input)
}

pub fn terms_added_json(input: &str) -> String {
    match serde_json::from_str::<TermsInput>(input) {
        Err(e) => err_json(&format!("bad input json: {e}")),
        Ok(i) => serde_json::json!({ "terms": terms_added(&i) }).to_string(),
    }
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_clean;

#[cfg(test)]
mod answer_line_tests {
    use super::*;

    fn answer(said: &str, target: &str, kind: ReqKind) -> Option<String> {
        let ps = PackSet::embedded();
        answer_line(&ps, target, kind, &["asks".to_string()], &said.to_lowercase(), said, false)
    }

    #[test]
    fn asks_get_a_fixed_answer_line() {
        let a = answer("explain it like I'm five, will I hit a rate limit", "chat", ReqKind::Question).unwrap();
        assert!(a.starts_with("In your answer: plain words"), "{a}");
        assert!(a.contains("the actual numbers"), "{a}");
    }

    #[test]
    fn no_line_for_people_loose_words_or_other_targets() {
        assert_eq!(answer("explain it like I'm five", "chat", ReqKind::Message), None);
        assert_eq!(answer("explain it like I'm five", "image", ReqKind::Question), None);
        assert_eq!(answer("make the header better looking", "coding-agent", ReqKind::Tweak), None);
    }
}
