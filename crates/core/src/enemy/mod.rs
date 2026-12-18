//! Enemies, their moves and how they choose between them.

use crate::card::{Card, CardId};
use crate::combat::Combat;
use crate::seed::Rng;
use crate::status::{Status, Statuses};

pub mod ash_wretch;
pub mod ashen_tempest;
pub mod barrow_crow;
pub mod bog_wisp;
pub mod bone_piper;
pub mod cairn_crawler;
pub mod cairn_king;
pub mod candle_wraith;
pub mod charred_zealot;
pub mod cinder_colossus;
pub mod cinder_hound;
pub mod cinder_moth;
pub mod coffin_mimic;
pub mod drowned_warden;
pub mod ember_imp;
pub mod gale_harrier;
pub mod grave_digger;
pub mod gravel_ghoul;
pub mod gutter_rat;
pub mod hail_wisp;
pub mod hexed_stag;
pub mod hollow_penitent;
pub mod hollow_pilgrim;
pub mod lampwright;
pub mod lantern_toad;
pub mod marsh_crawler;
pub mod mire_leech;
pub mod mire_midge;
pub mod mother_mire;
pub mod obsidian_sentinel;
pub mod ossuary_knight;
pub mod pallbearer;
pub mod reliquary;
pub mod rot_hound;
pub mod sexton;
pub mod shroud_widow;
pub mod slag_beetle;
pub mod slag_titan;
pub mod smoke_drake;
pub mod soot_hag;
pub mod soot_sprite;
pub mod spore_cluster;
pub mod sporeling;
pub mod static_wisp;
pub mod tallow_brute;
pub mod thunderhead;
pub mod tomb_wight;
pub mod twin_bell;
pub mod wake_mourner;
pub mod winding_sheet;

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
    GraveDigger,
    ShroudWidow,
    CairnCrawler,
    WakeMourner,
    OssuaryKnight,
    Pallbearer,
    Sexton,
    SootSprite,
    HailWisp,
    CinderHound,
    AshWretch,
    Thunderhead,
    CinderColossus,
    AshenTempest,
    Lampwright,
    BarrowCrow,
    GravelGhoul,
    TombWight,
    CoffinMimic,
    BonePiper,
    WindingSheet,
    HollowPenitent,
    Reliquary,
    CairnKing,
    EmberImp,
    SlagBeetle,
    GaleHarrier,
    SootHag,
    CharredZealot,
    StaticWisp,
    SmokeDrake,
    ObsidianSentinel,
    SlagTitan,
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
    DiggerChop,
    DiggerBury,
    DiggerHeave,
    WidowWeb,
    WidowBite,
    CairnHarden,
    CairnHeave,
    MournerWail,
    MournerStrike,
    KnightGuard,
    KnightCleave,
    KnightFlurry,
    PallbearerDirge,
    PallbearerHeave,
    SextonTithe,
    SextonKnell,
    SextonScythe,
    SextonInterment,
    SpriteFlit,
    SpriteSmudge,
    HailChill,
    HailPelt,
    CinderHowl,
    CinderBite,
    WretchCough,
    WretchLash,
    WretchSmother,
    ThunderGather,
    ThunderDownpour,
    ThunderBolt,
    ColossusStoke,
    ColossusEmbers,
    ColossusStomp,
    TempestGust,
    TempestHail,
    TempestSurge,
    TempestEye,
    LampSnuff,
    LampSlick,
    LampFlare,
    LampBlaze,
    CrowPeck,
    CrowCaw,
    GhoulClaw,
    GhoulGorge,
    WightDrain,
    WightChill,
    MimicSnap,
    MimicLid,
    PiperTune,
    PiperShriek,
    SheetWrap,
    SheetSmother,
    PenitentVow,
    PenitentStrike,
    ReliquaryOpen,
    ReliquaryBlast,
    ReliquaryCurse,
    KingGuard,
    KingDecree,
    KingLandslide,
    KingEntomb,
    ImpSpark,
    ImpCackle,
    BeetleArmor,
    BeetleRam,
    HarrierScreech,
    HarrierDive,
    HagHex,
    HagClaw,
    ZealotFervor,
    ZealotSmite,
    StaticCharge,
    StaticZap,
    DrakeSmog,
    DrakeTail,
    DrakeBreath,
    SentinelGuard,
    SentinelSlash,
    SentinelShatter,
    TitanFist,
    TitanForge,
    TitanQuake,
    TitanMeltdown,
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

