//! Throwaway cards for engine tests. They exist only under `cfg(test)` and are in no
//! list: not `CardId::ALL`, not the reward pool, not the library.

use super::{CardDef, CardId, CardKind, CardRarity, CardSpec, CardTarget, Effect};
use crate::character::Character;

pub struct Probe {
    id: CardId,
    def: fn() -> CardDef,
}

impl CardSpec for Probe {
    fn id(&self) -> CardId {
        self.id
    }
    fn rarity(&self) -> CardRarity {
        CardRarity::Special
    }
    fn character(&self) -> Option<Character> {
        None
    }
    fn def(&self) -> CardDef {
        (self.def)()
    }
    fn art(&self) -> [&'static str; 5] {
        [""; 5]
    }
}

/// Costs 1: gain 2 Energy next turn.
pub static ENERGY_NEXT: Probe = Probe {
    id: CardId::ProbeEnergyNext,
    def: || {
        CardDef::new(
            "Probe Energy Next",
            1,
            CardKind::Skill,
            CardTarget::None,
            vec![Effect::EnergyNext(2)],
        )
    },
};
