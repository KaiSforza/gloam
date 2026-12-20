use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
use crate::character::Character;

pub struct GillVolley;

impl CardSpec for GillVolley {
    fn id(&self) -> CardId {
        CardId::GillVolley
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Common
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Gill Volley",
            1,
            CardKind::Attack,
            CardTarget::Enemy,
            vec![],
        )
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.mush_attack(if up > 0 { 4 } else { 2 }, 1, 1);
    }
    fn art(&self) -> [&'static str; 5] {
        [
            " ╭────╮  ╱",
            "╱ ·  · ╲╱",
            "╰┬┬┬┬┬─╋━━╸",
            "   ││  ╲",
            "  ╱┴┴╲  ╲",
        ]
    }
}
