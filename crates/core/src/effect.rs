//! What things do in a fight, written once and read by many.
//!
//! A card ([`crate::card::CardSpec::script`]) or an enemy move ([`crate::enemy::EnemySpec::script`])
//! writes a [`Script`]: a list of [`Effect`]s. The fight runs the list, the rules text and
//! the intents read it, and one-off effects are a [`Custom`] in the file of the thing that
//! uses them.

use crate::card::CardId;
use crate::combat::Combat;
use crate::event::Combatant;
use crate::status::Status;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effect {
    /// A card's own code; see [`Custom`].
    Custom(&'static Custom, i32),
    MushAttack {
        amount: i32,
        hp_multiplier: i32,
        hits: u32,
    },
    GrowMush(i32),
    HealMush(i32),
    HealMushFully,
    RemoveMush,
    /// Attack damage, `hits` times on each target.
    Damage {
        amount: i32,
        hits: u32,
    },
    /// Attack damage equal to `multiplier` times the target's stacks of
    /// `status` (e.g. twice its Poison). Affected by Strength, Weak and
    /// Vulnerable like any attack.
    DamageFromStatus {
        status: Status,
        multiplier: i32,
        /// Flat damage added on top (even with none of the status).
        base: i32,
    },
    Block(i32),
    /// Apply a status to the target(s): for an enemy's move, to you.
    Apply {
        status: Status,
        amount: i32,
    },
    /// Double the target's stacks of a status (nothing if it has none).
    DoubleStatus {
        status: Status,
    },
    /// Apply a status to whoever is acting (you for a card, the enemy for a move).
    /// Power statuses make a card a Power.
    ApplySelf {
        status: Status,
        amount: i32,
    },
    /// Apply a status to every other living enemy (an enemy's move only).
    ApplyAllies {
        status: Status,
        amount: i32,
    },
    /// Shuffle `count` copies of a card into the player's discard pile (an enemy's move).
    AddToDiscard {
        card: CardId,
        count: u32,
    },
    Draw(u32),
    Energy(i32),
    /// Gain this much Energy at the start of your next turn.
    EnergyNext(i32),
    /// A random card in your hand that costs something costs this much less this turn.
    CutCostRandom {
        amount: i32,
    },
    /// Every card in your hand costs this much less this turn.
    CutCostHand {
        amount: i32,
    },
    /// The next card you play this turn costs this much less.
    CutNextCard {
        amount: i32,
    },
    /// Create `count` copies of a card in hand (in the discard pile if the
    /// hand is full).
    AddToHand {
        card: CardId,
        count: u32,
    },
    /// The player chooses this many cards from hand to discard.
    /// Must be the last effect on a card.
    Discard(u32),
    /// Discard this many cards from hand at random.
    DiscardRandom(u32),
    /// Damage to you that Block soaks up like any other (Burn).
    TakeDamage(i32),
    /// Lose HP outright: Block doesn't help.
    LoseHp(i32),
    /// Draw this many fewer cards at the start of your next turn.
    DrawLess(u32),
    /// Gain this many stacks of Pin: at the end of each turn, keep up to that many cards.
    Pin(i32),
    /// Gain `energy` Energy now and owe `debt` gold (Debt stacks) when the fight is won.
    Borrow {
        energy: i32,
        debt: i32,
    },
    /// Owe this much gold (gain that many Debt) when the fight is won.
    Owe(i32),
}

/// What an intent shows for a [`Custom`] effect, besides what its other effects show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CustomIntent {
    Nothing,
    /// The enemy will take one of your cards.
    Steal,
    /// The enemy will bring in another enemy.
    Summon,
}

/// One card's (or enemy's) own code for an effect the shared [`Effect`]s do not cover. It
/// lives in the file of whatever uses it, next to its numbers: what it does, how its rules
/// text reads, and what previews need to know about it. `arg` is that file's number for it.
pub struct Custom {
    /// Tells customs apart (for comparing and for debugging).
    pub name: &'static str,
    pub text: fn(arg: i32) -> String,
    /// The card does nothing without Mush (it is greyed out when he is gone).
    pub needs_mush: bool,
    /// The card needs a chosen or implied enemy.
    pub needs_enemies: bool,
    /// What an intent shows when an enemy's move has this effect.
    pub intent: CustomIntent,
    /// Do it. `source` is who acts and `targets` the enemies a card aimed at (none for a move).
    pub run: fn(combat: &mut Combat, source: Combatant, targets: &[usize], arg: i32),
}

impl PartialEq for Custom {
    fn eq(&self, other: &Custom) -> bool {
        self.name == other.name
    }
}

impl Eq for Custom {}

impl std::fmt::Debug for Custom {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Custom({})", self.name)
    }
}

/// What a card or an enemy move does, written once by [`crate::card::CardSpec::script`] or
/// [`crate::enemy::EnemySpec::script`]. The same list is read for the rules text, the
/// previews and the fight itself.
#[derive(Default)]
pub struct Script {
    effects: Vec<Effect>,
}

