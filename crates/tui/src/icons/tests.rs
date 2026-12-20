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
        Status::Power,
        Status::Steadfast,
        Status::Tally,
        Status::Dawnward,
        Status::Bracing,
        Status::Soot,
        Status::FirstLight,
        Status::Ashen,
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

#[test]
fn frail_uses_one_glyph_and_weak_keeps_the_crossed_out_strength_icon() {
    assert_eq!(status_glyphs(Status::Frail), "󰦜");
    assert_eq!(
        status_glyphs(Status::Weak),
        format!("{}{X}", Status::Strength.glyph())
    );
    assert_eq!(INTENT_STUNNED, '');
}
