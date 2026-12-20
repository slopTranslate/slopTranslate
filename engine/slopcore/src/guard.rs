//! Pre-paste guard: a few cheap checks that protect meaning (well under 1 ms).
//!
//! `check(said, output, ...)` -> `{ok, issues[]}`. Six checks, each phrased as a correction the model can act on:
//! 1. invented facts (numbers, file names, code names the user didn't say)
//! 2. a question turned into an order, or a request added where none was made
//! 3. a lost only / not / never / always
//! 4. a meta leak (talking about the transcript, the user or the rewrite; preamble; labels; persona)
//! 5. the wrong language
//! 6. far longer than what was said
//! Issues starting with `MEANING_ISSUE` mean the meaning changed: after the one retry the caller falls back to the
//! user's cleaned words.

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
    /// The route gate heard a request (default true). False: the output must not add a request.
    #[serde(default)]
    pub asks: Option<bool>,
    /// What was added on top of the cleaned words: none | line | brief | format (default: from mode and target).
    #[serde(default)]
    pub plus: Option<String>,
}

/// Every issue that means the meaning changed starts with this, so callers can fall back to the cleaned words.
pub const MEANING_ISSUE: &str = "Meaning changed";
/// Older name, kept for callers.
pub const NO_ASK_ISSUE: &str = MEANING_ISSUE;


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



// ---------- the six checks ----------

/// Tag questions and fillers that end in a question mark without asking anything ("right?", "yeah?").
const TAGS: &[&str] = &["right?", "yeah?", "yes?", "you know?", "okay?", "ok?", "huh?", "no?", "correct?", "eh?", "innit?", "alright?", "maybe?", "or something?", "not sure?", "i guess?", "i think?"];

/// A question was asked. In a request, a tag ("we start cooking, right?") is a tic, not a question; in talk,
/// "it was straight dictation, right?" asks for a yes or no, so it counts.
pub fn asks_question(said: &str, request: bool) -> bool {
    let mut l = said.to_lowercase().replace(['\u{2019}', '\u{2018}'], "'");
    if request {
        for t in TAGS {
            l = l.replace(&format!(", {t}"), ".").replace(&format!(" {t}"), ".");
        }
    }
    l.contains('?')
}

const CORRECTIONS: &[&str] = &["no wait", "wait no", "actually no", "no actually", "actually", "i mean", "scratch that", "or rather", "sorry"];

/// What was said after the last self-correction marker: the words that count.
fn final_version(said_l: &str) -> &str {
    let mut cut = 0;
    for m in CORRECTIONS {
        if let Some(i) = said_l.rfind(m) {
            cut = cut.max(i + m.len());
        }
    }
    &said_l[cut..]
}

fn negations(l: &str) -> usize {
    l.split(|c: char| !(c.is_alphanumeric() || c == '\''))
        .filter(|w| matches!(*w, "not" | "never" | "nothing" | "none" | "nobody" | "nowhere" | "without" | "neither" | "nor") || (w.ends_with("n't") && w.len() > 3))
        .count()
}

fn words(s: &str) -> usize {
    s.split_whitespace().filter(|w| w.chars().any(|c| c.is_alphanumeric())).count()
}

const META: &[&str] = &[
    "the transcript", "this transcript", "the spoken input", "spoken input", "the speaker", "the user said", "the user wants", "the user's",
    "the user is", "cleaned text", "cleaned version", "cleaned-up", "rewritten", "the dictation says", "expert line",
    "the original text", "original wording", "as requested",
];

const FORMAT_TARGETS: &[&str] = &["image", "video", "music"];

