use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Script};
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
        CardDef::new("Final Wick", 4, CardKind::Attack, CardTarget::Enemy, vec![])
            .cheaper_per_play()
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.damage(if up > 0 { 42 } else { 36 }, 1);
    }
    fn art(&self) -> [&'static str; 5] {
        ["    ╻", "    ┃", "  ╭─┸─╮", "  │▓▓▓│", "  ╰─▼─╯"]
    }
}
