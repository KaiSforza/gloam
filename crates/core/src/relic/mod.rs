//! Relics: permanent passive items carried for the rest of a run.
//!
//! Every relic is a unit struct in its own file that implements [`Relic`]: its name,
//! text, rarity, icon and what it does all live together. [`RelicId`] is the small,
//! serializable key a run carries; [`RelicId::def`] resolves it to the struct.
//!
//! To add a relic: write its file, add a [`RelicId`] variant, and list it in
//! [`RelicId::ALL`] and [`RelicId::def`] (and in [`RelicId::OFFERABLE`] or
//! [`RelicId::BOSS`] if it can be found). A test checks the lists against the rarities.

use crate::card::{Card, CardDef};
use crate::character::Character;
use crate::combat::Combat;
use crate::run::Run;
use crate::seed::Rng;

pub mod adder_fang;
pub mod ash_crown;
pub mod ashfall_hourglass;
pub mod banked_flame;
pub mod barrow_dust;
pub mod beacon_lens;
pub mod blood_ledger;
pub mod bloodied_banner;
pub mod bottomless_flask;
pub mod brazier_coal;
pub mod burning_wick;
pub mod chalice_of_rot;
pub mod cutpurses_glove;
pub mod ember_locket;
pub mod fogbank;
pub mod furnace_door;
pub mod gilded_tooth;
pub mod grave_salt;
pub mod grave_wax;
pub mod hailstone;
pub mod heartwood;
pub mod keepers_lantern;
pub mod marrow_bead;
pub mod menders_ash;
pub mod merchants_lamp;
pub mod mourning_veil;
pub mod obsidian_crown;
pub mod oil_purse;
pub mod opening_spark;
pub mod orrins_taper;
pub mod overfull_satchel;
pub mod pale_wick;
#[cfg(test)]
mod probe;
pub mod quiet_bell;
pub mod rain_charm;
pub mod reapers_tally;
pub mod rusted_spur;
pub mod sextons_spade;
pub mod smoldering_wick;
pub mod soot_lens;
pub mod stillwater_pearl;
pub mod tin_candle;
pub mod tithe_chest;
pub mod wardens_keyring;
pub mod wayfarers_whistle;
pub mod weatherglass;
pub mod whetstone_chip;
pub mod wick_clippings;
pub mod widows_comb;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Rarity {
    Starter,
    Common,
    Uncommon,
    Rare,
    Boss,
    /// Only ever offered by an ancient, as a gift or a bargain.
    Ancient,
}

impl Rarity {
    /// Relative chance of this rarity when an elite drops a relic.
    /// Starter and boss relics never drop from elites.
    pub fn elite_weight(self) -> u32 {
        match self {
            Rarity::Common => 50,
            Rarity::Uncommon => 33,
            Rarity::Rare => 17,
            Rarity::Starter | Rarity::Boss | Rarity::Ancient => 0,
        }
    }
}

/// Everything a relic is. Describe it with the required methods; make it do
/// something by overriding the hooks it needs (they all default to nothing).
///
/// Hooks that take a [`Combat`] run for every relic the player holds, in the
/// order they were picked up. A hook that fires visibly should call
/// `c.relic_triggered(self.id())` so the UI can make the relic glow.
pub trait Relic: Send + Sync {
    fn id(&self) -> RelicId;
    fn name(&self) -> &'static str;
    fn description(&self) -> &'static str;
    fn rarity(&self) -> Rarity;
    /// Whose relic it is. `None` means every character can have it.
    fn character(&self) -> Option<Character>;
    /// A Nerd Font glyph, distinct from every other relic's.
    fn icon(&self) -> char;

    // ---- run hooks --------------------------------------------------------

    /// The moment the relic is picked up.
    fn on_pickup(&self, _run: &mut Run) {}
    /// After a fight is won (the run's HP has already been set from the fight).
    fn on_combat_won(&self, _run: &mut Run) {}
    /// Whether resting to heal at a rest site is forbidden.
    fn blocks_rest_heal(&self) -> bool {
        false
    }

    // ---- combat hooks -----------------------------------------------------

