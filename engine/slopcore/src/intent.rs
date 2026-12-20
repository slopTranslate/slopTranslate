//! Rule-based reading of the request: kind, precision, follow-up, new build, anti-slop tier.
//! The model is the final judge of the kind: the system prompt says "detected" and lets it switch.

use crate::router::contains_word;
use crate::Context;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ReqKind {
    Fix,
    /// Refine something that exists; keep what's outside the ask.
    #[default]
    Tweak,
    /// The current look is the problem ("cheap", "generic", "AI slop", "redo"): keep content and function only.
    Redesign,
    /// Nothing exists yet: nothing to keep.
    Build,
    Question,
    Message,
    Agent,
}

impl ReqKind {
    pub fn parse(s: &str) -> Option<ReqKind> {
        match s.trim().to_ascii_lowercase().as_str() {
            "fix" => Some(ReqKind::Fix),
            // "create" is the old name (recent memory, older callers): a change to what exists.
            "tweak" | "create" => Some(ReqKind::Tweak),
            "redesign" => Some(ReqKind::Redesign),
            "build" => Some(ReqKind::Build),
            "question" => Some(ReqKind::Question),
            "message" => Some(ReqKind::Message),
            "agent" => Some(ReqKind::Agent),
            _ => None,
        }
    }
    pub fn as_str(self) -> &'static str {
        match self {
            ReqKind::Fix => "fix",
            ReqKind::Tweak => "tweak",
            ReqKind::Redesign => "redesign",
            ReqKind::Build => "build",
            ReqKind::Question => "question",
            ReqKind::Message => "message",
            ReqKind::Agent => "agent",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AntiSlop {
    /// Fixes, tweaks, questions, messages: no avoid list.
    None,
    /// The user asked for "not generic / not AI slop": name 2-4 domain patterns.
    Explicit,
    /// A new creative build with the look left open: one short line naming 2-3 defaults.
    OpenBuild,
}

const FILLER: &[&str] = &[
    "um", "uh", "so", "ok", "okay", "yo", "hey chat", "chat", "guys", "like", "and", "well", "alright", "right", "hmm", "bro", "dude", "just",
    "basically", "honestly", "listen", "look", "yeah", "oh",
];

/// Lowercase transcript with leading filler words removed.
pub fn core_text(t: &str) -> String {
    let mut s = t.trim().to_lowercase();
    loop {
        let before = s.len();
        for f in FILLER {
            if let Some(rest) = s.strip_prefix(f) {
                if rest.is_empty() || rest.starts_with(|c: char| !c.is_alphanumeric()) {
                    s = rest.trim_start_matches(|c: char| !c.is_alphanumeric()).to_string();
                }
            }
        }
        if s.len() == before {
            break;
        }
    }
    s
}

fn any_word(t: &str, words: &[&str]) -> bool {
    words.iter().any(|w| contains_word(t, w))
}

fn starts_any(t: &str, words: &[&str]) -> bool {
    words.iter().any(|w| t == *w || t.starts_with(&format!("{w} ")) || t.starts_with(&format!("{w},")))
}

const MESSAGE_APPS: &[&str] = &[
    "com.tinyspeck.slackmacgap", "com.apple.mobilesms", "com.apple.mail", "com.hnc.discord", "net.whatsapp.whatsapp", "ru.keepcoder.telegram",
    "com.microsoft.outlook", "com.microsoft.teams2", "com.apple.notes",
];
const MESSAGE_HOSTS: &[&str] = &["mail.google.com", "slack.com", "discord.com", "web.whatsapp.com", "outlook.live.com", "outlook.office.com", "web.telegram.org"];

const AGENT_WORDS: &[&str] = &[
    "swarm", "subagent", "subagents", "sub agents", "sub-agents", "agents", "parallel agents", "in parallel", "do it all", "your job is to",
    "my job is to", "worktree", "worktrees", "orchestrate", "don't ask me", "dont ask me", "without asking", "stop asking", "keep going until",
    "work on your own", "see what's going on", "see what you're doing", "spin up", "background agents",
];

const QUESTION_STARTS: &[&str] = &[
    "why", "what", "what's", "whats", "how come", "how do", "how does", "how is", "how can i", "how should", "how would", "is", "are", "does",
    "did", "should", "which", "where is", "where does", "where do", "when is", "when does", "when do", "when should", "when will", "who", "explain", "can you explain", "could you explain", "can you tell me", "any idea",
    "is there", "do you think", "would it", "wondering",
];

const FIX_WORDS: &[&str] = &[
    "broken", "broke", "breaks", "bug", "bugs", "buggy", "error", "errors", "crash", "crashes", "crashing", "fails", "failing", "failed",
    "doesn't work", "does not work", "not working", "isn't working", "stopped working", "won't", "nothing happens", "wrong", "slow", "slower",
    "faster", "lag", "laggy", "lags", "freezes", "frozen", "stuck", "loop", "loops", "undefined", "null", "exception", "white screen",
    "blank screen", "fix", "glitch", "glitchy", "flicker", "flickers", "flickering", "leak", "timeout", "misaligned", "overflow",
    "off the screen", "cut off", "keeps", "again", "regression", "404", "500", "sends me back", "doesn't", "can't", "cannot", "reset", "resets",
    "does nothing", "wasn't even touching", "not even touching", "shifted", "used to work", "flaky", "no funciona", "funktioniert nicht",
    "не работает", "ne marche pas", "ne fonctionne pas", "ishlamayapti",
];

const SOFT_FIX_WORDS: &[&str] = &[
    "smoother", "smooth", "janky", "jank", "floaty", "jumpy", "stutters", "stutter", "choppy", "unfair", "wasn't fair", "too fast", "too much",
    "too slow", "snappier", "tighter", "heavier", "lighter",
];

const BUILD_PHRASES: &[&str] = &[
    "from scratch", "build me", "build a", "build an", "create a", "create an", "make a", "make an", "make me a", "make me an", "design a",
    "design an", "start a", "new landing page", "new page", "new app", "new site", "new website", "new screen", "new game", "a landing page",
    "a website for", "a site for", "an app for", "a page for", "generate a", "generate an", "set up a", "write me", "write a", "write an",
    "draft a", "draft an", "draft me",
    // other languages: write me / make me
    "escríbeme", "escribe", "escribe un", "escribe una", "redacta", "redáctame", "hazme", "haz un", "haz una", "schreib", "schreibe",
    "schreib mir", "verfasse", "erstelle", "напиши", "написать", "составь", "сделай", "создай", "écris", "écrivez", "écris-moi", "rédige",
    "fais-moi", "crée", "yoz", "yozib ber", "yozing", "yozib", "tuzib ber",
];

/// Round 2, fix 5: feel words. With no real breakage they are a tweak (the feel wanted), never a bug hunt.
const FEEL: bool = true;

/// How it feels, not whether it works.
const FEEL_WORDS: &[&str] = &[
    "smoother", "smooth", "janky", "jank", "floaty", "floats", "float", "jumpy", "jump in weird", "stutters", "stutter", "choppy", "oomph",
    "no oomph", "flat", "feels flat", "satisfying", "not satisfying", "feels weird", "feels off", "feel weird", "stiff", "meh", "weak",
    "too fast", "too slow", "snappier", "snappy", "tighter", "heavier", "lighter", "sluggish", "mushy", "lags behind", "snaps", "clunky",
    "feels like anything", "doesn't feel", "does not feel", "feel like anything", "annoying", "responsive", "punchier", "juicy", "juice",
];

/// Something actually broken: it doesn't work, errors, crashes, gives a wrong result, or contradicts what's visible.
const BROKEN: &[&str] = &[
    "broken", "bug", "bugs", "error", "errors", "crash", "crashes", "crashing", "exception", "undefined", "null", "white screen", "blank screen",
    "404", "500", "not working", "doesn't work", "does not work", "stopped working", "fails", "failing", "failed", "nothing happens",
    "does nothing", "doesn't close", "doesn't open", "doesn't load", "doesn't save", "won't close", "won't open", "won't load", "won't save",
    "won't start", "wrong", "shifted", "wasn't even touching", "not even touching", "wasn't touching", "freezes", "frozen", "stuck",
    "sends me back", "logs me out", "used to work", "flaky", "goes through", "falls through", "off the screen", "goes off", "cut off",
    "overflow", "missing", "disappears", "duplicate", "twice", "infinite", "loop", "loops", "no funciona", "funktioniert nicht", "kaputt",
    "не работает", "сломал", "ошибка", "ne marche pas", "ne fonctionne pas", "ishlamayapti", "xato",
];

/// The feel words and the broken words that were said (for the mixed fix line).
pub fn feel_broken_words(t: &str) -> (Vec<&'static str>, Vec<&'static str>) {
    let c = core_text(t);
    let pick = |ws: &[&'static str]| {
        let mut v: Vec<&'static str> = ws.iter().copied().filter(|w| any_word(&c, &[w])).collect();
        // drop a word inside a longer one that was also said ("oomph" in "no oomph")
        let all = v.clone();
        v.retain(|w| !all.iter().any(|o| o != w && o.contains(w)));
        v.truncate(3);
        v
    };
    (pick(FEEL_WORDS), pick(BROKEN))
}

/// Feel words and nothing broken.
pub fn feel_only(t: &str) -> bool {
    let c = core_text(t);
    FEEL && any_word(&c, FEEL_WORDS) && !any_word(&c, BROKEN)
}

/// Feel words alongside something broken (the combat case): the root cause is only for the broken part.
pub fn feel_and_broken(t: &str) -> bool {
    let c = core_text(t);
    FEEL && any_word(&c, FEEL_WORDS) && any_word(&c, BROKEN)
}

/// Upgrade 2: split create into tweak, redesign and build. Off = the old single create kind.
pub const KINDS: bool = true;

/// The current look is the problem: a redesign, not a tweak.
const REDESIGN_WORDS: &[&str] = &[
    "cheap", "cheap looking", "looks cheap", "generic", "ugly", "boring", "looks bad", "looks terrible", "looks awful", "looks off", "ai slop",
    "slop", "looks like ai", "looks ai", "ai generated", "ai-generated", "ai made", "looks like a template", "templated", "cookie cutter", "cookie-cutter",
    "redo", "revamp", "redesign", "restyle", "rethink", "overhaul", "outdated", "dated", "amateur", "amateurish", "bland", "lifeless", "hate how",
    "hate the look", "start over", "from the ground up", "vibe coded", "vibecoded",
];

/// Real breakage: a request with these is a fix even when it also says "build" or "make a".
const HARD_BUG_WORDS: &[&str] = &[
    "broken", "bug", "bugs", "error", "errors", "crash", "crashes", "crashing", "exception", "undefined", "null", "white screen", "blank screen",
    "404", "500", "not working", "doesn't work", "stopped working", "fails", "failing",
];

const LOOK_WORDS: &[&str] = &[
    "style", "styled", "dark", "light mode", "minimal", "minimalist", "clean", "premium", "playful", "brutalist", "retro", "editorial", "luxury",
    "bold", "colors", "colours", "palette", "font", "fonts", "vibe", "moody", "cozy", "neon", "cinematic", "aesthetic", "modern", "sleek",
    "glassy", "pastel", "monochrome", "black and white", "colorful", "cute", "elegant", "futuristic", "vintage", "techy", "warm", "cold",
];

const LIKE_FILLER: &[&str] = &[
    "the", "that", "this", "it", "it's", "you", "just", "really", "kind", "kinda", "sort", "sorta", "something", "some", "um", "uh", "and",
    "so", "i", "i'm", "when", "maybe", "actually", "literally", "a", "an", "if", "to", "he", "she", "they", "we", "make", "not", "there",
    "what", "how", "is", "jump", "jumps", "go", "goes", "hit", "hits", "when", "where", "make", "do", "does", "have", "has", "get", "gets",
    "want", "need", "feel", "feels", "look", "looks", "he's", "she's", "they", "was", "were", "click", "move", "moves", "just", "super",
    "totally", "nothing", "everything", "all", "every", "one", "two", "three", "stuff", "things",
];

const EXPLICIT_SLOP: &[&str] = &[
    "ai slop", "not slop", "looks like slop", "less slop", "sloppy looking", "not generic", "too generic", "generic", "looks generic", "unique", "not template", "template", "templated",
    "looks like a template", "cookie cutter", "cookie-cutter", "looks ai", "looks like ai", "ai-generated", "ai generated", "ai made",
    "vibe coded", "vibecoded", "not boring", "stand out", "original",
];

const PRECISION_WORDS: &[&str] = &[
    "tune", "tuning", "exact", "exactly", "exact values", "the values", "numbers", "what numbers", "how much", "how many", "precise", "precisely", "pixels",
    "milliseconds", "in ms", "in px", "measurements", "specific values", "by how much",
];

/// The user asked for values: dictionary numbers may stay.
pub fn wants_precision(t: &str) -> bool {
    any_word(&t.to_lowercase(), PRECISION_WORDS)
}

pub fn explicit_anti_slop(t: &str) -> bool {
    any_word(&t.to_lowercase(), EXPLICIT_SLOP)
}

pub fn is_new_build(t: &str) -> bool {
    let c = core_text(t);
    any_word(&c, BUILD_PHRASES) || starts_any(&c, &["build", "create", "design", "generate"])
}

/// The user named a look: a style word or "like <something>" that isn't filler.
pub fn look_given(t: &str) -> bool {
    let l = t.to_lowercase();
    if any_word(&l, LOOK_WORDS) {
        return true;
    }
    let words: Vec<&str> = l.split(|c: char| c.is_whitespace() || c == ',').filter(|w| !w.is_empty()).collect();
    words.windows(2).any(|w| {
        let next = w[1].trim_matches(|c: char| !c.is_alphanumeric() && c != '\'');
        w[0] == "like" && next.len() >= 3 && !LIKE_FILLER.contains(&next)
    })
}

/// Something is actually broken ("doesn't close", "used to work", "sends me back"): the first such phrase said.
pub fn broken_hit(t: &str) -> Option<&'static str> {
    BROKEN.iter().copied().find(|w| contains_word(t, w))
}

/// Starts like a question ("why", "how do", "is there", "explain").
pub fn is_question_start(core: &str) -> bool {
    starts_any(core, QUESTION_STARTS)
}

/// Lists that mean the user wants something: problems, feel, looks, redesign, precision, agents, builds.
const ASK_LISTS: &[&[&str]] = &[FIX_WORDS, SOFT_FIX_WORDS, FEEL_WORDS, BROKEN, REDESIGN_WORDS, LOOK_WORDS, EXPLICIT_SLOP, PRECISION_WORDS, AGENT_WORDS, BUILD_PHRASES];

/// The first ask word said (lowercased text), for the route gate.
pub fn ask_hit(t: &str) -> Option<&'static str> {
    ASK_LISTS.iter().flat_map(|l| l.iter().copied()).find(|w| contains_word(t, w))
}

