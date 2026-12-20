//! Pack format: markdown with a small YAML-ish frontmatter.
//!
//! ```text
//! ---
//! id: game-dev
//! kind: domain            # domain | target | core
//! name: Game development
//! triggers: [jump, "game feel", godot!]   # inline or block list; phrases weigh 2, a trailing ! marks an
//!                                          # unambiguous word (weight 2). Dictionary vague phrases also count.
//! apps: [org.godotengine.godot, figma.com, labs.google/fx/tools/flow, com.jetbrains.*]
//! apps_if_coding: [...]   # target packs only: match these apps only when there is a coding hint
//! default: true           # target packs only: the fallback target
//! ---
//! ## Vibe dictionary
//! - "feels floaty" / "jump feels weird" -> coyote time, jump buffering (grace window)
//! ## Prompt skeleton
//! ## Anti-slop
//! ## Examples
//! ### Example title
//! ```

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

include!(concat!(env!("OUT_DIR"), "/embedded_packs.rs"));

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Core,
    Domain,
    Target,
}

#[derive(Debug, Clone)]
pub struct DictEntry {
    /// Vague phrases, lowercased, quotes stripped.
    pub vague: Vec<String>,
    /// Precise terms as written (parenthetical notes removed).
    pub terms: Vec<String>,
    /// The original line without the leading bullet.
    pub line: String,
    /// Subject keywords from `[fintech, dashboard]` after the vague phrases: the row is injected only when one
    /// appears in the transcript or context. `[default]` = injected when no subject row for the same want matched.
    /// Empty = always injected.
    pub subjects: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct Pack {
    pub id: String,
    pub kind: Kind,
    pub name: String,
    /// Lowercased, deduped, `!` stripped.
    pub triggers: Vec<String>,
    /// Parallel to `triggers`: true when the author marked it `word!` (unambiguous).
    pub strong: Vec<bool>,
    /// Lowercased bundle ids, hosts, host/path prefixes, or prefix* wildcards.
    pub apps: Vec<String>,
    pub apps_if_coding: Vec<String>,
    pub is_default: bool,
    /// Body after frontmatter, with a leading `# Title` line removed.
    pub body: String,
    /// (lowercased heading, content) for each `## ` section.
    pub sections: Vec<(String, String)>,
    pub dict: Vec<DictEntry>,
    /// `## Types` rows: what a professional knows a type of thing needs (landing page, cold email), sent only when it matches.
    pub types: Vec<DictEntry>,
    pub examples: Vec<String>,
    pub source: String,
}

impl Pack {
    pub fn section(&self, name: &str) -> Option<&str> {
        let name = name.to_ascii_lowercase();
        self.sections
            .iter()
            .find(|(h, _)| *h == name || h.starts_with(&name))
            .map(|(_, c)| c.as_str())
            .filter(|c| !c.trim().is_empty())
    }
}

fn unquote(s: &str) -> String {
    let s = s.trim();
    let s = s
        .strip_prefix('"')
        .and_then(|x| x.strip_suffix('"'))
        .or_else(|| s.strip_prefix('\'').and_then(|x| x.strip_suffix('\'')))
        .unwrap_or(s);
    s.trim().to_string()
}

/// Split on `sep` outside quotes and parentheses.
pub fn split_top_pub(s: &str, sep: char) -> Vec<String> {
    split_top(s, sep)
}

fn split_top(s: &str, sep: char) -> Vec<String> {
    let mut out = Vec::new();
    let (mut depth, mut quote, mut cur) = (0i32, None::<char>, String::new());
    for c in s.chars() {
        match (quote, c) {
            (Some(q), _) if c == q => {
                quote = None;
                cur.push(c)
            }
            (Some(_), _) => cur.push(c),
            (None, '"') => {
                quote = Some('"');
                cur.push(c)
            }
            (None, '(') | (None, '[') => {
                depth += 1;
                cur.push(c)
            }
            (None, ')') | (None, ']') => {
                depth -= 1;
                cur.push(c)
            }
            (None, c) if c == sep && depth <= 0 => out.push(std::mem::take(&mut cur)),
            _ => cur.push(c),
        }
    }
    out.push(cur);
    out.into_iter().map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect()
}

fn parse_list(v: &str) -> Vec<String> {
    let v = v.trim();
    let inner = v.strip_prefix('[').and_then(|x| x.strip_suffix(']')).unwrap_or(v);
    split_top(inner, ',').iter().map(|x| unquote(x)).filter(|x| !x.is_empty()).collect()
}

fn parse_frontmatter(text: &str) -> (BTreeMap<String, Vec<String>>, &str) {
    let mut map: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let t = text.trim_start_matches('\u{feff}').trim_start();
    let Some(rest) = t.strip_prefix("---") else { return (map, t) };
    let rest = rest.trim_start_matches(['\r', ' ']).strip_prefix('\n').unwrap_or(rest);
    // find closing --- line
    let mut end = None;
    let mut pos = 0;
    for line in rest.split_inclusive('\n') {
        if line.trim_end() == "---" {
            end = Some((pos, pos + line.len()));
            break;
        }
        pos += line.len();
    }
    let Some((fm_end, body_start)) = end else { return (map, t) };
    let mut last_key: Option<String> = None;
    for line in rest[..fm_end].lines() {
        let l = line.trim();
        if l.is_empty() || l.starts_with('#') {
            continue;
        }
        if let Some(item) = l.strip_prefix("- ") {
            if let Some(k) = &last_key {
                map.entry(k.clone()).or_default().push(unquote(item));
            }
            continue;
        }
        if let Some((k, v)) = l.split_once(':') {
            let k = k.trim().to_ascii_lowercase();
            let v = v.trim();
            // strip trailing comment
            let v = if v.starts_with('[') || v.starts_with('"') { v } else { v.split(" #").next().unwrap_or(v).trim() };
            let vals = if v.starts_with('[') { parse_list(v) } else if v.is_empty() { vec![] } else { vec![unquote(v)] };
            map.insert(k.clone(), vals);
            last_key = Some(k);
        }
    }
    (map, &rest[body_start..])
}

fn clean_term(t: &str) -> String {
    let t = match t.find('(') {
        Some(i) => &t[..i],
        None => t,
    };
    t.trim()
        .trim_matches(|c: char| c == '.' || c == ';' || c == '`' || c == '*' || c == '"' || c.is_whitespace())
        .to_string()
}

fn parse_dict_line(line: &str) -> Option<DictEntry> {
    let l = line.trim();
    let l = l.strip_prefix("- ").or_else(|| l.strip_prefix("* "))?;
    let (left, right) = l.split_once("->").or_else(|| l.split_once('→'))?;
    let mut vague: Vec<String> = Vec::new();
    let mut rest = left;
    while let Some(i) = rest.find('"') {
        let after = &rest[i + 1..];
        match after.find('"') {
            Some(j) => {
                vague.push(after[..j].trim().to_lowercase());
                rest = &after[j + 1..];
            }
            None => break,
        }
    }
    if vague.is_empty() {
        vague = left.split('/').map(|x| x.trim().to_lowercase()).filter(|x| !x.is_empty()).collect();
    }
    let terms: Vec<String> = split_top(right, ',')
        .iter()
        .map(|t| clean_term(t))
        .filter(|t| t.chars().filter(|c| c.is_alphanumeric()).count() >= 2)
        .collect();
    if terms.is_empty() {
        return None;
    }
    let subjects: Vec<String> = match (left.rfind('['), left.rfind(']')) {
        (Some(a), Some(b)) if b > a => left[a + 1..b].split(',').map(|x| x.trim().trim_matches('"').to_lowercase()).filter(|x| !x.is_empty()).collect(),
        _ => vec![],
    };
    Some(DictEntry { vague, terms, line: l.trim().to_string(), subjects })
}

pub fn parse_pack(text: &str, source: &str) -> Result<Pack, String> {
    let (fm, body) = parse_frontmatter(text);
    let first = |k: &str| fm.get(k).and_then(|v| v.first()).cloned();
    let stem = Path::new(source).file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    let id = first("id").unwrap_or_else(|| stem.trim_start_matches('_').to_string());
    if id.is_empty() {
        return Err(format!("{source}: pack has no id"));
    }
    let kind = match first("kind").map(|k| k.to_ascii_lowercase()).as_deref() {
        Some("core") => Kind::Core,
        Some("target") => Kind::Target,
        Some("domain") => Kind::Domain,
        Some(other) => return Err(format!("{source}: unknown kind '{other}'")),
        None if stem.starts_with('_') || id == "core" => Kind::Core,
        None if source.contains("targets/") => Kind::Target,
        None => Kind::Domain,
    };
    let lower = |k: &str| -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for x in fm.get(k).into_iter().flatten() {
            let x = x.to_lowercase();
            if !x.is_empty() && !out.contains(&x) {
                out.push(x); // deduped: a repeated trigger must not score twice
            }
        }
        out
    };