    /// Once, as the combat is set up, before the first turn.
    fn on_combat_start(&self, _c: &mut Combat) {}
    /// Each of your turns, after Block and Energy are reset and Poison has ticked.
    fn on_turn_start(&self, _c: &mut Combat) {}
    /// When you end your turn, before the hand is discarded and the enemies act.
    fn on_turn_end(&self, _c: &mut Combat) {}
    /// Extra Energy at the start of each turn.
    fn energy_bonus(&self) -> i32 {
        0
    }
    /// How many more cards (or fewer, if negative) to draw at the start of a turn.
    fn bonus_draw(&self, _c: &mut Combat) -> i32 {
        0
    }
    /// The most Block that survives into the next turn (the highest of all relics wins).
    fn kept_block(&self) -> i32 {
        0
    }
    /// How much cheaper (negative) or dearer this makes a card, as it is now. Costs never
    /// drop below 0.
    fn cost_modifier(&self, _c: &Combat, _card: &CardDef) -> i32 {
        0
    }
    /// How much higher (or lower) X is for X-cost cards.
    fn x_bonus(&self) -> i32 {
        0
    }
    /// After a card leaves the hand to be played, before its effects resolve.
    fn on_card_played(&self, _c: &mut Combat, _card: &CardDef) {}
    /// A card is about to apply `amount` Poison to enemies. Returns the new amount.
    fn on_apply_poison(&self, _c: &mut Combat, amount: i32) -> i32 {
        amount
    }
    /// A card was just exhausted (played, or ethereal at the end of the turn).
    fn on_exhaust(&self, _c: &mut Combat, _card: &Card) {}
    /// The discard pile was just shuffled back into the draw pile.
    fn on_shuffle(&self, _c: &mut Combat) {}
    /// Enemy `dead` just died (its statuses are still there to read).
    fn on_enemy_death(&self, _c: &mut Combat, _dead: usize) {}
}

/// The key for a relic: small, copyable and saved with the run. Everything else
/// about a relic is on its [`Relic`] struct, reached with [`RelicId::def`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum RelicId {
    PaleWick,
    KeepersLantern,
    RustedSpur,
    MourningVeil,
    AdderFang,
    MarrowBead,
    Heartwood,
    QuietBell,
    WhetstoneChip,
    CutpursesGlove,
    WidowsComb,
    StillwaterPearl,
    ObsidianCrown,
    BloodiedBanner,
    OverfullSatchel,
    ChaliceOfRot,
    // The Keeper's.
    SootLens,
    BottomlessFlask,
    WickClippings,
    BankedFlame,
    AshCrown,
    FurnaceDoor,
    // More, for everyone.
    TinCandle,
    GildedTooth,
    EmberLocket,
    GraveSalt,
    OpeningSpark,
    WayfarersWhistle,
    SmolderingWick,
    TitheChest,
    // Each ancient's own, offered only by them.
    OrrinsTaper,
    OilPurse,
    BrazierCoal,
    BurningWick,
    WardensKeyring,
    BarrowDust,
    SextonsSpade,
    BloodLedger,
    MendersAsh,
    Weatherglass,
    RainCharm,
    AshfallHourglass,
    BeaconLens,
    MerchantsLamp,
    GraveWax,
    ReapersTally,
    Hailstone,
    Fogbank,
    /// A test relic: not in any list.
    #[cfg(test)]
    ProbeLantern,
    #[cfg(test)]
    ProbeCandle,
    #[cfg(test)]
    ProbeAsh,
}

impl RelicId {
    pub const ALL: [RelicId; 48] = [
        RelicId::PaleWick,
        RelicId::KeepersLantern,
        RelicId::RustedSpur,
        RelicId::MourningVeil,
        RelicId::AdderFang,
        RelicId::MarrowBead,
        RelicId::Heartwood,
        RelicId::QuietBell,
        RelicId::WhetstoneChip,
        RelicId::CutpursesGlove,
        RelicId::WidowsComb,
        RelicId::StillwaterPearl,
        RelicId::ObsidianCrown,
        RelicId::BloodiedBanner,
        RelicId::OverfullSatchel,
        RelicId::ChaliceOfRot,
        RelicId::SootLens,
        RelicId::BottomlessFlask,
        RelicId::WickClippings,
        RelicId::BankedFlame,
        RelicId::AshCrown,
        RelicId::FurnaceDoor,
        RelicId::TinCandle,
        RelicId::GildedTooth,
        RelicId::EmberLocket,
        RelicId::GraveSalt,
        RelicId::OpeningSpark,
        RelicId::WayfarersWhistle,
        RelicId::SmolderingWick,
        RelicId::TitheChest,
        RelicId::OrrinsTaper,
        RelicId::OilPurse,
        RelicId::BrazierCoal,
        RelicId::BurningWick,
        RelicId::WardensKeyring,
        RelicId::BarrowDust,
        RelicId::SextonsSpade,
        RelicId::BloodLedger,
        RelicId::MendersAsh,
        RelicId::Weatherglass,
        RelicId::RainCharm,
        RelicId::AshfallHourglass,
        RelicId::BeaconLens,
        RelicId::MerchantsLamp,
        RelicId::GraveWax,
        RelicId::ReapersTally,
        RelicId::Hailstone,
        RelicId::Fogbank,
    ];

