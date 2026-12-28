//! Pictures. The rules crate knows nothing about how a card, enemy or character looks;
//! each table here is keyed by the id the rules crate hands out.

mod cards;
mod enemies;
mod icons;

pub use cards::card;
pub use enemies::{enemy, enemy_icon};
pub use icons::{incense_icon, relic_icon, status_glyph};

/// A one-row icon for the map, [ICON_W] cells wide: its cells, one character each, and
/// a string of the same length naming what colours them: F fold (thin outline), B
/// body, G glow (lamps, fire, eyes), M mote (smoke, ash, sparks); a space for an
/// empty cell. The middle cell is a glyph of the boss's own.
pub type Icon = (&'static str, &'static str);
pub const ICON_W: usize = 7;

/// The map icon of the boss in this encounter (the enemy that has one).
pub fn boss_icon(id: gloam_core::encounter::EncounterId) -> Option<Icon> {
    id.enemies().iter().find_map(|&e| enemy_icon(e))
}

#[cfg(test)]
mod tests;
