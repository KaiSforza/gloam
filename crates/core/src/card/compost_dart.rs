use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Custom, Script};
use crate::character::Character;
use crate::effect::CustomIntent;
use crate::status::Status;

pub struct CompostDart;

/// Compost Dart's own effect: grow Mush if the target has Spore.
const GROW_IF_SPORE: Custom = Custom {
    name: "compost_dart",
    text: |n| format!("If target has Spore, grow Mush {n}."),
    needs_mush: false,
    needs_enemies: false,
    intent: CustomIntent::Nothing,
    run: |c, _, targets, n| {
        if targets
            .iter()
            .any(|&i| c.enemies[i].statuses.get(Status::Spore) > 0)
        {
            c.grow_mush(n);
        }
    },
};

impl CardSpec for CompostDart {
    fn id(&self) -> CardId {
        CardId::CompostDart
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Common
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Compost Dart",
            0,
            CardKind::Attack,
            CardTarget::Enemy,
            vec![],
        )
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.damage(3, 1)
            .custom(&GROW_IF_SPORE, if up > 0 { 2 } else { 1 });
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "  ╭─╮ ·",
            " ╱▒░╰╮   ◦",
            " ╰┬──╯━━━╸",
            "  ╵ ▒░  ·",
            "  ░▒░ ░",
        ]
    }
}
