//! Enemies, their moves and how they choose between them.

use crate::card::{Card, CardId};
use crate::seed::Rng;
use crate::status::{Status, Statuses};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EnemyKind {
    MireLeech,
    BogWisp,
    RotHound,
    /// Buffs its allies; alone it just turtles and slams.
    LanternToad,
    /// Clogs your deck with Burn cards.
    CinderMoth,
    /// Grows stronger every turn.
    HollowPilgrim,
    /// Splits into a Sporeling when it dies.
    SporeCluster,
    /// What a Spore Cluster leaves behind.
    Sporeling,
    /// Steals a card from your draw pile. Kill it to get the card back.
    GutterRat,
    /// Elite: big, guards, and bristles with Thorns.
    DrownedWarden,
    /// Elite (two of them): when one dies, the other enrages.
    TwinBell,
    /// Boss: three phases, summons, drains Strength, and a big blow every
    /// fourth turn.
    MotherMire,
    /// Spits Poison at you.
    MarshCrawler,
    /// Hexes you frail behind a shield, then rakes.
    CandleWraith,
    /// Hits hard, and roars every third turn to get stronger.
    TallowBrute,
    /// Tiny and weak, but they come in clouds.
    MireMidge,
    /// Elite: bellows to empower itself, then gores and charges.
    HexedStag,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnemyMove {
    LeechBite,
    LeechLatch,
    WispFlicker,
    WispZap,
    HoundLunge,
    HoundHowl,
    ToadCroak,
    ToadSlam,
    MothDust,
    MothSwoop,
    PilgrimChant,
    PilgrimStrike,
    SporePuff,
    SporeBurst,
    SporelingNibble,
    RatNibble,
    RatSteal,
    WardenGuard,
    WardenSmash,
    BellToll,
    BellClang,
    MireLash,
    MireSummon,
    MireFrenzy,
    MireCrush,
    CrawlerGnaw,
    CrawlerSpit,
    WraithHex,
    WraithRake,
    BruteCleave,
    BruteRoar,
    MidgeSting,
    MidgeDrone,
    StagBellow,
    StagGore,
    StagCharge,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveAction {
    Attack {
        damage: i32,
        hits: u32,
    },
    Block(i32),
    /// Apply a status to the player.
    Debuff {
        status: Status,
        amount: i32,
    },
    /// Apply a status to the enemy itself.
    Buff {
        status: Status,
        amount: i32,
    },
    /// Apply a status to every other living enemy.
    BuffAllies {
        status: Status,
        amount: i32,
    },
    /// Shuffle junk into the player's discard pile.
    AddCard {
        card: CardId,
        count: u32,
    },
    /// Take a random card out of the player's draw pile (once; returned to
    /// the discard pile when this enemy dies).
    Steal,
    /// Bring a new enemy into an empty (dead) slot, if there is one.
    Summon(EnemyKind),
}

/// What an enemy knows when it picks its next move.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AiCtx {
    /// Moves this enemy has already made.
    pub turns: u32,
    pub hp: i32,
    pub max_hp: i32,
    /// It is holding a stolen card.
    pub holding: bool,
    /// Empty slots a summoner could fill.
    pub free_slots: usize,
}

impl AiCtx {
    /// 1, 2 or 3: how far a boss has been worn down.
    pub fn phase(&self) -> u8 {
        phase_for(self.hp, self.max_hp)
    }
}

/// Mother Mire's phase: 1 above two thirds HP, 2 above a third, then 3.
pub fn phase_for(hp: i32, max_hp: i32) -> u8 {
    if max_hp <= 0 || hp * 3 > max_hp * 2 {
        1
    } else if hp * 3 > max_hp {
        2
    } else {
        3
    }
}

impl EnemyKind {
    pub const ALL: [EnemyKind; 17] = [
        EnemyKind::MireLeech,
        EnemyKind::BogWisp,
        EnemyKind::RotHound,
        EnemyKind::LanternToad,
        EnemyKind::CinderMoth,
        EnemyKind::HollowPilgrim,
        EnemyKind::SporeCluster,
        EnemyKind::Sporeling,
        EnemyKind::GutterRat,
        EnemyKind::DrownedWarden,
        EnemyKind::TwinBell,
        EnemyKind::MotherMire,
        EnemyKind::MarshCrawler,
        EnemyKind::CandleWraith,
        EnemyKind::TallowBrute,
        EnemyKind::MireMidge,
        EnemyKind::HexedStag,
    ];

    /// Every move this enemy can use.
    pub fn moves(self) -> &'static [EnemyMove] {
        use EnemyMove::*;
        match self {
            EnemyKind::MireLeech => &[LeechBite, LeechLatch],
            EnemyKind::BogWisp => &[WispFlicker, WispZap],
            EnemyKind::RotHound => &[HoundLunge, HoundHowl],
            EnemyKind::LanternToad => &[ToadCroak, ToadSlam],
            EnemyKind::CinderMoth => &[MothDust, MothSwoop],
            EnemyKind::HollowPilgrim => &[PilgrimChant, PilgrimStrike],
            EnemyKind::SporeCluster => &[SporePuff, SporeBurst],
            EnemyKind::Sporeling => &[SporelingNibble],
            EnemyKind::GutterRat => &[RatNibble, RatSteal],
            EnemyKind::DrownedWarden => &[WardenGuard, WardenSmash],
            EnemyKind::TwinBell => &[BellToll, BellClang],
            EnemyKind::MotherMire => &[MireLash, MireSummon, MireFrenzy, MireCrush],
            EnemyKind::MarshCrawler => &[CrawlerGnaw, CrawlerSpit],
            EnemyKind::CandleWraith => &[WraithHex, WraithRake],
            EnemyKind::TallowBrute => &[BruteCleave, BruteRoar],
            EnemyKind::MireMidge => &[MidgeSting, MidgeDrone],
            EnemyKind::HexedStag => &[StagBellow, StagGore, StagCharge],
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            EnemyKind::MireLeech => "Mire Leech",
            EnemyKind::BogWisp => "Bog Wisp",
            EnemyKind::RotHound => "Rot Hound",
            EnemyKind::LanternToad => "Lantern Toad",
            EnemyKind::CinderMoth => "Cinder Moth",
            EnemyKind::HollowPilgrim => "Hollow Pilgrim",
            EnemyKind::SporeCluster => "Spore Cluster",
            EnemyKind::Sporeling => "Sporeling",
            EnemyKind::GutterRat => "Gutter Rat",
            EnemyKind::DrownedWarden => "Drowned Warden",
            EnemyKind::TwinBell => "Twin Bell",
            EnemyKind::MotherMire => "Mother Mire",
            EnemyKind::MarshCrawler => "Marsh Crawler",
            EnemyKind::CandleWraith => "Candle Wraith",
            EnemyKind::TallowBrute => "Tallow Brute",
            EnemyKind::MireMidge => "Mire Midge",
            EnemyKind::HexedStag => "Hexed Stag",
        }
    }

    /// One line on what is special about it.
    pub fn blurb(self) -> &'static str {
        match self {
            EnemyKind::MireLeech => "Bites, and latches on to weaken you.",
            EnemyKind::BogWisp => "Flickers behind a shield, then zaps.",
            EnemyKind::RotHound => "Fast and mean; howls to grow stronger.",
            EnemyKind::LanternToad => "Croaks to give its allies Strength.",
            EnemyKind::CinderMoth => "Dusts you with Burn cards that hurt while in your hand.",
            EnemyKind::HollowPilgrim => "Chants once, then gains Strength every turn.",
            EnemyKind::SporeCluster => "Leaves two Sporelings behind when it dies.",
            EnemyKind::Sporeling => "A scrap of spore. Nibbles.",
            EnemyKind::GutterRat => {
                "Steals a card from your draw pile. Kill it to get the card back."
            }
            EnemyKind::DrownedWarden => "Guards and gains Thorns, then smashes.",
            EnemyKind::TwinBell => "Always found in pairs. When one falls, the other enrages.",
            EnemyKind::MotherMire => {
                "Raises Leeches, lashes out, and every fourth turn crushes you and drains your Strength."
            }
            EnemyKind::MarshCrawler => "Spits Poison at you, then gnaws.",
            EnemyKind::CandleWraith => "Hexes you frail behind a shield, then rakes twice.",
            EnemyKind::TallowBrute => "Cleaves hard, and roars every third turn to grow stronger.",
            EnemyKind::MireMidge => "Stings and drones. Always in a cloud.",
            EnemyKind::HexedStag => {
                "Bellows to grow stronger and leave you exposed, then gores and charges."
            }
        }
    }

    /// Inclusive starting HP range.
    pub fn hp_range(self) -> (i32, i32) {
        match self {
            EnemyKind::MireLeech => (11, 15),
            EnemyKind::BogWisp => (8, 11),
            EnemyKind::RotHound => (28, 32),
            EnemyKind::LanternToad => (22, 26),
            EnemyKind::CinderMoth => (14, 18),
            EnemyKind::HollowPilgrim => (36, 42),
            EnemyKind::SporeCluster => (9, 12),
            EnemyKind::Sporeling => (4, 6),
            EnemyKind::GutterRat => (6, 9),
            EnemyKind::DrownedWarden => (92, 100),
            EnemyKind::TwinBell => (34, 38),
            EnemyKind::MotherMire => (125, 135),
            EnemyKind::MarshCrawler => (24, 28),
            EnemyKind::CandleWraith => (18, 22),
            EnemyKind::TallowBrute => (38, 44),
            EnemyKind::MireMidge => (6, 9),
            EnemyKind::HexedStag => (78, 86),
        }
    }

    pub fn first_move(self, rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;
        match self {
            EnemyKind::MireLeech => {
                if rng.chance(65) {
                    LeechBite
                } else {
                    LeechLatch
                }
            }
            EnemyKind::BogWisp => {
                if rng.chance(50) {
                    WispFlicker
                } else {
                    WispZap
                }
            }
            EnemyKind::RotHound => {
                if rng.chance(70) {
                    HoundLunge
                } else {
                    HoundHowl
                }
            }
            EnemyKind::LanternToad => {
                if rng.chance(60) {
                    ToadCroak
                } else {
                    ToadSlam
                }
            }
            EnemyKind::CinderMoth => {
                if rng.chance(60) {
                    MothDust
                } else {
                    MothSwoop
                }
            }
            EnemyKind::HollowPilgrim => PilgrimChant,
            EnemyKind::SporeCluster => {
                if rng.chance(50) {
                    SporePuff
                } else {
                    SporeBurst
                }
            }
            EnemyKind::Sporeling => SporelingNibble,
            EnemyKind::GutterRat => {
                if rng.chance(60) {
                    RatSteal
                } else {
                    RatNibble
                }
            }
            EnemyKind::DrownedWarden => WardenGuard,
            EnemyKind::TwinBell => {
                if rng.chance(50) {
                    BellToll
                } else {
                    BellClang
                }
            }
            EnemyKind::MotherMire => MireLash,
            EnemyKind::MarshCrawler => {
                if rng.chance(50) {
                    CrawlerSpit
                } else {
                    CrawlerGnaw
                }
            }
            EnemyKind::CandleWraith => {
                if rng.chance(50) {
                    WraithHex
                } else {
                    WraithRake
                }
            }
            EnemyKind::TallowBrute => {
                if rng.chance(40) {
                    BruteRoar
                } else {
                    BruteCleave
                }
            }
            EnemyKind::MireMidge => {
                if rng.chance(65) {
                    MidgeSting
                } else {
                    MidgeDrone
                }
            }
            EnemyKind::HexedStag => StagBellow,
        }
    }

    /// Choose the move after `prev`.
    pub fn next_move(self, prev: EnemyMove, ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        use EnemyMove::*;
        match self {
            EnemyKind::MireLeech => {
                if prev == LeechLatch || rng.chance(65) {
                    LeechBite
                } else {
                    LeechLatch
                }
            }
            EnemyKind::BogWisp => {
                if prev == WispFlicker || rng.chance(50) {
                    WispZap
                } else {
                    WispFlicker
                }
            }
            EnemyKind::RotHound => {
                if prev == HoundHowl || !rng.chance(40) {
                    HoundLunge
                } else {
                    HoundHowl
                }
            }
            EnemyKind::LanternToad => {
                if prev == ToadCroak || !rng.chance(50) {
                    ToadSlam
                } else {
                    ToadCroak
                }
            }
            EnemyKind::CinderMoth => {
                if prev == MothDust || !rng.chance(60) {
                    MothSwoop
                } else {
                    MothDust
                }
            }
            EnemyKind::HollowPilgrim => PilgrimStrike,
            EnemyKind::SporeCluster => {
                if prev == SporePuff || rng.chance(50) {
                    SporeBurst
                } else {
                    SporePuff
                }
            }
            EnemyKind::Sporeling => SporelingNibble,
            EnemyKind::GutterRat => {
                if ctx.holding || !rng.chance(40) {
                    RatNibble
                } else {
                    RatSteal
                }
            }
            EnemyKind::DrownedWarden => {
                if prev == WardenGuard {
                    WardenSmash
                } else {
                    WardenGuard
                }
            }
            EnemyKind::TwinBell => {
                if prev == BellClang || rng.chance(55) {
                    BellToll
                } else {
                    BellClang
                }
            }
            EnemyKind::MarshCrawler => {
                if prev == CrawlerSpit || rng.chance(40) {
                    CrawlerGnaw
                } else {
                    CrawlerSpit
                }
            }
            EnemyKind::CandleWraith => {
                if prev == WraithHex || rng.chance(45) {
                    WraithRake
                } else {
                    WraithHex
                }
            }
            // Cleave, cleave, roar.
            EnemyKind::TallowBrute => {
                if ctx.turns % 3 == 2 {
                    BruteRoar
                } else {
                    BruteCleave
                }
            }
            EnemyKind::MireMidge => {
                if prev == MidgeDrone || rng.chance(70) {
                    MidgeSting
                } else {
                    MidgeDrone
                }
            }
            // A fixed, telegraphed cycle: bellow, gore, charge.
            EnemyKind::HexedStag => match prev {
                StagBellow => StagGore,
                StagGore => StagCharge,
                _ => StagBellow,
            },
            EnemyKind::MotherMire => {
                // The big blow lands on every fourth turn.
                if ctx.turns % 4 == 3 {
                    return MireCrush;
                }
                match ctx.phase() {
                    1 => {
                        if prev != MireSummon && ctx.free_slots > 0 {
                            MireSummon
                        } else {
                            MireLash
                        }
                    }
                    2 => {
                        if prev == MireLash {
                            MireFrenzy
                        } else {
                            MireLash
                        }
                    }
                    _ => {
                        if prev == MireFrenzy && rng.chance(40) {
                            MireLash
                        } else {
                            MireFrenzy
                        }
                    }
                }
            }
        }
    }
}

