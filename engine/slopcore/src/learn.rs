//! The personal dictionary: words speech-to-text got wrong for this person, learned from their own fixes.
//!
//! - `corrections(pasted, now)`: after a paste, the app reads the text field again; when the person fixed a
//!   misheard word in what was pasted ("taxes" -> "texts"), this finds that word swap and nothing else.
//!   Rewrites, new sentences and deletions are not mishearings and teach nothing.
//! - `relevant(dict, transcript)`: the entries that matter for one transcript (the heard words are in it, or
//!   something that sounds like a term they use). Only those go to the model, as a hint it applies where they fit.
//! - `apply_names(text, dict)`: on the no-model route, a fixed name or brand ("cloud code" -> "Claude Code")
//!   is swapped in directly.
//!
//! Everything here is local and pure: the field text never leaves this function, only the word pair is kept.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct DictFix {
    /// What speech-to-text wrote ("taxes"). Empty for a plain term they spell their way ("Cerebras").
    #[serde(default)]
    pub heard: String,
    /// What they meant ("texts").
    pub meant: String,
}

/// A stretch the speech engine wasn't sure of, and what else it heard there ("dead base" / "database").
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct Unsure {
    pub heard: String,
    #[serde(default)]
    pub also: Vec<String>,
}

/// Mark the speech engine's doubts inside the transcript the model reads: "this time [at work | it worked], so".
/// Returns the marked transcript and the explanation line, or the transcript unchanged and None.
pub fn mark_unsure(transcript: &str, unsure: &[Unsure]) -> (String, Option<String>) {
    let mut w: Vec<String> = words(transcript).iter().map(|s| s.to_string()).collect();
    let mut marked = 0;
    for u in unsure.iter().take(6) {
        let hw: Vec<String> = words(&u.heard).iter().map(|x| norm(x)).collect();
        let also: Vec<String> = u.also.iter().map(|a| a.trim().to_string())
            .filter(|a| !a.is_empty() && norm(a) != norm(&u.heard) && !a.contains(['[', ']', '|'])).take(2).collect();
        if hw.is_empty() || also.is_empty() {
            continue;
        }
        let Some(at) = (0..w.len().saturating_sub(hw.len() - 1)).find(|&i| (0..hw.len()).all(|k| norm(&w[i + k]) == hw[k] && !w[i + k].contains('['))) else { continue };
        let last = &w[at + hw.len() - 1];
        let tail: String = last.chars().rev().take_while(|c| !c.is_alphanumeric()).collect::<Vec<_>>().into_iter().rev().collect();
        let lead: String = w[at].chars().take_while(|c| !c.is_alphanumeric()).collect();
        let heard: Vec<&str> = w[at..at + hw.len()].iter().map(|x| bare(x)).collect();
        let m = format!("{lead}[{} | {}]{tail}", heard.join(" "), also.join(" | "));
        w.splice(at..at + hw.len(), [m]);
        marked += 1;
    }
    if marked == 0 {
        return (transcript.to_string(), None);
    }
    (w.join(" "), Some("[heard | maybe] in the transcript: speech-to-text heard the first, maybe the other. Keep the first unless the sentence needs the other; no brackets.".into()))
}

/// Safety net after the model: a marked stretch it left in ("[at work | it worked]") becomes the first reading.
pub fn unmark(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(i) = rest.find('[') {
        let Some(j) = rest[i..].find(']') else { break };
        let inner = &rest[i + 1..i + j];
        out.push_str(&rest[..i]);
        if inner.contains(" | ") {
            out.push_str(inner.split(" | ").next().unwrap_or(""));
        } else {
            out.push_str(&rest[i..i + j + 1]);
        }
        rest = &rest[i + j + 1..];
    }
    out.push_str(rest);
    out
}

/// Longest fix span, in words, on either side ("at work" -> "it worked" is 2 -> 2).
const MAX_SPAN: usize = 3;
/// At most this many separate fixes from one paste; more means they rewrote it.
const MAX_FIXES: usize = 3;
/// Entries sent with one transcript.
const MAX_RELEVANT: usize = 8;

fn words(s: &str) -> Vec<&str> {
    s.split_whitespace().collect()
}

/// A word without the punctuation around it ("texts." -> "texts", "(Claude" -> "Claude").
fn bare(w: &str) -> &str {
    w.trim_matches(|c: char| !c.is_alphanumeric() && c != '\'' && c != '-')
        .trim_matches(|c: char| c == '\'' || c == '-')
}

