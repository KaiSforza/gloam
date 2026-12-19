use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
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
            vec![Effect::MushAttack {
                amount: 2,
                hp_multiplier: 1,
                hits: 1,
            }],
        )
    }
    fn upgrade(&self, d: &mut CardDef) {
        d.effects = vec![Effect::MushAttack {
            amount: 4,
            hp_multiplier: 1,
            hits: 1,
        }];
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