/// One token that is an ask word on its own.
pub fn ask_word(tok: &str) -> bool {
    ASK_LISTS.iter().any(|l| l.contains(&tok))
}

/// A polite request anywhere in the press: a sentence that opens with "can you" / "could you" + an action
/// ("can can you make it bouncy?", "... Can you do that?"), or a wish ("I want a website that..."). These ask for
/// work, so they get the plus line; "can you explain / tell me / hear me" stay questions.
fn polite_ask(c: &str) -> bool {
    const ASKS: &[&str] = &["can you", "could you", "would you", "will you", "can we", "could we"];
    const NOT_WORK: &[&str] = &["explain", "tell", "hear", "see", "remember", "help me understand", "check if", "confirm"];
    const WISHES: &[&str] = &["i want", "i wanna", "we want", "i'd like", "i would like", "we'd like", "i need you to", "i want you to"];
    if WISHES.iter().any(|w| contains_word(c, w)) {
        return true;
    }
    c.split(|ch: char| matches!(ch, '.' | '!' | '?' | ';' | '\n')).any(|sentence| {
        let mut t = core_text(sentence);
        // A stutter ("can can you") is one ask.
        while let Some(r) = t.strip_prefix("can can ") {
            t = format!("can {r}");
        }
        ASKS.iter().any(|a| {
            t.strip_prefix(&format!("{a} ")).is_some_and(|rest| !NOT_WORK.iter().any(|n| rest.starts_with(n)))
        })
    })
}