    // Drop a leading "# Title" line from the body.
    let mut body = body.trim_start();
    if body.starts_with("# ") {
        body = body.split_once('\n').map(|(_, r)| r).unwrap_or("").trim_start();
    }

    let mut sections: Vec<(String, String)> = Vec::new();
    let mut cur: Option<(String, String)> = None;
    for line in body.lines() {
        if let Some(h) = line.strip_prefix("## ") {
            if let Some(s) = cur.take() {
                sections.push(s);
            }
            cur = Some((h.trim().to_lowercase(), String::new()));
        } else if let Some((_, c)) = cur.as_mut() {
            c.push_str(line);
            c.push('\n');
        }
    }
    if let Some(s) = cur.take() {
        sections.push(s);
    }
    for (_, c) in sections.iter_mut() {
        *c = c.trim().to_string();
    }

    let mut triggers = Vec::new();
    let mut strong = Vec::new();
    for t in lower("triggers") {
        let s = t.ends_with('!');
        let t = t.trim_end_matches('!').trim().to_string();
        if !t.is_empty() && !triggers.contains(&t) {
            triggers.push(t);
            strong.push(s);
        }
    }
    let mut pack = Pack {
        name: first("name").unwrap_or_else(|| id.clone()),
        id,
        kind,
        triggers,
        strong,
        apps: lower("apps"),
        apps_if_coding: lower("apps_if_coding"),
        is_default: matches!(first("default").as_deref(), Some("true") | Some("yes")),
        body: body.trim().to_string(),
        sections,
        dict: Vec::new(),
        types: Vec::new(),
        examples: Vec::new(),
        source: source.to_string(),
    };
    if let Some(d) = pack.section("vibe dictionary") {
        pack.dict = d.lines().filter_map(parse_dict_line).collect();
    }
    if let Some(d) = pack.section("types") {
        pack.types = d.lines().filter_map(parse_dict_line).collect();
    }
    if let Some(ex) = pack.section("examples") {
        let mut items: Vec<String> = Vec::new();
        for line in ex.lines() {
            if line.starts_with("### ") || items.is_empty() {
                items.push(String::new());
            }
            let last = items.last_mut().unwrap();
            last.push_str(line);
            last.push('\n');
        }
        pack.examples = items.into_iter().map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
    }
    Ok(pack)
}

