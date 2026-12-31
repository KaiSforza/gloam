//! Words live in `gloam-middle`, glyphs and layout in `tui`. A string literal of four or
//! more words in `src/view` is a sentence the harness front end could not show, so it
//! belongs in `middle/src/text/screens`. A few literals are allowed (see [`ALLOWED`]).

use std::fs;
use std::path::{Path, PathBuf};

/// Literals that may stay in the view, each with the reason.
const ALLOWED: [&str; 7] = [
    // A panic message for the developer, not the player.
    "a boss has an icon",
    // Key hints built from arrow glyphs, which `middle` may not hold (`no_glyphs.rs`).
    "←/→ choose   Enter go   d deck   q quit",
    "←/→ choose   Enter go   d deck   q menu",
    "←/→ choose   Enter buy   d deck",
    "←/→ choose   Enter begin   r random seed   e edit seed   Esc back",
    "↑/↓ choose   Enter select   q quit",
    "↑↓ choose   ←→ or Enter change   Esc closes",
];

fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<_> = fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            sources(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs")
            && path.file_name().is_some_and(|n| n != "tests.rs")
        {
            out.push(path);
        }
    }
}

/// The string literals of some Rust source with their 1-based lines: comments, char
/// literals and everything from `#[cfg(test)]` on are left out.
fn literals(src: &str) -> Vec<(usize, String)> {
    let src = src.split("#[cfg(test)]").next().unwrap();
    let chars: Vec<char> = src.chars().collect();
    let (mut found, mut line, mut i) = (Vec::new(), 1, 0);
    while i < chars.len() {
        match chars[i] {
            '\n' => line += 1,
            '/' if chars.get(i + 1) == Some(&'/') => {
                while i < chars.len() && chars[i] != '\n' {
                    i += 1;
                }
                continue;
            }
            // A char literal such as '"' or '\'' (a lifetime has no closing quote).
            '\'' => {
                let end = if chars.get(i + 1) == Some(&'\\') {
                    i + 3
                } else {
                    i + 2
                };
                if chars.get(end) == Some(&'\'') {
                    i = end;
                }
            }
            '"' => {
                let start = line;
                let mut text = String::new();
                i += 1;
                while i < chars.len() && chars[i] != '"' {
                    if chars[i] == '\\' {
                        i += 1;
                    }
                    if chars[i] == '\n' {
                        line += 1;
                    }
                    text.push(chars[i]);
                    i += 1;
                }
                found.push((start, text));
            }
            _ => {}
        }
        i += 1;
    }
    found
}

/// Words in a literal: runs between spaces that hold a letter outside `{placeholders}`.
fn words(text: &str) -> usize {
    let mut plain = String::new();
    let mut depth = 0;
    for c in text.chars() {
        match c {
            '{' => depth += 1,
            '}' if depth > 0 => depth -= 1,
            _ if depth == 0 => plain.push(c),
            _ => {}
        }
    }
    plain
        .split_whitespace()
        .filter(|w| w.chars().any(char::is_alphabetic))
        .count()
}

#[test]
fn the_scanner_reads_literals_and_counts_words() {
    let src = "let a = \"one two\"; // \"not here a b c d\"\nlet b = '\"'; let c = \"a b\\\"c d e\";\n#[cfg(test)]\nmod t { \"x y z w v\" }";
    assert_eq!(
        literals(src),
        [(1, "one two".to_string()), (2, "a b\"c d e".to_string())]
    );
    assert_eq!(words("Take up to {POOL_PICKS} ({} selected)"), 4);
    assert_eq!(words("{a} {b}   {c}"), 0);
}

#[test]
fn no_view_holds_a_sentence() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/view");
    let mut files = Vec::new();
    sources(&src, &mut files);
    assert!(files.len() > 10, "found only {} sources", files.len());
    let mut bad = Vec::new();
    for file in &files {
        let text = fs::read_to_string(file).unwrap();
        for (line, lit) in literals(&text) {
            if words(&lit) >= 4 && !ALLOWED.contains(&lit.as_str()) {
                bad.push(format!(
                    "{}:{line}: {lit:?}",
                    file.strip_prefix(&src).unwrap().display()
                ));
            }
        }
    }
    assert!(
        bad.is_empty(),
        "sentences in tui/src/view (move them to middle/src/text/screens):\n{}",
        bad.join("\n")
    );
}
