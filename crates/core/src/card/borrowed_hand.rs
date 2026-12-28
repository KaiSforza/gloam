use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Custom, Script};
use crate::character::Character;
use crate::effect::CustomIntent;

pub struct BorrowedHand;

/// Borrowed Hand's own effect: offer three cards from other characters.
const BORROW: Custom = Custom {
    name: "borrowed_hand",
    text: |_| "Take 1 of 3 cards from other characters. Costs 0 this turn.".to_string(),
    needs_mush: false,
    needs_enemies: false,
    intent: CustomIntent::Nothing,
    run: |c, _, _, _| c.offer_borrowed_cards(),
};

impl CardSpec for BorrowedHand {
    fn id(&self) -> CardId {
        CardId::BorrowedHand
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Borrowed Hand",
            1,
            CardKind::Skill,
            CardTarget::None,
            vec![],
        )
        .exhaust()
    }
    fn script(&self, _up: u32, s: &mut Script) {
        s.custom(&BORROW, 0);
    }
    fn upgrade(&self, def: &mut CardDef) {
        def.cost = 0;
    }
    fn art(&self) -> [&'static str; 5] {
        ["  ╭─╮╭─╮", "  │░││▒│", "  ╰┬╯╰┬╯", "   ╰──╯", "    ░░"]
    }
}
