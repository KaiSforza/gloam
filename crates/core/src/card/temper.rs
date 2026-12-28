use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Custom, Script};
use crate::character::Character;
use crate::effect::CustomIntent;

pub struct Temper;

/// Temper's own effect: upgrade the hand for this fight.
const UPGRADE_HAND: Custom = Custom {
    name: "temper",
    text: |_| "Upgrade all cards in your hand for this fight.".to_string(),
    needs_mush: false,
    needs_enemies: false,
    intent: CustomIntent::Nothing,
    run: |c, _, _, _| c.upgrade_hand_for_fight(),
};

impl CardSpec for Temper {
    fn id(&self) -> CardId {
        CardId::Temper
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn def(&self) -> CardDef {
        CardDef::new("Temper", 1, CardKind::Skill, CardTarget::None, vec![]).exhaust()
    }
    fn script(&self, _up: u32, s: &mut Script) {
        s.custom(&UPGRADE_HAND, 0);
    }
    fn upgrade(&self, def: &mut CardDef) {
        def.cost = 0;
    }
    fn art(&self) -> [&'static str; 5] {
        ["   ╲ ╱", "  ──█──", "  ▓▓█▓▓", "   ▒█▒", "   ░░░"]
    }
}
