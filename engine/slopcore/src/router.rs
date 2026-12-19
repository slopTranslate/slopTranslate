//! Rule-based router: domain packs by trigger score, target pack by app / URL.

use crate::pack::{Kind, PackSet};
use crate::Context;

/// Minimum score for the top domain.
/// One generic word ("slow", "build") is not enough; a phrase, a strong word or two words are.
pub const TOP_THRESHOLD: f32 = 1.5;
/// A second domain must reach this score and at least half of the top score.
pub const SECOND_THRESHOLD: f32 = 2.0;

fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Case-insensitive whole-word / whole-phrase match. `hay` and `needle` must already be lowercase.
pub fn contains_word(hay: &str, needle: &str) -> bool {
    if needle.is_empty() {
        return false;
    }
    let mut start = 0;
    while let Some(i) = hay[start..].find(needle) {
        let a = start + i;
        let b = a + needle.len();
        let before_ok = hay[..a].chars().next_back().map(|c| !is_word_char(c)).unwrap_or(true)
            || !needle.chars().next().map(is_word_char).unwrap_or(true);
        let after_ok = hay[b..].chars().next().map(|c| !is_word_char(c)).unwrap_or(true)
            || !needle.chars().next_back().map(is_word_char).unwrap_or(true);
        if before_ok && after_ok {
            return true;
        }
        start = a + needle.chars().next().map(|c| c.len_utf8()).unwrap_or(1);
    }
    false
}

fn trigger_weight(t: &str, strong: bool) -> f32 {
    // Phrases are more specific than single words; `word!` marks an unambiguous single word.
    match t.split_whitespace().count() {
        0 | 1 if strong => 2.0,
        0 | 1 => 1.0,
        2 => 2.0,
        _ => 2.5,
    }
}

/// (host, path) of a URL, lowercased, `www.` and port stripped.
pub fn url_host_path(url: &str) -> Option<(String, String)> {
    let u = url.trim().to_lowercase();
    if u.is_empty() {
        return None;
    }
    let u = u.split_once("://").map(|(_, r)| r).unwrap_or(&u);
    let (host, path) = match u.find(['/', '?', '#']) {
        Some(i) => (&u[..i], &u[i..]),
        None => (u, ""),
    };
    let host = host.rsplit('@').next().unwrap_or(host);
    let host = host.split(':').next().unwrap_or(host);
    let host = host.strip_prefix("www.").unwrap_or(host);
    if host.is_empty() {
        return None;
    }
    Some((host.to_string(), path.to_string()))
}

/// Does an `apps` entry match the bundle id or URL?
pub fn app_matches(entry: &str, bundle: Option<&str>, url: Option<&(String, String)>) -> bool {
    let entry = entry.strip_prefix("www.").unwrap_or(entry);
    if let Some(prefix) = entry.strip_suffix('*') {
        return bundle.map(|b| b.starts_with(prefix)).unwrap_or(false);
    }
    if bundle == Some(entry) {
        return true;
    }
    if let Some((host, path)) = url {
        if let Some((eh, ep)) = entry.split_once('/') {
            let ep = format!("/{ep}");
            return (host == eh || host.ends_with(&format!(".{eh}"))) && path.starts_with(&ep);
        }
        return host == entry || host.ends_with(&format!(".{entry}"));
    }
    false
}

/// Score every domain pack. Returns (id, score) sorted by score desc, then id.
pub fn score_domains(ps: &PackSet, transcript: &str, ctx: &Context) -> Vec<(String, f32)> {
    let t = transcript.to_lowercase();
    let win = ctx.window_title.as_deref().unwrap_or("").to_lowercase();
    let sel: String = ctx.selected_text.as_deref().unwrap_or("").chars().take(4000).collect::<String>().to_lowercase();
    let hints: Vec<String> = ctx
        .project
        .as_ref()
        .and_then(|p| p.stack_hints.as_ref())
        .map(|h| h.iter().map(|x| x.trim().to_lowercase()).collect())
        .unwrap_or_default();
    let bundle = ctx.bundle_id.as_deref().map(|b| b.to_lowercase());
    let url = ctx.url.as_deref().and_then(url_host_path);

    let mut scores: Vec<(String, f32)> = ps
        .of_kind(Kind::Domain)
        .map(|p| {
            let mut s = 0.0f32;
            for (i, trig) in p.triggers.iter().enumerate() {
                let w = trigger_weight(trig, p.strong.get(i).copied().unwrap_or(false));
                if contains_word(&t, trig) {
                    s += w;
                }
                if !win.is_empty() && contains_word(&win, trig) {
                    s += 0.5 * w;
                }
                if !sel.is_empty() && contains_word(&sel, trig) {
                    s += 0.4 * w;
                }
                if hints.iter().any(|h| h == trig) {
                    s += 0.75 * w;
                }
            }
            // Multi-word vague phrases from the dictionary are what people actually say.
            for e in &p.dict {
                if e.vague.iter().any(|v| v.contains(' ') && !p.triggers.contains(v) && contains_word(&t, v)) {
                    s += 1.0;
                }
            }
            if p.apps.iter().any(|a| app_matches(a, bundle.as_deref(), url.as_ref())) {
                s += 2.0;
            }
            (p.id.clone(), s)
        })
        .collect();
    scores.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal).then(a.0.cmp(&b.0)));
    scores
}

/// Top 1-2 domains above threshold, else `["general"]`. Returned in score order.
pub fn pick_domains(scores: &[(String, f32)]) -> Vec<String> {
    let mut out = Vec::new();
    if let Some((id, top)) = scores.first() {
        if *top >= TOP_THRESHOLD {
            out.push(id.clone());
            if let Some((id2, s2)) = scores.get(1) {
                if *s2 >= SECOND_THRESHOLD && *s2 >= 0.5 * top {
                    out.push(id2.clone());
                }
            }
        }
    }
    if out.is_empty() {
        out.push("general".to_string());
    }
    out
}

/// Pick the target pack id from bundle id / URL. URL match wins over bundle id (a browser is not a target).
pub fn pick_target(ps: &PackSet, ctx: &Context, domains: &[String]) -> String {
    let bundle = ctx.bundle_id.as_deref().map(|b| b.trim().to_lowercase()).filter(|b| !b.is_empty());
    let url = ctx.url.as_deref().and_then(url_host_path);
    let coding_hint = ctx
        .project
        .as_ref()
        .map(|p| p.root.as_deref().map(|r| !r.is_empty()).unwrap_or(false) || p.stack_hints.as_ref().map(|h| !h.is_empty()).unwrap_or(false))
        .unwrap_or(false)
        || domains.iter().any(|d| d == "coding");

    let targets: Vec<_> = ps.of_kind(Kind::Target).collect();
    // 1. URL host/path (most specific), 2. conditional apps with a coding hint, 3. bundle id.
    if url.is_some() {
        for p in &targets {
            if p.apps.iter().any(|a| app_matches(a, None, url.as_ref())) {
                return p.id.clone();
            }
        }
    }
    if coding_hint {
        for p in &targets {
            if p.apps_if_coding.iter().any(|a| app_matches(a, bundle.as_deref(), None)) {
                return p.id.clone();
            }
        }
    }
    if bundle.is_some() {
        for p in &targets {
            if p.apps.iter().any(|a| app_matches(a, bundle.as_deref(), None)) {
                return p.id.clone();
            }
        }
    }
    targets
        .iter()
        .find(|p| p.is_default)
        .or_else(|| targets.iter().find(|p| p.id == "chat"))
        .map(|p| p.id.clone())
        .unwrap_or_else(|| "chat".to_string())
}
