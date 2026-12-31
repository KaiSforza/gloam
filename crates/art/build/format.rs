//! The sprite file format: parsing, checking, and writing the Rust source of a sprite.
//! Used by `build.rs`, and by `tests/format.rs` (which includes this file) to test it.

use serde::Deserialize;
use std::collections::BTreeMap;
use std::fmt::Write as _;
use unicode_width::UnicodeWidthChar;

pub const IDLE: &str = "idle";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    name: String,
    #[serde(default)]
    palette: BTreeMap<String, String>,
    frames: BTreeMap<String, FrameSrc>,
    #[serde(default)]
    animations: BTreeMap<String, AnimationSrc>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FrameSrc {
    art: Option<String>,
    color: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AnimationSrc {
    #[serde(default, rename = "loop")]
    looped: bool,
    steps: Vec<StepSrc>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StepSrc {
    pub frame: String,
    pub ms: u32,
    #[serde(default)]
    pub dx: i32,
    #[serde(default)]
    pub dy: i32,
    #[serde(default)]
    pub hit: bool,
}

/// A checked sprite.
#[derive(Debug)]
pub struct Sprite {
    pub name: String,
    pub width: usize,
    pub height: usize,
    pub palette: Vec<(char, String)>,
    pub frames: Vec<FrameOut>,
    pub animations: Vec<(String, bool, Vec<StepSrc>)>,
}

#[derive(Debug)]
pub struct FrameOut {
    pub name: String,
    /// What the frame shows: its own art, or `idle`'s when it has none.
    pub art: Vec<String>,
    pub color: Option<Vec<String>>,
    /// The frame has no art of its own and shares `idle`'s rows.
    pub is_idle_copy: bool,
}

/// Parses and checks the text of the file `<stem>.toml`.
pub fn load_str(stem: &str, text: &str) -> Result<Sprite, String> {
    let file: File = toml::from_str(text).map_err(|e| e.to_string().trim_end().to_string())?;
    if file.name != stem {
        return Err(format!(
            "name = {:?} must be the file name {stem:?}",
            file.name
        ));
    }
    let name_ok = file
        .name
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
    if !name_ok || file.name.is_empty() {
        return Err("a name is lowercase ASCII letters, digits and `_`".into());
    }

    let mut palette = Vec::new();
    for (letter, role) in &file.palette {
        let mut chars = letter.chars();
        match (chars.next(), chars.next()) {
            (Some(c), None) if c != ' ' => palette.push((c, role.clone())),
            _ => {
                return Err(format!(
                    "[palette] key {letter:?} must be one letter, not a space"
                ));
            }
        }
        if role.is_empty() {
            return Err(format!("[palette] {letter}: the role is empty"));
        }
    }

    let Some(idle) = file.frames.get(IDLE) else {
        return Err("there is no [frames.idle]".into());
    };
    let Some(idle_art) = &idle.art else {
        return Err("[frames.idle] has no art".into());
    };
    let idle_art = rows(idle_art);
    let idle_color = idle.color.as_deref().map(rows);

    // The size of a sprite is the box that holds all its frames.
    let (mut width, mut height) = (0, 0);
    let mut frames = Vec::new();
    for (name, frame) in &file.frames {
        let at = format!("frames.{name}");
        let (art, color, is_idle_copy) = match (&frame.art, &frame.color) {
            (Some(art), color) => (rows(art), color.as_deref().map(rows), false),
            (None, Some(_)) => {
                return Err(format!(
                    "[{at}] has a color layer but no art: a frame with no art is idle's, so \
                     it takes idle's colours too"
                ));
            }
            (None, None) => (idle_art.clone(), idle_color.clone(), true),
        };
        if !is_idle_copy {
            width = width.max(widest(&art, &at)?);
            height = height.max(art.len());
        }
        // A copy of idle is idle: its own check says what is wrong.
        if let Some(layer) = color.as_ref().filter(|_| !is_idle_copy) {
            check_color(&at, &art, layer, &palette)?;
        }
        frames.push(FrameOut {
            name: name.clone(),
            art,
            color,
            is_idle_copy,
        });
    }

    let mut animations = Vec::new();
    for (name, anim) in file.animations {
        if anim.steps.is_empty() {
            return Err(format!("[animations.{name}] has no steps"));
        }
        for (i, step) in anim.steps.iter().enumerate() {
            if !file.frames.contains_key(&step.frame) {
                return Err(format!(
                    "[animations.{name}] step {} shows frame {:?}, which does not exist",
                    i + 1,
                    step.frame
                ));
            }
            if step.ms == 0 {
                return Err(format!("[animations.{name}] step {} lasts 0 ms", i + 1));
            }
            if step.hit && name != "attack" && !name.starts_with("move_") {
                return Err(format!(
                    "[animations.{name}] step {} has `hit`, which only `attack` and `move_*` may",
                    i + 1
                ));
            }
        }
        animations.push((name, anim.looped, anim.steps));
    }

    Ok(Sprite {
        name: file.name,
        width,
        height,
        palette,
        frames,
        animations,
    })
}

/// The rows of a multi-line string: TOML has dropped the newline after the opening quotes,
/// and the one before the closing quotes ends the last row.
fn rows(text: &str) -> Vec<String> {
    let text = text.strip_suffix('\n').unwrap_or(text);
    text.split('\n').map(str::to_string).collect()
}

/// The cells of a row; every glyph must be one cell wide.
fn cells(row: &str) -> Result<usize, String> {
    let mut n = 0;
    for c in row.chars() {
        match c.width() {
            Some(1) => n += 1,
            other => {
                return Err(format!(
                    "{c:?} (U+{:04X}) is {} cells wide; glyphs must be one",
                    c as u32,
                    other.map_or("not a printable glyph, so 0".to_string(), |w| w.to_string())
                ));
            }
        }
    }
    Ok(n)
}

fn widest(art: &[String], at: &str) -> Result<usize, String> {
    let mut widest = 0;
    for (y, row) in art.iter().enumerate() {
        let n = cells(row).map_err(|e| format!("[{at}] row {}: {e}", y + 1))?;
        widest = widest.max(n);
    }
    Ok(widest)
}

fn check_color(
    at: &str,
    art: &[String],
    layer: &[String],
    palette: &[(char, String)],
) -> Result<(), String> {
    if layer.len() != art.len() {
        return Err(format!(
            "[{at}] color has {} rows, art has {}",
            layer.len(),
            art.len()
        ));
    }
    for (y, (row, paint)) in art.iter().zip(layer).enumerate() {
        let glyphs: Vec<char> = row.chars().collect();
        let letters: Vec<char> = paint.chars().collect();
        if letters.len() > glyphs.len() {
            return Err(format!(
                "[{at}] row {}: color is {} cells, longer than the art ({})",
                y + 1,
                letters.len(),
                glyphs.len()
            ));
        }
        for (x, glyph) in glyphs.iter().enumerate() {
            let letter = letters.get(x).copied().unwrap_or(' ');
            let at_cell = format!("[{at}] row {} column {}", y + 1, x + 1);
            match (*glyph == ' ', letter == ' ') {
                (false, true) => return Err(format!("{at_cell}: {glyph:?} has no colour letter")),
                (true, false) => {
                    return Err(format!(
                        "{at_cell}: colour letter {letter:?} under a blank cell"
                    ));
                }
                _ => {}
            }
            if letter != ' ' && !palette.iter().any(|(c, _)| *c == letter) {
                return Err(format!(
                    "{at_cell}: colour letter {letter:?} is not in [palette]"
                ));
            }
        }
    }
    Ok(())
}

/// The Rust source of a sprite as a `static` called `ident`. The rows of a frame are
/// statics of their own, so that a frame without art of its own shares those of `idle`.
pub fn emit(out: &mut String, ident: &str, s: &Sprite) {
    let strs = |rows: &[String]| {
        rows.iter()
            .map(|r| format!("{r:?}"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let key = |frame: &str| format!("{ident}_{}", frame.to_uppercase());
    // Rows of the frames that have their own.
    for f in s.frames.iter().filter(|f| !f.is_idle_copy) {
        writeln!(
            out,
            "static {}_ART: [&str; {}] = [{}];",
            key(&f.name),
            f.art.len(),
            strs(&f.art)
        )
        .unwrap();
        if let Some(color) = &f.color {
            writeln!(
                out,
                "static {}_COLOR: [&str; {}] = [{}];",
                key(&f.name),
                color.len(),
                strs(color)
            )
            .unwrap();
        }
    }
    let palette: Vec<String> = s
        .palette
        .iter()
        .map(|(c, role)| format!("({c:?}, {role:?})"))
        .collect();
    let idle_has_color = s.frames.iter().any(|f| f.name == IDLE && f.color.is_some());
    let frames: Vec<String> = s
        .frames
        .iter()
        .map(|f| {
            let owner = if f.is_idle_copy {
                key(IDLE)
            } else {
                key(&f.name)
            };
            let has_color = if f.is_idle_copy {
                idle_has_color
            } else {
                f.color.is_some()
            };
            let color = if has_color {
                format!("Some(&{owner}_COLOR)")
            } else {
                "None".to_string()
            };
            format!(
                "Frame {{ name: {:?}, art: &{owner}_ART, color: {color} }}",
                f.name
            )
        })
        .collect();
    let animations: Vec<String> = s
        .animations
        .iter()
        .map(|(name, looped, steps)| {
            let steps: Vec<String> = steps
                .iter()
                .map(|st| {
                    format!(
                        "Step {{ frame: {:?}, ms: {}, dx: {}, dy: {}, hit: {} }}",
                        st.frame, st.ms, st.dx, st.dy, st.hit
                    )
                })
                .collect();
            format!(
                "Animation {{ name: {name:?}, looped: {looped}, steps: &[{}] }}",
                steps.join(", ")
            )
        })
        .collect();
    writeln!(
        out,
        "static {ident}: Sprite = Sprite {{\n    name: {:?},\n    width: {},\n    height: {},\n    \
         palette: &[{}],\n    frames: &[\n        {},\n    ],\n    animations: &[{}],\n}};\n",
        s.name,
        s.width,
        s.height,
        palette.join(", "),
        frames.join(",\n        "),
        animations.join(", ")
    )
    .unwrap();
}