/// Rule-based kind. Returns (kind, confident). Not confident means "create by default".
pub fn detect_kind(t: &str, ctx: &Context, domains: &[String], target: &str) -> (ReqKind, bool) {
    let c = core_text(t);
    let bundle = ctx.bundle_id.as_deref().unwrap_or("").to_lowercase();
    let host = ctx.url.as_deref().and_then(crate::router::url_host_path).map(|(h, _)| h).unwrap_or_default();
    let in_message_app = MESSAGE_APPS.contains(&bundle.as_str()) || MESSAGE_HOSTS.iter().any(|h| host == *h || host.ends_with(&format!(".{h}")));
    let greeting = starts_any(&c, &["hey", "hi", "hello", "dear", "thanks", "thank you"]) && !starts_any(&c, &["hey chat", "hey guys"]);
    if in_message_app || (greeting && domains.iter().any(|d| d == "writing")) {
        return (ReqKind::Message, true);
    }
    if domains.iter().any(|d| d == "agents") || any_word(&c, AGENT_WORDS) {
        return (ReqKind::Agent, true);
    }
    let asks = c.trim_end().ends_with('?') || starts_any(&c, QUESTION_STARTS) || any_word(&c, &["what do you think", "is it possible", "any idea why", "why is", "why does", "why do"]);
    let imperative = (starts_any(&c, &["can you", "could you", "would you", "will you", "please", "make", "fix", "add", "change"]) || polite_ask(&c))
        && !any_word(&c, &["explain", "tell me why", "tell me how"]);
    if asks && !imperative {
        return (ReqKind::Question, true);
    }
    if matches!(target, "image" | "video" | "music") {
        return (ReqKind::Build, true);
    }
    if !KINDS {
        let created = is_new_build(t) || starts_any(&c, &["make", "add", "give", "redesign", "restyle", "write", "animate"]);
        if any_word(&c, FIX_WORDS) || (any_word(&c, SOFT_FIX_WORDS) && !look_given(&c) && !any_word(&c, &["look", "looks", "feel like", "feels like"])) {
            return (ReqKind::Fix, true);
        }
        return (if is_new_build(t) { ReqKind::Build } else { ReqKind::Tweak }, created);
    }
    // Something new, unless it's really about breakage ("build me a fix for the crash").
    if is_new_build(t) && !any_word(&c, HARD_BUG_WORDS) {
        return (ReqKind::Build, true);
    }
    if any_word(&c, REDESIGN_WORDS) && !any_word(&c, HARD_BUG_WORDS) {
        return (ReqKind::Redesign, true);
    }
    // A feel tweak ("janky", "no oomph", "floaty", "fix it" included) is a change, not a bug hunt.
    if feel_only(t) {
        return (ReqKind::Tweak, true);
    }
    if feel_and_broken(t) {
        return (ReqKind::Fix, true);
    }
    // Hard symptoms are fixes. Soft feel words ("smoother", "floaty") are fixes only when no look is being asked for.
    if any_word(&c, FIX_WORDS) {
        return (ReqKind::Fix, true);
    }
    if any_word(&c, SOFT_FIX_WORDS) && !look_given(&c) && !any_word(&c, &["look", "looks", "feel like", "feels like"]) {
        return (ReqKind::Fix, true);
    }
    let changed = starts_any(&c, &["make", "add", "give", "change", "turn", "move", "put", "swap", "write", "animate", "can you make", "could you make"]);
    (ReqKind::Tweak, changed)
}

