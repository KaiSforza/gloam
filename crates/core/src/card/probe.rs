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

/// Costs 3: deal 20 damage.
pub static HEAVY: Probe = Probe {
    id: CardId::ProbeHeavy,
    def: || {
        CardDef::new(
            "Probe Heavy",
            3,
            CardKind::Attack,
            CardTarget::Enemy,
            vec![Effect::Damage {
                amount: 20,
                hits: 1,
            }],
        )
    },
};

/// Costs 0: one random card in hand costs 1 less this turn.
pub static CUT_RANDOM: Probe = Probe {
    id: CardId::ProbeCutRandom,
    def: || {
        CardDef::new(
            "Probe Cut Random",
            0,
            CardKind::Skill,
            CardTarget::None,
            vec![Effect::CutCostRandom { amount: 1 }],
        )
    },
};

/// Costs 0: every card in hand costs 1 less this turn.
pub static CUT_HAND: Probe = Probe {
    id: CardId::ProbeCutHand,
    def: || {
        CardDef::new(
            "Probe Cut Hand",
            0,
            CardKind::Skill,
            CardTarget::None,
            vec![Effect::CutCostHand { amount: 1 }],
        )
    },
};

/// Costs 0: the next card costs 2 less.
pub static CUT_NEXT: Probe = Probe {
    id: CardId::ProbeCutNext,
    def: || {
        CardDef::new(
            "Probe Cut Next",
            0,
            CardKind::Skill,
            CardTarget::None,
            vec![Effect::CutNextCard { amount: 2 }],
        )
    },
};

/// Costs 0: gain 1 Block.
pub static FREE: Probe = Probe {
    id: CardId::ProbeFree,
    def: || {
        CardDef::new(
            "Probe Free",
            0,
            CardKind::Skill,
            CardTarget::None,
            vec![Effect::Block(1)],
        )
    },
};

/// Costs X: deal 3 damage X times.
pub static X: Probe = Probe {
    id: CardId::ProbeX,
    def: || {
        CardDef::new(
            "Probe X",
            0,
            CardKind::Attack,
            CardTarget::Enemy,
            vec![Effect::Damage { amount: 3, hits: 1 }],
        )
        .x_cost(true)
    },
};

/// Costs X (spends all energy): gain 5 Block once.
pub static X_FLAT: Probe = Probe {
    id: CardId::ProbeXFlat,
    def: || {
        CardDef::new(
            "Probe X Flat",
            0,
            CardKind::Skill,
            CardTarget::None,
            vec![Effect::Block(5)],
        )
        .x_cost(false)
    },
};

/// Costs X, repeats, exhausts: gain 1 Block X times.
pub static X_EXHAUST: Probe = Probe {
    id: CardId::ProbeXExhaust,
    def: || {
        CardDef::new(
            "Probe X Exhaust",
            0,
            CardKind::Skill,
            CardTarget::None,
            vec![Effect::Block(1)],
        )
        .x_cost(true)
        .exhaust()
    },
};

/// Costs 0: gain 2 Pin.
pub static PIN: Probe = Probe {
    id: CardId::ProbePin,
    def: || {
        CardDef::new(
            "Probe Pin",
            0,
            CardKind::Skill,
            CardTarget::None,
            vec![Effect::Pin(2)],
        )
    },
};
