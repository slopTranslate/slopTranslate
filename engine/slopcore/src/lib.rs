//! slopcore: the slopTranslate brain. Pure, synchronous, no network.
//!
//! JSON in, JSON out. See `include/slopcore.h` for the C ABI.

pub mod gate;
pub mod guard;
pub mod intent;
pub mod pack;
pub mod refs;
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
            Mode::Literal => "Mode: literal. Clean up only: fix grammar and punctuation, remove filler words, false starts and repeats, keep only the final version of self-corrections, and keep that final version word for word (words like only, never, always and not change the meaning). Keep the user's own words, order and structure. Do not add expert terms, headings, bullets, requirements or an assumption line. Output the cleaned request.",
            Mode::Sharpen => "Mode: sharpen (default). Use the vocabulary as a menu where it fits this subject, follow the kind's shape, keep it as short as the request allows, and add no scope.",
            Mode::Expand if PROSE_EXPAND => "Mode: expand. Everything in sharpen, but longer and more thorough: say what done looks like, the edge cases that matter here and how to check the result, all strictly inside the scope the user stated. Write it as two to four plain prose paragraphs, like a senior colleague briefing another: no headings, no labels like \"Acceptance criteria:\" or \"Edge cases:\", no bullet lists. Still no new features and no invented values. Mark anything you inferred in a plain sentence.",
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
#[derive(Debug, Clone)]
pub struct PromptOpts {
    pub kind: ReqKind,
    pub kind_confident: bool,
    pub precision: bool,
    pub anti_slop: AntiSlop,
    /// Example words the user hedged ("like morph or something").
    pub hedged: Vec<String>,
    /// What was said (plus the previous request on a follow-up): dictionary rows and the example are matched against it.
    pub said: String,
    /// Named references the user gave as the goal ("Linear", "Blade Runner").
    pub references: Vec<String>,
    /// The user spoke another language and wants text for a person: ask for it in this language.
    pub language: Option<&'static str>,
    /// A fix that also carries a feel tweak: root cause only for the broken part.
    pub feel_mixed: bool,
}

