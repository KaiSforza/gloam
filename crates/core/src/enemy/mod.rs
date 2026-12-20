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
    SextonDig,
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

/// A one-row icon for the map, [`ICON_W`] cells wide: its cells, one character each, and
/// a string of the same length naming what colours them: `F` fold (thin outline), `B`
/// body, `G` glow (lamps, fire, eyes), `M` mote (smoke, ash, sparks); a space for an
/// empty cell. The middle cell is a glyph of the boss's own.
pub type Icon = (&'static str, &'static str);
pub const ICON_W: usize = 7;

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
    /// An icon for the map, in the format of [`Icon`]; only bosses have one.
    fn icon(&self) -> Option<Icon> {
        None
    }
    /// Every move this enemy can use.
    fn moves(&self) -> &'static [EnemyMove];
    /// What the move is called on its intent.
    fn move_name(&self, mv: EnemyMove) -> &'static str;
    /// What the move does, in order.
    fn actions(&self, mv: EnemyMove) -> Vec<MoveAction>;
    fn first_move(&self, rng: &mut Rng) -> EnemyMove;
    /// The move at the start of a fight, when the whole `lineup` is known.
    fn opening_move(&self, _lineup: &[EnemyKind], _slot: usize, rng: &mut Rng) -> EnemyMove {
        self.first_move(rng)
    }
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

    /// The boss icon for the map, if it is a boss.
    pub fn icon(self) -> Option<Icon> {
        self.spec().icon()
    }

    /// The portrait: an enemy owns its own art.
    pub fn art(self) -> &'static [&'static str] {
        self.spec().art()
    }

    pub fn first_move(self, rng: &mut Rng) -> EnemyMove {
        self.spec().first_move(rng)
    }
    pub fn opening_move(self, lineup: &[EnemyKind], slot: usize, rng: &mut Rng) -> EnemyMove {
        self.spec().opening_move(lineup, slot, rng)
    }

    /// Choose the move after `prev`.
    pub fn next_move(self, prev: EnemyMove, ctx: &AiCtx, rng: &mut Rng) -> EnemyMove {
        self.spec().next_move(prev, ctx, rng)
    }
}

impl EnemyMove {
    pub const ALL: [EnemyMove; 121] = [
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
        EnemyMove::SextonDig,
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
mod tests;
