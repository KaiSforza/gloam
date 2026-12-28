use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Custom, Script};
use crate::character::Character;
use crate::effect::CustomIntent;

pub struct EtchingNeedle;

/// Etching Needle's own effect: pick a card in hand; it costs `arg` less this fight.
const ETCH: Custom = Custom {
    name: "etching_needle",
    text: |n| format!("Choose a card in your hand. It costs {n} less this fight."),
    needs_mush: false,
    needs_enemies: false,
    intent: CustomIntent::Nothing,
    run: |c, _, _, n| c.begin_card_pick(n),
};

impl CardSpec for EtchingNeedle {
    fn id(&self) -> CardId {
        CardId::EtchingNeedle
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Etching Needle",
            1,
            CardKind::Skill,
            CardTarget::None,
            vec![],
        )
    }
    fn script(&self, up: u32, s: &mut Script) {
        s.custom(&ETCH, if up > 0 { 2 } else { 1 });
    }
    fn art(&self) -> [&'static str; 5] {
        ["      ╱", "     ╱", "    ╱▒", "   ╱░", "  ╵"]
    }
}