fn norm(w: &str) -> String {
    bare(w).to_lowercase().replace('\u{2019}', "'")
}

/// A rough sound key: how a word is said, not spelled. Vowels go (but a leading one), letters that sound alike
/// merge, repeats collapse. "taxes" tks, "texts" tksts, "Kenya" kn, "can you" kn, "Claude Code" kltkt.
pub fn sound_key(s: &str) -> String {
    let s: String = s.to_lowercase().chars().filter(|c| c.is_ascii_alphabetic()).collect();
    let b = s.as_bytes();
    let mut out: Vec<u8> = Vec::new();
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        let next = b.get(i + 1).copied();
        let (code, skip): (Option<u8>, usize) = match (c, next) {
            (b'p', Some(b'h')) => (Some(b'f'), 2),
            (b'c', Some(b'k')) | (b'c', Some(b'h')) => (Some(b'k'), 2),
            (b's', Some(b'h')) => (Some(b's'), 2),
            (b't', Some(b'h')) => (Some(b't'), 2),
            (b'c', Some(b'e')) | (b'c', Some(b'i')) | (b'c', Some(b'y')) => (Some(b's'), 1),
            (b'c' | b'k' | b'q' | b'g', _) => (Some(b'k'), 1),
            (b'z', _) => (Some(b's'), 1),
            (b'x', _) => {
                out.extend_from_slice(b"ks");
                (None, 1)
            }
            (b'd', _) => (Some(b't'), 1),
            (b'b', _) => (Some(b'p'), 1),
            (b'v', _) => (Some(b'f'), 1),
            (b'a' | b'e' | b'i' | b'o' | b'u' | b'y' | b'w' | b'h', _) => (if i == 0 { Some(b'a') } else { None }, 1),
            (c, _) => (Some(c), 1),
        };
        if let Some(k) = code {
            out.push(k);
        }
        i += skip;
    }
    out.dedup();
    String::from_utf8(out).unwrap_or_default()
}

fn levenshtein(a: &[u8], b: &[u8]) -> usize {
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.iter().enumerate() {
        let mut cur = vec![i + 1; b.len() + 1];
        for (j, cb) in b.iter().enumerate() {
            cur[j + 1] = (prev[j] + usize::from(ca != cb)).min(prev[j + 1] + 1).min(cur[j] + 1);
        }
        prev = cur;
    }
    prev[b.len()]
}

fn near(a: &str, b: &str, max: f32) -> bool {
    let n = a.len().max(b.len());
    n > 0 && (levenshtein(a.as_bytes(), b.as_bytes()) as f32 / n as f32) <= max
}

