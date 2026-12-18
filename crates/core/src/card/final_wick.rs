use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;

pub struct FinalWick;

impl CardSpec for FinalWick {
    fn id(&self) -> CardId {
        CardId::FinalWick
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Rare
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Keeper)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Final Wick",
            4,
            CardKind::Attack,
            CardTarget::Enemy,
            vec![Effect::Damage {
                amount: 36,
                hits: 1,
            }],
        )
        .cheaper_per_play()
    }
    fn upgrade(&self, d: &mut CardDef) {
        d.plus_damage(6);
    }
    fn art(&self) -> [&'static str; 5] {
        ["    ╻", "    ┃", "  ╭─┸─╮", "  │▓▓▓│", "  ╰─▼─╯"]
    }
}
