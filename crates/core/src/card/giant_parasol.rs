use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Custom, Script};
use crate::character::Character;
use crate::effect::CustomIntent;
use crate::event::Combatant;

pub struct GiantParasol;

/// Giant Parasol's own effect: Block equal to Mush's max HP.
const PARASOL: Custom = Custom {
    name: "giant_parasol",
    text: |_| "Gain Block equal to Mush max HP.".to_string(),
    needs_mush: true,
    needs_enemies: false,
    intent: CustomIntent::Nothing,
    run: |c, _, _, _| {
        if let Some(mush) = c.mush() {
            c.gain_block(Combatant::Player, mush.max_hp);
        }
    },
};

impl CardSpec for GiantParasol {
    fn id(&self) -> CardId {
        CardId::GiantParasol
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Rare
    }
    fn character(&self) -> Option<Character> {
        Some(Character::Witch)
    }
    fn def(&self) -> CardDef {
        CardDef::new(
            "Giant Parasol",
            2,
            CardKind::Skill,
            CardTarget::None,
            vec![],
        )
    }
    fn script(&self, _up: u32, s: &mut Script) {
        s.custom(&PARASOL, 0);
    }
    fn upgrade(&self, d: &mut CardDef) {
        d.cost = 1;
    }
    fn art(&self) -> [&'static str; 5] {
        [
            "  ╭──────╮",
            "╭─╯·  ◦ ·╰─╮",
            "╰─┬──────┬─╯",
            "  │ ╭─╮  │",
            "  ╵ ╰┬╯  ╵",
        ]
    }
}
