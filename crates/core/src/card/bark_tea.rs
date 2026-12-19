use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;

pub struct BarkTea;

impl CardSpec for BarkTea {
    fn id(&self) -> CardId {
        CardId::BarkTea
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Common
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Bark Tea",
            1,
            CardKind::Skill,
            CardTarget::None,
            vec![Effect::GrowMush(2), Effect::MushBlock(4)],
        )
    }
    fn upgrade(&self, d: &mut CardDef) {
        d.effects = vec![Effect::GrowMush(2), Effect::MushBlock(6)];
    }
    fn art(&self) -> [&'static str; 5] {
        ["   ˙  ·", " ╭─╯ ╭─╮", " │   ╰┬╯", " ╰╮▒▒▒│╭╯", "  ╰────╯"]
    }
}
