//! Pre-paste guard: cheap, pure checks on a finished translation (well under 1 ms).
//!
//! `check(said, output, kind, mode)` -> `{ok, issues[]}`. Each issue is phrased as a correction
//! the model can act on, so the caller can send the issues back once as a follow-up turn.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Deserialize)]
pub struct CheckInput {
    pub said: String,
    pub output: String,
    /// fix | tweak | redesign | build | question | message | agent (default tweak; "create" = tweak)
    #[serde(default)]
    pub kind: Option<String>,
    /// literal | sharpen | expand (default sharpen)
    #[serde(default)]
    pub mode: Option<String>,
    /// The user asked for values ("tune", "exact", "numbers"): numbers in the output are fine.
    #[serde(default)]
    pub precision: Option<bool>,
    /// Text the user could see (selected text, window title): its numbers and code names count as said.
    /// File names do not: a file named only in the window title is rarely the right file, so it must not appear.
    #[serde(default)]
    pub context: Option<String>,
    /// coding-agent | chat | image | video | music (optional; music may not name artists).
    #[serde(default)]
    pub target: Option<String>,
    /// The route gate heard an explicit ask (default true). False: the output must not invent a request or
    /// a question, and must stay close to what was said; on failure the caller retries, then falls back to clean.
    #[serde(default)]
    pub asks: Option<bool>,
}

/// Every issue about an invented request starts with this, so callers can fall back to the clean route.
pub const NO_ASK_ISSUE: &str = "Nothing was asked here";

const ASK_FORMS: &[&str] = &[
    "can you", "could you", "would you", "please", "make sure", "what does", "what is", "how should", "how do", "how can", "explain",
    "help me", "i want", "i need", "let's", "find", "fix", "add", "make", "implement", "update", "change", "create", "check", "investigate",
    "review", "tell me", "show me", "suggest", "propose",
];

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct CheckOutput {
    pub ok: bool,
    pub issues: Vec<String>,
}

/// Number units that make "150ms" a number rather than an identifier like "h1" or "120b".
const UNITS: &[&str] = &[
    "px", "ms", "s", "sec", "secs", "fps", "deg", "x", "em", "rem", "vh", "vw", "dvh", "svh", "ch", "hz", "khz", "db", "bpm", "f", "k", "pt",
    "st", "nd", "rd", "th", "min", "mins", "h", "hr", "hrs", "kb", "mb", "gb", "frames", "frame",
];

/// Labels that turn a brief into a spec. "Assumption:" stays allowed (one line the agent can push back on).
const LABELS: &[&str] = &[
    "requirements", "requirement", "constraints", "constraint", "context", "done when", "goal", "goals", "acceptance criteria", "scope",
    "notes", "note", "deliverables", "deliverable", "steps", "task", "objective", "background", "success criteria", "out of scope",
    "verification", "verify", "approach", "expected", "observed", "evidence", "edge cases", "deliverable", "definition of done", "checks",
];

const PERSONA: &[&str] = &[
    "you are an expert", "you are a senior", "you are a world", "you're an expert", "you are a professional", "act as a ", "act as an ",
    "as an expert ", "you are an experienced", "you are a skilled", "you are a highly",
];

const PREAMBLE: &[&str] = &[
    "here's", "here is", "sure,", "sure!", "sure.", "certainly", "below is", "rewritten prompt", "translated prompt", "prompt:", "**prompt",
    "the rewritten", "the expert prompt", "okay, here", "ok, here",
];

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Spans inside `backticks` (code is evidence, its digits are not invented values).
fn outside_code(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_code = false;
    for c in s.chars() {
        if c == '`' {
            in_code = !in_code;
            out.push(' ');
        } else if in_code {
            out.push(' ');
        } else {
            out.push(c);
        }
    }
    out
}

