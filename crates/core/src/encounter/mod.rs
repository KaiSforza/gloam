//! Enemy groups. One encounter is one group, fought together.
//!
//! Every act belongs to an ancient, and each ancient has its own pools of encounters: some
//! normal fights, some elites, and a boss. Later acts are harder.

use crate::ancient::Ancient;
use crate::enemy::EnemyKind;
use crate::rewards::RoomKind;
use crate::seed::Rng;

/// The first this many floors of an act (the first three) only have easy fights.
pub const EASY_FLOORS: usize = 3;

pub mod ashen_tempest;
pub mod ashfall;
pub mod barrow_watch;
pub mod beetle_wall;
pub mod brute_and_midges;
pub mod burial_rites;
pub mod cairn_garden;
pub mod cairn_king;
pub mod cinder_colossus;
pub mod cinder_pack;
pub mod crawler_and_wraith;
pub mod crow_flock;
pub mod drowned_warden;
pub mod funeral_procession;
pub mod gale_flight;
pub mod ghoul_feast;
pub mod golem_and_imp;
pub mod graveside;
pub mod hags_circle;
pub mod hailstorm;
pub mod hexed_stag;
pub mod hound_and_leeches;
pub mod hound_and_wisp;
pub mod imp_and_wisp;
pub mod imp_pack;
pub mod lampwright;
pub mod leech_pair;
pub mod midge_cloud;
pub mod mimic_den;
pub mod mortsafe;
pub mod mother_mire;
pub mod obsidian_sentinel;
pub mod ossuary_knight;
pub mod pallbearers;
pub mod pilgrims_procession;
pub mod reliquary;
pub mod sextons_wake;
pub mod shade_and_wisp;
pub mod sheet_and_penitent;
pub mod slag_titan;
pub mod smokestack;
pub mod spore_garden;
pub mod sprite_pair;
pub mod sprites_and_imp;
pub mod storm_front;
pub mod thunderhead;
pub mod toad_and_wisp;
pub mod twin_bells;
pub mod widows_web;
pub mod wight_hollow;
pub mod wisp_swarm;
pub mod wraith_vigil;
pub mod wretched_drift;

/// Everything an encounter is: one group of enemies, fought together. Each encounter is a
/// unit struct in its own file under `encounter/`; [`EncounterId::spec`] finds it.
///
/// To add one: write its file, add an [`EncounterId`] variant, and list it in
/// [`EncounterId::ALL`], [`EncounterId::spec`] and the pool of its ancient (see
/// [`EncounterId::normals`], [`EncounterId::elites`] and [`EncounterId::boss`]). A test
/// checks the pools against the tiers.
pub trait EncounterSpec: Send + Sync {
    fn id(&self) -> EncounterId;
    fn name(&self) -> &'static str;
    /// Which kind of room it is fought in.
    fn tier(&self) -> RoomKind;
    fn enemies(&self) -> &'static [EnemyKind];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum EncounterId {
    // The Lamplighter's: the mire and its lights.
    LeechPair,
    WispSwarm,
    HoundAndWisp,
    ToadAndWisp,
    HoundAndLeeches,
    SporeGarden,
    PilgrimsProcession,
    DrownedWarden,
    TwinBells,
    MotherMire,
    CrawlerAndWraith,
    MidgeCloud,
    BruteAndMidges,
    WraithVigil,
    HexedStag,
    // The Gravewarden's: the barrow.
    Graveside,
    WidowsWeb,
    CairnGarden,
    FuneralProcession,
    BarrowWatch,
    OssuaryKnightEnc,
    MortsafeEnc,
    // Not the Gravewarden's, but kept here so the ids do not move: `ShadeAndWisp` is a
    // Lamplighter fight and `GolemAndImp` an Ashweather one (see `normals`).
    ShadeAndWisp,
    GolemAndImp,
    Pallbearers,
    SextonsWake,
    // Ashweather's: the ashfall.
    Ashfall,
    Hailstorm,
    CinderPack,
    WretchedDrift,
    StormFront,
    ThunderheadEnc,
    CinderColossusEnc,
    AshenTempestEnc,
    // More of each.
    LampwrightEnc,
    CrowFlock,
    MimicDen,
    GhoulFeast,
    WightHollow,
    BurialRites,
    ReliquaryEnc,
    CairnKingEnc,
    ImpPack,
    BeetleWall,
    GaleFlight,
    HagsCircle,
    Smokestack,
    SentinelEnc,
    SlagTitanEnc,
    // The easy groups of the first floors.
    SheetAndPenitent,
    SpritePair,
    ImpAndWisp,
    SpritesAndImp,
}

use EncounterId as E;