    /// Relics that can drop from elites or be sold (neither starter nor boss).
    pub const OFFERABLE: [RelicId; 21] = [
        RelicId::RustedSpur,
        RelicId::MourningVeil,
        RelicId::AdderFang,
        RelicId::MarrowBead,
        RelicId::Heartwood,
        RelicId::QuietBell,
        RelicId::WhetstoneChip,
        RelicId::CutpursesGlove,
        RelicId::WidowsComb,
        RelicId::StillwaterPearl,
        RelicId::SootLens,
        RelicId::BottomlessFlask,
        RelicId::WickClippings,
        RelicId::BankedFlame,
        RelicId::TinCandle,
        RelicId::GildedTooth,
        RelicId::EmberLocket,
        RelicId::GraveSalt,
        RelicId::OpeningSpark,
        RelicId::WayfarersWhistle,
        RelicId::SmolderingWick,
    ];

    /// Relics a boss offers.
    pub const BOSS: [RelicId; 7] = [
        RelicId::ObsidianCrown,
        RelicId::BloodiedBanner,
        RelicId::OverfullSatchel,
        RelicId::ChaliceOfRot,
        RelicId::AshCrown,
        RelicId::FurnaceDoor,
        RelicId::TitheChest,
    ];

    /// The relics that can drop or be sold to `character`: everyone's, and their own.
    pub fn offerable_for(character: Character) -> Vec<RelicId> {
        Self::OFFERABLE
            .into_iter()
            .filter(|r| r.character().is_none_or(|c| c == character))
            .collect()
    }

    /// The boss relics `character` can be offered.
    pub fn boss_for(character: Character) -> Vec<RelicId> {
        Self::BOSS
            .into_iter()
            .filter(|r| r.character().is_none_or(|c| c == character))
            .collect()
    }

