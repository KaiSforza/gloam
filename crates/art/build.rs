//! Reads every sprite file in `data/<kind>/*.toml`, checks it, and writes the Rust source of
//! the sprites into `OUT_DIR/sprites.rs` (included by `src/lib.rs`). The format is
//! described in `docs/art.md`; `build/format.rs` does the reading and checking. Any mistake
//! stops the build with the file, frame and row.

#[path = "build/format.rs"]
mod format;

use format::{Sprite, emit, load_str};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// The directory of each kind, the name of its registry and of its functions.
const KINDS: [(&str, &str, &str); 6] = [
    ("enemies", "ENEMIES", "enemy"),
    ("bosses", "BOSSES", "boss"),
    ("ancients", "ANCIENTS", "ancient"),
    ("icons", "ICONS", "icon"),
    ("cards", "CARDS", "card"),
    ("characters", "CHARACTERS", "character"),
];

const PLACEHOLDER: &str = "_placeholder";

fn main() {
    println!("cargo:rerun-if-changed=data");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=build");
    let root = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("data");
    let mut out = String::new();
    let mut failures = Vec::new();
    for (dir, registry, single) in KINDS {
        if let Err(mut errors) = kind(&root.join(dir), dir, registry, single, &mut out) {
            failures.append(&mut errors);
        }
    }
    if !failures.is_empty() {
        eprintln!("\nthe sprite files are not valid:");
        for f in &failures {
            eprintln!("  {f}");
        }
        eprintln!("(see docs/art.md for the format)\n");
        panic!("{} sprite error(s)", failures.len());
    }
    let dest = PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("sprites.rs");
    std::fs::write(dest, out).unwrap();
}

/// Reads one kind's directory and appends its statics and registry to `out`.
fn kind(
    path: &Path,
    dir: &str,
    registry: &str,
    single: &str,
    out: &mut String,
) -> Result<(), Vec<String>> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(path)
        .map_err(|e| vec![format!("{}: {e}", path.display())])?
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "toml"))
        .collect();
    files.sort();
    let mut errors = Vec::new();
    let mut sprites: Vec<Sprite> = Vec::new();
    for file in &files {
        let name = file.file_name().unwrap().to_string_lossy();
        let stem = file.file_stem().unwrap().to_string_lossy();
        let loaded = std::fs::read_to_string(file)
            .map_err(|e| e.to_string())
            .and_then(|text| load_str(&stem, &text));
        match loaded {
            Ok(s) => sprites.push(s),
            Err(e) => errors.push(format!("data/{dir}/{name}: {e}")),
        }
    }
    if !sprites.iter().any(|s| s.name == PLACEHOLDER) {
        errors.push(format!("data/{dir}/{PLACEHOLDER}.toml is missing"));
    }
    if !errors.is_empty() {
        return Err(errors);
    }
    sprites.sort_by(|a, b| a.name.cmp(&b.name));
    let upper = single.to_uppercase();
    let mut real = Vec::new();
    for s in &sprites {
        let ident = if s.name == PLACEHOLDER {
            format!("{upper}_PLACEHOLDER")
        } else {
            format!("{upper}_{}", s.name.to_uppercase())
        };
        emit(out, &ident, s);
        if s.name != PLACEHOLDER {
            real.push(format!("&{ident}"));
        }
    }
    write!(
        out,
        "/// The real sprites of this kind, sorted by name.\n\
         pub static {registry}: &[&Sprite] = &[{}];\n\
         /// The sprite called `name`, if there is one (never the placeholder).\n\
         pub fn {single}(name: &str) -> Option<&'static Sprite> {{\n\
         \x20   {registry}.binary_search_by(|s| s.name.cmp(name)).ok().map(|i| {registry}[i])\n\
         }}\n\
         /// The placeholder: what shows for a thing that has no sprite yet.\n\
         pub fn {single}_placeholder() -> &'static Sprite {{\n\
         \x20   &{upper}_PLACEHOLDER\n\
         }}\n\
         /// The sprite called `name`, or the placeholder when there is none.\n\
         pub fn {single}_or_placeholder(name: &str) -> &'static Sprite {{\n\
         \x20   {single}(name).unwrap_or(&{upper}_PLACEHOLDER)\n\
         }}\n\n",
        real.join(", ")
    )
    .unwrap();
    Ok(())
}
