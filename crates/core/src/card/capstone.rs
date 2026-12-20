use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Custom, Script};
use crate::character::Character;
use crate::effect::CustomIntent;
use crate::event::Combatant;

pub struct Capstone;

/// Capstone's own effect: Block equal to Mush's HP.
const BLOCK_FROM_MUSH_HP: Custom = Custom {
    name: "capstone",
    text: |_| "Gain Block equal to Mush HP.".to_string(),
    needs_mush: true,
    needs_enemies: false,
    intent: CustomIntent::Nothing,
    run: |c, _, _, _| {
        if let Some(mush) = c.mush() {
            c.gain_block(Combatant::Player, mush.hp);
        }
    },
};

impl CardSpec for Capstone {
    fn id(&self) -> CardId {
        CardId::Capstone
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn def(&self) -> CardDef {
        CardDef::new("Capstone", 1, CardKind::Skill, CardTarget::None, vec![])
    }
    fn script(&self, _up: u32, s: &mut Script) {
        s.custom(&BLOCK_FROM_MUSH_HP, 0);
    }
    fn upgrade(&self, d: &mut CardDef) {
        d.cost = 0;
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "  ╔══════╗",
            " ╔╝ ╭──╮ ╚╗",
            " ║  ╰┬─╯  ║",
            " ║   │    ║",
            " ╚═══╧════╝",
        ]
    }
}
