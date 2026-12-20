//! Slop score: how much of what was said is filler, stream talk, restarts, repeats, swearing or hype.
//! Pure and fast (well under 1 ms). Spans are UTF-8 *char* offsets into `said` (end exclusive),
//! so the app can strike them through in the morph.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Deserialize)]
pub struct ScoreInput {
    pub said: String,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Span {
    pub start: usize,
    pub end: usize,
    /// filler | restart | repeat | audience | swear | hype | vague (vague counts at half weight)
    pub kind: &'static str,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ScoreOutput {
    /// 0-100: weighted share of the transcript's words that are slop.
    pub score: u32,
    /// Normalized slop phrase -> count ("like": 3, "uh": 2, "bro": 1). Repeats are not listed.
    pub fillers: BTreeMap<String, u32>,
    /// Words covered by spans.
    pub removed_words: u32,
    pub spans: Vec<Span>,
}

struct Word {
    start: usize,
    end: usize,
    text: String,
    comma_after: bool,
    break_before: bool,
}

fn words(s: &str) -> Vec<Word> {
    let cs: Vec<char> = s.chars().collect();
    let mut out: Vec<Word> = Vec::new();
    let mut i = 0;
    let mut pending_break = true;
    while i < cs.len() {
        let c = cs[i];
        if c.is_alphanumeric() {
            let start = i;
            while i < cs.len() && (cs[i].is_alphanumeric() || ((cs[i] == '\'' || cs[i] == '\u{2019}') && i + 1 < cs.len() && cs[i + 1].is_alphanumeric())) {
                i += 1;
            }
            let text: String = cs[start..i].iter().collect::<String>().to_lowercase().replace('\u{2019}', "'");
            let mut j = i;
            while j < cs.len() && cs[j] == ' ' {
                j += 1;
            }
            let comma_after = j < cs.len() && matches!(cs[j], ',' | '.' | '!' | '?' | ';' | ':' | '\u{2014}');
            out.push(Word { start, end: i, text, comma_after, break_before: pending_break });
            pending_break = false;
        } else {
            if matches!(c, ',' | '.' | '!' | '?' | ';' | ':' | '\n' | '\u{2014}') {
                pending_break = true;
            }
            i += 1;
        }
    }
    out
}

/// (phrase, kind, weight). Longer phrases are tried first.
const PHRASES: &[(&str, &str, f32)] = &[
    // filler
    ("uh", "filler", 1.0), ("uhh", "filler", 1.0), ("um", "filler", 1.0), ("umm", "filler", 1.0), ("erm", "filler", 1.0), ("er", "filler", 1.0),
    ("hmm", "filler", 1.0), ("kinda", "filler", 1.0), ("sorta", "filler", 1.0), ("basically", "filler", 1.0), ("literally", "filler", 1.0),
    ("honestly", "filler", 1.0), ("you know", "filler", 1.0), ("i mean", "filler", 1.0), ("so yeah", "filler", 1.0), ("kind of", "filler", 1.0),
    ("sort of", "filler", 1.0), ("like literally", "filler", 1.0), ("ok so", "filler", 1.0), ("okay so", "filler", 1.0), ("anyway", "filler", 1.0),
    // audience / stream talk
    ("yo chat", "audience", 1.0), ("hey chat", "audience", 1.0), ("ok chat", "audience", 1.0), ("guys", "audience", 1.0), ("you guys", "audience", 1.0),
    ("watch this", "audience", 1.0), ("look at this", "audience", 1.0), ("check this out", "audience", 1.0), ("let's go", "audience", 1.0),
    ("subscribe", "audience", 1.0), ("hit like", "audience", 1.0),
    // restarts
    ("no wait", "restart", 1.0), ("wait no", "restart", 1.0), ("scratch that", "restart", 1.0), ("actually no", "restart", 1.0),
    ("never mind", "restart", 1.0), ("nevermind", "restart", 1.0), ("hold on", "restart", 1.0),
    // swearing / venting
    ("fuck", "swear", 1.0), ("fucking", "swear", 1.0), ("fucked", "swear", 1.0), ("shit", "swear", 1.0), ("shitty", "swear", 1.0), ("damn", "swear", 1.0),
    ("wtf", "swear", 1.0), ("crap", "swear", 1.0), ("crappy", "swear", 1.0), ("ass", "swear", 1.0), ("bullshit", "swear", 1.0), ("goddamn", "swear", 1.0),
    ("it's so bad", "hype", 1.0), ("so bad", "hype", 1.0), ("it sucks", "swear", 1.0), ("sucks", "swear", 1.0), ("i hate this", "swear", 1.0),
    // hype
    ("bro", "hype", 1.0), ("bruh", "hype", 1.0), ("dude", "hype", 1.0), ("yo", "hype", 1.0), ("omg", "hype", 1.0), ("lol", "hype", 1.0), ("lmao", "hype", 1.0),
    ("insane", "hype", 1.0), ("crazy", "hype", 1.0), ("like actually", "hype", 1.0), ("for real", "hype", 1.0), ("no cap", "hype", 1.0),
    ("super duper", "hype", 1.0),
    // vagueness (half weight)
    ("or something", "vague", 0.5), ("or whatever", "vague", 0.5), ("and stuff", "vague", 0.5), ("something like that", "vague", 0.5),
    ("make it good", "vague", 0.5), ("make it better", "vague", 0.5), ("actually good", "vague", 0.5), ("you know what i mean", "vague", 0.5),
    ("or anything", "vague", 0.5), ("stuff like that", "vague", 0.5), ("whatever", "vague", 0.5), ("somehow", "vague", 0.5),
];

/// Words after which "like" is a real verb or comparison, not filler.
const LIKE_KEEP_BEFORE: &[&str] = &[
    "look", "looks", "looked", "looking", "feel", "feels", "felt", "feeling", "sound", "sounds", "seem", "seems", "more", "less", "something",
    "anything", "nothing", "i", "you", "we", "they", "would", "i'd", "you'd", "much", "exactly", "just", "works", "work", "be", "is", "really",
    "don't", "didn't", "do", "does", "would", "people", "kids", "users", "players",
];

pub fn score(said: &str) -> ScoreOutput {
    let ws = words(said);
    let n = ws.len();
    let mut used = vec![false; n];
    let mut weight = vec![0f32; n];
    let mut spans: Vec<Span> = Vec::new();
    let mut fillers: BTreeMap<String, u32> = BTreeMap::new();

    let mut phrases: Vec<(Vec<&str>, &'static str, f32)> = PHRASES.iter().map(|(p, k, w)| (p.split(' ').collect(), *k, *w)).collect();
    phrases.sort_by(|a, b| b.0.len().cmp(&a.0.len()));

    let mut mark = |i: usize, len: usize, kind: &'static str, w: f32, label: Option<String>, used: &mut Vec<bool>, weight: &mut Vec<f32>| {
        for k in i..i + len {
            used[k] = true;
            weight[k] = w;
        }
        spans.push(Span { start: ws[i].start, end: ws[i + len - 1].end, kind });
        if let Some(l) = label {
            *fillers.entry(l).or_insert(0) += 1;
        }
    };

    // 1. phrases, longest first
    for (p, kind, w) in &phrases {
        let len = p.len();
        if len > n {
            continue;
        }
        let mut i = 0;
        while i + len <= n {
            if (i..i + len).all(|k| !used[k] && ws[k].text == p[k - i]) {
                // "chat" only as a vocative; "yo" only at a break; "crazy"/"insane" only as exclamations
                let ok = match p[0] {
                    "yo" => ws[i].break_before,
                    "crazy" | "insane" => ws[i].comma_after || i + 1 == n,
                    "ass" => i > 0 && matches!(ws[i - 1].text.as_str(), "kick" | "bad" | "dumb" | "lame" | "my"),
                    "whatever" | "somehow" => ws[i].break_before || ws[i].comma_after || i + 1 == n,
                    _ => true,
                };
                if ok {
                    mark(i, len, kind, *w, Some(p.join(" ")), &mut used, &mut weight);
                    i += len;
                    continue;
                }
            }
            i += 1;
        }
    }
    // 2. "chat" as a vocative ("chat, look", "ok chat")
    for i in 0..n {
        if !used[i] && ws[i].text == "chat" && (ws[i].break_before || ws[i].comma_after || i + 1 == n) {
            mark(i, 1, "audience", 1.0, Some("chat".into()), &mut used, &mut weight);
        }
    }
    // 3. "like" as filler
    for i in 0..n {
        if used[i] || ws[i].text != "like" {
            continue;
        }
        let prev = if i > 0 { Some(ws[i - 1].text.as_str()) } else { None };
        let keep = prev.map(|p| LIKE_KEEP_BEFORE.contains(&p)).unwrap_or(false) && !ws[i].break_before;
        let filler_ctx = ws[i].comma_after
            || ws[i].break_before
            || prev.map(|p| matches!(p, "and" | "so" | "it's" | "was" | "um" | "uh" | "but" | "then" | "its" | "it" | "he" | "she" | "they're")).unwrap_or(true)
            || (i + 1 < n && matches!(ws[i + 1].text.as_str(), "um" | "uh" | "when" | "so" | "i" | "he" | "she" | "it" | "the" | "a" | "actually" | "really" | "literally"));
        if !keep && filler_ctx {
            mark(i, 1, "filler", 1.0, Some("like".into()), &mut used, &mut weight);
        }
    }
    // 4. restarts: a cut-off word ("the bu- the button") and repeated words or word pairs
    let cs: Vec<char> = said.chars().collect();
    for i in 0..n {
        if used[i] {
            continue;
        }
        if cs.get(ws[i].end) == Some(&'-') && cs.get(ws[i].end + 1).map(|c| c.is_whitespace()).unwrap_or(true) {
            mark(i, 1, "restart", 1.0, None, &mut used, &mut weight);
            continue;
        }
        if i > 0 && ws[i].text == ws[i - 1].text && !matches!(ws[i].text.as_str(), "very" | "really" | "so" | "had" | "that" | "bye" | "no") && !ws[i].text.chars().all(|c| c.is_ascii_digit()) {
            mark(i, 1, "repeat", 1.0, None, &mut used, &mut weight);
            continue;
        }
        if i >= 3 && i + 1 < n && !used[i + 1] && ws[i].text == ws[i - 2].text && ws[i + 1].text == ws[i - 1].text && ws[i].text.len() > 1 {
            mark(i, 2, "repeat", 1.0, None, &mut used, &mut weight);
        }
    }

    spans.sort_by_key(|s| s.start);
    let total: f32 = weight.iter().sum();
    let score = if n == 0 { 0 } else { ((total / n as f32) * 100.0).round().clamp(0.0, 100.0) as u32 };
    ScoreOutput { score, fillers, removed_words: used.iter().filter(|u| **u).count() as u32, spans }
}

pub fn score_json(input: &str) -> String {
    match serde_json::from_str::<ScoreInput>(input) {
        Err(e) => serde_json::json!({ "error": format!("bad input json: {e}") }).to_string(),
        Ok(i) => serde_json::to_string(&score(&i.said)).unwrap_or_else(|e| serde_json::json!({ "error": e.to_string() }).to_string()),
    }
}
