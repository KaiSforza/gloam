use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Custom, Script};
use crate::character::Character;
use crate::effect::CustomIntent;

pub struct StolenHour;

/// Stolen Hour's own effect: when this turn ends the enemies do not take theirs.
const EXTRA_TURN: Custom = Custom {
    name: "stolen_hour",
    text: |_| "Take another turn after this one. The enemies skip theirs.".to_string(),
    needs_mush: false,
    needs_enemies: false,
    intent: CustomIntent::Nothing,
    run: |c, _, _, _| c.extra_turn = true,
};

impl CardSpec for StolenHour {
    fn id(&self) -> CardId {
        CardId::StolenHour
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Rare
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn def(&self) -> CardDef {
        CardDef::new("Stolen Hour", 3, CardKind::Skill, CardTarget::None, vec![]).exhaust()
    }
    fn script(&self, _up: u32, s: &mut Script) {
        s.custom(&EXTRA_TURN, 0);
    }
    fn upgrade(&self, def: &mut CardDef) {
        def.cost = 2;
    }
    fn art(&self) -> [&'static str; 5] {
        ["  ╭───╮", "  │ ╲ │", "  │  ◉│", "  │ ╱ │", "  ╰───╯"]
    }
}
