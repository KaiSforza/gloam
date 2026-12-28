use super::{Rarity, Relic, RelicId};
use crate::character::Character;
use crate::run::Run;

pub struct HeirloomLocket;

impl Relic for HeirloomLocket {
    fn id(&self) -> RelicId {
        RelicId::HeirloomLocket
    }
    fn name(&self) -> &'static str {
        "Heirloom Locket"
    }
    fn description(&self) -> &'static str {
        "Choose a card in your deck. It is Innate for the run."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Ancient
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f0a0}' // hdd (a small closed case)
    }

    /// The card is picked from the deck once the relic is in hand: see
    /// [`Run::choose_innate`].
    fn on_pickup(&self, run: &mut Run) {
        // With nothing it could mark, there is no pick to wait for.
        if run.deck.iter().any(|c| c.can_be_made_innate()) {
            run.innate_pending += 1;
        }
    }
}