    /// The relic itself.
    pub fn def(self) -> &'static dyn Relic {
        match self {
            RelicId::PaleWick => &pale_wick::PaleWick,
            RelicId::KeepersLantern => &keepers_lantern::KeepersLantern,
            RelicId::RustedSpur => &rusted_spur::RustedSpur,
            RelicId::MourningVeil => &mourning_veil::MourningVeil,
            RelicId::AdderFang => &adder_fang::AdderFang,
            RelicId::MarrowBead => &marrow_bead::MarrowBead,
            RelicId::Heartwood => &heartwood::Heartwood,
            RelicId::QuietBell => &quiet_bell::QuietBell,
            RelicId::WhetstoneChip => &whetstone_chip::WhetstoneChip,
            RelicId::CutpursesGlove => &cutpurses_glove::CutpursesGlove,
            RelicId::WidowsComb => &widows_comb::WidowsComb,
            RelicId::StillwaterPearl => &stillwater_pearl::StillwaterPearl,
            RelicId::ObsidianCrown => &obsidian_crown::ObsidianCrown,
            RelicId::BloodiedBanner => &bloodied_banner::BloodiedBanner,
            RelicId::OverfullSatchel => &overfull_satchel::OverfullSatchel,
            RelicId::ChaliceOfRot => &chalice_of_rot::ChaliceOfRot,
            RelicId::SootLens => &soot_lens::SootLens,
            RelicId::BottomlessFlask => &bottomless_flask::BottomlessFlask,
            RelicId::WickClippings => &wick_clippings::WickClippings,
            RelicId::BankedFlame => &banked_flame::BankedFlame,
            RelicId::AshCrown => &ash_crown::AshCrown,
            RelicId::FurnaceDoor => &furnace_door::FurnaceDoor,
            RelicId::TinCandle => &tin_candle::TinCandle,
            RelicId::GildedTooth => &gilded_tooth::GildedTooth,
            RelicId::EmberLocket => &ember_locket::EmberLocket,
            RelicId::GraveSalt => &grave_salt::GraveSalt,
            RelicId::OpeningSpark => &opening_spark::OpeningSpark,
            RelicId::WayfarersWhistle => &wayfarers_whistle::WayfarersWhistle,
            RelicId::SmolderingWick => &smoldering_wick::SmolderingWick,
            RelicId::TitheChest => &tithe_chest::TitheChest,
            RelicId::OrrinsTaper => &orrins_taper::OrrinsTaper,
            RelicId::OilPurse => &oil_purse::OilPurse,
            RelicId::BrazierCoal => &brazier_coal::BrazierCoal,
            RelicId::BurningWick => &burning_wick::BurningWick,
            RelicId::WardensKeyring => &wardens_keyring::WardensKeyring,
            RelicId::BarrowDust => &barrow_dust::BarrowDust,
            RelicId::SextonsSpade => &sextons_spade::SextonsSpade,
            RelicId::BloodLedger => &blood_ledger::BloodLedger,
            RelicId::MendersAsh => &menders_ash::MendersAsh,
            RelicId::Weatherglass => &weatherglass::Weatherglass,
            RelicId::RainCharm => &rain_charm::RainCharm,
            RelicId::AshfallHourglass => &ashfall_hourglass::AshfallHourglass,
            RelicId::BeaconLens => &beacon_lens::BeaconLens,
            RelicId::MerchantsLamp => &merchants_lamp::MerchantsLamp,
            RelicId::GraveWax => &grave_wax::GraveWax,
            RelicId::ReapersTally => &reapers_tally::ReapersTally,
            RelicId::Hailstone => &hailstone::Hailstone,
            RelicId::Fogbank => &fogbank::Fogbank,
            #[cfg(test)]
            RelicId::ProbeLantern => &probe::ProbeLantern,
            #[cfg(test)]
            RelicId::ProbeCandle => &probe::ProbeCandle,
            #[cfg(test)]
            RelicId::ProbeAsh => &probe::ProbeAsh,
        }
    }

    pub fn rarity(self) -> Rarity {
        self.def().rarity()
    }

    /// Whose relic it is; `None` if every character can have it.
    pub fn character(self) -> Option<Character> {
        self.def().character()
    }

    pub fn name(self) -> &'static str {
        self.def().name()
    }

    pub fn description(self) -> &'static str {
        self.def().description()
    }

    pub fn icon(self) -> char {
        self.def().icon()
    }
}

/// Pick a rarity from `available`, weighted by [`Rarity::elite_weight`].
/// Rarities with zero weight are never picked. `None` if nothing is eligible.
pub fn pick_rarity(available: &[Rarity], rng: &mut Rng) -> Option<Rarity> {
    let total: u32 = available.iter().map(|r| r.elite_weight()).sum();
    if total == 0 {
        return None;
    }
    let mut roll = rng.below(total);
    for &r in available {
        let w = r.elite_weight();
        if roll < w {
            return Some(r);
        }
        roll -= w;
    }
    None
}

/// A random relic for an elite to drop: never a starter or boss relic, never
/// one already owned. Rarity is weighted; rarities with nothing left to give
/// are skipped. `None` if the player owns everything eligible.
pub fn roll_elite_relic(character: Character, owned: &[RelicId], rng: &mut Rng) -> Option<RelicId> {
    let candidates: Vec<RelicId> = RelicId::offerable_for(character)
        .into_iter()
        .filter(|r| !owned.contains(r))
        .collect();
    let mut rarities: Vec<Rarity> = Vec::new();
    for r in &candidates {
        if !rarities.contains(&r.rarity()) {
            rarities.push(r.rarity());
        }
    }
    let rarity = pick_rarity(&rarities, rng)?;
    let of_rarity: Vec<RelicId> = candidates
        .into_iter()
        .filter(|r| r.rarity() == rarity)
        .collect();
    rng.pick(&of_rarity).copied()
}