/// Standalone numbers ("150", "0.35", "2x", "13px", "3rd"); skips identifiers ("h1", "gpt-4o", "1080p", "3d"),
/// aspect ratios ("16:9", a format choice) and list markers at line start ("1. ").
pub fn numbers(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in s.lines() {
        let trimmed = line.trim_start();
        let mut body = trimmed;
        // list marker "1. " / "2) "
        let digits: usize = body.chars().take_while(|c| c.is_ascii_digit()).count();
        if digits > 0 && digits < 3 {
            let rest = &body[digits..];
            if rest.starts_with(". ") || rest.starts_with(") ") {
                body = &rest[2..];
            }
        }
        let cs: Vec<char> = body.chars().collect();
        let mut i = 0;
        while i < cs.len() {
            if !cs[i].is_ascii_digit() {
                i += 1;
                continue;
            }
            let start = i;
            while i < cs.len() && (cs[i].is_ascii_digit() || ((cs[i] == '.' || cs[i] == ',') && i + 1 < cs.len() && cs[i + 1].is_ascii_digit())) {
                i += 1;
            }
            let num: String = cs[start..i].iter().collect();
            let prev = if start > 0 { Some(cs[start - 1]) } else { None };
            // part of an identifier: letter or underscore right before ("h1", "x86", "mp4"), or "gpt-4" style
            let glued_before = prev.map(|c| c.is_alphabetic() || c == '_').unwrap_or(false)
                || (prev == Some('-') && start >= 2 && cs[start - 2].is_alphabetic());
            // aspect ratio "16:9"
            let ratio = (i + 1 < cs.len() && cs[i] == ':' && cs[i + 1].is_ascii_digit()) || prev == Some(':') && start >= 2 && cs[start - 2].is_ascii_digit();
            let mut j = i;
            while j < cs.len() && cs[j].is_alphabetic() {
                j += 1;
            }
            let suffix: String = cs[i..j].iter().collect::<String>().to_lowercase();
            let unit_ok = suffix.is_empty() || UNITS.contains(&suffix.as_str());
            i = j.max(i);
            if glued_before || ratio || !unit_ok {
                continue;
            }
            out.push(num.replace(',', ""));
        }
    }
    out
}

fn said_facts(said: &str) -> Vec<String> {
    let mut f: Vec<String> = Vec::new();
    // `code`
    let mut parts = said.split('`');
    parts.next();
    while let (Some(code), Some(_)) = (parts.next(), parts.next()) {
        if !code.trim().is_empty() {
            f.push(code.trim().to_string());
        }
    }
    // "quoted" (straight or curly)
    for (open, close) in [('"', '"'), ('\u{201c}', '\u{201d}')] {
        let mut rest = said;
        while let Some(a) = rest.find(open) {
            let after = &rest[a + open.len_utf8()..];
            match after.find(close) {
                Some(b) => {
                    let q = after[..b].trim();
                    if !q.is_empty() && q.len() <= 200 {
                        f.push(q.to_string());
                    }
                    rest = &after[b + close.len_utf8()..];
                }
                None => break,
            }
        }
    }
    f.extend(file_names(said));
    f.sort();
    f.dedup();
    f
}

/// File names ("Navbar.tsx", "src/app/page.tsx") in a text.
pub fn file_names(s: &str) -> Vec<String> {
    const EXT: &[&str] = &[
        "ts", "tsx", "js", "jsx", "mjs", "py", "rs", "swift", "cs", "gd", "lua", "luau", "json", "md", "css", "scss", "html", "go", "rb", "java",
        "kt", "cpp", "c", "h", "yml", "yaml", "toml", "sql", "sh", "vue", "svelte", "png", "jpg", "svg", "env", "lock",
    ];
    let mut f = Vec::new();
    for tok in s.split(|c: char| c.is_whitespace() || c == ',' || c == '(' || c == ')' || c == '`' || c == '"' || c == '\'' || c == '*') {
        let tok = tok.trim_end_matches(['.', ':', ';', '!', '?']);
        if let Some((stem, ext)) = tok.rsplit_once('.') {
            if !stem.is_empty() && stem.chars().any(|c| c.is_alphabetic()) && EXT.contains(&ext.to_ascii_lowercase().as_str()) {
                f.push(tok.to_string());
            }
        }
    }
    f
}

/// The checks added with the kinds split (files, meta, root cause, keep). Off = the old guard.
pub const GUARD2: bool = true;

/// Talking about the tool or the prompt instead of to the tool.
const META: &[&str] = &[
    "the tool", "ask it to", "let the tool", "ask to preview", "the agent should", "let the agent", "ask the agent", "ask you to", "let you pick",
    "let you choose", "ask for a screenshot", "the assistant should", "ask the assistant", "pro touch",
];

/// "you can pick" is fine on its own ("you can pick the library"); after an offer of options it means the user picks.
const PICK_AFTER_OFFER: &[&str] = &["you can pick", "you can choose", "for you to choose", "for you to pick"];
const OFFER_WORDS: &[&str] = &["options", "directions", "variants", "versions", "alternatives", "choices", "concepts", "mockups", "takes"];

fn pick_after_offer(out_l: &str) -> Option<&'static str> {
    for sent in outside_code(out_l).split(['.', '!', '?', '\n', ';']) {
        if let Some(p) = PICK_AFTER_OFFER.iter().find(|p| crate::router::contains_word(sent, p)) {
            let at = sent.find(*p).unwrap_or(0);
            if OFFER_WORDS.iter().any(|o| crate::router::contains_word(&sent[..at], o)) {
                return Some(p);
            }
        }
    }
    None
}

