//! Route gate: does this press need a translation at all? Pure, rule based, a few microseconds.
//!
//! - `as_said`: nothing to translate and nothing to fix ("1, 2, 3", "yes", "option B", "test test", a lone name
//!   or link). No model call; the app pastes `as_said_text`.
//! - `clean`: no ask, but a real sentence (a fact, an answer to the agent's question). Literal mode: grammar only.
//! - `translate`: everything else, as before.
//!
//! Conservative on purpose: a missed ask is worse than a missed downgrade. Any question form, wish, request
//! verb, problem or feel word, comparative, other-language speech or domain trigger keeps the press on translate.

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

/// Statement verbs: a sentence with one of these and no ask reads as a fact.
const STATEMENT_VERBS: &[&str] = &[
    "is", "are", "was", "were", "been", "being", "am", "'s", "'re", "has", "have", "had", "meant", "mean", "means", "using", "uses", "used",
    "runs", "ran", "lives", "deployed", "hosted", "called", "named", "set to", "comes from", "happens", "happened", "logged",
];

/// Openers that continue the previous request.
const FOLLOW_MARKERS: &[&str] = &["and", "also", "now", "then", "but", "plus", "same", "even", "what about", "how about", "again", "and also"];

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

/// Words before a verb form that make it a noun ("the deploy", "the new build", "our plan").
const DETERMINERS: &[&str] = &[
    "the", "a", "an", "new", "my", "our", "your", "this", "that", "their", "his", "her", "its", "last", "first", "latest", "next", "old",
];

/// A request verb used as a verb: skips occurrences right after a determiner.
fn verb_hit(l: &str) -> Option<&'static str> {
    let toks: Vec<&str> = l.split(|c: char| !c.is_alphanumeric() && c != '\'' && c != '-').filter(|w| !w.is_empty()).collect();
    for v in VERBS {
        let vw: Vec<&str> = v.split(' ').collect();
        for i in 0..toks.len() {
            if i + vw.len() <= toks.len() && (0..vw.len()).all(|k| toks[i + k] == vw[k]) {
                let after_det = i > 0 && DETERMINERS.contains(&toks[i - 1]);
                if !after_det {
                    return Some(v);
                }
            }
        }
    }
    None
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

/// "-er" comparatives that ask for a change ("bigger", "darker"), with the usual nouns excluded.
fn comparative(t: &str) -> Option<String> {
    for w in t.split(|c: char| !c.is_alphanumeric() && c != '\'') {
        if w.len() > 4 && (w.ends_with("ier") || w.ends_with("er")) && !NOT_COMPARATIVE.contains(&w) {
            return Some(w.to_string());
        }
    }
    None
}

const NOT_COMPARATIVE: &[&str] = &[
    "never", "other", "player", "players", "under", "over", "after", "header", "footer", "user", "users", "server", "water", "paper",
    "number", "border", "corner", "center", "layer", "folder", "render", "filter", "slider", "trigger", "whether", "either", "together",
    "answer", "computer", "order", "power", "remember", "summer", "winter", "poster", "cover", "character", "monster", "finger", "spider",
    "timer", "banner", "letter", "ever", "however", "whatever", "docker", "browser", "router", "parser", "worker", "manager", "provider",
    "container", "wrapper", "handler", "listener", "controller", "helper", "member", "customer", "developer", "designer", "builder",
    "another", "neither", "rather", "earlier", "later", "matter", "minister", "december", "november", "october", "september", "number",
    "frontier", "premier", "cashier", "barrier", "carrier", "courier", "soldier", "engineer", "career", "pioneer", "partner", "owner",
    "printer", "speaker", "sticker", "drawer", "tracker", "scanner", "counter", "pointer", "cursor", "buffer", "linter", "bundler",
    "compiler", "debugger", "installer", "uploader", "loader", "spinner", "toaster", "fetcher", "scheduler", "dispatcher", "logger",
    "tower", "flower", "silver", "river", "dinner", "butter", "mother", "father", "brother", "sister", "daughter", "teacher", "officer",
    "whenever", "wherever", "forever", "offer", "super", "proper", "upper", "inner", "outer", "lower", "former", "latter", "chapter",
    "quarter", "register", "master", "poker", "joker", "hacker", "gamer", "streamer", "viewer", "reader", "writer", "leader", "sender",
];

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