/// The two say about the same thing out loud: the sound keys are close, or the spelling is ("Sara" / "Sarah").
pub fn sounds_alike(heard: &str, meant: &str) -> bool {
    let (h, m) = (heard.to_lowercase(), meant.to_lowercase());
    if h == m {
        return true; // a case fix ("claude" -> "Claude")
    }
    let (kh, km) = (sound_key(&h), sound_key(&m));
    if kh.is_empty() || km.is_empty() {
        return false;
    }
    // Same first sound, then close: keeps "good" -> "great" style rewrites mostly out.
    let first = kh.as_bytes()[0] == km.as_bytes()[0] || (h.as_bytes()[0] == m.as_bytes()[0]);
    first && (near(&kh, &km, 0.4) || near(&h.replace(' ', ""), &m.replace(' ', ""), 0.3))
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Op {
    Same,
    Swap,
    Del, // a pasted word is gone
    Ins, // a new word in the field
}

/// Word swaps between what was pasted and what the field holds now. Empty when nothing was fixed, when the
/// pasted text can't be found, or when it was rewritten rather than corrected.
pub fn corrections(pasted: &str, now: &str) -> Vec<DictFix> {
    let p: Vec<&str> = words(pasted);
    if p.len() < 2 || p.len() > 400 || now.contains(pasted.trim()) {
        return vec![];
    }
    let all: Vec<&str> = words(now);
    let pn: Vec<String> = p.iter().map(|w| norm(w)).collect();
    let an: Vec<String> = all.iter().map(|w| norm(w)).collect();
    // Find where the paste sits: the first and last places a pasted word pair shows up, with slack around.
    let pair_at = |i: usize| -> Option<usize> {
        (0..an.len().saturating_sub(1)).find(|&j| an[j] == pn[i] && an[j + 1] == pn[i + 1])
    };
    let pair_last = |i: usize| -> Option<usize> {
        (0..an.len().saturating_sub(1)).rev().find(|&j| an[j] == pn[i] && an[j + 1] == pn[i + 1])
    };
    let start = (0..pn.len() - 1).take(12).find_map(|i| pair_at(i).map(|j| j.saturating_sub(i)));
    let end = (0..pn.len() - 1).rev().take(12).find_map(|i| pair_last(i).map(|j| j + (pn.len() - i)));
    let (Some(s), Some(e)) = (start, end) else { return vec![] };
    let lo = s.saturating_sub(MAX_SPAN);
    let hi = (e + MAX_SPAN).min(an.len());
    if lo >= hi || hi - lo > p.len() * 2 + 10 {
        return vec![];
    }
    let win = &an[lo..hi];
    let win_raw = &all[lo..hi];

    // Semi-global alignment: the paste must match fully, the window may have extra words at either end.
    let (m, n) = (pn.len(), win.len());
    let mut d = vec![vec![0usize; n + 1]; m + 1];
    for (i, row) in d.iter_mut().enumerate() {
        row[0] = i;
    }
    for i in 1..=m {
        for j in 1..=n {
            let sub = d[i - 1][j - 1] + usize::from(pn[i - 1] != win[j - 1]);
            d[i][j] = sub.min(d[i - 1][j] + 1).min(d[i][j - 1] + 1);
        }
    }
    let (mut j, cost) = (0..=n).map(|j| (j, d[m][j])).min_by_key(|&(j, c)| (c, std::cmp::Reverse(j))).unwrap_or((0, usize::MAX));
    // A correction leaves most of the paste alone.
    if cost == 0 || cost * 3 > m {
        return vec![];
    }
    let mut ops: Vec<(Op, Option<usize>, Option<usize>)> = Vec::new();
    let mut i = m;
    while i > 0 {
        if j > 0 && d[i][j] == d[i - 1][j - 1] + usize::from(pn[i - 1] != win[j - 1]) {
            let op = if pn[i - 1] == win[j - 1] { Op::Same } else { Op::Swap };
            ops.push((op, Some(i - 1), Some(j - 1)));
            i -= 1;
            j -= 1;
        } else if d[i][j] == d[i - 1][j] + 1 {
            ops.push((Op::Del, Some(i - 1), None));
            i -= 1;
        } else {
            ops.push((Op::Ins, None, Some(j - 1)));
            j -= 1;
        }
    }
    ops.reverse();

    // Runs of changed words between unchanged ones: (pasted indexes, window indexes, first op, end op).
    let mut runs: Vec<(Vec<usize>, Vec<usize>, usize, usize)> = Vec::new();
    let mut k = 0;
    while k < ops.len() {
        // A capital added to a kept word next to a fix belongs to the fix ("cloud code" -> "Claude Code").
        let case_only = |o: &(Op, Option<usize>, Option<usize>)| {
            o.0 == Op::Same && o.1.zip(o.2).is_some_and(|(i, j)| bare(p[i]) != bare(win_raw[j]))
        };
        if ops[k].0 == Op::Same && !case_only(&ops[k]) {
            k += 1;
            continue;
        }
        let mut st = k;
        while k < ops.len() && (ops[k].0 != Op::Same || case_only(&ops[k])) {
            k += 1;
        }
        // a pure case change at a sentence start is grammar, not a word they fixed
        if ops[st..k].iter().all(|o| o.0 == Op::Same) {
            let i = ops[st].1.unwrap_or(0);
            let sentence_start = i == 0 || p[i - 1].ends_with(['.', '!', '?', ':']);
            if sentence_start {
                continue;
            }
        }
        if st > 0 && runs.last().is_some_and(|r| r.3 == st) {
            st = runs.last().unwrap().2; // touching runs are one fix
            runs.pop();
        }
        let olds = ops[st..k].iter().filter_map(|o| o.1).collect();
        let news = ops[st..k].iter().filter_map(|o| o.2).collect();
        runs.push((olds, news, st, k));
    }
    let first_j = ops.iter().find_map(|o| o.2);
    let last_j = ops.iter().rev().find_map(|o| o.2);
    let mut fixes = Vec::new();
    for (olds, mut news, st, end) in runs {
        let old: Vec<&str> = olds.iter().map(|&i| bare(p[i])).filter(|w| !w.is_empty()).collect();
        // A fix at the very start or end of the paste can fall partly outside the alignment ("Kenya make" vs
        // "Can you make" aligns Kenya with "you" alone): let it take the field words right next to it.
        let heard = old.join(" ");
        let says = |js: &[usize]| js.iter().map(|&j| bare(win_raw[j])).collect::<Vec<_>>().join(" ");
        if !old.is_empty() && !sounds_alike(&heard, &says(&news)) && (st == 0 || end == ops.len()) {
            let mut cands: Vec<Vec<usize>> = Vec::new();
            if st == 0 {
                let j0 = news.first().copied().or(first_j).unwrap_or(0);
                let j1 = news.last().map_or(j0, |j| j + 1);
                for n in 1..=MAX_SPAN.min(j0) {
                    cands.push((j0 - n..j1).collect());
                }
            }
            if end == ops.len() {
                let j0 = news.first().copied().unwrap_or_else(|| last_j.map_or(0, |j| j + 1));
                let j1 = news.last().map_or(j0, |j| j + 1);
                for n in 1..=MAX_SPAN {
                    if j1 + n <= win_raw.len() {
                        cands.push((j0..j1 + n).collect());
                    }
                }
            }
            if let Some(c) = cands.into_iter().filter(|c| c.len() <= MAX_SPAN).find(|c| sounds_alike(&heard, &says(c))) {
                news = c;
            }
        }
        let new: Vec<&str> = news.iter().map(|&j| bare(win_raw[j])).filter(|w| !w.is_empty()).collect();
        // A pure insert or delete is an edit, not a mishearing; so is a long swap.
        if old.is_empty() || new.is_empty() || old.len() > MAX_SPAN || new.len() > MAX_SPAN {
            return vec![];
        }
        let (heard, meant) = (old.join(" "), new.join(" "));
        if heard == meant || !sounds_alike(&heard, &meant) {
            // A swap that doesn't sound alike is a change of mind; the paste was edited, not fixed.
            return vec![];
        }
        if heard.to_lowercase() == meant.to_lowercase() && meant.chars().all(|c| !c.is_uppercase()) {
            continue; // only a case change to lower: nothing to learn
        }
        fixes.push(DictFix { heard, meant });
    }
    if fixes.len() > MAX_FIXES {
        return vec![];
    }
    fixes
}

/// Lowercase word windows of 1..=3 words from a transcript.
fn windows(t: &str) -> Vec<String> {
    let w: Vec<String> = words(t).iter().map(|w| norm(w)).filter(|w| !w.is_empty()).collect();
    let mut out = Vec::new();
    for n in 1..=MAX_SPAN {
        for s in w.windows(n) {
            out.push(s.join(" "));
        }
    }
    out
}

fn contains_phrase(hay: &str, phrase: &str) -> bool {
    let h: Vec<String> = words(hay).iter().map(|w| norm(w)).collect();
    let p: Vec<String> = words(phrase).iter().map(|w| norm(w)).collect();
    !p.is_empty() && h.windows(p.len()).any(|w| w == p.as_slice())
}

/// The entries that matter for this transcript, most recent (last in the list) first.
pub fn relevant(dict: &[DictFix], transcript: &str) -> Vec<DictFix> {
    let wins = windows(transcript);
    let mut out: Vec<DictFix> = Vec::new();
    for f in dict.iter().rev() {
        if f.meant.trim().is_empty() || out.iter().any(|o| o == f) {
            continue;
        }
        let hit = if f.heard.trim().is_empty() {
            // A term they use: worth a hint when something said sounds like it but isn't spelled that way.
            let km = sound_key(&f.meant);
            !contains_phrase(transcript, &f.meant)
                && km.len() >= 2
                && wins.iter().any(|w| words(w).len() == words(&f.meant).len().max(1) && sound_key(w) == km)
        } else {
            contains_phrase(transcript, &f.heard)
        };
        if hit {
            out.push(f.clone());
        }
        if out.len() >= MAX_RELEVANT {
            break;
        }
    }
    out
}

/// The hint line for the model, or None.
pub fn hint_line(fixes: &[DictFix]) -> Option<String> {
    let pairs: Vec<String> = fixes
        .iter()
        .filter(|f| !f.heard.trim().is_empty())
        .map(|f| format!("\"{}\" was \"{}\"", f.heard.trim(), f.meant.trim()))
        .collect();
    let terms: Vec<String> = fixes.iter().filter(|f| f.heard.trim().is_empty()).map(|f| f.meant.trim().to_string()).collect();
    let mut parts = Vec::new();
    if !pairs.is_empty() {
        parts.push(format!(
            "Their speech-to-text has misheard them before, and they fixed it: {}. Use the fix where it fits the sentence; where the heard word fits better, keep it.",
            pairs.join(", ")
        ));
    }
    if !terms.is_empty() {
        parts.push(format!("Words they use, spelled their way: {}.", terms.join(", ")));
    }
    (!parts.is_empty()).then(|| format!("Their dictionary: {}", parts.join(" ")))
}

/// Swap fixed names and brands in directly (the as-said route has no model to apply the hint).
pub fn apply_names(text: &str, dict: &[DictFix]) -> String {
    let mut out = text.to_string();
    for f in dict {
        let (h, m) = (f.heard.trim(), f.meant.trim());
        if h.is_empty() || !m.chars().any(|c| c.is_uppercase()) {
            continue;
        }
        let hw: Vec<String> = words(h).iter().map(|w| norm(w)).collect();
        let ow: Vec<&str> = words(&out).into_iter().collect();
        let on: Vec<String> = ow.iter().map(|w| norm(w)).collect();
        let Some(at) = on.windows(hw.len()).position(|w| w == hw.as_slice()) else { continue };
        // keep the punctuation that trailed the last heard word ("cloud code." -> "Claude Code.")
        let last = ow[at + hw.len() - 1];
        let tail: String = last.chars().rev().take_while(|c| !c.is_alphanumeric()).collect::<Vec<_>>().into_iter().rev().collect();
        let mut nw: Vec<String> = ow[..at].iter().map(|s| s.to_string()).collect();
        nw.push(format!("{m}{tail}"));
        nw.extend(ow[at + hw.len()..].iter().map(|s| s.to_string()));
        out = nw.join(" ");
    }
    out
}

/// Verbs that follow a misheard "can you" ("Kenya make it bounce").
const ASK_VERBS: &[&str] = &["make", "fix", "add", "change", "build", "write", "check", "run", "help", "do", "show", "tell",
    "give", "put", "move", "remove", "update", "create", "try", "send", "explain", "set", "turn", "clean", "look", "find"];

/// The transcript as they meant it, for the engine's own reading (routing, request kind, domain): their
/// fixes applied, and "Kenya" before a verb read as "can you". The model still gets the words as heard.
pub fn reading_text(t: &str, dict: &[DictFix]) -> String {
    let w: Vec<&str> = words(t);
    let mut out: Vec<String> = Vec::new();
    let mut i = 0;
    'outer: while i < w.len() {
        for f in dict.iter().filter(|f| !f.heard.trim().is_empty()) {
            let hw: Vec<String> = words(&f.heard).iter().map(|x| norm(x)).collect();
            if i + hw.len() <= w.len() && (0..hw.len()).all(|k| norm(w[i + k]) == hw[k]) {
                let last = w[i + hw.len() - 1];
                let tail: String = last.chars().rev().take_while(|c| !c.is_alphanumeric()).collect::<Vec<_>>().into_iter().rev().collect();
                out.push(format!("{}{tail}", f.meant.trim()));
                i += hw.len();
                continue 'outer;
            }
        }
        if norm(w[i]) == "kenya" && w[i].chars().last().is_some_and(char::is_alphanumeric) && w.get(i + 1).is_some_and(|n| ASK_VERBS.contains(&norm(n).as_str())) {
            out.push(if w[i].starts_with('K') { "Can you".into() } else { "can you".into() });
            i += 1;
            continue;
        }
        out.push(w[i].to_string());
        i += 1;
    }
    out.join(" ")
}

