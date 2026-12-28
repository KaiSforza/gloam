//! Relics: permanent passive items carried for the rest of a run.
//!
//! Every relic is a unit struct in its own file that implements [`Relic`]: its name,
//! text, rarity, icon and what it does all live together. [`RelicId`] is the small,
//! serializable key a run carries; [`RelicId::def`] resolves it to the struct.
//!
//! To add a relic: write its file, add a [`RelicId`] variant, and list it in
//! [`RelicId::ALL`] and [`RelicId::def`]. List ordinary drops in
//! [`RelicId::OFFERABLE`] and Ancient relics in their giver's pool.

use crate::card::{Card, CardDef};
use crate::character::Character;
use crate::combat::Combat;
use crate::effect::Script;
mod amber_gills;
mod anvil_tooth;
mod ash_ledger;
mod banked_ember;
mod beacon_lantern;
mod cap_hook;
mod chime_of_chance;
mod cinder_urn;
mod clay_planter;
mod cork_waterer;
mod crucible;
mod dark_cave;
mod dew_vial;
mod dust_mote;
mod hearth_tongs;
mod hollow_acorn;
mod lucky_folio;
mod masons_chisel;
mod mortuary_bell;
mod pewter_rod;
mod prospectors_lens;
mod rain_catcher;
mod root_spindle;
mod sagging_plate;
mod smiths_anvil;
mod spore_sieve;
mod tally_stick;
mod thrifty_scribe;
mod tin_terrarium;
mod waxen_wick;
mod wide_loom;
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
pub mod bone_chime;
pub mod bottomless_flask;
pub mod brazier_coal;
pub mod burning_wick;
pub mod chalice_of_rot;
pub mod cutpurses_glove;
pub mod ember_locket;
pub mod fogbank;
pub mod furnace_door;
pub mod gilded_tooth;
pub mod grave_robbers_hook;
pub mod grave_salt;
pub mod grave_wax;
pub mod hagglers_lamp;
pub mod hailstone;
pub mod heartwood;
pub mod heirloom_locket;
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
pub mod pedlars_coin;
pub mod pressed_posy;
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
    /// Only ever offered by an ancient, as a gift or a bargain.
    Ancient,
}

impl Rarity {
    /// Relative chance of this rarity when an elite drops a relic.
    /// Starter and ancient relics never drop from elites.
    pub fn elite_weight(self) -> u32 {
        match self {
            Rarity::Common => 50,
            Rarity::Uncommon => 33,
            Rarity::Rare => 17,
            Rarity::Starter | Rarity::Ancient => 0,
        }
    }
}

/// A price built into a relic instead of charged separately by an ancient.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Drawback {
    MaxHp(i32),
    /// Enforced by the relic's combat or resting hooks.
    Ongoing,
}

/// When something happens in a fight that a relic can answer with a [`Script`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trigger {
    /// Once, as the combat is set up, before the first turn.
    CombatStart,
    /// Each of your turns (this is the `n`th), after Block and Energy are reset and Poison
    /// has ticked.
    TurnStart(u32),
    /// When you end your turn.
    TurnEnd,
    /// A card was just exhausted.
    Exhaust,
    /// The discard pile was just shuffled back into the draw pile.
    Shuffle,
    /// An enemy just died.
    EnemyDeath,
    /// Mush just appeared.
    MushPlanted,
    /// An enemy just killed Mush.
    MushKilled,
}

/// Run what a relic's script does for `when`, if it does anything.
fn fire(relic: &(impl Relic + ?Sized), c: &mut Combat, when: Trigger) {
    let mut script = Script::default();
    relic.script(when, &mut script);
    c.run_relic_script(relic.id(), script);
}

