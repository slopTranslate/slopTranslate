//! Route gate: what does this press need? Pure, rule based, a few microseconds.
//!
//! - `as_said`: nothing to clean ("1, 2, 3", "yes", "option B", "test test", a lone name or link). No model call;
//!   the app pastes `as_said_text`.
//! - `clean`: talk, not a request: questions, status checks, opinions, approvals with reasons, facts. The base:
//!   the user's own words, cleaned. Most real presses land here.
//! - `translate`: a real request (make, fix, change, build), or a problem stated in a pack's field. Still the
//!   user's words first; the expert line is added only when a pack has words for it.
//!
//! Both clean and translate start from the same cleaned words, so a wrong call costs at most one optional line.

use crate::intent;
use crate::router::contains_word;
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Route {
    AsSaid,
    Clean,
    #[default]
    Translate,
}

impl Route {
    pub fn as_str(self) -> &'static str {
        match self {
            Route::AsSaid => "as_said",
            Route::Clean => "clean",
            Route::Translate => "translate",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Gate {
    pub route: Route,
    /// Short reason, for evals and logs ("choice", "approval", "statement", "ask: verb make", ...).
    pub reason: String,
    /// The text to paste on `as_said` (local cleanup; spoken number lists become digits).
    pub text: Option<String>,
    /// An explicit ask was heard (question, wish, verb, problem or feel word). False also on translate when the
    /// press only stayed there out of caution (domain words, other language, no statement shape): the guard then
    /// rejects outputs that invent a request.
    pub asks: bool,
}

// ---------- vocabulary ----------

/// Whole-reply phrases: approvals, refusals, go-aheads, thanks, mic checks. Matched as token sequences.
const REPLIES: &[&str] = &[
    // English
    "yes", "yeah", "yep", "yup", "ya", "yea", "y", "no", "nope", "nah", "n", "ok", "okay", "k", "sure", "go", "go ahead", "go for it", "go on",
    "do it", "do that", "continue", "keep going", "carry on", "proceed", "lock in", "lock it in", "lock that in", "locked", "locked in",
    "sounds good", "sounds great", "sounds right", "looks good", "looks great", "lgtm", "ship it", "send it", "perfect", "great", "nice",
    "cool", "awesome", "thanks", "thank you", "thx", "done", "approved", "approve", "agreed", "agree", "correct", "right", "exactly",
    "that's right", "thats right", "that's it", "that works", "works for me", "fine", "all good", "good", "yes please", "no thanks",
    "please", "stop", "wait", "hold on", "cancel", "skip", "next", "deal", "absolutely", "definitely", "of course", "for sure", "got it",
    "alright", "all right", "true", "false", "same", "same here", "me too", "totally", "makes sense", "fair", "fair enough", "understood",
    "confirmed", "confirm", "accept", "accepted", "allow", "deny", "always", "never mind", "nevermind", "that one", "this one", "both",
    "neither", "either", "none", "all", "all of them", "all of those", "any", "whatever", "whichever", "your call", "you decide",
    "up to you", "you pick", "good call", "let's go", "lets go", "let's do it", "lets do it", "let's do that", "go go", "yes yes", "hmm",
    "um", "uh", "so", "oh", "well", "like", "just", "and", "it works", "it works now", "works now", "all done", "that's fine",
    // mic checks and counting
    "test", "testing", "test test", "testing testing", "mic check", "check", "check check", "can you hear me", "do you hear me",
    "is this on", "hello", "hi", "hey", "hello hello", "one two", "one two three",
    // Spanish, Portuguese, Italian
    "sí", "si", "vale", "claro", "dale", "de acuerdo", "gracias", "perfecto", "listo", "sim", "não", "nao", "obrigado", "certo", "va bene",
    "grazie", "esatto",
    // German
    "ja", "nein", "genau", "passt", "gut", "danke", "weiter", "mach weiter", "alles klar", "stimmt", "richtig", "los", "klar",
    // French
    "oui", "non", "d'accord", "merci", "vas-y", "vas y", "parfait", "exactement", "c'est bon", "ça marche", "ca marche", "continue",
    // Russian, Ukrainian
    "да", "нет", "ага", "давай", "хорошо", "ок", "окей", "конечно", "продолжай", "спасибо", "верно", "точно", "так", "ні", "дякую",
    // Uzbek
    "ha", "xa", "yo'q", "yoq", "mayli", "davom et", "davom", "rahmat", "bo'ldi", "boldi", "zo'r", "zor", "to'g'ri", "togri", "ok bo'ldi",
];

/// Picking from a list: "go with", "i pick", "let's go with" + choice tokens.
const PICK_HEADS: &[&str] = &[
    "go with", "i'll go with", "ill go with", "let's go with", "lets go with", "i'd go with", "id go with", "i pick", "i choose",
    "i'll take", "ill take", "pick", "take", "option", "options", "choice", "number", "numbers", "answer", "the answer is",
];

const NUMBER_WORDS: &[(&str, &str)] = &[
    ("zero", "0"), ("one", "1"), ("two", "2"), ("three", "3"), ("four", "4"), ("five", "5"), ("six", "6"), ("seven", "7"),
    ("eight", "8"), ("nine", "9"), ("ten", "10"), ("eleven", "11"), ("twelve", "12"),
];

const CHOICE_WORDS: &[&str] = &[
    "first", "second", "third", "fourth", "fifth", "sixth", "last", "former", "latter", "top", "bottom", "middle", "left", "right", "one",
    "ones", "the", "and", "or", "then", "plus", "&", "+", "of", "them", "those", "these", "that", "this", "two", "all", "both", "except",
    "but", "not", "only", "just", "too", "as", "well", "with", "a", "b", "c", "d", "e", "f",
];

/// Request verbs (base forms). Said anywhere, they keep the press on translate.
const VERBS: &[&str] = &[
    "make", "fix", "add", "change", "remove", "delete", "build", "create", "write", "rewrite", "update", "refactor", "rename", "move",
    "put", "swap", "turn", "implement", "show", "check out", "look at", "look into", "find", "run", "rerun", "deploy", "use", "set",
    "give", "help", "explain", "tell", "debug", "improve", "clean", "redo", "undo", "revert", "roll back", "rollback", "design", "draft",
    "generate", "convert", "translate", "summarize", "list", "compare", "review", "investigate", "figure out", "sort", "replace",
    "insert", "drop", "merge", "rebase", "commit", "push", "pull", "install", "uninstall", "upgrade", "downgrade", "bump", "migrate",
    "format", "lint", "optimize", "speed up", "slow down", "resize", "align", "center", "animate", "style", "restyle", "hide", "open",
    "close", "save", "load", "send", "call", "fetch", "connect", "hook up", "wire", "split", "combine", "extract", "copy", "paste",
    "keep", "let", "allow", "disable", "enable", "toggle", "start", "restart", "kill", "reset", "clear", "simplify", "shorten",
    "lengthen", "increase", "decrease", "reduce", "raise", "lower", "darken", "lighten", "tweak", "adjust", "tune", "polish", "finish",
    "complete", "plan", "research", "search", "test it", "test the", "write tests", "document", "describe", "draw", "paint", "render",
    "record", "compose", "produce", "edit", "crop", "trim", "cut", "mute", "boost", "support", "handle", "catch", "retry", "ignore",
    "skip the", "stop the", "bring", "get", "go back", "come up with", "think", "try", "dockerize", "containerize", "scaffold", "spin",
    "ask", "answer", "read", "learn", "watch", "see", "imagine", "pretend", "act", "be", "do", "redesign", "rework", "rethink", "port",
    "wrap", "unwrap", "flip", "rotate", "scale", "stretch", "shrink", "grow", "expand", "collapse", "fill", "empty", "pad", "space",
];

/// Wishes and modal asks.
const WISHES: &[&str] = &[
    "i want", "i wanna", "i'd like", "id like", "i would like", "i need", "we need", "you need", "need to", "needs to", "should", "shouldn't",
    "could", "can you", "can we", "can i", "would you", "will you", "please", "let's", "lets", "let me", "have to", "has to", "gotta",
    "gonna", "wanna", "want", "wants", "wish", "hope", "maybe", "instead", "rather", "prefer", "must", "ought", "how about", "what if",
    "what about", "is it possible", "i'd love", "would be nice", "would be great", "would love", "it'd be", "trying to", "try to",
];

/// Problem, feel and value words beyond the intent lists.
const PROBLEM: &[&str] = &[
    "pop", "better", "worse", "nicer", "cleaner", "weird", "off", "ugly", "hard to", "confusing", "annoying", "not", "no longer", "never",
    "isn't", "aren't", "wasn't", "weren't", "doesn't", "don't", "didn't", "won't", "can't", "couldn't", "shouldn't", "too", "more", "less",
    "enough", "again", "still", "also", "feels", "feel", "looks", "look", "seems", "sounds", "messed", "messy", "mess", "hate", "sucks",
    "terrible", "awful", "bad", "worst", "issue", "issues", "problem", "problems", "weirdly", "somehow", "anymore", "instead", "ugh", "wtf",
    "jumps", "jank", "pixelated", "blurry", "hidden", "overlaps", "overlapping", "spacing", "padding", "margin", "contrast", "tiny",
    "huge", "cramped", "empty", "busy", "noisy", "quiet", "loud", "dark", "bright", "faded", "dull", "boring", "fast", "slow", "laggy",
    "todo", "missing", "need", "needs", "forever", "ages", "hangs", "hang", "takes", "blank", "behind", "stretched", "squished",
    "cropped", "covers", "covering", "overlaps", "overlap", "shakes", "flashes", "blinks", "lags", "drops", "duplicated", "doubled",
    "random", "randomly", "sometimes", "always", "every time", "whenever", "typo", "typos", "misspelled", "spelling", "stopped",
    "halfway", "died", "dies", "hung", "froze", "errored", "timed out", "crashed", "glitched", "lagging", "flickered", "vanished",
    "vanishes", "gone", "ignored", "ignores", "skipped", "skips", "jumped", "spammed", "spams", "leaks", "leaked", "red squiggles", "works", "work", "nothing shows", "shows nothing", "only shows", "keeps", "anything", "glitches", "supposed", "expected", "should've", "shouldve", "why", "how", "what", "where", "when", "which",
];

/// A sentence that opens like a statement or an answer, not an order.
const OPENERS: &[&str] = &[
    "i", "i'm", "im", "i've", "ive", "i was", "i meant", "i mean", "we", "we're", "were", "we've", "weve", "it", "it's", "its", "it was",
    "this", "this is", "that", "that's", "thats", "these", "those", "there", "there's", "theres", "they", "they're", "theyre", "the", "my",
    "our", "your", "you're", "youre", "he", "she", "his", "her", "their", "a", "an", "because", "since", "cause", "'cause", "yes", "no",
    "yeah", "yep", "nope", "nah", "sure", "ok", "okay", "right", "correct", "exactly", "only", "both", "all", "none", "neither",
    "everything", "nothing", "everyone", "nobody", "users", "the user", "on", "in", "at", "from", "for", "with", "after", "before",
    "during", "when i", "once", "every", "each", "some", "most", "fine",
];

// ---------- helpers ----------

fn norm(t: &str) -> String {
    t.trim().to_lowercase().replace(['’', '‘'], "'")
}

/// Tokens without surrounding punctuation; inner `.`, `/`, `_`, `-`, `:`, `@`, `'` stay (identifiers, links, contractions).
fn tokens(t: &str) -> Vec<String> {
    t.split(|c: char| c.is_whitespace() || c == ',' || c == ';')
        .map(|w| w.trim_matches(|c: char| !c.is_alphanumeric() && c != '&' && c != '+').to_string())
        .filter(|w| !w.is_empty())
        .collect()
}

fn hit(t: &str, words: &'static [&'static str]) -> Option<&'static str> {
    words.iter().copied().find(|w| contains_word(t, w))
}