/// The route for one press. `top_score` is the router's best domain score (pack triggers).
pub fn route(transcript: &str, top_score: f32) -> Gate {
    let raw = transcript.trim();
    let l = norm(raw);
    let toks = tokens(&l);
    if toks.is_empty() {
        return gate(Route::Translate, "empty", false, raw);
    }
    // 1. A whole reply: approvals, picks, numbers, mic checks ("1, 2, 3", "option B", "yes do it", "test test").
    //    Only when nothing else is in it; a question mark still goes through ("can you hear me?" is a mic check).
    if toks.len() <= 8 && all_replies(&toks) {
        return gate(Route::AsSaid, "reply", false, raw);
    }
    // 2. Explicit asks: question form, wishes, request verbs, problem and feel words, comparatives.
    let c = intent::core_text(raw);
    if l.contains('?') {
        return gate(Route::Translate, "ask: question mark", true, raw);
    }
    if intent::is_question_start(&c) {
        return gate(Route::Translate, "ask: question", true, raw);
    }
    if let Some(w) = hit(&l, WISHES) {
        return gate(Route::Translate, format!("ask: wish \"{w}\""), true, raw);
    }
    if let Some(w) = verb_hit(&l) {
        // "the second one" or "Postgres" never hit; "make it pop" does.
        return gate(Route::Translate, format!("ask: verb \"{w}\""), true, raw);
    }
    if let Some(w) = intent::ask_hit(&l) {
        return gate(Route::Translate, format!("ask: \"{w}\""), true, raw);
    }
    // "the staging one, not prod" is a clarification, not a complaint.
    let l_np = l.replace(", not ", ", ");
    if let Some(w) = hit(&l_np, PROBLEM) {
        return gate(Route::Translate, format!("ask: \"{w}\""), true, raw);
    }
    if let Some(w) = inflected_problem(&toks) {
        return gate(Route::Translate, format!("ask: \"{w}\" (inflected)"), true, raw);
    }
    if let Some(w) = comparative(&l) {
        return gate(Route::Translate, format!("ask: comparative \"{w}\""), true, raw);
    }
    if toks.iter().any(|t| t.len() > 4 && (t.ends_with("ize") || t.ends_with("ify"))) {
        return gate(Route::Translate, "ask: -ize/-ify verb", true, raw);
    }
    // 3. Caution: other languages (the ask lists are English), long speech, pack trigger hits.
    if crate::refs::spoken_language(raw).is_some() {
        // The ask lists are English: assume an ask.
        return gate(Route::Translate, "other language", true, raw);
    }
    if toks.len() > 30 {
        return gate(Route::Translate, "long", true, raw);
    }
    // A follow-up opener ("and the footer", "now the mobile one") carries the previous ask.
    if let Some(m) = FOLLOW_MARKERS.iter().find(|m| l == **m || l.starts_with(&format!("{m} ")) || l.starts_with(&format!("{m},"))) {
        return gate(Route::Translate, format!("ask: follow-up \"{m}\""), true, raw);
    }
    // 4. A lone name, link, number, version or identifier.
    let raw_toks: Vec<&str> = raw.split_whitespace().collect();
    if lone_item(&toks, &raw_toks) {
        return gate(Route::AsSaid, "lone item", false, raw);
    }
    if top_score >= crate::router::TOP_THRESHOLD {
        return gate(Route::Translate, format!("domain words ({top_score:.1})"), true, raw);
    }
    // 5. A statement: opens like one, or has a statement verb, and is a real sentence.
    let opener = OPENERS.iter().any(|o| c == *o || c.starts_with(&format!("{o} ")) || c.starts_with(&format!("{o},")));
    let stative = STATEMENT_VERBS.iter().any(|v| contains_word(&l, v)) || l.contains("'s ") || l.contains("'re ") || l.contains("'m ");
    if toks.len() >= 3 && (opener || stative) {
        return gate(Route::Clean, if opener { "statement" } else { "statement verb" }, false, raw);
    }
    if toks.len() <= 3 && opener {
        return gate(Route::AsSaid, "short answer", false, raw);
    }
    gate(Route::Translate, "no statement shape", false, raw)
}