/// Everything a relic is. Describe it with the required methods. Make it do something by
/// writing a [`Relic::script`] for the moments it answers, or by overriding the hooks it
/// needs (they all default to nothing, or to running the script).
///
/// Hooks that take a [`Combat`] run for every relic the player holds, in the
/// order they were picked up. A hook that fires visibly should call
/// `c.relic_triggered(self.id())` so the UI can make the relic glow; a script does that
/// for you.
pub trait Relic: Send + Sync {
    fn id(&self) -> RelicId;
    fn name(&self) -> &'static str;
    fn description(&self) -> &'static str;
    fn rarity(&self) -> Rarity;
    fn drawback(&self) -> Option<Drawback> {
        None
    }
    /// The price in the description's own words: the last sentence or two of
    /// [`Relic::description`], which a front end shows in red.
    fn drawback_text(&self) -> Option<&'static str> {
        None
    }
    /// Whose relic it is. `None` means every character can have it.
    fn character(&self) -> Option<Character>;
    /// A Nerd Font glyph, distinct from every other relic's.
    fn icon(&self) -> char;

    // ---- run hooks --------------------------------------------------------

    /// The moment the relic is picked up.
    fn on_pickup(&self, _run: &mut Run) {}
    /// After a fight is won (the run's HP has already been set from the fight).
    fn on_combat_won(&self, _run: &mut Run) {}
    /// After an elite fight is won, once its rewards are rolled (Grave-robber's Hook).
    fn on_elite_won(&self, _run: &mut Run) {}
    /// The gold it hands you outright, once, when you pick it up. A shop won't sell it for
    /// more than it gives back.
    fn gold_return(&self) -> i32 {
        0
    }
    /// Whether resting to heal at a rest site is forbidden.
    fn blocks_rest_heal(&self) -> bool {
        false
    }

    // ---- combat hooks -----------------------------------------------------

    /// What the relic does when `when` happens, in the same words as a card's script. It
    /// is you who acts, so `apply` lands on every living enemy and `apply_self` and
    /// `block` on you. The relic glows when the script does anything. Anything with a
    /// condition (only for Attacks, only if poisoned) is a hook below instead.
    fn script(&self, _when: Trigger, _s: &mut Script) {}

    /// Once, as the combat is set up, before the first turn.
    fn on_combat_start(&self, c: &mut Combat) {
        fire(self, c, Trigger::CombatStart);
    }
    /// Each of your turns, after Block and Energy are reset and Poison has ticked.
    fn on_turn_start(&self, c: &mut Combat) {
        let turn = c.turn;
        fire(self, c, Trigger::TurnStart(turn));
    }
    /// When you end your turn, before the hand is discarded and the enemies act.
    fn on_turn_end(&self, c: &mut Combat) {
        fire(self, c, Trigger::TurnEnd);
    }
    /// Extra Energy at the start of each turn.
    fn energy_bonus(&self) -> i32 {
        0
    }
    /// How many more cards (or fewer, if negative) to draw at the start of a turn.
    fn bonus_draw(&self, _c: &mut Combat) -> i32 {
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
    /// The first gray card you play each fight, after it leaves the hand (Pressed Posy).
    /// The relic is asked once per fight: it runs only for that first card.
    fn on_first_gray_card_played(&self, _c: &mut Combat) {}
    /// A card was just exhausted (played, or ethereal at the end of the turn).
    fn on_exhaust(&self, c: &mut Combat, _card: &Card) {
        fire(self, c, Trigger::Exhaust);
    }
    /// The discard pile was just shuffled back into the draw pile.
    fn on_shuffle(&self, c: &mut Combat) {
        fire(self, c, Trigger::Shuffle);
    }
    /// Enemy `dead` just died (its statuses are still there to read).
    fn on_enemy_death(&self, c: &mut Combat, _dead: usize) {
        fire(self, c, Trigger::EnemyDeath);
    }

    fn on_mush_planted(&self, c: &mut Combat) {
        fire(self, c, Trigger::MushPlanted);
    }
    fn on_mush_killed(&self, c: &mut Combat) {
        fire(self, c, Trigger::MushKilled);
    }
    fn on_mush_overheal(&self, _c: &mut Combat, _excess: i32) {}
    fn on_mush_blocked_hit(&self, _c: &mut Combat, _enemy: usize) {}
    fn on_apply_spore(&self, _c: &mut Combat, amount: i32) -> i32 {
        amount
    }
    fn mush_replant_hp(&self, hp: i32) -> i32 {
        hp
    }

    /// Percentage points added to the chance that a card on offer is already upgraded
    /// (Anvil Tooth).
    fn upgraded_card_chance_bonus(&self) -> u32 {
        0
    }
    /// How many times likelier rare cards are when cards are offered (Prospector's Lens).
    fn rare_card_boost(&self) -> u32 {
        1
    }
    /// What this starter relic becomes when a Crucible is taken.
    fn awakened(&self) -> Option<RelicId> {
        None
    }
    /// Gold you may take instead of a card from a card reward (Thrifty Scribe).
    fn gold_for_skipped_card_reward(&self) -> i32 {
        0
    }
    /// A second card reward follows every this many fights, if more than 0 (Wide Loom).
    fn extra_card_reward_every(&self) -> u32 {
        0
    }
    /// After you choose to rest at a rest site (Hearth Tongs).
    fn on_rest(&self, _run: &mut Run) {}

    /// How much less each hit that gets past your Block deals (Pewter Rod).
    fn hit_reduction(&self) -> i32 {
        0
    }
    /// The most HP you can lose in one enemy turn, all enemies together (Sagging Plate).
    fn enemy_turn_hp_cap(&self) -> Option<i32> {
        None
    }
    /// Whether a card you draw is exhausted on the spot (Mortuary Bell).
    fn exhausts_drawn(&self, _card: &CardDef) -> bool {
        false
    }
    /// Whether the first card that would be exhausted goes to the discard pile instead
    /// (Banked Ember).
    fn saves_first_exhaust(&self) -> bool {
        false
    }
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
    TinTerrarium,
    DewVial,
    CorkWaterer,
    CapHook,
    RootSpindle,
    SporeSieve,
    ClayPlanter,
    RainCatcher,
    AmberGills,
    HollowAcorn,
    // Gray cards, from the ancients.
    PedlarsCoin,
    HagglersLamp,
    GraveRobbersHook,
    BoneChime,
    PressedPosy,
    HeirloomLocket,
    // More, for everyone: damage, exhaust and random cards.
    PewterRod,
    SaggingPlate,
    CinderUrn,
    AshLedger,
    MortuaryBell,
    BankedEmber,
    TallyStick,
    LuckyFolio,
    ChimeOfChance,
    DustMote,
    // Rewards and upgrades.
    AnvilTooth,
    ProspectorsLens,
    MasonsChisel,
    SmithsAnvil,
    HearthTongs,
    ThriftyScribe,
    WideLoom,
    // The Crucible, and the starters it awakens (they are never offered).
    Crucible,
    WaxenWick,
    BeaconLantern,
    DarkCave,
    /// A test relic: not in any list.
    #[cfg(test)]
    ProbeLantern,
    #[cfg(test)]
    ProbeCandle,
    #[cfg(test)]
    ProbeAsh,
}