fn is_number(tok: &str) -> bool {
    let t = tok.trim_start_matches(['v', '#']);
    !t.is_empty() && t.chars().all(|c| c.is_ascii_digit() || c == '.') && t.chars().any(|c| c.is_ascii_digit())
}

fn number_word(tok: &str) -> Option<&'static str> {
    NUMBER_WORDS.iter().find(|(w, _)| *w == tok).map(|(_, d)| *d)
}

/// A link, path, file, flag, version or code identifier the user spelled out.
fn is_identifier(tok: &str) -> bool {
    let l = tok.to_lowercase();
    l.starts_with("http") || l.starts_with("www.") || l.starts_with("--") || l.contains('/') || l.contains('_') || l.contains('@')
        || l.contains("::")
        || (l.contains('.') && l.split('.').all(|p| !p.is_empty()) && !l.ends_with('.'))
        || (tok.chars().any(|c| c.is_ascii_digit()) && tok.chars().any(|c| c.is_alphabetic()))
        || tok.chars().skip(1).any(|c| c.is_uppercase()) && tok.chars().any(|c| c.is_lowercase())
}

/// Consume the whole token list as replies, picks and choice tokens. True when nothing is left.
fn all_replies(toks: &[String]) -> bool {
    let mut i = 0;
    let mut saw_reply = false;
    'outer: while i < toks.len() {
        // longest reply / pick phrase first
        let mut best = 0;
        for list in [REPLIES, PICK_HEADS] {
            for p in list {
                let pw: Vec<&str> = p.split(' ').collect();
                if pw.len() > best && i + pw.len() <= toks.len() && (0..pw.len()).all(|k| toks[i + k] == pw[k]) {
                    best = pw.len();
                }
            }
        }
        if best > 0 {
            i += best;
            saw_reply = true;
            continue 'outer;
        }
        let t = toks[i].as_str();
        if is_number(t) || number_word(t).is_some() || CHOICE_WORDS.contains(&t) {
            i += 1;
            saw_reply = true;
            continue;
        }
        return false;
    }
    saw_reply
}