/// Everything an enemy is. Describe it with the required methods; make it do something
/// when it dies or is hurt by overriding a hook. Every enemy is a unit struct in its
/// own file under `enemy/`, with its name, numbers, moves, AI and portrait together.
/// [`EnemyKind`] is the small key a fight carries, and [`EnemyKind::spec`] finds the
/// struct.
///
/// To add an enemy: write its file, add an [`EnemyKind`] variant and its
/// [`EnemyMove`]s, and list them in [`EnemyKind::ALL`], [`EnemyMove::ALL`] and
/// [`EnemyKind::spec`]. A test checks that every move has exactly one owner.
pub trait EnemySpec: Send + Sync {
    fn kind(&self) -> EnemyKind;
    fn name(&self) -> &'static str;
    /// One line on what is special about it.
    fn blurb(&self) -> &'static str;
    /// Inclusive starting HP range.
    fn hp_range(&self) -> (i32, i32);
    /// The portrait, as box-drawing and block characters. Elites are a little taller
    /// and bosses taller still; the rest are six lines.
    fn art(&self) -> &'static [&'static str];
    /// Every move this enemy can use.
    fn moves(&self) -> &'static [EnemyMove];
    /// What the move is called on its intent.
    fn move_name(&self, mv: EnemyMove) -> &'static str;
    /// What the move does, in order.
    fn actions(&self, mv: EnemyMove) -> Vec<MoveAction>;
    fn first_move(&self, rng: &mut Rng) -> EnemyMove;
    /// Choose the move after `prev`.
    fn next_move(&self, prev: EnemyMove, ctx: &AiCtx, rng: &mut Rng) -> EnemyMove;

    // ---- combat hooks -----------------------------------------------------

    /// Slot `dead` just died (its statuses are still there to read).
    fn on_death(&self, _c: &mut Combat, _dead: usize) {}
    /// Slot `i` took damage and survived.
    fn on_hurt(&self, _c: &mut Combat, _i: usize) {}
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
    pub const ALL: [EnemyKind; 50] = [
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
        EnemyKind::GraveDigger,
        EnemyKind::ShroudWidow,
        EnemyKind::CairnCrawler,
        EnemyKind::WakeMourner,
        EnemyKind::OssuaryKnight,
        EnemyKind::Pallbearer,
        EnemyKind::Sexton,
        EnemyKind::SootSprite,
        EnemyKind::HailWisp,
        EnemyKind::CinderHound,
        EnemyKind::AshWretch,
        EnemyKind::Thunderhead,
        EnemyKind::CinderColossus,
        EnemyKind::AshenTempest,
        EnemyKind::Lampwright,
        EnemyKind::BarrowCrow,
        EnemyKind::GravelGhoul,
        EnemyKind::TombWight,
        EnemyKind::CoffinMimic,
        EnemyKind::BonePiper,
        EnemyKind::WindingSheet,
        EnemyKind::HollowPenitent,
        EnemyKind::Reliquary,
        EnemyKind::CairnKing,
        EnemyKind::EmberImp,
        EnemyKind::SlagBeetle,
        EnemyKind::GaleHarrier,
        EnemyKind::SootHag,
        EnemyKind::CharredZealot,
        EnemyKind::StaticWisp,
        EnemyKind::SmokeDrake,
        EnemyKind::ObsidianSentinel,
        EnemyKind::SlagTitan,
    ];

    /// The enemy itself.
    pub fn spec(self) -> &'static dyn EnemySpec {
        match self {
            EnemyKind::MireLeech => &mire_leech::MireLeech,
            EnemyKind::BogWisp => &bog_wisp::BogWisp,
            EnemyKind::RotHound => &rot_hound::RotHound,
            EnemyKind::LanternToad => &lantern_toad::LanternToad,
            EnemyKind::CinderMoth => &cinder_moth::CinderMoth,
            EnemyKind::HollowPilgrim => &hollow_pilgrim::HollowPilgrim,
            EnemyKind::SporeCluster => &spore_cluster::SporeCluster,
            EnemyKind::Sporeling => &sporeling::Sporeling,
            EnemyKind::GutterRat => &gutter_rat::GutterRat,
            EnemyKind::DrownedWarden => &drowned_warden::DrownedWarden,
            EnemyKind::TwinBell => &twin_bell::TwinBell,
            EnemyKind::MotherMire => &mother_mire::MotherMire,
            EnemyKind::MarshCrawler => &marsh_crawler::MarshCrawler,
            EnemyKind::CandleWraith => &candle_wraith::CandleWraith,
            EnemyKind::TallowBrute => &tallow_brute::TallowBrute,
            EnemyKind::MireMidge => &mire_midge::MireMidge,
            EnemyKind::HexedStag => &hexed_stag::HexedStag,
            EnemyKind::GraveDigger => &grave_digger::GraveDigger,
            EnemyKind::ShroudWidow => &shroud_widow::ShroudWidow,
            EnemyKind::CairnCrawler => &cairn_crawler::CairnCrawler,
            EnemyKind::WakeMourner => &wake_mourner::WakeMourner,
            EnemyKind::OssuaryKnight => &ossuary_knight::OssuaryKnight,
            EnemyKind::Pallbearer => &pallbearer::Pallbearer,
            EnemyKind::Sexton => &sexton::Sexton,
            EnemyKind::SootSprite => &soot_sprite::SootSprite,
            EnemyKind::HailWisp => &hail_wisp::HailWisp,
            EnemyKind::CinderHound => &cinder_hound::CinderHound,
            EnemyKind::AshWretch => &ash_wretch::AshWretch,
            EnemyKind::Thunderhead => &thunderhead::Thunderhead,
            EnemyKind::CinderColossus => &cinder_colossus::CinderColossus,
            EnemyKind::AshenTempest => &ashen_tempest::AshenTempest,
            EnemyKind::Lampwright => &lampwright::Lampwright,
            EnemyKind::BarrowCrow => &barrow_crow::BarrowCrow,
            EnemyKind::GravelGhoul => &gravel_ghoul::GravelGhoul,
            EnemyKind::TombWight => &tomb_wight::TombWight,
            EnemyKind::CoffinMimic => &coffin_mimic::CoffinMimic,
            EnemyKind::BonePiper => &bone_piper::BonePiper,
            EnemyKind::WindingSheet => &winding_sheet::WindingSheet,
            EnemyKind::HollowPenitent => &hollow_penitent::HollowPenitent,
            EnemyKind::Reliquary => &reliquary::Reliquary,
            EnemyKind::CairnKing => &cairn_king::CairnKing,
            EnemyKind::EmberImp => &ember_imp::EmberImp,
            EnemyKind::SlagBeetle => &slag_beetle::SlagBeetle,
            EnemyKind::GaleHarrier => &gale_harrier::GaleHarrier,
            EnemyKind::SootHag => &soot_hag::SootHag,
            EnemyKind::CharredZealot => &charred_zealot::CharredZealot,
            EnemyKind::StaticWisp => &static_wisp::StaticWisp,
            EnemyKind::SmokeDrake => &smoke_drake::SmokeDrake,
            EnemyKind::ObsidianSentinel => &obsidian_sentinel::ObsidianSentinel,
            EnemyKind::SlagTitan => &slag_titan::SlagTitan,
        }
    }

    /// Every move this enemy can use.
    pub fn moves(self) -> &'static [EnemyMove] {
        self.spec().moves()
    }

    pub fn name(self) -> &'static str {
        self.spec().name()
    }

    /// One line on what is special about it.
    pub fn blurb(self) -> &'static str {
        self.spec().blurb()
    }

    /// Inclusive starting HP range.
    pub fn hp_range(self) -> (i32, i32) {
        self.spec().hp_range()
    }

    /// The portrait: an enemy owns its own art.
    pub fn art(self) -> &'static [&'static str] {
        self.spec().art()
    }

    pub fn first_move(self, rng: &mut Rng) -> EnemyMove {
        self.spec().first_move(rng)
    }

    /// Choose the move after `prev`.
    pub fn next_move(self, prev: EnemyMove, ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        self.spec().next_move(prev, ctx, rng)
    }
}