impl EnemyMove {
    pub const ALL: [EnemyMove; 36] = [
        EnemyMove::LeechBite,
        EnemyMove::LeechLatch,
        EnemyMove::WispFlicker,
        EnemyMove::WispZap,
        EnemyMove::HoundLunge,
        EnemyMove::HoundHowl,
        EnemyMove::ToadCroak,
        EnemyMove::ToadSlam,
        EnemyMove::MothDust,
        EnemyMove::MothSwoop,
        EnemyMove::PilgrimChant,
        EnemyMove::PilgrimStrike,
        EnemyMove::SporePuff,
        EnemyMove::SporeBurst,
        EnemyMove::SporelingNibble,
        EnemyMove::RatNibble,
        EnemyMove::RatSteal,
        EnemyMove::WardenGuard,
        EnemyMove::WardenSmash,
        EnemyMove::BellToll,
        EnemyMove::BellClang,
        EnemyMove::MireLash,
        EnemyMove::MireSummon,
        EnemyMove::MireFrenzy,
        EnemyMove::MireCrush,
        EnemyMove::CrawlerGnaw,
        EnemyMove::CrawlerSpit,
        EnemyMove::WraithHex,
        EnemyMove::WraithRake,
        EnemyMove::BruteCleave,
        EnemyMove::BruteRoar,
        EnemyMove::MidgeSting,
        EnemyMove::MidgeDrone,
        EnemyMove::StagBellow,
        EnemyMove::StagGore,
        EnemyMove::StagCharge,
    ];