/// Lone name, link, number, version or identifier: up to three tokens, none of them an ask.
fn lone_item(toks: &[String], raw_toks: &[&str]) -> bool {
    if toks.is_empty() || toks.len() > 3 {
        return false;
    }
    let idish = raw_toks.iter().any(|t| is_identifier(t.trim_matches(|c: char| !c.is_alphanumeric() && c != '/' && c != '_'))) || toks.iter().any(|t| is_number(t));
    let all_ok = toks.iter().all(|t| {
        let t = t.as_str();
        !VERBS.contains(&t) && !WISHES.contains(&t) && !PROBLEM.contains(&t) && !t.ends_with("ize") && !t.ends_with("ify")
            && !intent_word(t)
    });
    // A one-word name ("Postgres"), a capitalized name ("React Native"), "version 16", "v2.3.1", "src/app/page.tsx",
    // "https://…". Two lowercase words ("header sticky") can be a clipped ask: not here.
    let names = raw_toks.len() == toks.len() && raw_toks.iter().all(|t| t.chars().next().map(|c| c.is_uppercase()).unwrap_or(false));
    all_ok && (idish || toks.len() == 1 || names)
}

/// "crashed", "flickering", "breaks": a problem word in another form (stems against the problem lists only;
/// request verbs are not stemmed, so "it's deployed on Fly" stays a statement).
fn inflected_problem(toks: &[String]) -> Option<String> {
    for t in toks {
        let t = t.as_str();
        let mut stems: Vec<String> = Vec::new();
        for suf in ["ing", "ed", "es", "s", "d"] {
            if let Some(b) = t.strip_suffix(suf) {
                if b.len() >= 3 {
                    stems.push(b.to_string());
                    stems.push(format!("{b}e"));
                    // doubled consonant: "stopped" -> "stop", "lagging" -> "lag"
                    let cs: Vec<char> = b.chars().collect();
                    if cs.len() >= 4 && cs[cs.len() - 1] == cs[cs.len() - 2] {
                        stems.push(cs[..cs.len() - 1].iter().collect());
                    }
                }
            }
        }
        if let Some(st) = stems.iter().find(|st| intent_word(st) || PROBLEM.contains(&st.as_str())) {
            return Some(format!("{t} ~ {st}"));
        }
    }
    None
}

