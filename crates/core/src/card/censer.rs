use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Custom, Script};
use crate::character::Character;
use crate::effect::CustomIntent;

pub struct Censer;

/// Censer's own effect: a random incense into the first free slot.
pub(crate) const GRANT: Custom = Custom {
    name: "censer_grant",
    text: |_| "Gain a random incense. Needs a free slot.".to_string(),
    needs_mush: false,
    needs_enemies: false,
    intent: CustomIntent::Nothing,
    run: |c, _, _, _| {
        c.grant_incense();
    },
};

impl CardSpec for Censer {
    fn id(&self) -> CardId {
        CardId::Censer
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn def(&self) -> CardDef {
        CardDef::new("Censer", 1, CardKind::Skill, CardTarget::None, vec![]).exhaust()
    }
    fn script(&self, _up: u32, s: &mut Script) {
        s.custom(&GRANT, 0);
    }
    fn upgrade(&self, def: &mut CardDef) {
        def.cost = 0;
    }
    fn art(&self) -> [&'static str; 5] {
        ["    ░", "   ▒░", "  ╭┴╮", "  │▒│", "  ╰─╯"]
    }
}
