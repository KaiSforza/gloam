//! `middle` draws nothing: no glyph, icon or art lives in its sources. Those belong to
//! the front end (`tui`, `src/icons.rs` and `src/art`). Wording is fine.

use std::fs;
use std::path::{Path, PathBuf};

/// The few non-ASCII characters of plain wording that a player reads and any front end
/// would show the same:
/// - `·` U+00B7, a separator in the harness's header and intents ("seed X · act 1");
/// - `—` U+2014, the dash between a name and what it does ("Whetstone Chip — Hit harder.");
/// - `→` U+2192, "before → after" in an upgrade's description.
const WORDING: [char; 3] = ['\u{b7}', '\u{2014}', '\u{2192}'];

fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            sources(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

fn private_use(c: char) -> bool {
    matches!(c as u32, 0xE000..=0xF8FF | 0xF0000..=0xFFFFD)
}

/// Code points written as `\u{..}` escapes in a line, which hide a glyph from a scan of
/// the characters themselves.
fn escapes(line: &str) -> Vec<char> {
    let mut found = Vec::new();
    let mut rest = line;
    while let Some(at) = rest.find("\\u{") {
        rest = &rest[at + 3..];
        let Some(end) = rest.find('}') else { break };
        if let Some(c) = u32::from_str_radix(&rest[..end], 16)
            .ok()
            .and_then(char::from_u32)
        {
            found.push(c);
        }
        rest = &rest[end..];
    }
    found
}

#[test]
fn escapes_are_found_and_checked_like_characters() {
    assert_eq!(
        escapes(r#"let a = "\u{f24d}"; let b = '\u{b7}';"#),
        ['\u{f24d}', '\u{b7}']
    );
    assert!(escapes("no escapes here").is_empty());
}

#[test]
fn no_source_of_middle_holds_a_glyph() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    sources(&src, &mut files);
    assert!(files.len() > 10, "found only {} sources", files.len());
    let mut bad = Vec::new();
    for file in &files {
        let text = fs::read_to_string(file).unwrap();
        for (n, line) in text.lines().enumerate() {
            for c in line.chars().chain(escapes(line)) {
                if private_use(c) || (!c.is_ascii() && !WORDING.contains(&c)) {
                    bad.push(format!(
                        "{}:{}: U+{:04X}",
                        file.strip_prefix(&src).unwrap().display(),
                        n + 1,
                        c as u32
                    ));
                }
            }
        }
    }
    assert!(bad.is_empty(), "glyphs in middle:\n{}", bad.join("\n"));
}

#[test]
fn the_allowed_wording_is_not_private_use() {
    assert!(WORDING.iter().all(|&c| !private_use(c)));
}