fn intent_word(t: &str) -> bool {
    intent::ask_word(t)
}

/// The cleanup for an as-said paste: leading fillers out, spoken number lists as digits, first letter up (not for
/// links or identifiers), no stop added. Mirrors the app's `TextCleanup.clean` closely enough to be the same paste.
pub fn as_said_text(t: &str) -> String {
    let mut s = t.trim().to_string();
    // leading "um, uh, so, like," (not "ok", "yes": those are the answer)
    loop {
        let l = s.to_lowercase();
        let mut cut = None;
        for f in ["um", "uh", "uhm", "erm", "hmm", "so", "like", "well"] {
            if let Some(rest) = l.strip_prefix(f) {
                if rest.starts_with(|c: char| c == ',' || c == ' ' || c == '.') {
                    cut = Some(f.len());
                }
            }
        }
        match cut {
            Some(n) if s.len() > n + 1 => s = s[n..].trim_start_matches(|c: char| c == ',' || c == ' ' || c == '.').to_string(),
            _ => break,
        }
    }
    // spoken numbers: "One, two, three." -> "1, 2, 3" (only when every word is a number word or a separator)
    let words: Vec<&str> = s.split(|c: char| c.is_whitespace() || c == ',').filter(|w| !w.is_empty()).collect();
    let bare = |w: &str| w.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase();
    if !words.is_empty() && words.iter().all(|w| number_word(&bare(w)).is_some() || is_number(&bare(w)) || matches!(bare(w).as_str(), "and" | "or")) {
        let mut out: Vec<String> = Vec::new();
        for w in &words {
            let b = bare(w);
            match number_word(&b) {
                Some(d) => out.push(d.to_string()),
                None if is_number(&b) => out.push(b.clone()),
                None => out.push(b.clone()),
            }
        }
        // join numbers with ", " and keep "and" / "or" as words
        let mut r = String::new();
        for (i, w) in out.iter().enumerate() {
            if i > 0 {
                let prev_word = matches!(out[i - 1].as_str(), "and" | "or");
                let this_word = matches!(w.as_str(), "and" | "or");
                r.push_str(if prev_word || this_word { " " } else { ", " });
            }
            r.push_str(w);
        }
        return r;
    }
    s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    let first = s.split_whitespace().next().unwrap_or("");
    let is_id = is_identifier(first.trim_end_matches(['.', ',', '!']));
    // short replies don't need the recognizer's full stop ("Yes." -> "Yes", "Option B." -> "Option B")
    if s.split_whitespace().count() <= 4 && s.ends_with('.') && !s.ends_with("..") {
        s.pop();
    }
    if is_id {
        // "src/app.tsx." from the recognizer: the stop is not part of the path
        return s;
    }
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => s,
    }
}

