use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Custom, Script};
use crate::character::Character;
use crate::effect::CustomIntent;
use crate::status::Status;

pub struct Pustule;

/// Pustule's own effect: halve the target's Spore (rounded down, like Mush's hit).
const HALVE_SPORE: Custom = Custom {
    name: "pustule",
    text: |_| "Halve its Spore.".to_string(),
    needs_mush: false,
    needs_enemies: false,
    intent: CustomIntent::Nothing,
    run: |c, _, targets, _| {
        for &i in targets {
            let spore = c.enemies[i].statuses.get(Status::Spore);
            if c.enemies[i].is_alive() && spore > 0 {
                c.apply_status(
                    crate::event::Combatant::Enemy(i),
                    Status::Spore,
                    spore / 2 - spore,
                );
            }
        }
    },
};

impl CardSpec for Pustule {
    fn id(&self) -> CardId {
        CardId::Pustule
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn def(&self) -> CardDef {
        CardDef::new("Pustule", 1, CardKind::Attack, CardTarget::Enemy, vec![])
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.damage_from_status(Status::Spore, 1, if up > 0 { 6 } else { 4 })
            .custom(&HALVE_SPORE, 0);
    }
    fn art(&self) -> [&'static str; 5] {
        ["  ╭───╮", " ╱ ◦ ▒ ╲", " │▒ ● ░│", " ╲ ░ ◦ ╱", "  ╰─┬─╯"]
    }
}
