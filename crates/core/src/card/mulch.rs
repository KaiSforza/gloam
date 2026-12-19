use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;

pub struct Mulch;

impl CardSpec for Mulch {
    fn id(&self) -> CardId {
        CardId::Mulch
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Common
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Mulch",
            0,
            CardKind::Skill,
            CardTarget::None,
            vec![Effect::GrowMush(2)],
        )
        .exhaust()
    }
    fn upgrade(&self, d: &mut CardDef) {
        d.effects = vec![Effect::GrowMush(3)];
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "   ╷ ╷",
            "  ╱╲ ╱╲",
            " ╔══╧╧════╗",
            " ║▓▒▓▒▓▒▓▒║",
            " ╚════════╝",
        ]
    }
}
