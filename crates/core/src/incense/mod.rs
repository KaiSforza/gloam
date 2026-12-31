//! Incense: one-use items carried from fight to fight.
//!
//! You hold up to [`SLOTS`] of them. In a fight, on your turn, an incense is **burned**
//! (it works on everything it reaches: you, all enemies, your side, everyone) or
//! **thrown** (it is aimed at one enemy, or at your ally Mush). Either way it is gone for
//! the rest of the run. It can also be **discarded**, unused, at any time but the enemies'
//! turn: on the map, in a shop, over a reward screen.
//!
//! Every incense is a unit struct in its own file that implements [`Incense`]: its name,
//! text, price and what it does all live together. [`IncenseId`] is the small,
//! serializable key a run carries; [`IncenseId::def`] resolves it to the struct.
//!
//! To add an incense: write its file, add an [`IncenseId`] variant, and list it in
//! [`IncenseId::ALL`] and [`IncenseId::def`]. Put the numbers it uses with the others below.

use crate::character::Character;
use crate::combat::Combat;
use crate::run::Run;
use crate::seed::Rng;

mod bloody;
mod fervor;
mod grace;
mod hex;
mod kindred;
mod life;
mod mantle;
mod needle;
mod seedling;
mod sigil;
mod stone;
mod talon;
mod venom;
mod wildfire;

/// How many incense you can carry.
pub const SLOTS: usize = 3;

/// The numbers the incense use: the text in each file and the effect read the same ones.
pub const STONE_BLOCK: i32 = 14;
pub const FERVOR_STRENGTH: i32 = 3;
pub const LIFE_HEAL_PERCENT: i32 = 20;
pub const BLOODY_DAMAGE: i32 = 10;
pub const KINDRED_HEAL: i32 = 8;
pub const WILDFIRE_ENEMY_DAMAGE: i32 = 14;
pub const WILDFIRE_OWN_DAMAGE: i32 = 7;
pub const GRACE_DEXTERITY: i32 = 3;
pub const NEEDLE_DAMAGE: i32 = 20;
pub const VENOM_POISON: i32 = 10;
pub const HEX_STACKS: i32 = 3;
pub const SEEDLING_GROWTH: i32 = 8;

/// Who an incense reaches when it is used.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reach {
    /// You.
    Yourself,
    /// Every living enemy.
    AllEnemies,
    /// Your side: you, and Mush if he is out.
    AllAllies,
    /// Everyone: you, Mush and every enemy.
    AllUnits,
    /// One enemy, chosen when it is thrown.
    Enemy,
    /// One ally: Mush. He has to be out.
    Ally,
}

impl Reach {
    /// Aimed at one thing, so it is thrown. The others are burned.
    pub fn is_thrown(self) -> bool {
        matches!(self, Reach::Enemy | Reach::Ally)
    }
}

/// Everything an incense is. Describe it with the required methods and make it do
/// something in [`Incense::take_effect`].
pub trait Incense: Send + Sync {
    fn id(&self) -> IncenseId;
    fn name(&self) -> &'static str;
    /// Starts with "Burn:" or "Throw:", whichever its [`Incense::reach`] says.
    fn description(&self) -> &'static str;
    fn reach(&self) -> Reach;
    /// Whose it is. `None` means every character can have it.
    fn character(&self) -> Option<Character> {
        None
    }
    /// How likely it is among the incense a reward or a shop picks from.
    fn weight(&self) -> u32;
    /// What a shop asks for it, give or take.
    fn price(&self) -> i32;

    /// Whether it can be burned on the map, in a shop, at a rest site, an event or over the
    /// rewards, not just in a fight. Only an incense that reaches no one but you, and does
    /// something to the run itself, can be.
    fn usable_out_of_combat(&self) -> bool {
        false
    }
    /// Out of combat only: whether using it now would do anything (so a heal is not wasted
    /// at full HP).
    fn helps_out_of_combat(&self, _run: &Run) -> bool {
        false
    }
    /// Out of combat only: what it does to the run. The same as in a fight, on the run's HP.
    fn take_effect_in_run(&self, _run: &mut Run) {}

    /// What it does, once the fight has checked that it can be used. `enemy` is the target
    /// of a throw at an enemy and is `None` for everything else.
    fn take_effect(&self, c: &mut Combat, enemy: Option<usize>);
}

/// The key for an incense: small, copyable and saved with the run. Everything else about
/// it is on its [`Incense`] struct, reached with [`IncenseId::def`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum IncenseId {
    Stone,
    Fervor,
    Life,
    Bloody,
    Talon,
    Mantle,
    Sigil,
    Grace,
    Kindred,
    Wildfire,
    Needle,
    Venom,
    Hex,
    Seedling,
}

impl IncenseId {
    pub const ALL: [IncenseId; 14] = [
        IncenseId::Stone,
        IncenseId::Fervor,
        IncenseId::Life,
        IncenseId::Bloody,
        IncenseId::Talon,
        IncenseId::Mantle,
        IncenseId::Sigil,
        IncenseId::Grace,
        IncenseId::Kindred,
        IncenseId::Wildfire,
        IncenseId::Needle,
        IncenseId::Venom,
        IncenseId::Hex,
        IncenseId::Seedling,
    ];

    /// The incense itself.
    pub fn def(self) -> &'static dyn Incense {
        match self {
            IncenseId::Stone => &stone::Stone,
            IncenseId::Fervor => &fervor::Fervor,
            IncenseId::Life => &life::Life,
            IncenseId::Bloody => &bloody::Bloody,
            IncenseId::Talon => &talon::Talon,
            IncenseId::Mantle => &mantle::Mantle,
            IncenseId::Sigil => &sigil::Sigil,
            IncenseId::Grace => &grace::Grace,
            IncenseId::Kindred => &kindred::Kindred,
            IncenseId::Wildfire => &wildfire::Wildfire,
            IncenseId::Needle => &needle::Needle,
            IncenseId::Venom => &venom::Venom,
            IncenseId::Hex => &hex::Hex,
            IncenseId::Seedling => &seedling::Seedling,
        }
    }

    pub fn name(self) -> &'static str {
        self.def().name()
    }

    pub fn description(self) -> &'static str {
        self.def().description()
    }

    pub fn reach(self) -> Reach {
        self.def().reach()
    }

    pub fn character(self) -> Option<Character> {
        self.def().character()
    }

    pub fn price(self) -> i32 {
        self.def().price()
    }

    /// Can be burned outside a fight (see [`Incense::usable_out_of_combat`]).
    pub fn usable_out_of_combat(self) -> bool {
        self.def().usable_out_of_combat()
    }

    /// "Burn" or "Throw": what you do with it.
    pub fn verb(self) -> &'static str {
        if self.reach().is_thrown() {
            "Throw"
        } else {
            "Burn"
        }
    }

    /// What `character` can be offered: everyone's, and their own.
    pub fn offerable_for(character: Character) -> Vec<IncenseId> {
        Self::ALL
            .into_iter()
            .filter(|i| i.character().is_none_or(|c| c == character))
            .collect()
    }

    /// One of what `character` can be offered, by weight.
    pub fn roll(character: Character, rng: &mut Rng) -> IncenseId {
        let options = Self::offerable_for(character);
        let total: u32 = options.iter().map(|i| i.def().weight()).sum();
        let mut roll = rng.below(total);
        for id in &options {
            let w = id.def().weight();
            if roll < w {
                return *id;
            }
            roll -= w;
        }
        options[0]
    }
}

#[cfg(test)]
mod tests;