/// Midjourney-style parameter names. The tool only parses two plain hyphens ("--ar"), never a dash ("\u{2013}ar").
const MJ_PARAMS: &[&str] = &["ar", "aspect", "v", "niji", "style", "s", "stylize", "chaos", "c", "q", "quality", "no", "weird", "w", "seed", "tile", "sref", "cref"];

/// "\u{2013}ar" / "\u{2014}v" where a parameter belongs: dash after a space (or at the start), the name, then a space, digit or end.
pub fn dashed_params(out: &str) -> Vec<String> {
    let mut found = Vec::new();
    let cs: Vec<char> = out.chars().collect();
    for i in 0..cs.len() {
        if !matches!(cs[i], '\u{2013}' | '\u{2014}') || (i > 0 && !cs[i - 1].is_whitespace()) {
            continue;
        }
        let name: String = cs[i + 1..].iter().take_while(|c| c.is_ascii_alphabetic()).collect();
        let after = cs.get(i + 1 + name.len()).copied();
        if MJ_PARAMS.contains(&name.to_ascii_lowercase().as_str()) && after.map(|c| c.is_whitespace() || c.is_ascii_digit()).unwrap_or(true) {
            found.push(format!("{}{}", cs[i], name));
        }
    }
    found.dedup();
    found
}

/// Stack words: naming them in a keep line freezes the how and blocks the change.
const STACK_WORDS: &[&str] = &["tailwind", "css", "classes", "class names", "styles", "styling", "stylesheet", "components", "markup", "props", "hooks"];

/// "keep the Tailwind classes unchanged": a keep line that names the implementation, which the user didn't say.
fn keeps_impl(out_l: &str, said_l: &str, redesign: bool) -> Option<(String, &'static str)> {
    for sent in outside_code(out_l).split(['.', '!', '?', '\n', ';']) {
        let has_keep = ["keep", "keeping", "leave", "leaving", "preserve", "preserving", "don't change", "do not change", "don't touch"]
            .iter()
            .any(|k| crate::router::contains_word(sent, k));
        if !has_keep {
            continue;
        }
        // "styles"/"styling" alone is often a scope fence ("keep all other styling as it is"): only a redesign can't keep it
        let soft_ok = redesign && !crate::router::contains_word(sent, "other");
        if let Some(w) = STACK_WORDS
            .iter()
            .filter(|w| soft_ok || !matches!(**w, "styles" | "styling"))
            .find(|w| crate::router::contains_word(sent, w) && !crate::router::contains_word(said_l, w))
        {
            return Some((sent.trim().chars().take(80).collect(), w));
        }
    }
    None
}

/// Spoken self-corrections. In literal mode the words after the last one are the user's final version.
const CORRECTIONS: &[&str] = &["no wait", "wait no", "actually", "i mean", "scratch that", "or rather", "sorry"];
/// Words that flip the meaning when dropped from a correction.
const CORRECTION_KEEP: &[&str] = &["only", "never", "always", "not"];

/// (clause, word): a meaning word from the corrected part that the output lost.
fn lost_correction(said_l: &str, out_l: &str) -> Option<(String, &'static str)> {
    let mut last: Option<usize> = None;
    for m in CORRECTIONS {
        let mut start = 0;
        while let Some(i) = said_l[start..].find(m) {
            let a = start + i;
            if said_l[..a].chars().next_back().map(|c| !c.is_alphanumeric()).unwrap_or(true)
                && said_l[a + m.len()..].chars().next().map(|c| !c.is_alphanumeric()).unwrap_or(true)
            {
                last = Some(last.map_or(a + m.len(), |l: usize| l.max(a + m.len())));
            }
            start = a + m.len();
        }
    }
    let tail = &said_l[last?..];
    for w in CORRECTION_KEEP {
        if !crate::router::contains_word(tail, w) {
            continue;
        }
        let kept = crate::router::contains_word(out_l, w) || (*w == "not" && out_l.contains("n't"));
        if !kept {
            let clause = tail.split([',', '.', ';']).find(|c| crate::router::contains_word(c, w)).unwrap_or(tail).trim();
            return Some((clause.chars().take(80).collect(), w));
        }
    }
    None
}

/// Root-cause and debugging talk: only for things that are broken.
const ROOT_CAUSE: &[&str] = &["root cause", "find why", "identify why", "figure out why", "find out why", "investigate why", "diagnose", "what's causing", "what is causing"];

