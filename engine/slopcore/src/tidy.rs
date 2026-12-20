//! Deterministic tidy after the model, before the paste (CLI and app both call it).
//! Capitalizes sentence starts, collapses doubled and trailing spaces, ends a mid-text line that runs into
//! the next sentence with a period, and drops exact duplicate tags from a music style line.
//! Code in backticks (inline or fenced) is never touched.

use serde::Deserialize;

#[derive(Debug, Clone, Default, Deserialize)]
pub struct TidyInput {
    pub text: String,
    /// coding-agent | chat | image | video | music (music style lines stay lowercase tags).
    #[serde(default)]
    pub target: Option<String>,
    /// none | line | brief | format (format text is left as written, apart from spaces).
    #[serde(default)]
    pub plus: Option<String>,
}

/// Lowercase command names that start a sentence as written ("npm run build fails").
const LOWER_OK: &[&str] = &[
    "npm", "npx", "pnpm", "yarn", "bun", "git", "gh", "cargo", "rustc", "pip", "pip3", "brew", "curl", "wget", "ssh", "sudo", "kubectl", "ls", "cd",
    "grep", "sed", "awk", "ffmpeg", "deno", "uv", "zsh", "bash", "xcodebuild",
];
/// A period after these doesn't end a sentence.
const ABBR: &[&str] = &["e.g.", "i.e.", "etc.", "vs.", "approx.", "incl.", "ca.", "cf.", "mr.", "mrs.", "ms.", "dr.", "st.", "no."];

/// Split into (is_code, text) runs: ``` fences and `inline` spans are code.
fn runs(s: &str) -> Vec<(bool, String)> {
    let mut out: Vec<(bool, String)> = Vec::new();
    let mut rest = s;
    while !rest.is_empty() {
        let fence = rest.find("```");
        let tick = rest.find('`');
        match tick {
            None => {
                out.push((false, rest.to_string()));
                break;
            }
            Some(t) => {
                if t > 0 {
                    out.push((false, rest[..t].to_string()));
                }
                let is_fence = fence == Some(t);
                let open = if is_fence { 3 } else { 1 };
                let after = &rest[t + open..];
                let close = if is_fence { after.find("```").map(|j| j + 3) } else { after.find('`').map(|j| j + 1) };
                match close {
                    Some(c) => {
                        out.push((true, rest[t..t + open + c].to_string()));
                        rest = &after[c..];
                    }
                    None => {
                        // An unclosed backtick: leave the rest exactly as written.
                        out.push((true, rest[t..].to_string()));
                        break;
                    }
                }
            }
        }
    }
    out
}

/// The word may be capitalized: plain lowercase letters (apostrophes and hyphens allowed), not a command name.
fn capitalizable(word: &str) -> bool {
    let w = word.trim_end_matches(['\'', '\u{2019}', '-']);
    !w.is_empty()
        && w.chars().next().map(|c| c.is_lowercase()).unwrap_or(false)
        && w.chars().all(|c| c.is_lowercase() || c == '\'' || c == '\u{2019}' || c == '-')
        && !LOWER_OK.contains(&w)
}

fn upper_first(word: &str) -> String {
    let mut cs = word.chars();
    match cs.next() {
        Some(f) => f.to_uppercase().collect::<String>() + cs.as_str(),
        None => String::new(),
    }
}

/// Spaces: no runs inside a line (leading indent kept), no trailing spaces, at most one blank line.
fn spaces(s: &str, at_line_start: bool) -> String {
    let mut out = String::with_capacity(s.len());
    let mut prev_space = false;
    let mut line_start = at_line_start;
    for c in s.chars() {
        if c == '\n' {
            while out.ends_with(' ') || out.ends_with('\t') {
                out.pop();
            }
            out.push('\n');
            prev_space = false;
            line_start = true;
        } else if c == ' ' || c == '\t' {
            if line_start || !prev_space {
                out.push(c);
            }
            prev_space = true;
        } else {
            out.push(c);
            prev_space = false;
            line_start = false;
        }
    }
    out
}

