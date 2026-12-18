use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;

pub struct Chandelier;

impl CardSpec for Chandelier {
    fn id(&self) -> CardId {
        CardId::Chandelier
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Rare
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Keeper)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Chandelier",
            0,
            CardKind::Skill,
            CardTarget::None,
            vec![
                Effect::ExhaustHand,
                Effect::DrawExhausted,
                Effect::EnergyExhausted,
            ],
        )
        .x_cost(false)
    }
    fn upgrade(&self, d: &mut CardDef) {
        d.effects.push(Effect::Draw(1));
    }
    fn art(&self) -> [&'static str; 5] {
        ["  ╻ ╻ ╻", "╭─┴─┴─┴─╮", "╰─┬─┬─┬─╯", "  ╵ ╵ ╵", "   ╷"]
    }
}