/// "keep the hero unchanged" on something that doesn't exist yet.
fn keeps_existing(out_l: &str) -> Option<String> {
    let t = outside_code(out_l);
    for sent in t.split(['.', '!', '?', '\n', ';']) {
        let has_keep = ["keep", "leave", "preserve", "don't change", "do not change", "don't touch"].iter().any(|k| crate::router::contains_word(sent, k));
        let has_same = ["unchanged", "as is", "as-is", "as it is", "as they are", "existing", "intact", "untouched", "alone", "don't change", "don't touch"]
            .iter()
            .any(|k| crate::router::contains_word(sent, k));
        if has_keep && has_same {
            return Some(sent.trim().chars().take(80).collect());
        }
    }
    None
}

fn sentence_count(s: &str) -> usize {
    let t = outside_code(s);
    let cs: Vec<char> = t.chars().collect();
    let mut n = 0;
    for i in 0..cs.len() {
        if matches!(cs[i], '.' | '!' | '?') {
            let next = cs.get(i + 1).copied();
            let prev = if i > 0 { Some(cs[i - 1]) } else { None };
            // "e.g." / "3.5" / "file.ts" are not sentence ends
            if next.map(|c| c.is_whitespace()).unwrap_or(true) && prev.map(|c| c != '.' && !c.is_whitespace()).unwrap_or(false) {
                n += 1;
            }
        }
    }
    let tail = t.trim_end();
    if !tail.is_empty() && !tail.ends_with(['.', '!', '?']) {
        n += 1;
    }
    n.max(1)
}

fn word_count(s: &str) -> usize {
    s.split_whitespace().filter(|w| w.chars().any(is_word)).count()
}

/// Brand and platform names that look like code (camel case) but are just names.
const NAMES: &[&str] = &[
    "swiftui", "appkit", "uikit", "typescript", "javascript", "github", "gitlab", "youtube", "iphone", "ipad", "ios", "ipados", "macos", "watchos",
    "visionos", "linkedin", "tiktok", "playstation", "wordpress", "postgresql", "mysql", "mongodb", "openai", "chatgpt", "devtools", "fastapi",
    "nextauth", "capcut", "davinci", "imessage", "facetime", "airpods", "powerpoint", "whatsapp", "testflight", "soundcloud", "garageband",
    "airdrop", "jetbrains", "intellij", "pycharm", "webgl", "webgpu", "graphql", "websocket", "websockets", "oauth", "javafx", "deepseek",
    "elevenlabs", "midjourney", "runwayml", "framer", "figjam", "nodejs", "vuejs", "nuxtjs", "sveltekit", "supabase", "firebase", "vercel",
    "netlify", "cloudflare", "tailwindcss", "shadcn", "storybook", "xcode", "applescript", "coffeescript", "mcdonald", "mcdonald's", "macbook",
    "imac", "icloud", "itunes", "ipod", "vscode", "pubsub", "roblox", "luau", "robloxstudio", "tweakpane", "phpstorm", "webstorm", "chromeos",
    "dropbox", "paypal", "openxr", "unrealengine", "lightroom", "photoshop", "aftereffects", "premiere", "logicpro", "flstudio", "abletonlive",
];

/// CSS properties and implementation words that name the HOW, not the experience.
const IMPL_WORDS: &[&str] = &[
    "backdrop-filter", "will-change", "z-index", "cubic-bezier", "translatey", "translatex", "translate3d", "prefers-reduced-motion",
    "prefers-color-scheme", "@media", ":focus-visible", ":active", ":hover", "text-wrap", "font-display", "clamp(", "dvh", "svh", "oklch",
    "box-shadow", "border-radius", "letter-spacing", "overflow-x", "overflow-y", "grid-template", "flex-direction", "justify-content",
    "align-items", "position: sticky", "position: fixed", "requestanimationframe", "useeffect", "usestate", "usememo", "usecallback",
    "settimeout", "setinterval", "samesite", "set-cookie", "httponly", "content-security-policy", "lerp(", "deltatime", "fixedupdate",
    "rigidbody2d", "characterbody2d", "physics_process", "debounce(", "memoize", "n+1", "eager loading", "eager-load", "index on", "add an index",
];