impl Script {
    pub fn is_empty(&self) -> bool {
        self.effects.is_empty()
    }
    pub fn into_effects(self) -> Vec<Effect> {
        self.effects
    }
    pub fn effect(&mut self, effect: Effect) -> &mut Self {
        self.effects.push(effect);
        self
    }
    pub fn custom(&mut self, custom: &'static Custom, arg: i32) -> &mut Self {
        self.effect(Effect::Custom(custom, arg))
    }
    pub fn damage(&mut self, amount: i32, hits: u32) -> &mut Self {
        self.effect(Effect::Damage { amount, hits })
    }
    pub fn damage_from_status(&mut self, status: Status, multiplier: i32, base: i32) -> &mut Self {
        self.effect(Effect::DamageFromStatus {
            status,
            multiplier,
            base,
        })
    }
    pub fn block(&mut self, amount: i32) -> &mut Self {
        self.effect(Effect::Block(amount))
    }
    /// Apply a status to the target(s): for an enemy's move, to you.
    pub fn apply(&mut self, status: Status, amount: i32) -> &mut Self {
        self.effect(Effect::Apply { status, amount })
    }
    pub fn double_status(&mut self, status: Status) -> &mut Self {
        self.effect(Effect::DoubleStatus { status })
    }
    /// Apply a status to whoever acts. Power statuses make a card a Power.
    pub fn apply_self(&mut self, status: Status, amount: i32) -> &mut Self {
        self.effect(Effect::ApplySelf { status, amount })
    }
    /// Apply a status to every other living enemy (an enemy's move).
    pub fn apply_allies(&mut self, status: Status, amount: i32) -> &mut Self {
        self.effect(Effect::ApplyAllies { status, amount })
    }
    /// Shuffle copies of a card into your discard pile (an enemy's move).
    pub fn add_to_discard(&mut self, card: CardId, count: u32) -> &mut Self {
        self.effect(Effect::AddToDiscard { card, count })
    }
    pub fn draw(&mut self, n: u32) -> &mut Self {
        self.effect(Effect::Draw(n))
    }
    pub fn energy(&mut self, n: i32) -> &mut Self {
        self.effect(Effect::Energy(n))
    }
    /// Gain this much Energy at the start of your next turn.
    pub fn energy_next(&mut self, n: i32) -> &mut Self {
        self.effect(Effect::EnergyNext(n))
    }
    /// Gain Energy now and owe gold when the fight is won.
    pub fn borrow(&mut self, energy: i32, debt: i32) -> &mut Self {
        self.effect(Effect::Borrow { energy, debt })
    }
    /// Owe this much gold when the fight is won.
    pub fn owe(&mut self, n: i32) -> &mut Self {
        self.effect(Effect::Owe(n))
    }
    /// A random card in your hand that costs something costs this much less this turn.
    pub fn cut_cost_random(&mut self, amount: i32) -> &mut Self {
        self.effect(Effect::CutCostRandom { amount })
    }
    /// Every card in your hand costs this much less this turn.
    pub fn cut_cost_hand(&mut self, amount: i32) -> &mut Self {
        self.effect(Effect::CutCostHand { amount })
    }
    /// The next card you play this turn costs this much less.
    pub fn cut_next_card(&mut self, amount: i32) -> &mut Self {
        self.effect(Effect::CutNextCard { amount })
    }
    pub fn add_to_hand(&mut self, card: CardId, count: u32) -> &mut Self {
        self.effect(Effect::AddToHand { card, count })
    }
    /// You choose this many cards to discard. Must be the card's last effect.
    pub fn discard(&mut self, n: u32) -> &mut Self {
        self.effect(Effect::Discard(n))
    }
    pub fn discard_random(&mut self, n: u32) -> &mut Self {
        self.effect(Effect::DiscardRandom(n))
    }
    /// Damage to you that Block soaks up like any other.
    pub fn take_damage(&mut self, n: i32) -> &mut Self {
        self.effect(Effect::TakeDamage(n))
    }
    /// Lose HP outright: Block doesn't help.
    pub fn lose_hp(&mut self, n: i32) -> &mut Self {
        self.effect(Effect::LoseHp(n))
    }
    /// Draw this many fewer cards at the start of your next turn.
    pub fn draw_less(&mut self, n: u32) -> &mut Self {
        self.effect(Effect::DrawLess(n))
    }
    /// Gain this many stacks of Pin.
    pub fn pin(&mut self, n: i32) -> &mut Self {
        self.effect(Effect::Pin(n))
    }
    pub fn mush_attack(&mut self, amount: i32, hp_multiplier: i32, hits: u32) -> &mut Self {
        self.effect(Effect::MushAttack {
            amount,
            hp_multiplier,
            hits,
        })
    }
    pub fn grow_mush(&mut self, n: i32) -> &mut Self {
        self.effect(Effect::GrowMush(n))
    }
    pub fn heal_mush(&mut self, n: i32) -> &mut Self {
        self.effect(Effect::HealMush(n))
    }
    pub fn heal_mush_fully(&mut self) -> &mut Self {
        self.effect(Effect::HealMushFully)
    }
    pub fn remove_mush(&mut self) -> &mut Self {
        self.effect(Effect::RemoveMush)
    }
}

impl Effect {
    /// Whether resolving it asks the player to choose something.
    pub fn needs_choice(&self) -> bool {
        matches!(self, Effect::Discard(_))
    }
}