pub fn check(input: &CheckInput) -> CheckOutput {
    let said = input.said.trim();
    let out = input.output.trim();
    let mut issues: Vec<String> = Vec::new();
    if out.is_empty() {
        return CheckOutput { ok: false, issues: vec!["The answer is empty. Write the cleaned text.".into()] };
    }
    let said_l = said.to_lowercase().replace(['\u{2019}', '\u{2018}'], "'");
    let out_l = out.to_lowercase().replace(['\u{2019}', '\u{2018}'], "'");
    let ctx = input.context.as_deref().unwrap_or("");
    let target = input.target.as_deref().unwrap_or("");
    let mode = input.mode.as_deref().unwrap_or("sharpen");
    let kind = input.kind.as_deref().unwrap_or("");
    let plus = match input.plus.as_deref() {
        Some(p) if !p.is_empty() => p.to_string(),
        _ if mode == "literal" => "none".into(),
        _ if FORMAT_TARGETS.contains(&target) || kind == "message" => "format".into(),
        _ => "line".into(),
    };
    let format = plus == "format";
    let media = format && FORMAT_TARGETS.contains(&target);

    // 1. Invented facts: numbers, file names and code names nobody said or showed.
    if !input.precision.unwrap_or(false) {
        let seen: Vec<String> = numbers(&outside_code(said)).into_iter().chain(numbers(ctx)).collect();
        // Midjourney parameters ("--ar 16:9", "--v 7") are format, not facts.
        let out_np: String = out.split_whitespace().scan(false, |param, w| {
            let skip = *param;
            *param = w.starts_with("--");
            Some(if skip || w.starts_with("--") { "" } else { w })
        }).collect::<Vec<_>>().join(" ");
        let said_words: Vec<String> = said_l.split_whitespace().map(|w| w.trim_matches(|c: char| !c.is_alphanumeric()).to_string()).collect();
        let new: Vec<String> = numbers(&outside_code(&out_np))
            .into_iter()
            .filter(|n| !seen.contains(n) && !spoken_number(n, &said_words))
            .collect();
        if let Some(n) = new.first() {
            issues.push(format!("Don't add numbers nobody said (\"{n}\"). Use words, or leave it out."));
        }
    }
    let said_files = said_facts(said);
    for f in file_names(out) {
        if !said_files.iter().any(|s| s.eq_ignore_ascii_case(&f)) && !said_l.contains(&f.to_lowercase()) {
            issues.push(format!("Don't name the file `{f}`: nobody said it. Name the thing by its role."));
            break;
        }
    }
    if !format {
        let said_impl: Vec<String> = impl_tokens(said).into_iter().chain(impl_tokens(ctx)).map(|t| t.to_lowercase()).collect();
        if let Some(t) = impl_tokens(out).into_iter().find(|t| !said_impl.contains(&t.to_lowercase()) && !said_l.contains(&t.to_lowercase())) {
            issues.push(format!("Don't add code or implementation names nobody said (`{t}`): name what it should do, not how."));
        }
    }

    // 2. Sentence type: a question stays a question; nothing asked stays nothing asked.
    if !media && asks_question(said, input.asks.unwrap_or(true)) && !out.contains('?') && kind != "message" {
        issues.push(format!("{MEANING_ISSUE}: they asked a question, so it must stay a question. Keep their question in their words, with its question mark."));
    }
    if !format && !input.asks.unwrap_or(true) && plus == "none" {
        const ADDED: &[&str] = &["can you", "could you", "please", "make sure", "explain", "investigate", "find out", "tell me", "show me", "i want you to"];
        if let Some(a) = ADDED.iter().find(|a| crate::router::contains_word(&out_l, a) && !crate::router::contains_word(&said_l, a)) {
            issues.push(format!("{MEANING_ISSUE}: they didn't ask for anything here, so don't add \"{a}\". Keep their statement as a statement."));
        }
    }

    // 3. Lost only / not / never / always (in the final version of what was said).
    if !media {
        let fin = final_version(&said_l);
        for w in ["only", "never", "always"] {
            if crate::router::contains_word(fin, w) && !crate::router::contains_word(&out_l, w) {
                issues.push(format!("{MEANING_ISSUE}: they said \"{w}\" and it is gone. Put it back where they said it."));
            }
        }
        // "I don't know" and "don't you think" are hedges a cleanup may drop; they carry no negation of the ask.
        let fin_n = fin.replace("i don't know", "").replace("i dunno", "").replace("don't you think", "").replace("i don't think so", "");
        if negations(&fin_n) > 0 && negations(&out_l) == 0 {
            issues.push(format!("{MEANING_ISSUE}: they said \"not\" (or \"don't\", \"never\") and the negation is gone. Keep it."));
        }
    }

    // 3b. Same person: they spoke as "I" and the text now says "you" instead ("le conocí" -> "lo conociste").
    if !media && person_shift(&said_l, &out_l) {
        issues.push(format!("{MEANING_ISSUE}: they spoke as \"I\" and the text now says \"you\". Keep their person: what they did stays theirs."));
    }
    // 3c. A number they said is gone ("like 8 seconds"). Not a meaning fallback: a self-correction can drop one.
    if !CORRECTIONS.iter().any(|m| said_l.contains(m)) {
        let out_words: Vec<String> = out_l.split_whitespace().map(|w| w.trim_matches(|c: char| !c.is_alphanumeric()).to_string()).collect();
        let kept = numbers(&out_l);
        if let Some(n) = numbers(&outside_code(said)).into_iter().find(|n| !kept.contains(n) && !spoken_number(n, &out_words)) {
            issues.push(format!("Keep every number they said: \"{n}\" is gone. Put it back where they said it."));
        }
    }

    // 3d. An image or video prompt keeps the reference they named ("kinda blade runner", "like an apple ad").
    if media && target != "music" {
        if let Some(r) = crate::refs::named_references(said).into_iter().find(|r| !out_l.contains(&r.to_lowercase())) {
            issues.push(format!("Keep the reference they named (\"{r}\"): it is the look they want."));
        }
    }

    // 3e. A tag question keeps its comma: "it wasn't at all, right?" is not "wasn't at all right?" (rp35).
    if let Some(tag) = lost_tag_comma(&said_l, &out_l) {
        issues.push(format!("Keep the comma before the tag question (\", {tag}?\"): without it the question means something else. Keep what they observed in it."));
    }
    // 3f. A song keeps its topic ("about driving at night", ho06): the style line alone loses it.
    if target == "music" {
        if let Some(t) = song_topic(&said_l).filter(|t| !t.split_whitespace().filter(|w| w.len() > 3).all(|w| out_l.contains(&crate::stem(w)))) {
            issues.push(format!("Keep what the song is about (\"about {t}\"): end the style line with it."));
        }
    }
    // 3g. The expert line is one sentence, not a list (up12).
    if plus == "line" {
        let list = |s: &str| s.lines().filter(|l| { let t = l.trim_start(); t.starts_with("- ") || t.starts_with("* ") || t.starts_with("• ") }).count();
        let lines = |s: &str| s.lines().filter(|l| !l.trim().is_empty()).count();
        // Their words, the options and the check: three lines at most on top of what they said.
        if list(out) > list(said) || lines(out) > lines(said) + 3 {
            issues.push("Write the options as one sentence after their words (\"Options that fit: a, b, c.\"), not a list.".into());
        }
    }

    // 4. Meta leak: talking about the transcript, the user or the rewrite; preamble; labels; persona.
    if let Some(m) = META.iter().find(|m| out_l.contains(*m) && !said_l.contains(*m)) {
        issues.push(format!("Write the text itself, in their voice (\"I\", \"we\"). Don't talk about it (\"{m}\")."));
    }
    if let Some(p) = PREAMBLE.iter().find(|p| out_l.starts_with(*p) && !said_l.contains(*p)) {
        issues.push(format!("No preamble (\"{p}\"): output only the text."));
    }
    if let Some(p) = PERSONA.iter().find(|p| out_l.contains(*p) && !said_l.contains(*p)) {
        issues.push(format!("No role line (\"{p}\")."));
    }
    if !format {
        for line in outside_code(out).lines() {
            let t = line.trim().trim_start_matches(['-', '*', '#', ' ']).trim_start_matches("**").to_lowercase();
            if let Some((label, _)) = t.split_once(':') {
                let label = label.trim().trim_end_matches("**");
                if LABELS.contains(&label) {
                    issues.push(format!("No labels like \"{label}:\". Plain sentences."));
                    break;
                }
            }
        }
    }

    // 5. Language: their own words stay in the language they spoke; media prompts are written in English.
    let spoke = crate::refs::spoken_language(said);
    let wrote = crate::refs::spoken_language(out);
    if media {
        if let Some(l) = wrote {
            issues.push(format!("Write the prompt in English, not {l}. Quoted lyrics or on-screen text stay as said."));
        }
    } else if words(said) >= 4 {
        match (spoke, wrote) {
            (Some(l), None) if !said_l.contains("in english") => issues.push(format!("They spoke {l}: keep the text in {l}.")),
            (None, Some(l)) => issues.push(format!("They spoke English: keep the text in English, not {l}.")),
            _ => {}
        }
    }

    // 6. Length: cleaning only shrinks; one expert line adds a sentence; a brief adds a few.
    let (sw, ow) = (words(said) as f64, words(out) as f64);
    let cap = match plus.as_str() {
        "none" => sw * 1.15 + 12.0,
        "line" => sw * 1.15 + 48.0,
        "brief" => sw * 1.2 + 130.0,
        _ if kind == "message" => sw * 1.6 + 30.0,
        _ => (sw * 4.0).max(140.0),
    };
    if ow > cap {
        issues.push(format!(
            "Too long ({} words for {} said). {}",
            ow as usize,
            sw as usize,
            match plus.as_str() {
                "none" => "Clean their words only: drop filler, add nothing.",
                "line" => "Their cleaned words plus at most one short sentence of options.",
                _ => "Cut it to what matters.",
            }
        ));
    }
    CheckOutput { ok: issues.is_empty(), issues }
}