impl RelicId {
    pub const ALL: [RelicId; 85] = [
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
        RelicId::TinTerrarium,
        RelicId::DewVial,
        RelicId::CorkWaterer,
        RelicId::CapHook,
        RelicId::RootSpindle,
        RelicId::SporeSieve,
        RelicId::ClayPlanter,
        RelicId::RainCatcher,
        RelicId::AmberGills,
        RelicId::HollowAcorn,
        RelicId::PedlarsCoin,
        RelicId::HagglersLamp,
        RelicId::GraveRobbersHook,
        RelicId::BoneChime,
        RelicId::PressedPosy,
        RelicId::HeirloomLocket,
        RelicId::PewterRod,
        RelicId::SaggingPlate,
        RelicId::CinderUrn,
        RelicId::AshLedger,
        RelicId::MortuaryBell,
        RelicId::BankedEmber,
        RelicId::TallyStick,
        RelicId::LuckyFolio,
        RelicId::ChimeOfChance,
        RelicId::DustMote,
        RelicId::AnvilTooth,
        RelicId::ProspectorsLens,
        RelicId::MasonsChisel,
        RelicId::SmithsAnvil,
        RelicId::HearthTongs,
        RelicId::ThriftyScribe,
        RelicId::WideLoom,
        RelicId::Crucible,
        RelicId::WaxenWick,
        RelicId::BeaconLantern,
        RelicId::DarkCave,
    ];

    /// Relics that can drop from elites or be sold (neither starter nor ancient).
    pub const OFFERABLE: [RelicId; 47] = [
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
        RelicId::DewVial,
        RelicId::CorkWaterer,
        RelicId::CapHook,
        RelicId::RootSpindle,
        RelicId::SporeSieve,
        RelicId::ClayPlanter,
        RelicId::RainCatcher,
        RelicId::AmberGills,
        RelicId::HollowAcorn,
        RelicId::PewterRod,
        RelicId::SaggingPlate,
        RelicId::CinderUrn,
        RelicId::AshLedger,
        RelicId::MortuaryBell,
        RelicId::BankedEmber,
        RelicId::TallyStick,
        RelicId::LuckyFolio,
        RelicId::ChimeOfChance,
        RelicId::DustMote,
        RelicId::AnvilTooth,
        RelicId::ProspectorsLens,
        RelicId::MasonsChisel,
        RelicId::SmithsAnvil,
        RelicId::HearthTongs,
        RelicId::ThriftyScribe,
        RelicId::WideLoom,
    ];