fn gate(route: Route, reason: impl Into<String>, asks: bool, t: &str) -> Gate {
    let text = (route == Route::AsSaid).then(|| as_said_text(t));
    Gate { route, reason: reason.into(), text, asks }
}

/// Words that open a clause without changing what it is ("okay so", "and maybe", "honestly").
const LEADS: &[&str] = &[
    "okay", "ok", "so", "and", "but", "also", "yeah", "yes", "uh", "um", "uhm", "er", "like", "maybe", "then", "now", "just", "hey",
    "yo", "alright", "well", "oh", "honestly", "basically", "actually", "bro", "brother", "dude", "chat", "guys", "right", "hmm", "look",
    "listen", "lastly", "finally", "plus", "anyway", "and also", "i think", "i guess", "real quick", "quickly", "first", "next", "please",
];

/// Verbs that look imperative but usually open a question or a statement ("do you", "see, the thing is").
const NOT_IMPERATIVE: &[&str] = &["do", "be", "see", "think", "read", "learn", "watch", "act", "answer", "ask", "catch", "handle", "support", "let", "get", "list", "space", "empty", "fill", "pad", "call", "record"];

/// Wishes that make a request wherever they sit in a clause ("the final thing we want is...").
const STRONG_WISHES: &[&str] = &[
    "i want", "i wanna", "we want", "we wanna", "i'd like", "i would like", "we'd like", "i need you", "we need to", "i need to", "i need a",
    "i need the", "you need to", "can you", "could you", "would you", "will you", "can we", "could we", "let's", "let us", "i want you to",
    "make sure", "we have to", "you have to", "we gotta", "you gotta", "we should", "you should", "i'd love", "would be nice", "would be great",
];

/// Clauses of a press: split at sentence ends, semicolons and commas.
fn clauses(l: &str) -> Vec<String> {
    let l = l.replace(" but ", ", ").replace(" and then ", ", ").replace(" and ", ", ").replace(" so ", ", ");
    l.split(|c: char| matches!(c, '.' | '!' | '?' | ';' | ',' | '\n')).map(|c| c.trim().to_string()).filter(|c| !c.is_empty()).collect()
}