impl EncounterId {
    pub const ALL: [EncounterId; 53] = [
        E::LeechPair,
        E::WispSwarm,
        E::HoundAndWisp,
        E::ToadAndWisp,
        E::HoundAndLeeches,
        E::SporeGarden,
        E::PilgrimsProcession,
        E::DrownedWarden,
        E::TwinBells,
        E::MotherMire,
        E::CrawlerAndWraith,
        E::MidgeCloud,
        E::BruteAndMidges,
        E::WraithVigil,
        E::HexedStag,
        E::Graveside,
        E::WidowsWeb,
        E::CairnGarden,
        E::FuneralProcession,
        E::BarrowWatch,
        E::OssuaryKnightEnc,
        E::MortsafeEnc,
        E::ShadeAndWisp,
        E::GolemAndImp,
        E::Pallbearers,
        E::SextonsWake,
        E::Ashfall,
        E::Hailstorm,
        E::CinderPack,
        E::WretchedDrift,
        E::StormFront,
        E::ThunderheadEnc,
        E::CinderColossusEnc,
        E::AshenTempestEnc,
        E::LampwrightEnc,
        E::CrowFlock,
        E::MimicDen,
        E::GhoulFeast,
        E::WightHollow,
        E::BurialRites,
        E::ReliquaryEnc,
        E::CairnKingEnc,
        E::ImpPack,
        E::BeetleWall,
        E::GaleFlight,
        E::HagsCircle,
        E::Smokestack,
        E::SentinelEnc,
        E::SlagTitanEnc,
        E::SheetAndPenitent,
        E::SpritePair,
        E::ImpAndWisp,
        E::SpritesAndImp,
    ];