    pub fn name(self) -> &'static str {
        match self {
            EnemyMove::LeechBite => "Bite",
            EnemyMove::LeechLatch => "Latch",
            EnemyMove::WispFlicker => "Flicker",
            EnemyMove::WispZap => "Zap",
            EnemyMove::HoundLunge => "Lunge",
            EnemyMove::HoundHowl => "Howl",
            EnemyMove::ToadCroak => "Croak",
            EnemyMove::ToadSlam => "Slam",
            EnemyMove::MothDust => "Dust",
            EnemyMove::MothSwoop => "Swoop",
            EnemyMove::PilgrimChant => "Chant",
            EnemyMove::PilgrimStrike => "Strike",
            EnemyMove::SporePuff => "Puff",
            EnemyMove::SporeBurst => "Burst",
            EnemyMove::SporelingNibble | EnemyMove::RatNibble => "Nibble",
            EnemyMove::RatSteal => "Steal",
            EnemyMove::WardenGuard => "Guard",
            EnemyMove::WardenSmash => "Smash",
            EnemyMove::BellToll => "Toll",
            EnemyMove::BellClang => "Clang",
            EnemyMove::MireLash => "Lash",
            EnemyMove::MireSummon => "Summon",
            EnemyMove::MireFrenzy => "Frenzy",
            EnemyMove::MireCrush => "Crush",
            EnemyMove::CrawlerGnaw => "Gnaw",
            EnemyMove::CrawlerSpit => "Spit",
            EnemyMove::WraithHex => "Hex",
            EnemyMove::WraithRake => "Rake",
            EnemyMove::BruteCleave => "Cleave",
            EnemyMove::BruteRoar => "Roar",
            EnemyMove::MidgeSting => "Sting",
            EnemyMove::MidgeDrone => "Drone",
            EnemyMove::StagBellow => "Bellow",
            EnemyMove::StagGore => "Gore",
            EnemyMove::StagCharge => "Charge",
        }
    }

    pub fn actions(self) -> Vec<MoveAction> {
        use MoveAction::*;
        match self {
            EnemyMove::LeechBite => vec![Attack { damage: 5, hits: 1 }],
            EnemyMove::LeechLatch => vec![
                Attack { damage: 2, hits: 1 },
                Debuff {
                    status: Status::Weak,
                    amount: 1,
                },
            ],
            EnemyMove::WispFlicker => vec![Block(6)],
            EnemyMove::WispZap => vec![Attack { damage: 4, hits: 1 }],
            EnemyMove::HoundLunge => vec![Attack { damage: 3, hits: 2 }],
            EnemyMove::HoundHowl => vec![
                Debuff {
                    status: Status::Vulnerable,
                    amount: 1,
                },
                Buff {
                    status: Status::Strength,
                    amount: 1,
                },
            ],
            EnemyMove::ToadCroak => vec![
                Block(6),
                BuffAllies {
                    status: Status::Strength,
                    amount: 2,
                },
            ],
            EnemyMove::ToadSlam => vec![Attack { damage: 9, hits: 1 }],
            EnemyMove::MothDust => vec![AddCard {
                card: CardId::Burn,
                count: 1,
            }],
            EnemyMove::MothSwoop => vec![Attack { damage: 6, hits: 1 }],
            EnemyMove::PilgrimChant => vec![Buff {
                status: Status::Ritual,
                amount: 2,
            }],
            EnemyMove::PilgrimStrike => vec![Attack { damage: 4, hits: 1 }],
            EnemyMove::SporePuff => vec![Debuff {
                status: Status::Weak,
                amount: 1,
            }],
            EnemyMove::SporeBurst => vec![Attack { damage: 5, hits: 1 }],
            EnemyMove::SporelingNibble => vec![Attack { damage: 3, hits: 1 }],
            EnemyMove::RatNibble => vec![Attack { damage: 3, hits: 1 }],
            EnemyMove::RatSteal => vec![Attack { damage: 1, hits: 1 }, Steal],
            EnemyMove::WardenGuard => vec![
                Block(14),
                Buff {
                    status: Status::Thorns,
                    amount: 2,
                },
            ],
            EnemyMove::WardenSmash => vec![Attack {
                damage: 17,
                hits: 1,
            }],
            EnemyMove::BellToll => vec![Attack { damage: 6, hits: 1 }],
            EnemyMove::BellClang => vec![
                Block(8),
                Debuff {
                    status: Status::Frail,
                    amount: 1,
                },
            ],
            EnemyMove::MireLash => vec![Attack { damage: 7, hits: 1 }],
            EnemyMove::MireSummon => vec![Block(12), Summon(EnemyKind::MireLeech)],
            EnemyMove::MireFrenzy => vec![Attack { damage: 5, hits: 3 }],
            EnemyMove::CrawlerGnaw => vec![Attack { damage: 7, hits: 1 }],
            EnemyMove::CrawlerSpit => vec![
                Attack { damage: 2, hits: 1 },
                Debuff {
                    status: Status::Poison,
                    amount: 3,
                },
            ],
            EnemyMove::WraithHex => vec![
                Block(6),
                Debuff {
                    status: Status::Frail,
                    amount: 1,
                },
            ],
            EnemyMove::WraithRake => vec![Attack { damage: 4, hits: 2 }],
            EnemyMove::BruteCleave => vec![Attack {
                damage: 11,
                hits: 1,
            }],
            EnemyMove::BruteRoar => vec![
                Block(8),
                Buff {
                    status: Status::Strength,
                    amount: 2,
                },
            ],
            EnemyMove::MidgeSting => vec![Attack { damage: 3, hits: 1 }],
            EnemyMove::MidgeDrone => vec![Debuff {
                status: Status::Weak,
                amount: 1,
            }],
            EnemyMove::StagBellow => vec![
                Buff {
                    status: Status::Strength,
                    amount: 3,
                },
                Debuff {
                    status: Status::Vulnerable,
                    amount: 1,
                },
            ],
            EnemyMove::StagGore => vec![Attack {
                damage: 15,
                hits: 1,
            }],
            EnemyMove::StagCharge => vec![Attack { damage: 8, hits: 2 }, Block(8)],
            EnemyMove::MireCrush => vec![
                Attack {
                    damage: 24,
                    hits: 1,
                },
                Debuff {
                    status: Status::Strength,
                    amount: -1,
                },
            ],
        }
    }
}

