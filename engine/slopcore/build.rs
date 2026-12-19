// Embeds every pack markdown file from ../../packs (or $SLOP_PACKS_SRC) into the library.
use std::{env, fs, path::{Path, PathBuf}};

fn collect(root: &Path, dir: &Path, out: &mut Vec<(String, PathBuf)>) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        let name = e.file_name().to_string_lossy().to_string();
        if name.starts_with('.') { continue; }
        if p.is_dir() {
            collect(root, &p, out);
        } else if name.ends_with(".md") && !name.eq_ignore_ascii_case("README.md") {
            let rel = p.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/");
            out.push((rel, p.canonicalize().unwrap_or(p)));
        }
    }
}

fn main() {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    println!("cargo:rerun-if-env-changed=SLOP_PACKS_SRC");
    let packs = env::var("SLOP_PACKS_SRC").map(PathBuf::from).unwrap_or_else(|_| manifest.join("../../packs"));
    println!("cargo:rerun-if-changed={}", packs.display());
    let mut files = Vec::new();
    collect(&packs, &packs, &mut files);
    files.sort();
    let mut src = String::from("/// (path relative to packs/, file contents), embedded at build time.\npub static EMBEDDED: &[(&str, &str)] = &[\n");
    for (rel, abs) in &files {
        println!("cargo:rerun-if-changed={}", abs.display());
        src.push_str(&format!("    ({:?}, include_str!({:?})),\n", rel, abs.display().to_string()));
    }
    src.push_str("];\n");
    fs::write(PathBuf::from(env::var("OUT_DIR").unwrap()).join("embedded_packs.rs"), src).unwrap();
}