#[derive(Debug, Clone, Default)]
pub struct PackSet {
    pub packs: BTreeMap<String, Pack>,
    pub warnings: Vec<String>,
}

impl PackSet {
    /// Built-in packs only (embedded at compile time).
    pub fn embedded() -> PackSet {
        let mut ps = PackSet::default();
        for (path, text) in EMBEDDED {
            ps.insert(parse_pack(text, path));
        }
        ps
    }

    /// Built-ins plus every `*.md` in `dir` (and its subfolders); same id replaces the built-in.
    pub fn load(dir: Option<&Path>) -> PackSet {
        let mut ps = PackSet::embedded();
        if let Some(dir) = dir {
            for (p, _, _) in scan_dir(dir) {
                let src = p.strip_prefix(dir).unwrap_or(&p).to_string_lossy().replace('\\', "/");
                match std::fs::read_to_string(&p) {
                    Ok(text) => ps.insert(parse_pack(&text, &format!("user:{src}"))),
                    Err(e) => ps.warnings.push(format!("user:{src}: {e}")),
                }
            }
        }
        ps
    }

    fn insert(&mut self, r: Result<Pack, String>) {
        match r {
            Ok(p) => {
                self.packs.insert(p.id.clone(), p);
            }
            Err(e) => self.warnings.push(e),
        }
    }

    pub fn get(&self, id: &str) -> Option<&Pack> {
        self.packs.get(id)
    }
    pub fn core(&self) -> Option<&Pack> {
        self.packs.values().find(|p| p.kind == Kind::Core)
    }
    pub fn of_kind(&self, k: Kind) -> impl Iterator<Item = &Pack> {
        self.packs.values().filter(move |p| p.kind == k)
    }
}

pub type DirSig = Vec<(PathBuf, Option<SystemTime>, u64)>;

/// `*.md` files in dir and one level of subfolders, sorted, with mtime and size (the cache key).
pub fn scan_dir(dir: &Path) -> DirSig {
    let mut out = Vec::new();
    let walk = |d: &Path, out: &mut DirSig, subdirs: &mut Vec<PathBuf>| {
        if let Ok(rd) = std::fs::read_dir(d) {
            for e in rd.flatten() {
                let p = e.path();
                let Ok(md) = e.metadata() else { continue };
                if md.is_dir() {
                    subdirs.push(p);
                } else if p.extension().map(|x| x == "md").unwrap_or(false) {
                    out.push((p, md.modified().ok(), md.len()));
                }
            }
        }
    };
    let mut subdirs = Vec::new();
    walk(dir, &mut out, &mut subdirs);
    let mut ignored = Vec::new();
    for s in subdirs {
        walk(&s, &mut out, &mut ignored);
    }
    out.sort();
    out
}