#[derive(Clone, Debug)]
pub struct Enemy {
    pub kind: EnemyKind,
    pub hp: i32,
    pub max_hp: i32,
    pub block: i32,
    pub statuses: Statuses,
    /// The move this enemy will make on its next turn.
    pub intent: EnemyMove,
    /// Moves made so far.
    pub turns: u32,
    /// A card taken from the player's hand. Returned if this enemy dies.
    pub stolen: Option<Card>,
    /// Boss phase (1 for everything else).
    pub phase: u8,
    /// Summoned by another enemy. When the last enemy that isn't a minion
    /// falls, the minions run away and the fight is won.
    pub minion: bool,
}

impl Enemy {
    pub fn is_alive(&self) -> bool {
        self.hp > 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seed::{Seed, Stream};

    fn rng(n: u64) -> Rng {
        Seed::from_bits(n).stream(Stream::EnemyAi)
    }

    fn ctx() -> AiCtx {
        AiCtx {
            turns: 0,
            hp: 50,
            max_hp: 50,
            holding: false,
            free_slots: 1,
        }
    }

    #[test]
    fn every_move_is_listed_for_exactly_one_kind() {
        for mv in EnemyMove::ALL {
            let owners = EnemyKind::ALL
                .iter()
                .filter(|k| k.moves().contains(&mv))
                .count();
            assert_eq!(owners, 1, "{mv:?}");
        }
        let listed: usize = EnemyKind::ALL.iter().map(|k| k.moves().len()).sum();
        assert_eq!(listed, EnemyMove::ALL.len());
    }

    #[test]
    fn everything_has_a_name_text_and_sane_hp() {
        for k in EnemyKind::ALL {
            let (lo, hi) = k.hp_range();
            assert!(0 < lo && lo <= hi, "{k:?}");
            assert!(!k.name().is_empty() && !k.blurb().is_empty(), "{k:?}");
        }
        for mv in EnemyMove::ALL {
            assert!(!mv.name().is_empty() && !mv.actions().is_empty(), "{mv:?}");
        }
    }

    #[test]
    fn moves_belong_to_their_kind() {
        let mut rng = rng(1);
        for kind in EnemyKind::ALL {
            let mut mv = kind.first_move(&mut rng);
            let mut c = ctx();
            for _ in 0..300 {
                assert!(kind.moves().contains(&mv), "{kind:?} chose {mv:?}");
                c.turns += 1;
                c.holding = !c.holding;
                c.free_slots = (c.turns % 3) as usize;
                mv = kind.next_move(mv, &c, &mut rng);
            }
        }
    }

    #[test]
    fn leech_never_latches_twice_in_a_row() {
        let mut rng = rng(9);
        let mut prev = EnemyKind::MireLeech.first_move(&mut rng);
        for _ in 0..500 {
            let next = EnemyKind::MireLeech.next_move(prev, &ctx(), &mut rng);
            assert!(!(prev == EnemyMove::LeechLatch && next == EnemyMove::LeechLatch));
            prev = next;
        }
    }

    #[test]
    fn the_toad_never_croaks_twice_in_a_row() {
        let mut rng = rng(4);
        let mut prev = EnemyMove::ToadCroak;
        for _ in 0..300 {
            let next = EnemyKind::LanternToad.next_move(prev, &ctx(), &mut rng);
            assert!(!(prev == EnemyMove::ToadCroak && next == EnemyMove::ToadCroak));
            prev = next;
        }
    }

    #[test]
    fn the_moth_never_dusts_twice_in_a_row() {
        let mut rng = rng(5);
        let mut prev = EnemyMove::MothDust;
        for _ in 0..300 {
            let next = EnemyKind::CinderMoth.next_move(prev, &ctx(), &mut rng);
            assert!(!(prev == EnemyMove::MothDust && next == EnemyMove::MothDust));
            prev = next;
        }
    }

    #[test]
    fn the_pilgrim_chants_once_then_strikes() {
        let mut rng = rng(1);
        let first = EnemyKind::HollowPilgrim.first_move(&mut rng);
        assert_eq!(first, EnemyMove::PilgrimChant);
        for _ in 0..20 {
            let next = EnemyKind::HollowPilgrim.next_move(first, &ctx(), &mut rng);
            assert_eq!(next, EnemyMove::PilgrimStrike);
        }
    }

    #[test]
    fn a_rat_that_already_holds_a_card_does_not_steal_again() {
        let mut rng = rng(2);
        let holding = AiCtx {
            holding: true,
            ..ctx()
        };
        for _ in 0..200 {
            let mv = EnemyKind::GutterRat.next_move(EnemyMove::RatNibble, &holding, &mut rng);
            assert_eq!(mv, EnemyMove::RatNibble);
        }
        // Empty-handed, it does steal sometimes.
        let steals = (0..200)
            .filter(|_| {
                EnemyKind::GutterRat.next_move(EnemyMove::RatNibble, &ctx(), &mut rng)
                    == EnemyMove::RatSteal
            })
            .count();
        assert!(steals > 30, "{steals}");
    }

    #[test]
    fn the_warden_alternates_guard_and_smash() {
        let mut rng = rng(1);
        let mut mv = EnemyKind::DrownedWarden.first_move(&mut rng);
        assert_eq!(mv, EnemyMove::WardenGuard);
        for i in 0..10 {
            mv = EnemyKind::DrownedWarden.next_move(mv, &ctx(), &mut rng);
            let expected = if i % 2 == 0 {
                EnemyMove::WardenSmash
            } else {
                EnemyMove::WardenGuard
            };
            assert_eq!(mv, expected);
        }
    }

    #[test]
    fn mother_mire_crushes_on_every_fourth_turn() {
        let mut rng = rng(3);
        let mut mv = EnemyKind::MotherMire.first_move(&mut rng);
        let mut c = ctx();
        for turn in 1..=24u32 {
            // `turns` is how many moves she has made, including `mv`.
            c.turns = turn;
            let was = mv;
            mv = EnemyKind::MotherMire.next_move(was, &c, &mut rng);
            let move_number = turn + 1;
            assert_eq!(
                mv == EnemyMove::MireCrush,
                move_number % 4 == 0,
                "move {move_number} was {mv:?}"
            );
        }
    }

    #[test]
    fn mother_mire_only_summons_when_there_is_room() {
        let mut rng = rng(3);
        for turn in [1u32, 2, 4, 5, 6, 9] {
            let full = AiCtx {
                turns: turn,
                free_slots: 0,
                ..ctx()
            };
            for _ in 0..50 {
                let mv = EnemyKind::MotherMire.next_move(EnemyMove::MireLash, &full, &mut rng);
                assert_ne!(mv, EnemyMove::MireSummon);
            }
        }
        // With room and in phase 1 she does.
        let room = AiCtx {
            turns: 1,
            free_slots: 1,
            ..ctx()
        };
        assert_eq!(
            EnemyKind::MotherMire.next_move(EnemyMove::MireLash, &room, &mut rng),
            EnemyMove::MireSummon
        );
    }

    #[test]
    fn mother_mire_changes_her_pattern_as_she_is_worn_down() {
        let mut rng = rng(6);
        let mut hits = |hp: i32| -> Vec<EnemyMove> {
            let c = AiCtx {
                turns: 1,
                hp,
                max_hp: 120,
                free_slots: 0,
                ..ctx()
            };
            let mut mv = EnemyMove::MireLash;
            let mut seen = Vec::new();
            for _ in 0..12 {
                mv = EnemyKind::MotherMire.next_move(mv, &c, &mut rng);
                seen.push(mv);
            }
            seen
        };
        assert!(!hits(110).contains(&EnemyMove::MireFrenzy), "phase 1");
        assert!(hits(70).contains(&EnemyMove::MireFrenzy), "phase 2");
        assert!(hits(20).contains(&EnemyMove::MireFrenzy), "phase 3");
    }

    #[test]
    fn phases_split_at_two_thirds_and_one_third() {
        assert_eq!(phase_for(120, 120), 1);
        assert_eq!(phase_for(81, 120), 1);
        assert_eq!(phase_for(80, 120), 2);
        assert_eq!(phase_for(41, 120), 2);
        assert_eq!(phase_for(40, 120), 3);
        assert_eq!(phase_for(1, 120), 3);
        assert_eq!(phase_for(0, 0), 1);
    }
}