/// A clause stripped of the words that only lead into it.
fn strip_leads(c: &str) -> String {
    let mut c = c.trim().to_string();
    loop {
        let before = c.clone();
        for l in LEADS {
            if c == *l {
                c.clear();
            } else if let Some(r) = c.strip_prefix(&format!("{l} ")) {
                c = r.trim().to_string();
            }
        }
        if c == before {
            return c;
        }
    }
}

/// The request in a press, if there is one: an imperative clause ("make it pop", "don't touch the footer") or a wish.
pub fn request_hit(l: &str) -> Option<String> {
    for raw in clauses(l) {
        let c = strip_leads(&raw);
        if c.is_empty() {
            continue;
        }
        let first = c.split_whitespace().next().unwrap_or("");
        let second = c.split_whitespace().nth(1).unwrap_or("");
        if matches!(first, "don't" | "dont" | "never") && !second.is_empty() && !matches!(second, "know" | "think" | "worry" | "mind") && !matches!(second, "you" | "we" | "i" | "they" | "it") {
            return Some(format!("don't {second}"));
        }
        if let Some(v) = VERBS.iter().find(|v| c == **v || c.starts_with(&format!("{v} "))) {
            let subject_next = matches!(second, "you" | "we" | "i" | "they" | "it's" | "that's");
            if !NOT_IMPERATIVE.contains(v) && !subject_next {
                return Some(format!("verb \"{v}\""));
            }
        }
        if let Some(w) = STRONG_WISHES.iter().find(|w| contains_word(&c, w)) {
            return Some(format!("wish \"{w}\""));
        }
    }
    None
}

/// The route for one press. `top_score` is the router's best domain score (pack triggers, what was said only).
pub fn route(transcript: &str, top_score: f32) -> Gate {
    let raw = transcript.trim();
    let l = norm(raw);
    let toks = tokens(&l);
    if toks.is_empty() {
        return gate(Route::Clean, "empty", false, raw);
    }
    // 1. A whole reply: approvals, picks, numbers, mic checks ("1, 2, 3", "option B", "yes do it", "test test").
    if toks.len() <= 8 && all_replies(&toks) {
        return gate(Route::AsSaid, "reply", false, raw);
    }
    // 2. A request: an imperative clause or a wish, anywhere in the press.
    if let Some(r) = request_hit(&l) {
        return gate(Route::Translate, format!("request: {r}"), true, raw);
    }
    let c = intent::core_text(raw);
    // 3. A bug report: something is broken and no clause asks the agent a question ("is it broken?", "why does").
    //    A hedge like "I think it's the cookie maybe?" is still a report.
    if let Some(w) = intent::broken_hit(&l) {
        if !clauses(&l).iter().any(|cl| intent::is_question_start(&intent::core_text(&strip_leads(cl)))) {
            return gate(Route::Translate, format!("bug report \"{w}\""), true, raw);
        }
    }
    // 4. Talk: a question stays the user's question, cleaned.
    if l.contains('?') || intent::is_question_start(&c) {
        return gate(Route::Clean, "question", false, raw);
    }
    // 4. Other languages: the request lists are English, so allow the optional line (it needs a vocabulary match).
    if crate::refs::spoken_language(raw).is_some() {
        return gate(Route::Translate, "other language", true, raw);
    }
    // 5. A lone name, link, number, version or identifier.
    let raw_toks: Vec<&str> = raw.split_whitespace().collect();
    if lone_item(&toks, &raw_toks) {
        return gate(Route::AsSaid, "lone item", false, raw);
    }
    // 6. A problem or feel stated in a pack's field ("the jump feels floaty", "login keeps looping").
    let problem = intent::ask_hit(&l).map(String::from).or_else(|| hit(&l.replace(", not ", ", "), PROBLEM).map(String::from)).or_else(|| inflected_problem(&toks));
    if let Some(w) = problem {
        if top_score >= crate::router::TOP_THRESHOLD && toks.len() <= 40 {
            return gate(Route::Translate, format!("problem \"{w}\" in a pack's field ({top_score:.1})"), true, raw);
        }
    }
    let opener = OPENERS.iter().any(|o| c == *o || c.starts_with(&format!("{o} ")) || c.starts_with(&format!("{o},")));
    if toks.len() <= 3 && opener {
        return gate(Route::AsSaid, "short answer", false, raw);
    }
    // 7. Everything else is talk: statements, opinions, status, facts.
    gate(Route::Clean, "talk", false, raw)
}
