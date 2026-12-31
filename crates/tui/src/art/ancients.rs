//! The ancients' pictures: the big one for their screen and the small emblem for the map.
//! Both are in one sprite file each (`crates/art/data/ancients`): the `idle` frame is the big
//! picture and the `emblem` frame the map's.

use gloam_art::Sprite;
use gloam_core::ancient::Ancient;

pub const EMBLEM_H: usize = 5;
pub const EMBLEM_MAX_W: usize = 10;

/// A picture for the map: each row is its cells, one character each, and a string of the
/// same length naming what colours them: `F` fold (thin outline), `B` body, `G` glow
/// (lamps, fire, eyes), `M` mote (smoke, ash, sparks); a space for an empty cell.
pub type Emblem = [(&'static str, &'static str); EMBLEM_H];

/// The file name of an ancient's sprite, without `.toml`; `"placeholder"` for one not yet
/// drawn.
fn file(who: Ancient) -> &'static str {
    match who {
        Ancient::Lamplighter => "lamplighter",
        Ancient::Gravewarden => "gravewarden",
        Ancient::Ashweather => "ashweather",
    }
}

/// The sprite of an ancient: the placeholder when it has none yet.
pub fn ancient_sprite(who: Ancient) -> &'static Sprite {
    gloam_art::ancient_or_placeholder(file(who))
}

/// A big picture of them in block and box-drawing characters: up to 30 lines and 116
/// columns. The front end centres it and lays the choices over its bottom.
pub fn ancient(who: Ancient) -> &'static [&'static str] {
    ancient_sprite(who).idle().art
}

/// A small emblem for the map, [`EMBLEM_H`] rows tall and up to [`EMBLEM_MAX_W`] cells
/// wide (every row of one emblem the same width).
pub fn emblem(who: Ancient) -> Emblem {
    let frame = ancient_sprite(who).frame("emblem");
    let color = frame.color.expect("an emblem is coloured");
    std::array::from_fn(|y| (frame.art[y], color[y]))
}