const HEDGE_TAILS: &[&str] = &["or something", "or whatever", "or anything", "or something like that", "or sth"];
const HEDGE_HEADS: &[&str] = &["kinda like", "kind of like", "sort of like", "sorta like", "something like", "some kind of", "some sort of", "maybe like"];
const HEDGE_SKIP: &[&str] = &["like", "a", "an", "the", "some", "kinda", "just", "maybe", "um", "uh", "more", "and", "it", "that", "this"];

/// Example words the user hedged ("like morph or something", "kinda like a bounce"): hints of a category, not orders.
pub fn hedged_words(t: &str) -> Vec<String> {
    let l = t.to_lowercase();
    let toks: Vec<&str> = l.split(|c: char| c.is_whitespace()).filter(|w| !w.is_empty()).collect();
    let clean = |w: &str| w.trim_matches(|c: char| !c.is_alphanumeric() && c != '-' && c != '\'').to_string();
    let mut out: Vec<String> = Vec::new();
    for i in 0..toks.len() {
        // "... X or something": up to two words before, stopping at a comma or skip word
        for tail in HEDGE_TAILS {
            let tw: Vec<&str> = tail.split(' ').collect();
            if i + tw.len() <= toks.len() && (0..tw.len()).all(|k| clean(toks[i + k]) == tw[k]) && i > 0 {
                let mut words: Vec<String> = Vec::new();
                let mut j = i;
                while j > 0 && words.len() < 2 {
                    j -= 1;
                    let w = clean(toks[j]);
                    if HEDGE_SKIP.contains(&w.as_str()) || w.is_empty() || toks[j].ends_with(',') && !words.is_empty() {
                        break;
                    }
                    words.insert(0, w);
                    if toks[j].ends_with(',') {
                        break;
                    }
                }
                if !words.is_empty() {
                    out.push(words.join(" "));
                }
            }
        }
        // "kinda like X": up to two words after, stopping at a comma
        for head in HEDGE_HEADS {
            let hw: Vec<&str> = head.split(' ').collect();
            if i + hw.len() < toks.len() && (0..hw.len()).all(|k| clean(toks[i + k]) == hw[k]) {
                let mut words: Vec<String> = Vec::new();
                let mut j = i + hw.len();
                while j < toks.len() && words.len() < 2 {
                    let w = clean(toks[j]);
                    if w.is_empty() || (HEDGE_SKIP.contains(&w.as_str()) && !words.is_empty()) || w == "or" {
                        break;
                    }
                    if !HEDGE_SKIP.contains(&w.as_str()) {
                        words.push(w);
                    }
                    if toks[j].ends_with(',') {
                        break;
                    }
                    j += 1;
                }
                if !words.is_empty() {
                    out.push(words.join(" "));
                }
            }
        }
    }
    out.sort();
    out.dedup();
    out
}