#[derive(Deserialize)]
struct LearnIn {
    pasted: String,
    now: String,
}

/// FFI/CLI: {"pasted","now"} -> {"fixes":[{"heard","meant"}]}.
pub fn learn_json(input: &str) -> String {
    match serde_json::from_str::<LearnIn>(input) {
        Ok(i) => serde_json::json!({ "fixes": corrections(&i.pasted, &i.now) }).to_string(),
        Err(e) => serde_json::json!({ "error": format!("bad input: {e}") }).to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fx(h: &str, m: &str) -> DictFix {
        DictFix { heard: h.into(), meant: m.into() }
    }

    #[test]
    fn sound_keys() {
        assert_eq!(sound_key("Kenya"), sound_key("can you"));
        assert!(sounds_alike("taxes", "texts"));
        assert!(sounds_alike("at work", "it worked"));
        assert!(sounds_alike("cloud code", "Claude Code"));
        assert!(sounds_alike("Sara", "Sarah"));
        assert!(sounds_alike("super base", "Supabase"));
        assert!(!sounds_alike("blue", "red"));
        assert!(!sounds_alike("make", "build"));
        assert!(!sounds_alike("tomorrow", "Friday"));
    }

    #[test]
    fn learns_a_word_fix() {
        let pasted = "You can feel the taxes being edited. How is it happening?";
        let now = "You can feel the texts being edited. How is it happening?";
        assert_eq!(corrections(pasted, now), vec![fx("taxes", "texts")]);
    }

    #[test]
    fn finds_the_paste_inside_a_longer_field() {
        let pasted = "Kenya make the header sticky and add a shadow";
        let now = "Hey team,\n\nCan you make the header sticky and add a shadow\n\nThanks, A";
        assert_eq!(corrections(pasted, now), vec![fx("Kenya", "Can you")]);
        let pasted = "This time at work, so ship it.";
        let now = "notes: This time it worked, so ship it. more notes";
        assert_eq!(corrections(pasted, now), vec![fx("at work", "it worked")]);
    }

    #[test]
    fn names_and_brands() {
        let pasted = "Open cloud code and run the tests";
        let now = "Open Claude Code and run the tests";
        assert_eq!(corrections(pasted, now), vec![fx("cloud code", "Claude Code")]);
    }

    #[test]
    fn rewrites_teach_nothing() {
        // unchanged, gone, a change of mind, a new sentence, a full rewrite
        assert!(corrections("make the button blue please", "make the button blue please").is_empty());
        assert!(corrections("make the button blue please", "something else entirely").is_empty());
        assert!(corrections("make the button blue please", "make the button red please").is_empty());
        assert!(corrections("make the button blue please", "make the button blue please and also the footer").is_empty());
        assert!(corrections("make the button blue please", "turn the link green now").is_empty());
        assert!(corrections("make the button blue please now", "make the blue please now").is_empty());
        assert!(corrections("one", "two").is_empty());
    }

    #[test]
    fn relevant_entries_only() {
        let dict = vec![fx("taxes", "texts"), fx("cloud code", "Claude Code"), fx("", "Cerebras"), fx("", "Supabase")];
        let r = relevant(&dict, "the taxes keep jumping around");
        assert_eq!(r, vec![fx("taxes", "texts")]);
        let r = relevant(&dict, "use the serebras key");
        assert_eq!(r, vec![fx("", "Cerebras")]);
        assert!(relevant(&dict, "make the jump less floaty").is_empty());
        assert!(relevant(&dict, "we use Supabase already").is_empty(), "spelled right already");
        let line = hint_line(&relevant(&dict, "open cloud code, the taxes are off")).unwrap();
        assert!(line.contains("\"cloud code\" was \"Claude Code\"") && line.contains("\"taxes\" was \"texts\""), "{line}");
    }

    #[test]
    fn reading_text_is_what_they_meant() {
        let dict = vec![fx("taxes", "texts")];
        assert_eq!(reading_text("Hey, um, Kenya make the object more bouncy?", &[]), "Hey, um, Can you make the object more bouncy?");
        assert_eq!(reading_text("an office in Kenya next month", &[]), "an office in Kenya next month");
        assert_eq!(reading_text("we love Kenya. make it pop", &[]), "we love Kenya. make it pop");
        assert_eq!(reading_text("the taxes, they jump", &dict), "the texts, they jump");
    }

    #[test]
    fn unsure_is_marked_inline() {
        let u = vec![
            Unsure { heard: "at work".into(), also: vec!["it worked".into(), "at work".into()] },
            Unsure { heard: "nowhere".into(), also: vec!["now here".into()] },
            Unsure { heard: "dock".into(), also: vec![] },
        ];
        let (t, line) = mark_unsure("So this time at work, let's commit the dock.", &u);
        assert_eq!(t, "So this time [at work | it worked], let's commit the dock.");
        assert!(line.is_some());
        let (t, line) = mark_unsure("ship it", &u);
        assert_eq!((t.as_str(), line), ("ship it", None));
        assert_eq!(unmark("This time [at work | it worked], ship it [now]."), "This time at work, ship it [now].");
    }

    #[test]
    fn names_apply_without_a_model() {
        let dict = vec![fx("cloud code", "Claude Code"), fx("taxes", "texts")];
        assert_eq!(apply_names("open cloud code.", &dict), "open Claude Code.");
        assert_eq!(apply_names("pay the taxes", &dict), "pay the taxes", "common words wait for the model");
    }
}