impl EnemyMove {
    pub const ALL: [EnemyMove; 120] = [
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
        EnemyMove::DiggerChop,
        EnemyMove::DiggerBury,
        EnemyMove::DiggerHeave,
        EnemyMove::WidowWeb,
        EnemyMove::WidowBite,
        EnemyMove::CairnHarden,
        EnemyMove::CairnHeave,
        EnemyMove::MournerWail,
        EnemyMove::MournerStrike,
        EnemyMove::KnightGuard,
        EnemyMove::KnightCleave,
        EnemyMove::KnightFlurry,
        EnemyMove::PallbearerDirge,
        EnemyMove::PallbearerHeave,
        EnemyMove::SextonTithe,
        EnemyMove::SextonKnell,
        EnemyMove::SextonScythe,
        EnemyMove::SextonInterment,
        EnemyMove::SpriteFlit,
        EnemyMove::SpriteSmudge,
        EnemyMove::HailChill,
        EnemyMove::HailPelt,
        EnemyMove::CinderHowl,
        EnemyMove::CinderBite,
        EnemyMove::WretchCough,
        EnemyMove::WretchLash,
        EnemyMove::WretchSmother,
        EnemyMove::ThunderGather,
        EnemyMove::ThunderDownpour,
        EnemyMove::ThunderBolt,
        EnemyMove::ColossusStoke,
        EnemyMove::ColossusEmbers,
        EnemyMove::ColossusStomp,
        EnemyMove::TempestGust,
        EnemyMove::TempestHail,
        EnemyMove::TempestSurge,
        EnemyMove::TempestEye,
        EnemyMove::LampSnuff,
        EnemyMove::LampSlick,
        EnemyMove::LampFlare,
        EnemyMove::LampBlaze,
        EnemyMove::CrowPeck,
        EnemyMove::CrowCaw,
        EnemyMove::GhoulClaw,
        EnemyMove::GhoulGorge,
        EnemyMove::WightDrain,
        EnemyMove::WightChill,
        EnemyMove::MimicSnap,
        EnemyMove::MimicLid,
        EnemyMove::PiperTune,
        EnemyMove::PiperShriek,
        EnemyMove::SheetWrap,
        EnemyMove::SheetSmother,
        EnemyMove::PenitentVow,
        EnemyMove::PenitentStrike,
        EnemyMove::ReliquaryOpen,
        EnemyMove::ReliquaryBlast,
        EnemyMove::ReliquaryCurse,
        EnemyMove::KingGuard,
        EnemyMove::KingDecree,
        EnemyMove::KingLandslide,
        EnemyMove::KingEntomb,
        EnemyMove::ImpSpark,
        EnemyMove::ImpCackle,
        EnemyMove::BeetleArmor,
        EnemyMove::BeetleRam,
        EnemyMove::HarrierScreech,
        EnemyMove::HarrierDive,
        EnemyMove::HagHex,
        EnemyMove::HagClaw,
        EnemyMove::ZealotFervor,
        EnemyMove::ZealotSmite,
        EnemyMove::StaticCharge,
        EnemyMove::StaticZap,
        EnemyMove::DrakeSmog,
        EnemyMove::DrakeTail,
        EnemyMove::DrakeBreath,
        EnemyMove::SentinelGuard,
        EnemyMove::SentinelSlash,
        EnemyMove::SentinelShatter,
        EnemyMove::TitanFist,
        EnemyMove::TitanForge,
        EnemyMove::TitanQuake,
        EnemyMove::TitanMeltdown,
    ];

    /// The enemy that makes this move.
    pub fn owner(self) -> EnemyKind {
        EnemyKind::ALL
            .into_iter()
            .find(|k| k.moves().contains(&self))
            .expect("every move belongs to an enemy")
    }

    pub fn name(self) -> &'static str {
        self.owner().spec().move_name(self)
    }

    pub fn actions(self) -> Vec<MoveAction> {
        self.owner().spec().actions(self)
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
    fn every_kind_resolves_to_its_own_enemy_with_art() {
        for k in EnemyKind::ALL {
            assert_eq!(k.spec().kind(), k);
            assert!(k.art().iter().any(|l| !l.trim().is_empty()), "{k:?}");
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