pub fn anti_slop_tier(t: &str, kind: ReqKind, open_builds: bool) -> AntiSlop {
    if matches!(kind, ReqKind::Question | ReqKind::Message) {
        return AntiSlop::None;
    }
    if explicit_anti_slop(t) {
        return AntiSlop::Explicit;
    }
    if open_builds && matches!(kind, ReqKind::Build | ReqKind::Agent) && is_new_build(t) && !look_given(t) {
        return AntiSlop::OpenBuild;
    }
    AntiSlop::None
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct Recent {
    pub said: String,
    #[serde(default)]
    pub output: String,
    #[serde(default)]
    pub domains: Vec<String>,
    #[serde(default)]
    pub kind: Option<String>,
    #[serde(default)]
    pub age_s: Option<f64>,
}

/// Seconds after which a previous request no longer counts.
pub const FOLLOW_UP_MAX_AGE_S: f64 = 600.0;

const FOLLOW_STARTS: &[&str] = &[
    "now", "also", "and", "then", "again", "more", "less", "make it", "make them", "make that", "make this", "do the same", "same",
    "the other", "the rest", "what about", "but", "actually", "instead", "too", "even", "a bit", "a little", "bit more", "undo", "revert",
    "go back", "keep", "try", "nope", "no,", "not quite", "still", "slightly", "do that", "do it", "now do",
];
const PRONOUNS: &[&str] = &["it", "that", "this", "them", "those", "these", "one", "ones", "he", "she", "they"];

/// The most recent usable previous request, if this transcript reads as a follow-up to it.
pub fn follow_up<'a>(t: &str, recent: &'a [Recent], own_top_score: f32) -> Option<&'a Recent> {
    let prev = recent
        .iter()
        .filter(|r| !r.said.trim().is_empty() && r.age_s.map(|a| a <= FOLLOW_UP_MAX_AGE_S).unwrap_or(true))
        .min_by(|a, b| a.age_s.unwrap_or(0.0).partial_cmp(&b.age_s.unwrap_or(0.0)).unwrap_or(std::cmp::Ordering::Equal))?;
    let c = core_text(t);
    let words = c.split_whitespace().count();
    if words == 0 || words > 14 {
        return None;
    }
    let marker = starts_any(&c, FOLLOW_STARTS);
    let pronoun = any_word(&c, PRONOUNS);
    let comparative = c.split_whitespace().any(|w| {
        let w = w.trim_matches(|ch: char| !ch.is_alphanumeric());
        w.len() > 4 && (w.ends_with("ier") || w.ends_with("er")) && !matches!(w, "never" | "other" | "player" | "under" | "over" | "after" | "header" | "footer" | "user" | "server" | "water" | "paper" | "number" | "border" | "corner" | "center" | "layer" | "folder" | "render" | "filter" | "slider" | "trigger" | "whether" | "either" | "together" | "answer" | "computer" | "order" | "power" | "remember" | "summer" | "winter" | "poster" | "cover" | "character" | "monster" | "finger" | "spider" | "timer" | "banner" | "letter" | "ever" | "however" | "whatever")
    });
    let weak_own = own_top_score < crate::router::TOP_THRESHOLD;
    if marker || (weak_own && (pronoun || comparative)) || (comparative && pronoun) {
        Some(prev)
    } else {
        None
    }
}