pub fn tidy(input: &TidyInput) -> String {
    let target = input.target.as_deref().unwrap_or("");
    let plus = input.plus.as_deref().unwrap_or("");
    let text = crate::learn::unmark(&input.text.replace("\r\n", "\n"));
    // Models write non-breaking hyphens and spaces ("hit\u{2011}stop"); they look the same but break search,
    // terminals and code, so the pasted text uses the plain characters.
    let text: String = text
        .chars()
        .map(|c| match c {
            '\u{2010}' | '\u{2011}' => '-',
            '\u{00a0}' | '\u{202f}' | '\u{2007}' => ' ',
            c => c,
        })
        .collect();
    let rs = runs(text.trim());
    let music = target == "music";
    let format = plus == "format" || matches!(target, "image" | "video" | "music");
    let mut out = String::with_capacity(text.len());
    // Sentence start pending: true at the very start, after . ! ? + space, and after a blank line.
    let mut pending = !music;
    for (code, r) in rs {
        if code {
            out.push_str(&r);
            pending = false;
            continue;
        }
        let r = spaces(&r, out.is_empty() || out.ends_with('\n'));
        let mut seg = String::with_capacity(r.len());
        let mut i = 0;
        let chars: Vec<char> = r.chars().collect();
        while i < chars.len() {
            let c = chars[i];
            if pending && c.is_alphabetic() {
                let wordy = |c: char| c.is_alphabetic() || c == '\'' || c == '\u{2019}' || c == '-';
                let end = (i..chars.len()).find(|&j| !wordy(chars[j])).unwrap_or(chars.len());
                let word: String = chars[i..end].iter().collect();
                // "node.js", "src/app", "api_key", "https://", "v2": an identifier, written as it is.
                let next = chars.get(end).copied();
                let after = chars.get(end + 1).copied();
                let ident = matches!(next, Some('/' | '_' | '@' | '(' | '\\')) || next.map(|c| c.is_ascii_digit()).unwrap_or(false)
                    || (matches!(next, Some('.' | ':')) && after.map(|c| c.is_alphanumeric() || c == '/').unwrap_or(false));
                seg.push_str(&if !ident && capitalizable(&word) { upper_first(&word) } else { word });
                pending = false;
                i = end;
                continue;
            }
            if !c.is_whitespace() && !matches!(c, '"' | '\'' | '(' | '\u{201C}') {
                pending = false;
            }
            // A mid-text line with no closing punctuation, followed by a new sentence: end it with a period.
            if c == '\n' && !format && !music {
                let line = seg.rsplit('\n').next().unwrap_or("");
                let last = line.trim_end().chars().last();
                let next_line: String = chars[i + 1..].iter().skip_while(|c| **c == '\n').take_while(|c| **c != '\n').collect();
                let next_first = next_line.trim_start().chars().next();
                let is_list = |l: &str| l.trim_start().starts_with(['-', '*', '#', '|', '>']) || l.trim_start().chars().next().map(|c| c.is_ascii_digit()).unwrap_or(false);
                // "Subject: Quick update" is a header line, not a sentence.
                let header = line.split_once(':').map(|(h, _)| h.split_whitespace().count() <= 2).unwrap_or(false);
                if !header && last.map(|l| l.is_alphanumeric()).unwrap_or(false) && next_first.map(|n| n.is_uppercase()).unwrap_or(false) && !is_list(line) && !is_list(&next_line) {
                    seg.push('.');
                }
            }
            seg.push(c);
            if matches!(c, '.' | '!' | '?') && chars.get(i + 1).map(|n| n.is_whitespace()).unwrap_or(false) {
                let tok = seg.rsplit(char::is_whitespace).next().unwrap_or("").to_lowercase();
                let inner_dot = tok.trim_end_matches('.').contains('.');
                if c != '.' || (!ABBR.contains(&tok.as_str()) && !inner_dot && tok.chars().count() > 2) {
                    pending = !music;
                }
            }
            if c == '\n' && chars.get(i + 1) == Some(&'\n') {
                pending = !music;
            }
            i += 1;
        }
        out.push_str(&seg);
    }
    while out.contains("\n\n\n") {
        out = out.replace("\n\n\n", "\n\n");
    }
    let out = out.trim().to_string();
    if music { dedupe_style_line(&out) } else { out }
}

/// "lo-fi, warm keys, Warm keys, rain" keeps the first of each tag, on the first line only (lyrics are left alone).
fn dedupe_style_line(s: &str) -> String {
    let (first, rest) = match s.split_once('\n') {
        Some((a, b)) => (a, Some(b)),
        None => (s, None),
    };
    if first.contains('`') {
        return s.to_string();
    }
    let mut seen: Vec<String> = Vec::new();
    let mut tags: Vec<&str> = Vec::new();
    for t in first.split(',') {
        let k = t.trim().trim_end_matches('.').to_lowercase();
        if k.is_empty() || seen.contains(&k) {
            continue;
        }
        seen.push(k);
        tags.push(t.trim());
    }
    let line = tags.join(", ");
    match rest {
        Some(r) => format!("{line}\n{r}"),
        None => line,
    }
}

#[cfg(test)]
mod plain_chars {
    #[test]
    fn non_breaking_hyphens_and_spaces_become_plain() {
        let out = super::tidy(&super::TidyInput { text: "Add hit\u{2011}stop and a\u{00a0}small shake.".into(), target: None, plus: None });
        assert_eq!(out, "Add hit-stop and a small shake.");
    }
}

pub fn tidy_json(input: &str) -> String {
    match serde_json::from_str::<TidyInput>(input) {
        Err(e) => serde_json::json!({ "error": format!("bad input json: {e}") }).to_string(),
        Ok(i) => serde_json::json!({ "text": tidy(&i) }).to_string(),
    }
}
