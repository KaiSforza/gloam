//! Nerd Font glyphs. The game assumes a patched *Mono* font (one cell per
//! icon), so each is drawn as a single character. All of them come from the
//! Font Awesome block (`U+F000..`), which every Nerd Font version carries.

use gloam_core::relic::RelicId;

pub const DRAW: char = '\u{f0c5}'; // files-o
pub const DISCARD: char = '\u{f1f8}'; // trash
pub const EXHAUST: char = '\u{f06d}'; // fire
pub const DECK: char = '\u{f24d}'; // clone
pub const GEAR: char = '\u{f013}'; // cog

/// One distinct glyph per relic.
pub fn relic(id: RelicId) -> char {
    match id {
        RelicId::PaleWick => '\u{f0eb}',        // lightbulb-o
        RelicId::RustedSpur => '\u{f0ad}',      // wrench
        RelicId::MourningVeil => '\u{f186}',    // moon-o
        RelicId::AdderFang => '\u{f0c3}',       // flask
        RelicId::MarrowBead => '\u{f004}',      // heart
        RelicId::Heartwood => '\u{f1bb}',       // tree
        RelicId::QuietBell => '\u{f0f3}',       // bell
        RelicId::WhetstoneChip => '\u{f0e7}',   // bolt
        RelicId::CutpursesGlove => '\u{f0d6}',  // money
        RelicId::WidowsComb => '\u{f0e8}',      // sitemap
        RelicId::StillwaterPearl => '\u{f192}', // dot-circle-o
        RelicId::ObsidianCrown => '\u{f091}',   // trophy
        RelicId::BloodiedBanner => '\u{f024}',  // flag
        RelicId::OverfullSatchel => '\u{f0b1}', // briefcase
        RelicId::ChaliceOfRot => '\u{f000}',    // glass
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn every_relic_has_its_own_icon() {
        let icons: HashSet<char> = RelicId::ALL.iter().map(|r| relic(*r)).collect();
        assert_eq!(icons.len(), RelicId::ALL.len());
    }
}
