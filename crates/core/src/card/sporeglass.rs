use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Custom, Script};
use crate::character::Character;
use crate::effect::CustomIntent;

pub struct Sporeglass;

/// Sporeglass's own effect: Spore equal to half of Mush's HP.
const SPORE_FROM_MUSH: Custom = Custom {
    name: "sporeglass",
    text: |_| "Apply ½ his HP as Spore.".to_string(),
    needs_mush: false,
    needs_enemies: true,
    intent: CustomIntent::Nothing,
    run: |c, _, targets, _| {
        if let Some(mush) = c.mush() {
            for &i in targets {
                c.apply_spore(i, (mush.hp + 1) / 2);
            }
        }
    },
};

impl CardSpec for Sporeglass {
    fn id(&self) -> CardId {
        CardId::Sporeglass
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn def(&self) -> CardDef {
        CardDef::new("Sporeglass", 1, CardKind::Attack, CardTarget::Enemy, vec![])
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.mush_attack(if up > 0 { 8 } else { 5 }, 0, 1)
            .custom(&SPORE_FROM_MUSH, 0);
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "   ╭────╮",
            "   │◦  ◦│",
            "   │╭──╮│",
            "   │╰┬─╯│",
            "   ╰─┴──╯",
        ]
    }
}