    /// The relics that can drop or be sold to `character`: everyone's, and their own.
    pub fn offerable_for(character: Character) -> Vec<RelicId> {
        Self::OFFERABLE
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
            RelicId::TinTerrarium => &tin_terrarium::TinTerrarium,
            RelicId::DewVial => &dew_vial::DewVial,
            RelicId::CorkWaterer => &cork_waterer::CorkWaterer,
            RelicId::CapHook => &cap_hook::CapHook,
            RelicId::RootSpindle => &root_spindle::RootSpindle,
            RelicId::SporeSieve => &spore_sieve::SporeSieve,
            RelicId::ClayPlanter => &clay_planter::ClayPlanter,
            RelicId::RainCatcher => &rain_catcher::RainCatcher,
            RelicId::AmberGills => &amber_gills::AmberGills,
            RelicId::HollowAcorn => &hollow_acorn::HollowAcorn,
            RelicId::PedlarsCoin => &pedlars_coin::PedlarsCoin,
            RelicId::HagglersLamp => &hagglers_lamp::HagglersLamp,
            RelicId::GraveRobbersHook => &grave_robbers_hook::GraveRobbersHook,
            RelicId::BoneChime => &bone_chime::BoneChime,
            RelicId::PressedPosy => &pressed_posy::PressedPosy,
            RelicId::HeirloomLocket => &heirloom_locket::HeirloomLocket,
            RelicId::PewterRod => &pewter_rod::PewterRod,
            RelicId::SaggingPlate => &sagging_plate::SaggingPlate,
            RelicId::CinderUrn => &cinder_urn::CinderUrn,
            RelicId::AshLedger => &ash_ledger::AshLedger,
            RelicId::MortuaryBell => &mortuary_bell::MortuaryBell,
            RelicId::BankedEmber => &banked_ember::BankedEmber,
            RelicId::TallyStick => &tally_stick::TallyStick,
            RelicId::LuckyFolio => &lucky_folio::LuckyFolio,
            RelicId::ChimeOfChance => &chime_of_chance::ChimeOfChance,
            RelicId::DustMote => &dust_mote::DustMote,
            RelicId::AnvilTooth => &anvil_tooth::AnvilTooth,
            RelicId::ProspectorsLens => &prospectors_lens::ProspectorsLens,
            RelicId::MasonsChisel => &masons_chisel::MasonsChisel,
            RelicId::SmithsAnvil => &smiths_anvil::SmithsAnvil,
            RelicId::HearthTongs => &hearth_tongs::HearthTongs,
            RelicId::ThriftyScribe => &thrifty_scribe::ThriftyScribe,
            RelicId::WideLoom => &wide_loom::WideLoom,
            RelicId::Crucible => &crucible::Crucible,
            RelicId::WaxenWick => &waxen_wick::WaxenWick,
            RelicId::BeaconLantern => &beacon_lantern::BeaconLantern,
            RelicId::DarkCave => &dark_cave::DarkCave,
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

    /// Whether Quick Play may offer it. Quick Play has no gold and no gray cards, so the
    /// relics that give gold or gray cards, or make them cheaper, are left out.
    pub fn offered_in_quick_play(self) -> bool {
        !matches!(
            self,
            RelicId::PedlarsCoin
                | RelicId::HagglersLamp
                | RelicId::GraveRobbersHook
                | RelicId::BoneChime
                | RelicId::PressedPosy
                | RelicId::HeirloomLocket
                | RelicId::OilPurse
                | RelicId::MerchantsLamp
                | RelicId::TitheChest
        )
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

    /// The description in two parts: what it does, and the price it carries, if any (the
    /// last sentences of the description).
    pub fn split_description(self) -> (&'static str, Option<&'static str>) {
        let all = self.def().description();
        match self.def().drawback_text() {
            Some(tail) => (all.strip_suffix(tail).unwrap_or(all).trim_end(), Some(tail)),
            None => (all, None),
        }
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

/// A random relic for an elite to drop: never a starter or ancient relic, never
/// one already owned. Rarity is weighted; rarities with nothing left to give
/// are skipped. `None` if the player owns everything eligible.
pub fn roll_elite_relic(character: Character, owned: &[RelicId], rng: &mut Rng) -> Option<RelicId> {
    roll_relic_where(character, owned, rng, |_| true)
}

/// [`roll_elite_relic`], from only the relics `allowed` says yes to.
pub fn roll_relic_where(
    character: Character,
    owned: &[RelicId],
    rng: &mut Rng,
    allowed: impl Fn(RelicId) -> bool,
) -> Option<RelicId> {
    let candidates: Vec<RelicId> = RelicId::offerable_for(character)
        .into_iter()
        .filter(|r| !owned.contains(r) && allowed(*r))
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

/// A random common or uncommon relic for a treasure chest: never one you already own.
/// Rarity is weighted like an elite's drop. `None` if you own every one.
pub fn roll_treasure_relic(
    character: Character,
    owned: &[RelicId],
    rng: &mut Rng,
) -> Option<RelicId> {
    let candidates: Vec<RelicId> = RelicId::offerable_for(character)
        .into_iter()
        .filter(|r| !owned.contains(r) && matches!(r.rarity(), Rarity::Common | Rarity::Uncommon))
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

#[cfg(test)]
mod tests;