/// Implementation-level tokens: camelCase / PascalCase with inner capitals, snake_case, calls `foo()`,
/// `Foo:Bar` / `Foo.Bar` member access, and CSS property names. Brand names are skipped.
pub fn impl_tokens(s: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let lower = s.to_lowercase();
    for w in IMPL_WORDS {
        if let Some(i) = lower.find(w) {
            // whole-token match for plain words
            let before = lower[..i].chars().next_back();
            let after = lower[i + w.len()..].chars().next();
            let wordy = |c: Option<char>| c.map(|c| c.is_alphanumeric() || c == '_' || c == '-').unwrap_or(false);
            let edge_ok = (!w.chars().next().map(|c| c.is_alphanumeric()).unwrap_or(false) || !wordy(before))
                && (!w.chars().last().map(|c| c.is_alphanumeric()).unwrap_or(false) || !wordy(after));
            if edge_ok {
                out.push(s[i..i + w.len()].to_string());
            }
        }
    }
    for raw in s.split(|c: char| c.is_whitespace() || matches!(c, ',' | ';' | '"' | '\'' | '`' | '[' | ']' | '{' | '}' | '<' | '>')) {
        let tok = raw.trim_matches(|c: char| matches!(c, '.' | '!' | '?' | '(' | ')' | '*' | ':' | '\u{2019}' | '\u{2018}'));
        if tok.len() < 3 || !tok.chars().any(|c| c.is_alphabetic()) {
            continue;
        }
        let tl = tok.to_lowercase();
        let base = tl.trim_end_matches("'s").trim_end_matches("\u{2019}s");
        if NAMES.contains(&base) {
            continue;
        }
        let cs: Vec<char> = tok.chars().collect();
        // camel case per hyphen segment, so "native-macOS" and "SaaS" read as names, not code
        let camel = tok.split(['-', '\u{2011}', '\u{2010}', '/']).any(|seg| {
            let sl = seg.to_lowercase();
            let sc: Vec<char> = seg.chars().collect();
            sc.len() > 4 && !NAMES.contains(&sl.trim_end_matches("'s")) && sc.windows(2).any(|p| p[0].is_lowercase() && p[1].is_uppercase())
        });
        let snake = cs.windows(3).any(|p| p[0].is_alphanumeric() && p[1] == '_' && p[2].is_alphanumeric());
        let call = raw.contains("()") || raw.find('(').map(|i| i > 0 && raw[i + 1..].starts_with(|c: char| c.is_ascii_digit() || c == '"' || c == '{')).unwrap_or(false);
        let member = cs.windows(3).any(|p| p[0].is_alphanumeric() && (p[1] == ':' || p[1] == '.') && p[2].is_uppercase());
        if camel || snake || call || member {
            out.push(tok.to_string());
        }
    }
    out.sort();
    out.dedup();
    out
}

/// Round 2 guard checks: references kept, language asked for, one check line, no labelled sections.
pub const GUARD3: bool = true;

/// Phrases that make a sentence a check line.
const CHECK_MARKERS: &[&str] = &[
    "before you call it done", "show me how you checked", "show how you checked", "show how you verified", "show me how you verified",
    "show me the result", "how you checked it", "how you verified", "run the failing case", "run the tests", "playtest", "phone and desktop width",
    "in play mode", "light and dark mode", "confirm the fix", "verify the fix", "verify that the fix", "prove the fix",
];

fn sentences(s: &str) -> Vec<String> {
    let mut v = Vec::new();
    let mut cur = String::new();
    let cs: Vec<char> = s.chars().collect();
    for (i, c) in cs.iter().enumerate() {
        cur.push(*c);
        let end = matches!(c, '.' | '!' | '?') && cs.get(i + 1).map(|n| n.is_whitespace()).unwrap_or(true) || *c == '\n';
        if end {
            if !cur.trim().is_empty() {
                v.push(cur.trim().to_string());
            }
            cur.clear();
        }
    }
    if !cur.trim().is_empty() {
        v.push(cur.trim().to_string());
    }
    v
}

/// How many sentences are check lines.
pub fn check_lines(out: &str) -> usize {
    sentences(&out.to_lowercase()).iter().filter(|s| CHECK_MARKERS.iter().any(|m| s.contains(m))).count()
}

/// Labels at line starts ("Acceptance criteria:", "Edge cases:", "**Verification:**"), headings and bullet items.
pub fn line_labels(out: &str) -> Vec<String> {
    let mut found = Vec::new();
    for line in outside_code(out).lines() {
        let t = line.trim();
        if t.starts_with('#') {
            found.push(t.chars().take(30).collect());
            continue;
        }
        let l = t.trim_start_matches(['-', '*', '•', ' ']).trim_start_matches("**");
        if let Some((label, rest)) = l.split_once(':') {
            let label = label.trim().trim_end_matches("**").trim();
            let words = label.split_whitespace().count();
            let first_up = label.chars().next().map(|c| c.is_uppercase()).unwrap_or(false);
            let rest_ok = rest.is_empty() || rest.starts_with(' ') || rest.starts_with("**");
            if first_up && (1..=4).contains(&words) && label.chars().count() <= 32 && rest_ok && !label.contains('`') {
                found.push(format!("{label}:"));
            }
        }
    }
    found
}