impl Default for PromptOpts {
    fn default() -> Self {
        PromptOpts { kind: ReqKind::Tweak, kind_confident: false, precision: false, anti_slop: AntiSlop::None, hedged: vec![], said: String::new(), references: vec![], language: None, feel_mixed: false }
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
    let dpacks: Vec<&pack::Pack> = ds.iter().filter_map(|d| ps.get(d)).filter(|p| p.kind == Kind::Domain).collect();
    for p in &dpacks {
        s.push_str(&format!("# Domain: {}\n\n", p.name));
        if let Some(x) = p.section("prompt skeleton") {
            s.push_str("## Shape\n");
            s.push_str(x);
            s.push_str("\n\n");
        }
        if !EXAMPLE_PICK && !p.examples.is_empty() {
            s.push_str("## Examples (voice reference only: never copy their content or wording)\n");
            for e in p.examples.iter().take(2) {
                s.push_str(e);
                s.push_str("\n\n");
            }
        }
    }
    // Volatile part last, so everything above stays byte-identical for prompt caching.
    s.push_str("# This request\n");
    let said_l = o.said.to_lowercase();
    for p in &dpacks {
        if p.dict.is_empty() || mode == Mode::Literal {
            continue;
        }
        let rows = matched_rows(p, subject, &said_l, o.precision);
        if rows.is_empty() {
            continue;
        }
        s.push_str(&format!(
            "## {} vocabulary for the words used (vague -> expert words; a menu: offer only the few that fit, never all{})\n",
            p.name,
            if o.precision { "; the user asked for values, so starting values are fine" } else { "" }
        ));
        for r in rows {
            s.push_str(&r);
            s.push('\n');
        }
        s.push('\n');
    }
    if TYPES && mode != Mode::Literal && !matches!(o.kind, ReqKind::Fix | ReqKind::Question | ReqKind::Agent | ReqKind::Message) {
        for p in &dpacks {
            let rows = matched_types(p, subject, &said_l);
            if rows.is_empty() {
                continue;
            }
            s.push_str(&format!(
                "## {}: what a professional knows this type needs ({}; a menu in plain words, never a section list; invent no facts, prices or quotes)\n",
                p.name,
                if o.kind == ReqKind::Build { "it's new, so name the two to four that matter most for this one in a sentence" } else { "name only the ones that touch what the user asked to change" }
            ));
            for r in rows {
                s.push_str(&r);
                s.push('\n');
            }
            s.push('\n');
        }
    }
    for p in &dpacks {
        if o.anti_slop != AntiSlop::None {
            if let Some(x) = p.section("anti-slop") {
                s.push_str(&format!("## {}: Default patterns to avoid (name only the few that fit)\n", p.name));
                s.push_str(x);
                s.push_str("\n\n");
            }
        }
        if EXAMPLE_PICK {
            if let Some(e) = best_example(p, &said_l) {
                s.push_str("## Example (voice reference only: never copy its content or wording)\n");
                s.push_str(e);
                s.push_str("\n\n");
            }
        }
    }
    let (feel_w, broken_w) = intent::feel_broken_words(&o.said);
    let mixed_line = format!(
        "Two parts. The feel part ({}) is not broken: say the feel wanted and the fitting options, and never ask for its root cause. Only the broken part ({}) gets \"find the root cause and fix it\". Keep them in separate sentences. What to leave alone, one check.",
        feel_w.iter().map(|w| format!("\"{w}\"")).collect::<Vec<_>>().join(", "),
        broken_w.iter().map(|w| format!("\"{w}\"")).collect::<Vec<_>>().join(", ")
    );
    if mode != Mode::Literal {
        s.push_str(&format!(
            "Kind: {}{}. {}\n",
            if intent::KINDS { o.kind.as_str() } else if matches!(o.kind, ReqKind::Tweak | ReqKind::Redesign | ReqKind::Build) { "create" } else { o.kind.as_str() },
            if o.kind_confident { " (detected; if the transcript is clearly another kind, use that kind's shape)" } else { " (a guess; judge the kind yourself)" },
            match o.kind {
                ReqKind::Fix if o.feel_mixed => mixed_line.as_str(),
                ReqKind::Fix => "Be precise: the symptom or goal, what to leave alone, one check. Ask for the root cause only when something is broken; a feel tweak gets the feel wanted and the fitting options instead.",
                ReqKind::Tweak | ReqKind::Redesign | ReqKind::Build if !intent::KINDS => "A brief of one to four sentences. Name what stays only when the thing already exists.",
                ReqKind::Tweak if !o.kind_confident => "Use the create shape. If it changes something that exists, say the change and that the rest stays; if it's something new, there is nothing to keep. No root-cause talk unless something is broken.",
                ReqKind::Tweak => "A change to something that exists: use the create shape. Say the change wanted in expert words and, in a few words, that the rest stays as it is. Nothing is broken, so no root-cause or debugging talk.",
                ReqKind::Redesign => "The current look is the problem: use the create shape. Keep only the content and what it does; the layout, type, color and motion may all change. Say the feel wanted and the directions that fit. No root-cause talk.",
                ReqKind::Build => "Nothing exists yet: use the create shape. Say what it is, who it's for when known, and the feel. There is nothing to keep, so never say keep, unchanged or as is. No root-cause talk.",
                ReqKind::Question => "Keep it a question that asks for an explanation. No fixes, refactors or edits.",
                ReqKind::Message => "Output the message itself, cleaned up and ready to send.",
                ReqKind::Agent => "Directions for how the agent works. Invent no tasks.",
            }
        ));
        if PRO_TOUCH && matches!(o.kind, ReqKind::Tweak | ReqKind::Redesign) {
            s.push_str("Pro touch: add one detail a top professional would add that the user didn't say, when one clearly fits this exact change and makes it better, in its own short sentence. The kind of thing: a dropdown menu that also closes on a click outside it. Never a generic effect (a hover lift, a drop shadow), never a label like \"pro touch\", never a new deliverable or feature: no personas, style guides, SEO, docs or tests nobody asked for. If nothing clearly fits, add nothing.\n");
        }
        if CHECKS && target == "coding-agent" && matches!(o.kind, ReqKind::Fix | ReqKind::Tweak | ReqKind::Redesign | ReqKind::Build) {
            // The routed domain with the best score names the check (domains arrive ranked).
            if let Some(c) = domains.iter().filter_map(|d| ps.get(d)).filter(|p| p.kind == Kind::Domain).find_map(|p| p.section("check")) {
                s.push_str(&format!("Check: end with this one check, in your own words: {} It is the only check line: no second \"show how you checked\" or \"verify\" sentence.\n", c.trim()));
            }
        }
        if REFERENCES && !o.references.is_empty() {
            let names = o.references.join(" and ");
            if target == "music" {
                s.push_str(&format!("Reference: the user named {names} as the sound they want. That sound is the goal. Music tools refuse artist names, so don't write the name: describe that sound concretely (genre, era, instruments, vocal treatment, production).\n"));
            } else {
                s.push_str(&format!("Reference: the user named {names} as the goal, not an example. Keep the name, capitalized, in a natural phrase (\"feel like {first}\", \"in the spirit of {first}\"), and say in a few concrete words what it means for this subject, using the vocabulary row for it when there is one. The reference pins the look, so don't offer alternative directions.\n", first = o.references[0]));
            }
        }
        if LANGUAGE {
            if let Some(l) = o.language {
                s.push_str(&format!("Language: the user spoke {l} and the result is text a person will read, so ask for it in {l} (say \"in {l}\"). Write the prompt itself in English unless you are writing the message itself, which is then in {l}.\n"));
            }
        }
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

/// Upgrade 3: allow one professional addition on tweaks and redesigns. Off: A/B net worse (hero video, hover lift, duplicates) despite two great picks.
const PRO_TOUCH: bool = false;

/// Upgrade 4: a check the coding agent can actually do, per domain.
const CHECKS: bool = true;

/// Send one example picked by word overlap (volatile) instead of the first two (static).
const EXAMPLE_PICK: bool = false;

/// Round 2 switches (fix 1 references, fix 2 language, fix 4 prose expand, types rows).
pub const REFERENCES: bool = true;
pub const LANGUAGE: bool = true;
const PROSE_EXPAND: bool = true;
const TYPES: bool = true;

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

/// Types rows (landing page, cold email) that match what was said or the window, best fit first: at most two.
pub fn matched_types(p: &pack::Pack, subject: &str, said_l: &str) -> Vec<String> {
    let hay = format!("{said_l}\n{subject}");
    let st = stems(&hay);
    let applicable: Vec<&pack::DictEntry> = {
        let matches = |e: &pack::DictEntry| e.subjects.iter().any(|k| k != "default" && router::contains_word(subject, k));
        let shares = |a: &pack::DictEntry, b: &pack::DictEntry| a.vague.iter().any(|v| b.vague.contains(v));
        p.types
            .iter()
            .filter(|e| e.subjects.is_empty() || matches(e) || (e.subjects.iter().any(|k| k == "default") && !p.types.iter().any(|o| !std::ptr::eq(o, *e) && !o.subjects.is_empty() && shares(o, e) && matches(o))))
            .collect()
    };
    applicable
        .into_iter()
        .filter(|e| e.vague.iter().any(|v| router::contains_word(&hay, v)) || row_matches(e, &hay, &st))
        .take(2)
        .filter_map(|e| render_row(e, false))
        .collect()
}

/// The example whose "Said" line shares the most content words with what was said (first on a tie).
pub fn best_example<'a>(p: &'a pack::Pack, said_l: &str) -> Option<&'a String> {
    let st = stems(said_l);
    let score = |e: &String| {
        let said_line = e.lines().find(|l| l.trim_start().to_lowercase().starts_with("said:")).unwrap_or("");
        let cs: std::collections::HashSet<String> = content_stems(said_line.trim_start().get(5..).unwrap_or("").trim()).into_iter().collect();
        cs.iter().filter(|c| st.contains(*c)).count()
    };
    let mut best: Option<(&String, usize)> = None;
    for e in &p.examples {
        let sc = score(e);
        if best.map(|(_, b)| sc > b).unwrap_or(true) {
            best = Some((e, sc));
        }
    }
    best.map(|(e, _)| e)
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
        // A file in the title is a subject hint, rarely the right file: the guard fails a prompt that names it.
        let file_hint = guard::GUARD2 && guard::file_names(w).iter().any(|f| !transcript.contains(f.as_str()));
        lines.push(format!("Window: {}{}", truncate_chars(w, 200).0, if file_hint { " (a hint at the subject only; never name its file)" } else { "" }));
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
    let mut mode = match input.mode.as_deref() {
        None => Mode::Sharpen,
        Some(m) => Mode::parse(m).ok_or_else(|| format!("unknown mode '{m}' (literal|sharpen|expand)"))?,
    };
    let ctx = input.context.clone().unwrap_or_default();
    let scores = router::score_domains(ps, transcript, &ctx);
    // Route gate: only what was said counts (a window title naming a game is not an ask).
    let said_top = router::score_domains(ps, transcript, &Context::default()).first().map(|x| x.1).unwrap_or(0.0);
    let forced_kind = input.kind.as_deref().map(|k| !k.trim().is_empty()).unwrap_or(false);
    let g = if input.gate.unwrap_or(true) && !forced_kind {
        gate::route(transcript, said_top)
    } else {
        gate::Gate { route: gate::Route::Translate, reason: "gate off".into(), text: None, asks: true }
    };
    if g.route == gate::Route::Clean {
        mode = Mode::Literal;
    }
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
        kind = ReqKind::parse(k).ok_or_else(|| format!("unknown kind '{k}' (fix|tweak|redesign|build|question|message|agent)"))?;
        confident = true;
    }
    let precision = intent::wants_precision(transcript);
    let mut anti_slop = intent::anti_slop_tier(transcript, kind, input.anti_slop_open_builds.unwrap_or(true));
    // "The look is left open" means nothing for an email or a post: writing builds get no avoid list unless asked.
    if anti_slop == AntiSlop::OpenBuild && target == "chat" && domains.iter().all(|d| d == "writing" || d == "general") {
        anti_slop = AntiSlop::None;
    }
    let mut said = transcript.to_string();
    if let Some(p) = previous {
        said.push('\n');
        said.push_str(&p.said);
    }
    let references = if REFERENCES { refs::named_references(transcript) } else { vec![] };
    // A named reference is the goal, not a hedge: "like linear or something" keeps Linear.
    let hedged: Vec<String> = intent::hedged_words(transcript).into_iter().filter(|h| !references.iter().any(|r| refs::mentions(r, h) || refs::mentions(h, r))).collect();
    let language = if LANGUAGE { refs::text_language(transcript) } else { None };
    let feel_mixed = kind == ReqKind::Fix && intent::feel_and_broken(transcript);
    let opts = PromptOpts { kind, kind_confident: confident, precision, anti_slop, hedged, said, references, language, feel_mixed };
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
        route: g.route,
        route_reason: g.reason,
        as_said: g.text,
        asks: g.asks,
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
