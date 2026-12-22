use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Custom, Script};
use crate::character::Character;
use crate::effect::CustomIntent;
use crate::event::Combatant;
use crate::status::Status;

pub struct MossShield;

/// Moss Shield's own effect: Block equal to all the Spore on the living enemies, plus `n`.
const BLOCK_FROM_SPORE: Custom = Custom {
    name: "moss_shield",
    text: |n| {
        if n > 0 {
            format!("Gain Block equal to all enemies' Spore, +{n}.")
        } else {
            "Gain Block equal to all enemies' Spore.".to_string()
        }
    },
    needs_mush: false,
    needs_enemies: false,
    intent: CustomIntent::Nothing,
    run: |c, _, _, n| {
        let spore: i32 = c
            .enemies
            .iter()
            .filter(|e| e.is_alive())
            .map(|e| e.statuses.get(Status::Spore))
            .sum();
        c.gain_block(Combatant::Player, spore + n);
    },
};

impl CardSpec for MossShield {
    fn id(&self) -> CardId {
        CardId::MossShield
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn def(&self) -> CardDef {
        CardDef::new("Moss Shield", 1, CardKind::Skill, CardTarget::None, vec![])
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.custom(&BLOCK_FROM_SPORE, if up > 0 { 4 } else { 0 });
    }
    fn art(&self) -> [&'static str; 5] {
        [
            " ╭───────╮",
            " │▒░▒░▒░▒│",
            " │░▒░▒░▒░│",
            "  ╲▒░▒░▒╱",
            "   ╰───╯",
        ]
    }
}
