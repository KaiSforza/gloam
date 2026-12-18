//! Nerd Font glyphs. The game assumes a patched *Mono* font (one cell per
//! icon), so each is drawn as a single character. Most come from the Font
//! Awesome block (`U+F000..`); the room icons are newer Nerd Font glyphs.

use crate::theme;
use gloam_core::map::NodeKind;
use gloam_core::relic::RelicId;
use gloam_core::status::Status;
use ratatui::style::Color;

pub const DRAW: char = '\u{f0c5}'; // files-o
pub const DISCARD: char = '\u{f1f8}'; // trash
pub const EXHAUST: char = '\u{f06d}'; // fire
pub const DECK: char = '\u{f24d}'; // clone
/// What an enemy means to do.
pub const INTENT_ATTACK: char = ''; // gavel
pub const INTENT_BLOCK: char = ''; // shield
pub const INTENT_DEBUFF: char = ''; // arrow-down
pub const INTENT_STUNNED: char = ''; // debian swirl, nf-linux-debian
pub const INTENT_BUFF: char = ''; // arrow-up
/// Gold, as a coin.
pub const GOLD: char = ''; // nf-fa-coins
/// Rest site and shop choices.
pub const HEAL: char = ''; // heart
pub const UPGRADE: char = ''; // arrow-up
pub const REMOVE: char = ''; // trash
pub const RELIC: char = ''; // star
pub const MAP: char = ''; // map
pub const GEAR: char = ''; // cog = '\u{f013}'; // cog

/// The glyph for a kind of room.
pub fn room(kind: NodeKind) -> char {
    match kind {
        NodeKind::Fight => '󰞇',        // nf-md-sword_cross
        NodeKind::Elite => '',        // nf-fa-dragon
        NodeKind::Rest => '',         // nf-fa-campground
        NodeKind::Shop => '',         // nf-fa-sack_dollar
        NodeKind::Event => '\u{f059}', // nf-fa-question_circle
        NodeKind::Boss => '',         // nf-fa-crown
    }
}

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

const X: char = ''; // times

/// The glyphs for a status, each with its color. Broken things (Weak, Frail)
/// are the thing in grey with a red cross over it.
pub fn status(s: Status) -> Vec<(char, Color)> {
    let broken = |c: char| vec![(c, theme::DIM), (X, theme::BAD)];
    match s {
        Status::Strength => vec![('', theme::ATTACK)], // gavel
        Status::Weak => broken(''),
        Status::Dexterity => vec![('', theme::GOOD)], // shield
        Status::Frail => broken(''),
        Status::Vulnerable => vec![('', theme::BAD)], // crosshairs
        Status::Poison => vec![('', theme::GOOD)],    // tint
        Status::Miasma => vec![('', theme::GOOD)],    // cloud
        Status::Murk => vec![('', theme::BLOCK)],     // moon
        Status::Fangs => vec![('', theme::GOOD)],     // paw
        Status::Spite => vec![('', theme::GOLD)],     // bolt
        Status::Thorns => vec![('', theme::ATTACK)],  // asterisk
        Status::Ritual => vec![('', theme::POWER)],   // magic
        Status::Stunned => vec![('', theme::GOLD)],   // pause
    }
}

/// The glyphs alone, for places that color the whole thing one way.
pub fn status_glyphs(s: Status) -> String {
    status(s).into_iter().map(|(c, _)| c).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn every_status_has_its_own_icon() {
        let all = [
            Status::Strength,
            Status::Dexterity,
            Status::Weak,
            Status::Vulnerable,
            Status::Frail,
            Status::Poison,
            Status::Miasma,
            Status::Murk,
            Status::Fangs,
            Status::Spite,
            Status::Thorns,
            Status::Ritual,
            Status::Stunned,
        ];
        let glyphs: HashSet<String> = all.iter().map(|s| status_glyphs(*s)).collect();
        assert_eq!(glyphs.len(), all.len());
    }

    #[test]
    fn every_room_has_its_own_icon() {
        let kinds = [
            NodeKind::Fight,
            NodeKind::Elite,
            NodeKind::Rest,
            NodeKind::Shop,
            NodeKind::Event,
            NodeKind::Boss,
        ];
        let icons: HashSet<char> = kinds.iter().map(|k| room(*k)).collect();
        assert_eq!(icons.len(), kinds.len());
    }

    #[test]
    fn every_relic_has_its_own_icon() {
        let icons: HashSet<char> = RelicId::ALL.iter().map(|r| relic(*r)).collect();
        assert_eq!(icons.len(), RelicId::ALL.len());
    }
}