    /// The normal fights of an ancient's act.
    pub fn normals(ancient: Ancient) -> &'static [EncounterId] {
        match ancient {
            Ancient::Lamplighter => &[
                E::ToadAndWisp,
                E::HoundAndLeeches,
                E::SporeGarden,
                E::PilgrimsProcession,
                E::CrawlerAndWraith,
                E::BruteAndMidges,
                E::WraithVigil,
                E::ShadeAndWisp,
            ],
            Ancient::Gravewarden => &[
                E::WidowsWeb,
                E::CairnGarden,
                E::FuneralProcession,
                E::BarrowWatch,
                E::MimicDen,
                E::GhoulFeast,
                E::WightHollow,
                E::BurialRites,
            ],
            Ancient::Ashweather => &[
                E::Ashfall,
                E::Hailstorm,
                E::CinderPack,
                E::WretchedDrift,
                E::StormFront,
                E::ImpPack,
                E::BeetleWall,
                E::GaleFlight,
                E::HagsCircle,
                E::Smokestack,
                E::GolemAndImp,
            ],
        }
    }

    /// The easy fights of an ancient's act, for its first [`EASY_FLOORS`] floors only. They are
    /// not in [`EncounterId::normals`], so the harder fights never repeat them and these never
    /// turn up later.
    pub fn easy(ancient: Ancient) -> &'static [EncounterId] {
        match ancient {
            Ancient::Lamplighter => &[E::LeechPair, E::WispSwarm, E::MidgeCloud, E::HoundAndWisp],
            Ancient::Gravewarden => &[E::Graveside, E::CrowFlock, E::SheetAndPenitent],
            Ancient::Ashweather => &[E::SpritePair, E::ImpAndWisp, E::SpritesAndImp],
        }
    }

    /// The elite fights of an ancient's act.
    pub fn elites(ancient: Ancient) -> &'static [EncounterId] {
        match ancient {
            Ancient::Lamplighter => &[E::DrownedWarden, E::TwinBells, E::HexedStag],
            Ancient::Gravewarden => &[
                E::OssuaryKnightEnc,
                E::Pallbearers,
                E::ReliquaryEnc,
                E::MortsafeEnc,
            ],
            Ancient::Ashweather => &[E::ThunderheadEnc, E::CinderColossusEnc, E::SentinelEnc],
        }
    }

    /// The bosses that can end an ancient's act: one of them does.
    pub fn bosses(ancient: Ancient) -> &'static [EncounterId] {
        match ancient {
            Ancient::Lamplighter => &[E::MotherMire, E::LampwrightEnc],
            Ancient::Gravewarden => &[E::SextonsWake, E::CairnKingEnc],
            Ancient::Ashweather => &[E::AshenTempestEnc, E::SlagTitanEnc],
        }
    }

    /// The encounter itself.
    pub fn spec(self) -> &'static dyn EncounterSpec {
        match self {
            E::LeechPair => &leech_pair::LeechPair,
            E::WispSwarm => &wisp_swarm::WispSwarm,
            E::HoundAndWisp => &hound_and_wisp::HoundAndWisp,
            E::ToadAndWisp => &toad_and_wisp::ToadAndWisp,
            E::HoundAndLeeches => &hound_and_leeches::HoundAndLeeches,
            E::SheetAndPenitent => &sheet_and_penitent::SheetAndPenitent,
            E::SpritePair => &sprite_pair::SpritePair,
            E::ImpAndWisp => &imp_and_wisp::ImpAndWisp,
            E::SpritesAndImp => &sprites_and_imp::SpritesAndImp,
            E::SporeGarden => &spore_garden::SporeGarden,
            E::PilgrimsProcession => &pilgrims_procession::PilgrimsProcession,
            E::DrownedWarden => &drowned_warden::DrownedWarden,
            E::TwinBells => &twin_bells::TwinBells,
            E::MotherMire => &mother_mire::MotherMire,
            E::CrawlerAndWraith => &crawler_and_wraith::CrawlerAndWraith,
            E::MidgeCloud => &midge_cloud::MidgeCloud,
            E::BruteAndMidges => &brute_and_midges::BruteAndMidges,
            E::WraithVigil => &wraith_vigil::WraithVigil,
            E::HexedStag => &hexed_stag::HexedStag,
            E::Graveside => &graveside::Graveside,
            E::WidowsWeb => &widows_web::WidowsWeb,
            E::CairnGarden => &cairn_garden::CairnGarden,
            E::FuneralProcession => &funeral_procession::FuneralProcession,
            E::BarrowWatch => &barrow_watch::BarrowWatch,
            E::OssuaryKnightEnc => &ossuary_knight::OssuaryKnightEnc,
            E::MortsafeEnc => &mortsafe::MortsafeEnc,
            E::ShadeAndWisp => &shade_and_wisp::ShadeAndWisp,
            E::GolemAndImp => &golem_and_imp::GolemAndImp,
            E::Pallbearers => &pallbearers::Pallbearers,
            E::SextonsWake => &sextons_wake::SextonsWake,
            E::Ashfall => &ashfall::Ashfall,
            E::Hailstorm => &hailstorm::Hailstorm,
            E::CinderPack => &cinder_pack::CinderPack,
            E::WretchedDrift => &wretched_drift::WretchedDrift,
            E::StormFront => &storm_front::StormFront,
            E::ThunderheadEnc => &thunderhead::ThunderheadEnc,
            E::CinderColossusEnc => &cinder_colossus::CinderColossusEnc,
            E::AshenTempestEnc => &ashen_tempest::AshenTempestEnc,
            E::LampwrightEnc => &lampwright::LampwrightEnc,
            E::CrowFlock => &crow_flock::CrowFlock,
            E::MimicDen => &mimic_den::MimicDen,
            E::GhoulFeast => &ghoul_feast::GhoulFeast,
            E::WightHollow => &wight_hollow::WightHollow,
            E::BurialRites => &burial_rites::BurialRites,
            E::ReliquaryEnc => &reliquary::ReliquaryEnc,
            E::CairnKingEnc => &cairn_king::CairnKingEnc,
            E::ImpPack => &imp_pack::ImpPack,
            E::BeetleWall => &beetle_wall::BeetleWall,
            E::GaleFlight => &gale_flight::GaleFlight,
            E::HagsCircle => &hags_circle::HagsCircle,
            E::Smokestack => &smokestack::Smokestack,
            E::SentinelEnc => &obsidian_sentinel::SentinelEnc,
            E::SlagTitanEnc => &slag_titan::SlagTitanEnc,
        }
    }

    pub fn name(self) -> &'static str {
        self.spec().name()
    }

    pub fn tier(self) -> RoomKind {
        self.spec().tier()
    }

    pub fn enemies(self) -> &'static [EnemyKind] {
        self.spec().enemies()
    }

    /// The ancient whose act this is fought in.
    pub fn ancient(self) -> Ancient {
        Ancient::ALL
            .into_iter()
            .find(|&a| {
                Self::normals(a).contains(&self)
                    || Self::easy(a).contains(&self)
                    || Self::elites(a).contains(&self)
                    || Self::bosses(a).contains(&self)
            })
            .expect("every encounter belongs to an ancient")
    }

    pub fn roll_normal(ancient: Ancient, rng: &mut Rng) -> EncounterId {
        *rng.pick(Self::normals(ancient)).expect("pool is non-empty")
    }

    pub fn roll_easy(ancient: Ancient, rng: &mut Rng) -> EncounterId {
        *rng.pick(Self::easy(ancient)).expect("pool is non-empty")
    }

    pub fn roll_boss(ancient: Ancient, rng: &mut Rng) -> EncounterId {
        *rng.pick(Self::bosses(ancient)).expect("pool is non-empty")
    }

    /// Elites that are left out of the draw for now (they are still elites, in the library and
    /// everywhere else). The Pallbearers rest while the Mortsafe, a new elite and the first
    /// with Ward, is being tried: with them out, it turns up one fight in three in the Barrow.
    const RESTING_ELITES: [EncounterId; 1] = [E::Pallbearers];

    pub fn roll_elite(ancient: Ancient, rng: &mut Rng) -> EncounterId {
        let pool: Vec<EncounterId> = Self::elites(ancient)
            .iter()
            .copied()
            .filter(|e| !Self::RESTING_ELITES.contains(e))
            .collect();
        *rng.pick(&pool).expect("pool is non-empty")
    }
}

#[cfg(test)]
mod tests;
