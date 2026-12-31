//! Icons: one Nerd Font glyph per relic, incense and status. The rules crate names the
//! things; the glyphs are sprite files (`crates/art/data/icons`: `relic_<id>`, `incense_<id>`
//! and `status_<id>`, the id in snake case). No two relics, no two incense and no two statuses
//! share a glyph (see the tests). A thing with no file shows the placeholder glyph.

use gloam_core::incense::IncenseId;
use gloam_core::relic::RelicId;
use gloam_core::status::Status;

/// The glyph of the icon file `<kind>_<id>`.
fn glyph(kind: &str, id: &impl std::fmt::Debug) -> char {
    let sprite = gloam_art::icon_or_placeholder(&format!("{kind}_{}", super::snake(id)));
    sprite
        .idle()
        .art
        .first()
        .and_then(|row| row.chars().next())
        .expect("an icon is one glyph")
}

/// One distinct glyph per relic; each relic owns its own.
pub fn relic_icon(id: RelicId) -> char {
    glyph("relic", &id)
}

/// One distinct glyph per incense.
pub fn incense_icon(id: IncenseId) -> char {
    glyph("incense", &id)
}

/// A Nerd Font glyph for a status, distinct from every other status's (Weak and Frail
/// are drawn with a cross added over a grey one: see `icons::status`).
pub fn status_glyph(s: Status) -> char {
    glyph("status", &s)
}
