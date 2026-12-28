use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Custom, Script};
use crate::character::Character;
use crate::effect::CustomIntent;

pub struct SecondBreath;

/// Second Breath's own effect: pick a held incense and use it without spending it.
pub(crate) const REUSE: Custom = Custom {
    name: "second_breath_reuse",
    text: |_| "Choose an incense you hold. Burn or throw it, and keep it.".to_string(),
    needs_mush: false,
    needs_enemies: true,
    intent: CustomIntent::Nothing,
    run: |c, _, targets, _| c.begin_incense_pick(targets.first().copied()),
};

impl CardSpec for SecondBreath {
    fn id(&self) -> CardId {
        CardId::SecondBreath
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Uncommon
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Second Breath",
            1,
            CardKind::Skill,
            CardTarget::Enemy,
            vec![],
        )
        .exhaust()
    }
    fn script(&self, _up: u32, s: &mut Script) {
        s.custom(&REUSE, 0);
    }
    fn upgrade(&self, def: &mut CardDef) {
        def.cost = 0;
    }
    fn art(&self) -> [&'static str; 5] {
        ["   ░▒░", "  ▒╭╮▒", "  ░││░", "  ▒╰╯▒", "   ░▒░"]
    }
}