/// First- and second-person words in the languages the app hears most.
const FIRST_PERSON: &[&str] = &[
    "i", "i'm", "i've", "i'd", "i'll", "me", "my", "mine", "myself", "yo", "mi", "mis", "conmigo", "ich", "mich", "mir", "mein", "meine",
    "meinen", "meinem", "meiner", "je", "j'ai", "moi", "mon", "ma", "mes", "я", "мне", "меня", "мой", "моя", "моё", "мои", "моего", "моей", "моим",
];
const SECOND_PERSON: &[&str] = &[
    "you", "you're", "you've", "you'd", "you'll", "your", "yours", "yourself", "tú", "tu", "tus", "te", "ti", "contigo", "du", "dich", "dir",
    "dein", "deine", "deinen", "deinem", "deiner", "toi", "ta", "tes", "ты", "тебе", "тебя", "твой", "твоя", "твоё", "твои", "твоего", "твоей",
];

fn person_words(l: &str, list: &[&str]) -> Vec<String> {
    // The pack check clause ("... before you call it done") is ours, not a person shift.
    let l = l.replace("before you call it done", "");
    l.split(|c: char| !(c.is_alphanumeric() || c == '\''))
        .filter(|w| !w.is_empty())
        .filter(|w| list.contains(w))
        .map(|w| w.to_string())
        .collect()
}

