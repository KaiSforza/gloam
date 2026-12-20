use super::{Rarity, Relic, RelicId};
use crate::character::Character;
use crate::run::Run;

pub struct Crucible;

impl Relic for Crucible {
    fn id(&self) -> RelicId {
        RelicId::Crucible
    }
    fn name(&self) -> &'static str {
        "Crucible"
    }
    fn description(&self) -> &'static str {
        "On pickup, your starter relic becomes its awakened form."
    }
    fn rarity(&self) -> Rarity {
        Rarity::Ancient
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn icon(&self) -> char {
        '\u{f1b3}' // cubes
    }

    /// The Crucible is spent: the starter relic takes its own place on the belt.
    fn on_pickup(&self, run: &mut Run) {
        for relic in run.relics.clone() {
            if let Some(awake) = relic.def().awakened()
                && let Some(at) = run.relics.iter().position(|r| *r == relic)
            {
                run.relics[at] = awake;
            }
        }
        run.relics.retain(|r| *r != RelicId::Crucible);
    }
}
