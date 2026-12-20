use super::{Rarity, Relic, RelicId};
use crate::card::CardKind;
use crate::character::Character;
use crate::run::Run;

pub struct MasonsChisel;

impl Relic for MasonsChisel {
    fn id(&self) -> RelicId {
        RelicId::MasonsChisel
    }
    fn name(&self) -> &'static str {
        "Mason's Chisel"
    }
    fn description(&self) -> &'static str {
        "On pickup, upgrade 2 random Skills in your deck."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Common
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f0c6}' // paperclip
    }

    fn on_pickup(&self, run: &mut Run) {
        run.upgrade_random_cards(Some(CardKind::Skill), 2);
    }
}