/// They spoke as "I" (or "me", "my"), the text has no first person left, and a "you" appeared that they never said.
pub fn person_shift(said_l: &str, out_l: &str) -> bool {
    let said_first = person_words(said_l, FIRST_PERSON);
    let said_second = person_words(said_l, SECOND_PERSON);
    !said_first.is_empty() && person_words(out_l, FIRST_PERSON).is_empty() && person_words(out_l, SECOND_PERSON).iter().any(|w| !said_second.contains(w))
}

/// "123" said as "one two three" or "a hundred and twenty three" counts as said (spoken digits).
fn spoken_number(n: &str, said_words: &[String]) -> bool {
    const W: &[(&str, &str)] = &[("0", "zero"), ("1", "one"), ("2", "two"), ("3", "three"), ("4", "four"), ("5", "five"), ("6", "six"), ("7", "seven"), ("8", "eight"), ("9", "nine"), ("10", "ten"), ("12", "twelve"), ("20", "twenty"), ("30", "thirty"), ("50", "fifty"), ("100", "hundred")];
    let digit_words = n.chars().all(|c| c.is_ascii_digit()) && n.chars().all(|d| W.iter().any(|(k, w)| k.len() == 1 && k.starts_with(d) && said_words.iter().any(|s| s == w)));
    digit_words || W.iter().any(|(k, w)| *k == n && said_words.iter().any(|s| s == w))
}

/// Tag questions that change meaning without their comma ("at all, right?" vs "at all right?").
const COMMA_TAGS: &[&str] = &["right", "correct", "yeah", "no", "ok", "okay", "yes", "true"];

/// They said ", right?" and the text has "right?" with the comma gone (a dash or a new sentence is fine).
pub fn lost_tag_comma(said_l: &str, out_l: &str) -> Option<&'static str> {
    COMMA_TAGS.iter().copied().find(|t| {
        let tagged = format!(", {t}?");
        if !said_l.contains(&tagged) {
            return false;
        }
        let bare = format!(" {t}?");
        out_l.match_indices(&bare).any(|(i, _)| {
            let before = out_l[..i].trim_end();
            !(before.ends_with(',') || before.ends_with('\u{2014}') || before.ends_with('-') || before.ends_with(['.', '?', '!', ':', ';']))
        })
    })
}

/// "a song ... about driving at night, upbeat" -> "driving at night" (up to five words, to the next comma).
pub fn song_topic(said_l: &str) -> Option<String> {
    let i = said_l.find(" about ")?;
    let rest = &said_l[i + 7..];
    let end = rest.find([',', '.', ';', '?', '!']).unwrap_or(rest.len());
    let t: Vec<&str> = rest[..end].split_whitespace().take(5).collect();
    (!t.is_empty() && !matches!(t[0], "it" | "that" | "this")).then(|| t.join(" "))
}

pub fn check_json(input: &str) -> String {
    match serde_json::from_str::<CheckInput>(input) {
        Err(e) => serde_json::json!({ "error": format!("bad input json: {e}") }).to_string(),
        Ok(i) => serde_json::to_string(&check(&i)).unwrap_or_else(|e| serde_json::json!({ "error": e.to_string() }).to_string()),
    }
}