pub fn check(input: &CheckInput) -> CheckOutput {
    let said = input.said.trim();
    let out = input.output.trim();
    let kind = input.kind.as_deref().unwrap_or("tweak").trim().to_ascii_lowercase();
    let mode = input.mode.as_deref().unwrap_or("sharpen").trim().to_ascii_lowercase();
    let precision = input.precision.unwrap_or(false) || mode == "expand";
    let ctx = input.context.as_deref().unwrap_or("");
    let out_l = out.to_lowercase();
    let mut issues: Vec<String> = Vec::new();

    if out.is_empty() {
        return CheckOutput { ok: false, issues: vec!["The output is empty; write the prompt.".into()] };
    }

    // 1. facts from what was said survive
    let out_nums = numbers(out);
    let out_digits: Vec<String> = {
        // every digit run, code included, for the facts check
        let mut v = Vec::new();
        let mut cur = String::new();
        for c in out.chars().chain(std::iter::once(' ')) {
            if c.is_ascii_digit() || (c == '.' && !cur.is_empty()) {
                cur.push(c);
            } else if !cur.is_empty() {
                v.push(cur.trim_end_matches('.').to_string());
                cur.clear();
            }
        }
        v
    };
    let said_nums = numbers(said);
    let mut missing_nums: Vec<String> = said_nums.iter().filter(|n| !out_digits.contains(n)).cloned().collect();
    missing_nums.dedup();
    if !missing_nums.is_empty() {
        issues.push(format!("Keep the number{} the user said: {}.", if missing_nums.len() > 1 { "s" } else { "" }, missing_nums.join(", ")));
    }
    let missing: Vec<String> = said_facts(said).into_iter().filter(|f| !out.contains(f.as_str())).collect();
    if !missing.is_empty() {
        issues.push(format!("Keep these exactly as the user said them: {}.", missing.iter().map(|m| format!("\"{m}\"")).collect::<Vec<_>>().join(", ")));
    }

    // 2a. name the what, not the how: no API, method or CSS names the user didn't say or select
    if mode != "literal" {
        let seen = format!("{}\n{}", said, ctx).to_lowercase();
        let extra: Vec<String> = impl_tokens(out).into_iter().filter(|t| !seen.contains(&t.to_lowercase())).collect();
        if !extra.is_empty() {
            issues.push(format!(
                "Remove the implementation detail{} {}: describe what the user wants and observes, and let the tool that sees the code decide how.",
                if extra.len() > 1 { "s" } else { "" },
                extra.iter().take(6).map(|t| format!("\"{t}\"")).collect::<Vec<_>>().join(", ")
            ));
        }
    }

    // 2. no invented numbers (outside code), unless values were asked for
    if !precision && mode != "literal" {
        let ctx_nums = numbers(ctx);
        let ctx_digits: Vec<&str> = ctx.split(|c: char| !c.is_ascii_digit() && c != '.').filter(|x| !x.is_empty()).collect();
        let mut extra: Vec<String> = Vec::new();
        for n in numbers(&outside_code(out)) {
            if said_nums.contains(&n) || ctx_nums.contains(&n) || ctx_digits.contains(&n.as_str()) {
                continue;
            }
            // fixes may cite versions (x.y.z) from the project
            if kind == "fix" && n.matches('.').count() >= 2 {
                continue;
            }
            if !extra.contains(&n) {
                extra.push(n);
            }
        }
        if !extra.is_empty() {
            issues.push(format!(
                "Remove the invented number{} {}: the user gave no values, so name the technique and leave the tuning to the tool.",
                if extra.len() > 1 { "s" } else { "" },
                extra.join(", ")
            ));
        }
        let _ = out_nums;
    }

    // 3. no section labels or headings outside expand mode
    if mode != "expand" {
        let mut found: Vec<String> = Vec::new();
        for line in out.lines() {
            let l = line.trim().trim_start_matches(['-', '*', '#', ' ']).trim_start_matches("**");
            if line.trim_start().starts_with('#') {
                found.push(line.trim().chars().take(30).collect());
                continue;
            }
            if let Some((label, _)) = l.split_once(':') {
                let label = label.trim().trim_end_matches("**").trim().to_lowercase();
                if LABELS.contains(&label.as_str()) {
                    found.push(format!("{}:", label));
                }
            }
        }
        if !found.is_empty() {
            issues.push(format!("Drop the section label{} ({}); write plain sentences.", if found.len() > 1 { "s" } else { "" }, found.join(", ")));
        }
    }

    if mode != "expand" && (out_l.contains("e.g.") || out_l.contains("e.g ") || out_l.contains("for example,")) {
        issues.push("Drop the \"e.g.\" or \"for example\" aside; say the options plainly in the sentence.".into());
    }

    // never name a file the user didn't say (window-title file names don't count as said)
    if GUARD2 && kind != "message" {
        let mut extra: Vec<String> = file_names(out).into_iter().filter(|f| !said.contains(f.as_str())).collect();
        extra.dedup();
        if !extra.is_empty() {
            issues.push(format!(
                "Don't name the file{} {}: the user didn't say {}. Name the part by its role (\"the navbar\", \"the hero\") and let the tool find the file.",
                if extra.len() > 1 { "s" } else { "" },
                extra.iter().map(|f| format!("\"{f}\"")).collect::<Vec<_>>().join(", "),
                if extra.len() > 1 { "them" } else { "it" }
            ));
        }
    }

    // no debugging talk on changes, no "keep" on things that don't exist yet
    if GUARD2 && matches!(kind.as_str(), "tweak" | "redesign" | "build" | "create") {
        if let Some(p) = ROOT_CAUSE.iter().find(|p| crate::router::contains_word(&out_l, p)) {
            issues.push(format!("Drop \"{p}\": nothing is broken, this is a change. Say the result wanted instead."));
        }
    }
    if GUARD2 && kind == "build" {
        if let Some(sent) = keeps_existing(&out_l) {
            issues.push(format!("Drop \"{sent}\": this is a new build, so nothing exists yet to keep."));
        }
    }

    // voice: talk to the tool, never about it
    if kind != "message" {
        let old: &[&str] = &["let the agent", "the agent should", "ask the agent", "ask you to", "let you pick", "let you choose", "let the tool", "the tool should", "ask the tool", "ask for a screenshot"];
        if let Some(p) = META.iter().filter(|p| GUARD2 || old.contains(p)).find(|p| crate::router::contains_word(&out_l, p)) {
            if p.starts_with("let you") {
                issues.push(format!("Fix the voice (\"{p}\"): the user is the one who picks, so write \"so I can pick\" (the user is \"I\", the tool is \"you\")."));
            } else {
                issues.push(format!("Fix the voice (\"{p}\"): talk to the tool as \"you\" and write the user as \"I\" or \"me\", and don't write instructions about the prompt."));
            }
        } else if let Some(p) = pick_after_offer(&out_l) {
            issues.push(format!("Fix the voice (\"{p}\"): the user picks from the options, so write \"so I can pick\" (the user is \"I\", the tool is \"you\")."));
        }
    }

    // keep content and function, never the stack: "keep the Tailwind classes unchanged" blocks the change
    if kind != "message" && mode != "literal" {
        if let Some((sent, w)) = keeps_impl(&out_l, &said.to_lowercase(), kind == "redesign") {
            issues.push(format!(
                "Drop \"{sent}\": \"{w}\" is how it's built, and freezing it blocks the change asked for. Change the look freely; if something must stay, name it by what this page shows or does, never by how it's built."
            ));
        }
    }

    // image and video tools parse parameters only with two plain hyphens
    if matches!(input.target.as_deref().unwrap_or("").to_ascii_lowercase().as_str(), "image" | "video") {
        let d = dashed_params(out);
        if !d.is_empty() {
            issues.push(format!(
                "Write the parameter{} with two plain hyphens ({}): the tool ignores a parameter after a dash.",
                if d.len() > 1 { "s" } else { "" },
                d.iter().map(|x| format!("\"--{}\" not \"{x}\"", x.chars().skip(1).collect::<String>())).collect::<Vec<_>>().join(", ")
            ));
        }
    }

    // literal mode: the user's final version after "no wait" / "actually" survives word for word
    if mode == "literal" {
        if let Some((clause, w)) = lost_correction(&said.to_lowercase(), &out_l) {
            issues.push(format!("Keep the user's correction word for word: they said \"{clause}\", so keep \"{w}\"."));
        }
    }

    // 4. no persona, no preamble, no wrapping
    if PERSONA.iter().any(|p| out_l.contains(p)) || out_l.starts_with("you are ") {
        issues.push("Remove the persona line (\"You are an expert...\"); address the tool directly.".into());
    }
    if kind != "message" && PREAMBLE.iter().any(|p| out_l.starts_with(p)) {
        issues.push("Start directly with the prompt itself: no preamble or label before it.".into());
    }
    if out.starts_with("```") || (out.len() > 2 && out.starts_with('"') && out.ends_with('"') && !said.trim_start().starts_with('"')) {
        issues.push("Don't wrap the whole prompt in quotes or a code fence.".into());
    }

    // round 2: named references, language, one check, prose
    if GUARD3 && mode != "literal" {
        let target = input.target.as_deref().unwrap_or("").to_ascii_lowercase();
        let named = crate::refs::named_references(said);
        if target == "music" {
            if let Some(n) = named.iter().find(|n| crate::refs::mentions(out, n)) {
                issues.push(format!("Music tools refuse artist names: describe the sound of {n} instead of naming it."));
            }
        } else if kind != "message" {
            let lost: Vec<&String> = named.iter().filter(|n| !crate::refs::mentions(out, n)).collect();
            if !lost.is_empty() {
                issues.push(format!(
                    "Keep the reference the user named: write {} by name and say what it means for this subject.",
                    lost.iter().map(|n| format!("\"{n}\"")).collect::<Vec<_>>().join(" and ")
                ));
            }
            if !named.is_empty() {
                if let Some(p) = ["two or three directions", "2-3 directions", "three directions", "a few directions", "alternative directions", "two or three options", "different directions"].iter().find(|p| out_l.contains(*p)) {
                    issues.push(format!("Drop \"{p}\": the user named the look, so build that one."));
                }
            }
        }
        if let Some(lang) = crate::refs::text_language(said) {
            if kind != "message" && !crate::refs::language_names(lang).iter().any(|n| out_l.contains(n)) {
                issues.push(format!("The user spoke {lang}: ask for the text in {lang}."));
            }
        }
        if check_lines(out) > 1 {
            issues.push("Use exactly one check line at the end: merge or drop the other \"show how you checked\" sentence.".into());
        }
        if kind != "message" && target != "music" && !issues.iter().any(|i| i.starts_with("Drop the section label")) {
            let labels = line_labels(out);
            if !labels.is_empty() {
                issues.push(format!("Drop the labelled sections ({}); write plain prose paragraphs.", labels.into_iter().take(4).collect::<Vec<_>>().join(", ")));
            } else if mode == "expand" && out.lines().filter(|l| { let t = l.trim_start(); t.starts_with("- ") || t.starts_with("* ") || t.starts_with("• ") }).count() >= 2 {
                issues.push("Write it as prose paragraphs, not a bullet list.".into());
            }
        }
    }

    // 4b. no ask in, no ask out: the press only reached the model out of caution.
    if input.asks == Some(false) && mode != "literal" {
        let said_l = said.to_lowercase();
        let new_q = out.contains('?') && !said.contains('?');
        let new_ask = ASK_FORMS.iter().copied().find(|w| crate::router::contains_word(&out_l, w) && !crate::router::contains_word(&said_l, w));
        if new_q || new_ask.is_some() {
            issues.push(format!(
                "{NO_ASK_ISSUE}: the user stated something ({}). Don't turn it into a request or a question; clean up their words and keep them a statement.",
                if new_q { "you added a question".to_string() } else { format!("you added \"{}\"", new_ask.unwrap_or("")) }
            ));
        }
        let cap = said.chars().count() * 2 + 60;
        if out.chars().count() > cap {
            issues.push(format!("{NO_ASK_ISSUE}: keep it about as long as what was said (under {cap} characters)."));
        }
    }

    // 5. length fits the ask
    let said_words = word_count(said);
    let chars = out.chars().count();
    let said_chars = said.chars().count();
    match mode.as_str() {
        "literal" => {
            let cap = said_chars * 13 / 10 + 40;
            if chars > cap {
                issues.push(format!("Literal mode only cleans the speech: keep it about as long as what was said (under {cap} characters)."));
            }
        }
        "expand" => {
            if chars > 3500 {
                issues.push("Trim it under 3,500 characters.".into());
            }
        }
        _ => {
            let cap = match kind.as_str() {
                "fix" => 700,
                "question" => 450,
                "agent" => 650,
                "message" => said_chars * 16 / 10 + 80,
                _ => 600,
            };
            if kind != "message" && said_words < 8 && sentence_count(out) > 3 {
                issues.push("The ask was short, so keep the prompt to at most three sentences.".into());
            } else if chars > cap {
                issues.push(format!("Too long for this kind of request: cut it under {cap} characters by dropping anything the user didn't ask for."));
            }
        }
    }

    CheckOutput { ok: issues.is_empty(), issues }
}

pub fn check_json(input: &str) -> String {
    match serde_json::from_str::<CheckInput>(input) {
        Err(e) => serde_json::json!({ "error": format!("bad input json: {e}") }).to_string(),
        Ok(i) => serde_json::to_string(&check(&i)).unwrap_or_else(|e| serde_json::json!({ "error": e.to_string() }).to_string()),
    }
}