/// Up to [`BOSS_RELIC_CHOICES`] distinct boss relics you don't own.
pub fn roll_boss_relics(character: Character, owned: &[RelicId], rng: &mut Rng) -> Vec<RelicId> {
    let mut pool: Vec<RelicId> = RelicId::boss_for(character)
        .into_iter()
        .filter(|r| !owned.contains(r))
        .collect();
    rng.shuffle(&mut pool);
    pool.truncate(BOSS_RELIC_CHOICES);
    pool
}

pub const BOSS_RELIC_CHOICES: usize = 3;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seed::{Seed, Stream};

    fn rng() -> Rng {
        Seed::from_bits(3).stream(Stream::Rewards)
    }

    #[test]
    fn offerable_is_neither_starter_nor_boss() {
        for r in RelicId::ALL {
            let expected = !matches!(r.rarity(), Rarity::Starter | Rarity::Boss | Rarity::Ancient);
            assert_eq!(RelicId::OFFERABLE.contains(&r), expected, "{r:?}");
        }
    }

    #[test]
    fn every_id_resolves_to_its_own_distinct_relic() {
        let mut names = std::collections::HashSet::new();
        let mut icons = std::collections::HashSet::new();
        for id in RelicId::ALL {
            assert_eq!(id.def().id(), id);
            assert!(names.insert(id.name()), "{id:?}");
            assert!(icons.insert(id.icon()), "{id:?}");
        }
    }

    #[test]
    fn the_lists_agree_with_the_rarities() {
        let boss: Vec<RelicId> = RelicId::ALL
            .into_iter()
            .filter(|r| r.rarity() == Rarity::Boss)
            .collect();
        assert_eq!(boss, RelicId::BOSS);
        let offerable: Vec<RelicId> = RelicId::ALL
            .into_iter()
            .filter(|r| !matches!(r.rarity(), Rarity::Starter | Rarity::Boss | Rarity::Ancient))
            .collect();
        assert_eq!(offerable, RelicId::OFFERABLE);
    }

    #[test]
    fn starters_and_the_keepers_relics_are_bound_to_a_character() {
        let keepers = [
            RelicId::KeepersLantern,
            RelicId::SootLens,
            RelicId::BottomlessFlask,
            RelicId::WickClippings,
            RelicId::BankedFlame,
            RelicId::AshCrown,
            RelicId::FurnaceDoor,
            RelicId::SmolderingWick,
        ];
        for id in RelicId::ALL {
            let bound = id.rarity() == Rarity::Starter || keepers.contains(&id);
            assert_eq!(id.character().is_some(), bound, "{id:?}");
        }
        assert_eq!(RelicId::PaleWick.character(), Some(Character::Haunter));
        for id in keepers {
            assert_eq!(id.character(), Some(Character::Keeper), "{id:?}");
        }
    }

    #[test]
    fn each_character_is_only_offered_their_own_relics() {
        let mut rng = rng();
        for _ in 0..300 {
            let r = roll_elite_relic(Character::Haunter, &[], &mut rng).unwrap();
            assert_ne!(r.character(), Some(Character::Keeper), "{r:?}");
            let r = roll_elite_relic(Character::Keeper, &[], &mut rng).unwrap();
            assert_eq!(
                r.character().unwrap_or(Character::Keeper),
                Character::Keeper
            );
        }
        assert_eq!(RelicId::offerable_for(Character::Haunter).len(), 16);
        assert_eq!(RelicId::offerable_for(Character::Keeper).len(), 21);
        assert_eq!(RelicId::boss_for(Character::Haunter).len(), 5);
        assert_eq!(RelicId::boss_for(Character::Keeper).len(), 7);
        // Everything the Keeper's boss list holds can really come up.
        let mut seen = std::collections::HashSet::new();
        for _ in 0..200 {
            seen.extend(roll_boss_relics(Character::Keeper, &[], &mut rng));
        }
        assert_eq!(seen.len(), 7);
    }

    #[test]
    fn rarity_weights_hold_up() {
        let all = [Rarity::Common, Rarity::Uncommon, Rarity::Rare];
        let mut rng = rng();
        let mut counts = [0u32; 3];
        for _ in 0..10_000 {
            match pick_rarity(&all, &mut rng).unwrap() {
                Rarity::Common => counts[0] += 1,
                Rarity::Uncommon => counts[1] += 1,
                Rarity::Rare => counts[2] += 1,
                other => panic!("{other:?}"),
            }
        }
        // Expected 5000 / 3300 / 1700; allow generous slack.
        assert!((4700..5300).contains(&counts[0]), "{counts:?}");
        assert!((3000..3600).contains(&counts[1]), "{counts:?}");
        assert!((1450..1950).contains(&counts[2]), "{counts:?}");
    }

    #[test]
    fn absent_rarities_are_never_picked() {
        let mut rng = rng();
        for _ in 0..500 {
            let r = pick_rarity(&[Rarity::Uncommon, Rarity::Rare], &mut rng).unwrap();
            assert_ne!(r, Rarity::Common);
        }
        assert_eq!(pick_rarity(&[], &mut rng), None);
        assert_eq!(
            pick_rarity(&[Rarity::Boss, Rarity::Starter], &mut rng),
            None
        );
    }

    #[test]
    fn elite_relic_is_never_starter_boss_or_owned() {
        let mut rng = rng();
        let owned = [RelicId::PaleWick, RelicId::Heartwood];
        for _ in 0..300 {
            let r = roll_elite_relic(Character::Haunter, &owned, &mut rng).unwrap();
            assert!(!owned.contains(&r));
            assert!(RelicId::OFFERABLE.contains(&r));
        }
    }

    #[test]
    fn elite_relic_falls_back_when_a_rarity_is_exhausted() {
        // Own every common relic: only uncommon ones can drop.
        let owned: Vec<RelicId> = RelicId::ALL
            .into_iter()
            .filter(|r| r.rarity() == Rarity::Common)
            .collect();
        let mut rng = rng();
        for _ in 0..100 {
            let r = roll_elite_relic(Character::Haunter, &owned, &mut rng).unwrap();
            assert_ne!(r.rarity(), Rarity::Common);
        }
        // Own the uncommons too: only rares are left.
        let owned: Vec<RelicId> = RelicId::ALL
            .into_iter()
            .filter(|r| matches!(r.rarity(), Rarity::Common | Rarity::Uncommon))
            .collect();
        for _ in 0..100 {
            let r = roll_elite_relic(Character::Haunter, &owned, &mut rng).unwrap();
            assert_eq!(r.rarity(), Rarity::Rare);
        }
    }

    #[test]
    fn elite_relic_none_when_everything_owned() {
        assert_eq!(
            roll_elite_relic(Character::Haunter, &RelicId::ALL, &mut rng()),
            None
        );
    }

    #[test]
    fn the_relic_set_matches_the_design() {
        let count = |r: Rarity| RelicId::ALL.iter().filter(|x| x.rarity() == r).count();
        assert_eq!(
            [
                count(Rarity::Starter),
                count(Rarity::Common),
                count(Rarity::Uncommon),
                count(Rarity::Rare),
                count(Rarity::Boss),
                count(Rarity::Ancient)
            ],
            [2, 9, 8, 4, 7, 18]
        );
        for r in RelicId::BOSS {
            assert_eq!(r.rarity(), Rarity::Boss);
        }
        assert_eq!(RelicId::BOSS.len(), count(Rarity::Boss));
    }

    #[test]
    fn boss_relics_are_distinct_unowned_and_never_run_out_of_order() {
        let mut rng = rng();
        for _ in 0..100 {
            let v = roll_boss_relics(Character::Haunter, &[], &mut rng);
            assert_eq!(v.len(), BOSS_RELIC_CHOICES);
            for (i, r) in v.iter().enumerate() {
                assert!(RelicId::BOSS.contains(r));
                assert!(!v[i + 1..].contains(r));
            }
        }
        let owned = [
            RelicId::ObsidianCrown,
            RelicId::ChaliceOfRot,
            RelicId::TitheChest,
        ];
        let v = roll_boss_relics(Character::Haunter, &owned, &mut rng);
        assert_eq!(v.len(), 2, "only two left");
        assert!(v.iter().all(|r| !owned.contains(r)));
        assert!(roll_boss_relics(Character::Haunter, &RelicId::BOSS, &mut rng).is_empty());
    }

    #[test]
    fn every_relic_has_text() {
        for r in RelicId::ALL {
            assert!(!r.name().is_empty() && !r.description().is_empty());
        }
    }
}
