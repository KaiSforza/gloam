use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Custom, Script};
use crate::character::Character;
use crate::effect::CustomIntent;
use crate::event::Combatant;

pub struct Understory;

/// Understory's own effect: Block plus Mush's HP.
const BLOCK_FROM_MUSH: Custom = Custom {
    name: "understory",
    text: |n| format!("Gain {n} + Mush HP Block."),
    needs_mush: true,
    needs_enemies: false,
    intent: CustomIntent::Nothing,
    run: |c, _, _, n| {
        if let Some(mush) = c.mush() {
            c.gain_block(Combatant::Player, n + mush.hp);
        }
    },
};

impl CardSpec for Understory {
    fn id(&self) -> CardId {
        CardId::Understory
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Common
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn def(&self) -> CardDef {
        CardDef::new("Understory", 1, CardKind::Skill, CardTarget::None, vec![])
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.custom(&BLOCK_FROM_MUSH, if up > 0 { 6 } else { 3 });
    }
    fn art(&self) -> [&'static str; 5] {
        [
            " ╭────────╮",
            "╱░░░░░░░░░░╲",
            "╰────┬─────╯",
            "   ◦ │ ╭─╮",
            "  ╱╲ │ ╰┬╯",
        ]
    }
}
