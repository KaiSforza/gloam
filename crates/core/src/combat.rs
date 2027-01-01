//! The combat state machine.
//!
//! Drive it with [`Combat::apply`]; each call returns the [`Event`]s that
//! happened. All randomness comes from the two RNG streams it owns.

use crate::card::{Card, CardDef, CardId, CardKind, CardRef, CardTarget, Effect};
use crate::card::{censer, second_breath};
use crate::character::Character;
use crate::effect::{CustomIntent, Script};
use crate::enemy::{AiCtx, Enemy, EnemyKind, EnemyMove};
use crate::event::{Combatant, Event};
use crate::incense::{IncenseId, SLOTS};
use crate::relic::{Relic, RelicId};
use crate::seed::{Rng, Seed, Stream};
use crate::status::{Status, Statuses};
use std::mem;
use std::sync::{Arc, Mutex, PoisonError};

pub const HAND_SIZE: u32 = 5;
/// The statuses that last a number of turns and lose a stack as their side's turn ends.
const TIMED: [Status; 3] = [Status::Weak, Status::Vulnerable, Status::Frail];
pub const MAX_HAND: usize = 10;
/// Enemies' own moves (Drain, Crush) cannot take your Strength below this.
pub const MIN_STRENGTH_FROM_ENEMIES: i32 = -3;
pub const ENERGY_PER_TURN: i32 = 3;
/// The most enemies that can be on the field at once.
pub const MAX_ENEMIES: usize = 4;

/// How long a cut to a card's cost lasts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CostUntil {
    EndOfTurn,
    EndOfCombat,
}

/// A card that costs less (told apart by its uid, so the cut follows it between piles).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CostCut {
    pub uid: u32,
    pub amount: i32,
    pub until: CostUntil,
}

#[derive(Clone, Debug)]
pub struct Player {
    pub hp: i32,
    pub max_hp: i32,
    pub block: i32,
    pub energy: i32,
    pub statuses: Statuses,
}

/// What picking a card in hand does to it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PickPurpose {
    /// It costs `amount` less until the fight ends.
    CostCut { amount: i32 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    PlayerTurn,
    /// The player must discard `count` more cards from hand.
    Discarding {
        count: u32,
    },
    /// An incense offers three cards; the player picks one to add to their hand.
    Choosing {
        choices: [CardId; 3],
    },
    /// The player must pick a held incense to use again and keep (Second Breath).
    PickingIncense,
    /// The player must pick one card in hand (Etching Needle).
    PickingCard {
        purpose: PickPurpose,
    },
    /// Your turn is ending with Pin: choose up to `max` cards of the hand to keep
    /// ([`Action::Keep`] marks or unmarks one, [`Action::KeepDone`] ends the turn).
    Keeping {
        max: u32,
    },
    Won,
    Lost,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    PlayCard {
        hand_index: usize,
        target: Option<usize>,
    },
    Discard {
        hand_index: usize,
    },
    /// Burn the incense in `slot`, or throw it at the enemy `target` (the ones aimed at
    /// one enemy need one).
    UseIncense {
        slot: usize,
        target: Option<usize>,
    },
    /// Throw the incense in `slot` away unused.
    DiscardIncense {
        slot: usize,
    },
    /// Take the card at `index` of the three an incense offered.
    ChooseCard {
        index: usize,
    },
    /// Pick the card at this hand index while the game asks for one (Etching Needle).
    PickCard(usize),
    /// Pick the incense in this slot while the game asks for one (Second Breath).
    PickIncense(usize),
    /// While keeping cards (Pin): mark the card at this hand index to keep, or take its mark
    /// off again. Up to the Pin stacks may be marked.
    Keep {
        hand_index: usize,
    },
    /// Finish keeping: the marked cards stay (maybe none), and the turn ends.
    KeepDone,
    EndTurn,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionError {
    WrongPhase,
    BadHandIndex,
    NotEnoughEnergy,
    NeedsTarget,
    BadTarget,
    /// The card can't be played (a status card like Burn).
    Unplayable,
    /// There is no incense in that slot.
    NoIncense,
    /// The incense needs Mush, and he is not out.
    NoMush,
    /// Pin lets you keep no more cards than it has stacks.
    KeepFull,
}

/// What an enemy is about to do, with damage already adjusted for statuses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Intent {
    /// (damage per hit, number of hits)
    pub attack: Option<(i32, u32)>,
    pub block: bool,
    pub debuff: bool,
    pub buff: bool,
    /// Takes a card from your hand.
    pub steal: bool,
    /// Brings in another enemy.
    pub summon: bool,
}

/// What one enemy is foreseen to do when you end your turn now: found by playing the
/// enemy turn out on a copy of the fight, so Poison ticks that end an enemy or start
/// the next phase of a boss, allies that buff each other and your end-of-turn Block are all in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnemyPreview {
    /// Its attack (damage per hit, hits) as it will really be when it strikes.
    pub attack: Option<(i32, u32)>,
    /// That attack costs you or Mush HP, after Block.
    pub hurts: bool,
}

/// Everything a screen foretells about the fight as it stands, found once per state (see
/// [`Combat::preview`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Preview {
    /// What each enemy is foreseen to do (see [`Combat::enemy_turn_preview`]).
    pub enemies: Vec<Option<EnemyPreview>>,
    /// For each enemy, whether its attack gets past your Block
    /// (see [`Combat::attacks_getting_through`]).
    pub through: Vec<bool>,
    /// For each card of the hand, what it costs once another card has been played this turn
    /// (see [`Combat::cost_after_a_play`]).
    pub cost_later: Vec<i32>,
}

/// The last [`Preview`], with the [`Combat::rev`] it was made for. Not part of the fight:
/// a copy of the fight keeps it, and it is never saved.
#[derive(Debug, Default)]
struct PreviewCache(Mutex<Option<(u32, Arc<Preview>)>>);

impl PreviewCache {
    fn get(&self, rev: u32) -> Option<Arc<Preview>> {
        let slot = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        slot.as_ref()
            .filter(|(r, _)| *r == rev)
            .map(|(_, p)| p.clone())
    }

    fn set(&self, rev: u32, preview: Arc<Preview>) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = Some((rev, preview));
    }
}

impl Clone for PreviewCache {
    fn clone(&self) -> Self {
        let slot = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        PreviewCache(Mutex::new(slot.clone()))
    }
}

mod incense;
mod mush;
mod relic_fx;
pub use mush::Mush;

#[derive(Clone, Debug)]
pub struct Combat {
    pub player: Player,
    mush: Option<Mush>,
    pub enemies: Vec<Enemy>,
    pub hand: Vec<Card>,
    /// Top of the draw pile is the end of the vec.
    pub draw: Vec<Card>,
    pub discard: Vec<Card>,
    pub exhaust: Vec<Card>,
    /// Power cards played this fight. They stay out of every pile.
    pub in_play: Vec<Card>,
    pub phase: Phase,
    pub turn: u32,
    pub relics: Vec<RelicId>,
    /// Energy at the start of each turn, before relics: set by the character.
    pub base_energy: i32,
    rng_shuffle: Rng,
    pub(crate) rng_ai: Rng,
    pending_discard: u32,
    /// Extra damage for every hit of the card being played.
    pub(crate) bonus_damage: i32,
    /// Gold earned in this fight (Hired Knife), paid into the fight's reward when it is won.
    pub gold_gained: i32,
    /// The card being played took an enemy to 0 HP with its own damage.
    pub(crate) card_killed: bool,
    /// Set on the copy that plays the enemy turn out for a preview: what each enemy does.
    recorder: Option<Vec<Option<EnemyPreview>>>,
    /// Enemies killed so far this fight.
    pub kills: u32,
    /// The enemies the fight began with (slots later refill with summons).
    pub opened_with: Vec<EnemyKind>,
    /// Cutpurse's Glove has drawn this turn.
    pub(crate) glove_used: bool,
    /// Enemies to bring into dead slots once the current action settles.
    /// The flag says whether the newcomer is a minion.
    pub(crate) pending_spawns: Vec<(usize, EnemyKind, bool)>,
    /// The enemies are taking their turns.
    in_enemy_phase: bool,
    /// Stolen Hour was played: the next end of turn skips the enemy phase once.
    pub(crate) extra_turn: bool,
    /// An enemy's attack hit is being resolved (Last Stand guards these, not your own HP loss).
    in_enemy_hit: bool,
    /// Cards to draw fewer at the start of the next turn.
    draw_penalty: u32,
    /// Extra Energy for the next turn from a relic (Banked Flame, Opening Spark). Not a
    /// status, so it is never shown.
    pub(crate) relic_energy: i32,
    /// Cuts to single cards' costs.
    pub cost_cuts: Vec<CostCut>,
    /// The next card played this turn costs this much less.
    pub next_card_cut: i32,
    /// Pin: the cards (by uid) marked to keep while the turn ends, and then the ones that were
    /// kept, until the next turn ends.
    pub kept: Vec<u32>,
    /// Cards played this turn, counting the one being played once it is paid for.
    pub cards_played: u32,
    /// Every action accepted so far, for the run's log.
    pub actions: Vec<crate::run::Act>,
    /// Damage dealt to enemies since your turn began (poison on their turn included).
    pub turn_damage: i32,
    /// The most damage dealt in one turn so far this fight.
    pub best_turn_damage: i32,
    /// The most cards played in one turn so far this fight.
    pub best_turn_cards: u32,
    /// What the card being played cost.
    pub(crate) cost_paid: i32,
    /// uid for the next card created during the fight.
    next_uid: u32,
    /// Whose fight it is, when known: random cards come from their pool.
    character: Option<Character>,
    /// The incense carried into the fight; what is left goes back to the run.
    pub incense: [Option<IncenseId>; SLOTS],
    /// Cards exhausted so far this turn.
    pub(crate) exhausts_turn: u32,
    /// Dexterity a relic gave you for this turn only (Tally Stick).
    temp_dexterity: i32,
    /// Thorns a card gave you until your next turn (Bramble Veil): they go once the enemies
    /// have had their turn.
    temp_thorns: i32,
    /// Cards played so far this fight.
    pub(crate) plays: u32,
    /// Banked Ember has already saved a card.
    ember_spent: bool,
    /// A gray card has been played this fight (Pressed Posy only answers the first).
    gray_played: bool,
    /// HP you have lost in the enemy phase under way.
    enemy_phase_hp_lost: i32,
    /// Cards a relic made Ethereal for this fight (by uid).
    ethereal_uids: Vec<u32>,
    /// Cards a relic made exhaust when played, for this fight (by uid).
    exhaust_uids: Vec<u32>,
    /// The cards on offer cost 0 this turn once taken (Borrowed Hand).
    offer_is_free: bool,
    /// The enemy Second Breath was played on, for an incense that is thrown.
    incense_target: Option<usize>,
    pub(crate) events: Vec<Event>,
    /// Counts every change to the fight: a [`Preview`] made at another count is stale.
    /// Bumped by [`Combat::apply`], [`Combat::cut_cost`] and [`Combat::touch`].
    rev: u32,
    preview_cache: PreviewCache,
}

/// The statuses an enemy of this kind starts a fight with (a Ward, for the ones that begin
/// warded).
fn start_statuses(kind: EnemyKind) -> Statuses {
    let mut statuses = Statuses::default();
    for &(status, amount) in kind.start_statuses() {
        statuses.add(status, amount);
    }
    statuses
}

/// Outgoing attack damage after Strength, Weak and the target's Vulnerable.
pub fn calc_attack(base: i32, attacker: &Statuses, defender: &Statuses) -> i32 {
    let d = (base + attacker.get(Status::Strength)).max(0);
    let (mut num, mut den) = (1, 1);
    if attacker.get(Status::Weak) > 0 {
        num *= 3;
        den *= 4;
    }
    if defender.get(Status::Vulnerable) > 0 {
        num *= 3;
        den *= 2;
    }
    let hit = d * num / den;
    // A Ward turns a hit that would hurt into 1 damage (the hit itself spends it).
    if hit > 1 && defender.get(Status::Ward) > 0 {
        1
    } else {
        hit
    }
}

/// Block gained after Dexterity and Frail.
pub fn calc_block(base: i32, who: &Statuses) -> i32 {
    let b = (base + who.get(Status::Dexterity)).max(0);
    if who.get(Status::Frail) > 0 {
        b * 3 / 4
    } else {
        b
    }
}

impl Combat {
    /// Start a fight. `fight_index` makes each fight in a run use its own
    /// RNG sequences.
    pub fn new<D: Into<CardRef> + Copy>(
        seed: Seed,
        fight_index: u32,
        deck: &[D],
        player_hp: i32,
        player_max_hp: i32,
        enemies: &[EnemyKind],
    ) -> Combat {
        Self::with_relics(
            seed,
            fight_index,
            deck,
            player_hp,
            player_max_hp,
            enemies,
            &[],
        )
    }

    /// Like [`Combat::new`], with the player's relics in effect.
    pub fn with_relics<D: Into<CardRef> + Copy>(
        seed: Seed,
        fight_index: u32,
        deck: &[D],
        player_hp: i32,
        player_max_hp: i32,
        enemies: &[EnemyKind],
        relics: &[RelicId],
    ) -> Combat {
        Self::with_base_energy(
            seed,
            fight_index,
            deck,
            player_hp,
            player_max_hp,
            enemies,
            relics,
            ENERGY_PER_TURN,
        )
    }

    /// Like [`Combat::with_relics`], for a character whose energy per turn is
    /// `base_energy` (before relics).
    #[allow(clippy::too_many_arguments)]
    pub fn with_base_energy<D: Into<CardRef> + Copy>(
        seed: Seed,
        fight_index: u32,
        deck: &[D],
        player_hp: i32,
        player_max_hp: i32,
        enemies: &[EnemyKind],
        relics: &[RelicId],
        base_energy: i32,
    ) -> Combat {
        Self::build(
            seed,
            fight_index,
            deck,
            player_hp,
            player_max_hp,
            enemies,
            relics,
            base_energy,
            None,
        )
    }

    /// Like [`Combat::with_base_energy`], for a known character: their Energy, and
    /// their card pool for relics that make random cards.
    #[allow(clippy::too_many_arguments)]
    pub fn with_character<D: Into<CardRef> + Copy>(
        seed: Seed,
        fight_index: u32,
        deck: &[D],
        player_hp: i32,
        player_max_hp: i32,
        enemies: &[EnemyKind],
        relics: &[RelicId],
        character: Character,
    ) -> Combat {
        Self::build(
            seed,
            fight_index,
            deck,
            player_hp,
            player_max_hp,
            enemies,
            relics,
            character.base_energy(),
            Some(character),
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn build<D: Into<CardRef> + Copy>(
        seed: Seed,
        fight_index: u32,
        deck: &[D],
        player_hp: i32,
        player_max_hp: i32,
        enemies: &[EnemyKind],
        relics: &[RelicId],
        base_energy: i32,
        character: Option<Character>,
    ) -> Combat {
        let mut rng_shuffle = seed.stream_n(Stream::Combat, fight_index);
        let mut rng_ai = seed.stream_n(Stream::EnemyAi, fight_index);
        let mut rng_setup = seed.stream_n(Stream::Encounters, fight_index);

        // Cards a relic made Innate for the run (Heirloom Locket), by uid.
        let mut made_innate: Vec<u32> = Vec::new();
        let mut draw: Vec<Card> = deck
            .iter()
            .enumerate()
            .map(|(i, &c)| {
                let c: CardRef = c.into();
                if c.innate {
                    made_innate.push(i as u32);
                }
                Card {
                    uid: i as u32,
                    id: c.id,
                    upgraded: c.upgraded,
                }
            })
            .collect();
        rng_shuffle.shuffle(&mut draw);
        // Innate cards go on top of the draw pile (the end of the vec), so
        // they are in the opening hand.
        let (innate, mut rest): (Vec<Card>, Vec<Card>) = draw
            .into_iter()
            .partition(|c| c.def().innate || made_innate.contains(&c.uid));
        rest.extend(innate);
        let draw = rest;
        let next_uid = deck.len() as u32;

        let opened_with = enemies.to_vec();
        let lineup = enemies;
        let enemies = enemies
            .iter()
            .enumerate()
            .map(|(slot, &kind)| {
                let (lo, hi) = kind.hp_range();
                let hp = rng_setup.range(lo, hi);
                Enemy {
                    kind,
                    hp,
                    max_hp: hp,
                    block: 0,
                    statuses: start_statuses(kind),
                    intent: kind.opening_move(lineup, slot, &mut rng_ai),
                    turns: 0,
                    stolen: None,
                    phase: 1,
                    minion: false,
                }
            })
            .collect();

        let mut c = Combat {
            mush: None,
            player: Player {
                hp: player_hp,
                max_hp: player_max_hp,
                block: 0,
                energy: 0,
                statuses: Statuses::default(),
            },
            enemies,
            hand: Vec::new(),
            draw,
            discard: Vec::new(),
            exhaust: Vec::new(),
            in_play: Vec::new(),
            phase: Phase::PlayerTurn,
            turn: 0,
            relics: relics.to_vec(),
            base_energy,
            rng_shuffle,
            rng_ai,
            pending_discard: 0,
            bonus_damage: 0,
            gold_gained: 0,
            card_killed: false,
            recorder: None,
            kills: 0,
            opened_with,
            glove_used: false,
            pending_spawns: Vec::new(),
            in_enemy_phase: false,
            extra_turn: false,
            in_enemy_hit: false,
            draw_penalty: 0,
            relic_energy: 0,
            cost_cuts: Vec::new(),
            next_card_cut: 0,
            kept: Vec::new(),
            cards_played: 0,
            actions: Vec::new(),
            turn_damage: 0,
            best_turn_damage: 0,
            best_turn_cards: 0,
            cost_paid: 0,
            next_uid,
            character,
            incense: [None; SLOTS],
            exhausts_turn: 0,
            temp_dexterity: 0,
            temp_thorns: 0,
            plays: 0,
            ember_spent: false,
            gray_played: false,
            enemy_phase_hp_lost: 0,
            ethereal_uids: Vec::new(),
            exhaust_uids: Vec::new(),
            offer_is_free: false,
            incense_target: None,
            events: Vec::new(),
            rev: 0,
            preview_cache: PreviewCache::default(),
        };
        c.each_relic(|r, c| r.on_combat_start(c));
        if c.player.hp <= 0 && c.check_end() {
            return c;
        }
        c.start_player_turn();
        c
    }

    pub fn has_relic(&self, relic: RelicId) -> bool {
        self.relics.contains(&relic)
    }

    /// Run a hook of every relic held, in the order they were picked up.
    fn each_relic(&mut self, hook: impl Fn(&dyn Relic, &mut Combat)) {
        for id in self.relics.clone() {
            hook(id.def(), self);
        }
    }

    /// Run what a relic's script does: it glows, then you act, with every living enemy
    /// as the target of anything that needs one. Nothing happens for an empty script.
    pub(crate) fn run_relic_script(&mut self, relic: RelicId, script: Script) {
        if script.is_empty() {
            return;
        }
        self.relic_triggered(relic);
        let targets = self.living_enemies();
        for effect in script.into_effects() {
            self.run_effect(Combatant::Player, effect, &targets);
        }
    }

    pub(crate) fn relic_triggered(&mut self, relic: RelicId) {
        self.events.push(Event::RelicTriggered { relic });
    }

    /// Events produced by [`Combat::new`] (the opening draw). Later events
    /// are returned from [`Combat::apply`].
    pub fn take_events(&mut self) -> Vec<Event> {
        mem::take(&mut self.events)
    }

    pub fn is_over(&self) -> bool {
        matches!(self.phase, Phase::Won | Phase::Lost)
    }

    pub fn card_def(&self, hand_index: usize) -> Option<CardDef> {
        self.hand.get(hand_index).map(|c| c.def())
    }

    pub fn can_play(&self, hand_index: usize) -> bool {
        self.phase == Phase::PlayerTurn
            && self.hand.get(hand_index).is_some_and(|c| {
                !self.card_unplayable(&c.def()) && self.cost_of(c) <= self.player.energy
            })
    }

    /// Why the card at `hand_index` can't be played right now, when `can_play` is false.
    pub fn unplayable_reason(&self, hand_index: usize) -> ActionError {
        match self.hand.get(hand_index) {
            Some(c) if self.card_unplayable(&c.def()) => ActionError::Unplayable,
            _ => ActionError::NotEnoughEnergy,
        }
    }

    fn card_unplayable(&self, def: &CardDef) -> bool {
        def.unplayable
            || (def.requires_mush() && self.mush.is_none())
            || (def.has_custom(&censer::GRANT) && self.incense.iter().all(Option::is_some))
            || (def.has_custom(&second_breath::REUSE) && !self.has_reusable_incense())
    }

    /// What a card costs to play right now: its printed cost, plus what relics and
    /// statuses say, less the cuts on it and the next-card discount; never below 0.
    pub fn cost_of(&self, card: &Card) -> i32 {
        let def = card.def();
        if def.x_cost {
            return 0;
        }
        let relics: i32 = self
            .relics
            .iter()
            .map(|r| r.def().cost_modifier(self, &def))
            .sum();
        let statuses: i32 = self
            .player
            .statuses
            .iter()
            .map(|(s, n)| s.spec().cost_modifier(n, &def))
            .sum();
        let cuts: i32 = self
            .cost_cuts
            .iter()
            .filter(|x| x.uid == card.uid)
            .map(|x| x.amount)
            .sum();
        let played = if def.cheaper_per_play {
            self.cards_played as i32
        } else {
            0
        };
        (def.cost + relics + statuses - cuts - self.next_card_cut - played).max(0)
    }

    /// What the card will cost once another card has been played this turn. The discount on
    /// the first card (First Light) and the next-card cut are spent by then, and a card
    /// that gets cheaper with every play counts that play. The same as [`Combat::cost_of`]
    /// when nothing depends on it.
    pub fn cost_after_a_play(&self, card: &Card) -> i32 {
        self.after_a_play().cost_of(card)
    }

    /// A copy of the fight as it is once one more card has been played this turn.
    fn after_a_play(&self) -> Combat {
        let mut next = self.clone();
        next.cards_played += 1;
        let first_light = next.player.statuses.get(Status::FirstLight);
        next.player.statuses.add(Status::FirstLight, -first_light);
        next.next_card_cut = 0;
        next
    }

    /// Make the card with this uid cost less until the end of the turn or the combat.
    pub fn cut_cost(&mut self, uid: u32, amount: i32, until: CostUntil) {
        self.touch();
        self.cost_cuts.push(CostCut { uid, amount, until });
    }

    /// Say that the fight has changed, so that [`Combat::preview`] looks again. Every
    /// method that changes the fight does this itself; it is only for code (mostly tests)
    /// that writes to a public field directly.
    pub fn touch(&mut self) {
        self.rev = self.rev.wrapping_add(1);
    }

    /// What the screen foretells about the fight as it stands: the enemy turn played out,
    /// which attacks get through, and what each card of the hand will cost after a play.
    /// Found once per state, then handed out again until the fight changes. (A debug build
    /// checks every saved preview it hands out against a fresh one.)
    pub fn preview(&self) -> Arc<Preview> {
        if let Some(saved) = self.preview_cache.get(self.rev) {
            #[cfg(debug_assertions)]
            assert_eq!(
                *saved,
                self.compute_preview(),
                "stale combat preview: a public field changed without `Combat::touch`"
            );
            return saved;
        }
        let fresh = Arc::new(self.compute_preview());
        self.preview_cache.set(self.rev, fresh.clone());
        fresh
    }

    /// [`Combat::preview`], worked out from scratch: two copies of the fight, one for
    /// the enemy turn and one for the cost of the next card.
    fn compute_preview(&self) -> Preview {
        let cost_later = if self.hand.is_empty() {
            Vec::new()
        } else {
            let next = self.after_a_play();
            self.hand.iter().map(|c| next.cost_of(c)).collect()
        };
        let enemies = self.play_enemy_turn_out();
        let through = self.work_out_attacks_getting_through(&enemies);
        Preview {
            enemies,
            through,
            cost_later,
        }
    }

    pub fn living_enemies(&self) -> Vec<usize> {
        self.enemies
            .iter()
            .enumerate()
            .filter(|(_, e)| e.is_alive())
            .map(|(i, _)| i)
            .collect()
    }

    pub fn intent(&self, enemy: usize) -> Intent {
        self.intent_shown(enemy, self.enemies[enemy].intent)
    }

    /// What every enemy is foreseen to do if you end your turn now (see [`EnemyPreview`]).
    /// Only while it is your turn to play; otherwise nothing is foreseen.
    pub fn enemy_turn_preview(&self) -> Vec<Option<EnemyPreview>> {
        self.preview().enemies.clone()
    }

    fn play_enemy_turn_out(&self) -> Vec<Option<EnemyPreview>> {
        let none = vec![None; self.enemies.len()];
        if self.phase != Phase::PlayerTurn {
            return none;
        }
        let mut sim = self.clone();
        sim.recorder = Some(none.clone());
        let _ = sim.end_turn();
        sim.recorder.take().unwrap_or(none)
    }

    /// [`Combat::intent_for`], but for the move an enemy is about to make, with the attack
    /// as it will really land once everything before it in the enemy turn has happened.
    pub fn intent_shown(&self, enemy: usize, mv: EnemyMove) -> Intent {
        let mut intent = self.intent_for(enemy, mv);
        if mv == self.enemies[enemy].intent
            && let Some(Some(p)) = self.preview().enemies.get(enemy)
        {
            intent.attack = p.attack;
        }
        intent
    }

    /// The energy you start each turn with.
    pub fn energy_per_turn(&self) -> i32 {
        self.base_energy
            + self
                .relics
                .iter()
                .map(|r| r.def().energy_bonus())
                .sum::<i32>()
    }

    /// What `mv` would look like as `enemy`'s intent (damage adjusted for
    /// the statuses in play now).
    pub fn intent_for(&self, enemy: usize, mv: EnemyMove) -> Intent {
        let e = &self.enemies[enemy];
        let mut intent = Intent {
            attack: None,
            block: false,
            debuff: false,
            buff: false,
            steal: false,
            summon: false,
        };
        for effect in mv.effects() {
            match effect {
                Effect::Damage { amount, hits } => {
                    let power = e.statuses.get(Status::Power);
                    let d = calc_attack(amount + power, &e.statuses, &self.player.statuses);
                    intent.attack = Some((d, hits));
                }
                Effect::Block(_) => intent.block = true,
                Effect::Apply { .. } | Effect::AddToDiscard { .. } => intent.debuff = true,
                Effect::ApplySelf { .. } | Effect::ApplyAllies { .. } => intent.buff = true,
                Effect::Custom(custom, _) => match custom.intent {
                    CustomIntent::Nothing => {}
                    CustomIntent::Steal => intent.steal = true,
                    CustomIntent::Summon => intent.summon = true,
                },
                _ => {}
            }
        }
        intent
    }

    /// For each enemy, whether its attack (if it has one) gets past your Block
    /// when the enemies act. They go left to right and each hit uses up Block,
    /// so with 5 Block and two 5-damage attacks only the second gets through.
    /// Enemies that are stunned or dead don't attack.
    pub fn attacks_getting_through(&self) -> Vec<bool> {
        self.preview().through.clone()
    }

    fn work_out_attacks_getting_through(&self, turn: &[Option<EnemyPreview>]) -> Vec<bool> {
        // On your turn, play their turn out on a copy and see.
        if self.phase == Phase::PlayerTurn {
            return turn.iter().map(|p| p.is_some_and(|p| p.hurts)).collect();
        }
        // What you will have when they act: the Block you have, plus what Murk adds as
        // your turn ends.
        let murk = self.player.statuses.get(Status::Murk);
        let mut block = self.player.block
            + if murk > 0 {
                calc_block(murk, &self.player.statuses)
            } else {
                0
            };
        (0..self.enemies.len())
            .map(|i| {
                let e = &self.enemies[i];
                if !e.is_alive() || self.is_stunned(i) {
                    return false;
                }
                let Some((damage, hits)) = self.intent_for(i, e.intent).attack else {
                    return false;
                };
                let total = damage * hits as i32;
                let through = total > block;
                block = (block - total).max(0);
                through
            })
            .collect()
    }

    /// Perform an action. On error nothing changes.
    pub fn apply(&mut self, action: Action) -> Result<Vec<Event>, ActionError> {
        self.touch();
        let act = crate::run::Act::of(self, action);
        match action {
            Action::PlayCard { hand_index, target } => self.play_card(hand_index, target)?,
            Action::Discard { hand_index } => self.discard_choice(hand_index)?,
            Action::UseIncense { slot, target } => self.use_incense(slot, target)?,
            Action::DiscardIncense { slot } => self.discard_incense(slot)?,
            Action::ChooseCard { index } => self.choose_offered_card(index)?,
            Action::PickCard(index) => self.pick_card(index)?,
            Action::PickIncense(slot) => self.pick_incense(slot)?,
            Action::Keep { hand_index } => self.keep_card(hand_index)?,
            Action::KeepDone => self.keep_done()?,
            Action::EndTurn => self.end_turn()?,
        }
        self.actions.extend(act);
        Ok(mem::take(&mut self.events))
    }

    // ---- player actions -------------------------------------------------

    fn play_card(&mut self, idx: usize, target: Option<usize>) -> Result<(), ActionError> {
        if self.phase != Phase::PlayerTurn {
            return Err(ActionError::WrongPhase);
        }
        let card = *self.hand.get(idx).ok_or(ActionError::BadHandIndex)?;
        let def = self.def_of(&card);
        if self.card_unplayable(&def) {
            return Err(ActionError::Unplayable);
        }
        // An X card spends everything; X is that much plus what relics add.
        let cost = if def.x_cost {
            self.player.energy
        } else {
            self.cost_of(&card)
        };
        if cost > self.player.energy {
            return Err(ActionError::NotEnoughEnergy);
        }
        let x = cost + self.relics.iter().map(|r| r.def().x_bonus()).sum::<i32>();
        let targets: Vec<usize> = match def.target {
            CardTarget::Enemy => {
                let t = target.ok_or(ActionError::NeedsTarget)?;
                if !self.enemies.get(t).is_some_and(Enemy::is_alive) {
                    return Err(ActionError::BadTarget);
                }
                vec![t]
            }
            CardTarget::AllEnemies => self.living_enemies(),
            CardTarget::None => vec![],
        };

        // Echo Chamber is read before this card counts as played (Echo Chamber itself
        // does not echo).
        let echo = self.cards_played == 0 && self.player.statuses.get(Status::EchoChamber) > 0;
        self.hand.remove(idx);
        self.player.energy -= cost;
        self.cost_paid = cost;
        self.cards_played += 1;
        self.best_turn_cards = self.best_turn_cards.max(self.cards_played);
        self.plays += 1;
        // The first card of the turn has had its discount.
        let first_light = self.player.statuses.get(Status::FirstLight);
        if first_light > 0 {
            self.apply_status(Combatant::Player, Status::FirstLight, -first_light);
        }
        if !def.x_cost {
            self.next_card_cut = 0;
        }
        self.events.push(Event::EnergyChanged {
            energy: self.player.energy,
        });
        self.events.push(Event::CardPlayed {
            card,
            target: targets
                .first()
                .copied()
                .filter(|_| def.target == CardTarget::Enemy),
        });

        // Power is spent by the next Attack: every hit of it deals that much extra.
        let power = self.player.statuses.get(Status::Power);
        if def.kind == CardKind::Attack && power > 0 {
            self.events.push(Event::PowerTriggered {
                status: Status::Power,
            });
            self.apply_status(Combatant::Player, Status::Power, -power);
            self.bonus_damage = power;
        }
        self.each_relic(|r, c| r.on_card_played(c, &def));
        if card.id.is_gray() && !mem::replace(&mut self.gray_played, true) {
            self.each_relic(|r, c| r.on_first_gray_card_played(c));
        }

        self.card_killed = false;
        let repeats = if def.x_cost && def.x_repeats {
            x.max(0)
        } else {
            1
        };
        for _ in 0..repeats {
            for effect in &def.effects {
                self.resolve_effect(*effect, &targets);
            }
        }
        // Echo Chamber: the first card of the turn is resolved a second time, free. Not when
        // the first pass opened a pick screen or a discard, or left nothing to hit.
        if echo && self.echo_applies(&def, &targets) {
            self.events.push(Event::PowerTriggered {
                status: Status::EchoChamber,
            });
            let targets: Vec<usize> = match def.target {
                CardTarget::AllEnemies => self.living_enemies(),
                _ => targets.clone(),
            };
            self.card_killed = false;
            for _ in 0..repeats {
                for effect in &def.effects {
                    self.resolve_effect(*effect, &targets);
                }
            }
        }
        self.bonus_damage = 0;

        // Where the card goes: powers stay in play, exhausting cards leave
        // the fight, everything else is discarded (not "discarded" in the
        // sense that triggers discard effects).
        if def.kind == CardKind::Power {
            self.in_play.push(card);
        } else if def.exhaust {
            self.exhaust_card(card);
        } else {
            self.discard.push(card);
        }

        if self.check_end() {
            self.pending_discard = 0;
        } else {
            self.begin_discard();
            self.check_end();
        }
        Ok(())
    }

    /// Whether Echo Chamber replays `def` after its first resolution: the fight goes on,
    /// no pick screen or discard was opened, and a single target is still alive.
    fn echo_applies(&self, def: &CardDef, targets: &[usize]) -> bool {
        if self.phase != Phase::PlayerTurn || self.pending_discard > 0 {
            return false;
        }
        let alive = |t: &usize| self.enemies.get(*t).is_some_and(Enemy::is_alive);
        match def.target {
            CardTarget::Enemy => targets.iter().all(alive),
            CardTarget::AllEnemies => !self.living_enemies().is_empty(),
            CardTarget::None => !self.living_enemies().is_empty(),
        }
    }

    /// Move a card to the exhaust pile and tell the relics.
    pub(crate) fn exhaust_card(&mut self, card: Card) {
        // Banked Ember: the first card that would leave the fight (never a Status or
        // Curse) goes to the discard pile instead.
        if !self.ember_spent && !matches!(card.def().kind, CardKind::StatusCard | CardKind::Curse) {
            let saver = self
                .relics
                .iter()
                .copied()
                .find(|r| r.def().saves_first_exhaust());
            if let Some(relic) = saver {
                self.ember_spent = true;
                self.relic_triggered(relic);
                self.discard.push(card);
                self.events.push(Event::CardDiscarded { card });
                return;
            }
        }
        self.exhausts_turn += 1;
        self.exhaust.push(card);
        self.events.push(Event::CardExhausted { card });
        self.each_relic(|r, c| r.on_exhaust(c, &card));
    }

    pub(crate) fn add_to_hand(&mut self, card: CardId) {
        let made = self.new_card(card);
        // A full hand sends the new card to the discard pile.
        if self.hand.len() < MAX_HAND {
            self.hand.push(made);
        } else {
            self.discard.push(made);
            self.events.push(Event::HandFull);
        }
        self.events.push(Event::CardAdded { card: made });
    }

    fn discard_choice(&mut self, idx: usize) -> Result<(), ActionError> {
        let Phase::Discarding { count } = self.phase else {
            return Err(ActionError::WrongPhase);
        };
        if idx >= self.hand.len() {
            return Err(ActionError::BadHandIndex);
        }
        self.phase = if count <= 1 || self.hand.len() <= 1 {
            Phase::PlayerTurn
        } else {
            Phase::Discarding { count: count - 1 }
        };
        self.discard_from_hand(idx);
        self.check_end();
        Ok(())
    }

    /// Ask the player to pick a card in hand to cut by `amount` for the fight (Etching
    /// Needle). With nothing in hand there is nothing to pick.
    pub(crate) fn begin_card_pick(&mut self, amount: i32) {
        if !self.hand.is_empty() {
            self.phase = Phase::PickingCard {
                purpose: PickPurpose::CostCut { amount },
            };
        }
    }

    fn pick_card(&mut self, idx: usize) -> Result<(), ActionError> {
        let Phase::PickingCard { purpose } = self.phase else {
            return Err(ActionError::WrongPhase);
        };
        let uid = self.hand.get(idx).ok_or(ActionError::BadHandIndex)?.uid;
        self.phase = Phase::PlayerTurn;
        match purpose {
            PickPurpose::CostCut { amount } => self.cut_cost(uid, amount, CostUntil::EndOfCombat),
        }
        Ok(())
    }

    fn begin_discard(&mut self) {
        let n = mem::take(&mut self.pending_discard);
        if n == 0 || self.hand.is_empty() {
            return;
        }
        if self.hand.len() as u32 <= n {
            // Only the cards that were in hand: triggers may draw more.
            let uids: Vec<u32> = self.hand.iter().map(|c| c.uid).collect();
            for uid in uids {
                if let Some(i) = self.hand.iter().position(|c| c.uid == uid) {
                    self.discard_from_hand(i);
                }
            }
        } else {
            self.phase = Phase::Discarding { count: n };
        }
    }

    /// Discard the card at `idx` because of a card effect. This is what
    /// triggers "if discarded" text and Spite; end-of-turn discards don't.
    fn discard_from_hand(&mut self, idx: usize) {
        let card = self.hand.remove(idx);
        self.discard.push(card);
        self.events.push(Event::CardDiscarded { card });
        for effect in card.def().on_discard {
            self.resolve_effect(effect, &[]);
        }
        let spite = self.player.statuses.get(Status::Spite);
        if spite > 0 {
            self.events.push(Event::PowerTriggered {
                status: Status::Spite,
            });
            for i in self.living_enemies() {
                self.hit(Combatant::Enemy(i), spite, false);
            }
        }
    }

    /// A new card made during the fight (a token, a created copy).
    fn new_card(&mut self, id: CardId) -> Card {
        let card = Card {
            uid: self.next_uid,
            id,
            upgraded: false,
        };
        self.next_uid += 1;
        card
    }

    fn end_turn(&mut self) -> Result<(), ActionError> {
        if self.phase != Phase::PlayerTurn {
            return Err(ActionError::WrongPhase);
        }
        // Cards that bite if you are still holding them (Burn).
        let biting: Vec<Effect> = self
            .hand
            .iter()
            .flat_map(|c| c.def().end_of_turn_in_hand)
            .collect();
        for effect in biting {
            self.resolve_effect(effect, &[]);
        }
        if self.check_end() {
            return Ok(());
        }
        self.each_relic(|r, c| r.on_turn_end(c));
        if self.mush.is_some() {
            self.spore_all_from_power(Status::FairyRing);
        }
        let first_light = self.player.statuses.get(Status::FirstLight);
        if first_light > 0 {
            self.apply_status(Combatant::Player, Status::FirstLight, -first_light);
        }
        self.cost_cuts.retain(|c| c.until == CostUntil::EndOfCombat);
        self.next_card_cut = 0;

        // Pin: the marks of the last turn are spent, and you choose what to keep now. (The
        // copy that foresees the enemies' turn keeps nothing: it can't be asked.)
        self.kept.clear();
        let pin = self.player.statuses.get(Status::Pin);
        // Nothing to choose when no card would be discarded anyway: Still Water keeps the
        // whole hand, and retained and Ethereal cards stay or go whatever you pick.
        let keep_all = self.player.statuses.get(Status::StillWater) > 0;
        let can_choose = !keep_all
            && self.hand.iter().any(|c| {
                let def = self.def_of(c);
                !def.retain && !def.ethereal
            });
        if pin > 0 && can_choose && self.recorder.is_none() {
            self.phase = Phase::Keeping { max: pin as u32 };
            return Ok(());
        }
        self.finish_turn()
    }

    /// Mark the card at `idx` to keep through the end of the turn, or unmark it.
    fn keep_card(&mut self, idx: usize) -> Result<(), ActionError> {
        let Phase::Keeping { max } = self.phase else {
            return Err(ActionError::WrongPhase);
        };
        let uid = self.hand.get(idx).ok_or(ActionError::BadHandIndex)?.uid;
        if let Some(at) = self.kept.iter().position(|&u| u == uid) {
            self.kept.remove(at);
        } else if self.kept.len() >= max as usize {
            return Err(ActionError::KeepFull);
        } else {
            self.kept.push(uid);
        }
        Ok(())
    }

    /// The turn goes on with the cards marked to keep.
    fn keep_done(&mut self) -> Result<(), ActionError> {
        if !matches!(self.phase, Phase::Keeping { .. }) {
            return Err(ActionError::WrongPhase);
        }
        self.phase = Phase::PlayerTurn;
        self.finish_turn()
    }

    /// The rest of ending your turn, once it is known which cards stay: the hand goes, then
    /// the enemies take their turn and yours begins again.
    fn finish_turn(&mut self) -> Result<(), ActionError> {
        // End of turn: retained cards stay, ethereal ones are exhausted, the
        // rest are discarded. None of this triggers discard effects.
        // Still Water keeps the whole hand, and Pin the cards chosen, but Ethereal
        // cards still go.
        let keep_hand = self.player.statuses.get(Status::StillWater) > 0;
        let chosen = mem::take(&mut self.kept);
        for card in mem::take(&mut self.hand) {
            let def = self.def_of(&card);
            let pinned = chosen.contains(&card.uid);
            if def.ethereal && (keep_hand || pinned) && !def.retain {
                self.exhaust_card(card);
            } else if pinned {
                self.kept.push(card.uid);
                self.events.push(Event::CardKept { card });
                self.hand.push(card);
            } else if def.retain || keep_hand {
                self.hand.push(card);
            } else if def.ethereal {
                self.exhaust_card(card);
            } else {
                self.discard.push(card);
                self.events.push(Event::CardDiscarded { card });
            }
        }
        let murk = self.player.statuses.get(Status::Murk);
        if murk > 0 {
            self.events.push(Event::PowerTriggered {
                status: Status::Murk,
            });
            self.gain_block(Combatant::Player, murk);
        }
        // Dexterity that lasted only for this turn.
        if self.temp_dexterity != 0 {
            let temp = mem::take(&mut self.temp_dexterity);
            self.apply_status(Combatant::Player, Status::Dexterity, -temp);
        }

        // Stolen Hour: the enemies' turn is skipped, once however many were played. Only
        // a real enemy phase advances enemy Poison, statuses, Block and intents. Your own
        // Weak, Vulnerable and Frail still wear down at the end of every turn of yours,
        // so an extra turn uses one extra tick of them.
        if mem::take(&mut self.extra_turn) {
            for s in TIMED {
                if self.player.statuses.get(s) > 0 {
                    self.apply_status(Combatant::Player, s, -1);
                }
            }
            if self.temp_thorns != 0 {
                let temp = mem::take(&mut self.temp_thorns);
                self.apply_status(Combatant::Player, Status::Thorns, -temp);
            }
            self.start_player_turn();
            return Ok(());
        }

        self.in_enemy_phase = true;
        self.enemy_phase_hp_lost = 0;
        // Your own Weak, Vulnerable and Frail last through the enemies' turn, so what
        // they say they will do is what they do. Only what you already had wears down
        // after it: a debuff they put on you this turn starts at full length.
        let had: Vec<Status> = TIMED
            .into_iter()
            .filter(|&s| self.player.statuses.get(s) > 0)
            .collect();
        // The enemies' turn begins for all of them at once: the Poison ticks around the
        // table in order, then their old Block goes (a stunned newcomer keeps what it
        // has), and only then does anyone act.
        for i in 0..self.enemies.len() {
            if self.enemies[i].is_alive() {
                self.tick_poison(Combatant::Enemy(i));
                if self.check_end() {
                    self.in_enemy_phase = false;
                    return Ok(());
                }
            }
        }
        for i in 0..self.enemies.len() {
            if self.enemies[i].is_alive() && !self.is_stunned(i) {
                self.enemies[i].block = 0;
            }
        }
        for i in 0..self.enemies.len() {
            // Stunned (just appeared): it does nothing this turn.
            if !self.enemies[i].is_alive() || self.is_stunned(i) {
                continue;
            }
            let hp_before = self.player.hp;
            let mush_hp_before = self.mush().map_or(0, |mush| mush.hp);
            let foreseen = if self.recorder.is_some() {
                self.intent_for(i, self.enemies[i].intent).attack
            } else {
                None
            };
            self.enemy_act(i);
            let hurt = self.player.hp < hp_before
                || self.mush().map_or(0, |mush| mush.hp) < mush_hp_before;
            if let Some(rec) = &mut self.recorder {
                rec[i] = Some(EnemyPreview {
                    attack: foreseen,
                    hurts: hurt,
                });
            }
            if self.check_end() {
                self.in_enemy_phase = false;
                return Ok(());
            }
            let ritual = self.enemies[i].statuses.get(Status::Ritual);
            if ritual > 0 {
                self.apply_status(Combatant::Enemy(i), Status::Strength, ritual);
            }
            self.enemies[i].turns += 1;
            let ctx = self.ai_ctx(i);
            let e = &self.enemies[i];
            let next = e.kind.next_move(e.intent, &ctx, &mut self.rng_ai);
            self.enemies[i].intent = next;
            self.events.push(Event::EnemyIntent { enemy: i, mv: next });
        }
        self.in_enemy_phase = false;
        // Their turns are over: Weak, Vulnerable and Frail wear down on every enemy at once.
        for i in 0..self.enemies.len() {
            if self.enemies[i].is_alive() {
                self.decay(Combatant::Enemy(i));
            }
        }
        for s in had {
            if self.player.statuses.get(s) > 0 {
                self.apply_status(Combatant::Player, s, -1);
            }
        }
        // The stun has been served.
        for i in 0..self.enemies.len() {
            let stun = self.enemies[i].statuses.get(Status::Stunned);
            if stun > 0 {
                self.apply_status(Combatant::Enemy(i), Status::Stunned, -stun);
            }
        }

        // Thorns that lasted only through their turn.
        if self.temp_thorns != 0 {
            let temp = mem::take(&mut self.temp_thorns);
            self.apply_status(Combatant::Player, Status::Thorns, -temp);
        }

        self.start_player_turn();
        Ok(())
    }

    /// Bramble Veil: Thorns until your next turn (what you had already is kept).
    pub(crate) fn gain_thorns_this_turn(&mut self, amount: i32) {
        self.temp_thorns += amount;
        self.apply_status(Combatant::Player, Status::Thorns, amount);
    }

    // ---- turn flow ------------------------------------------------------

    fn start_player_turn(&mut self) {
        self.turn += 1;
        self.events.push(Event::TurnStarted { turn: self.turn });
        self.glove_used = false;
        self.cards_played = 0;
        self.turn_damage = 0;
        self.exhausts_turn = 0;
        // Poison first, then the old Block goes (all but what Steadfast keeps).
        self.tick_poison(Combatant::Player);
        if self.check_end() {
            return;
        }
        // Block gained before the first turn (a relic at the start of the fight) is kept: there
        // is no old Block to lose yet.
        if self.turn > 1 {
            let kept = self.player.statuses.get(Status::Steadfast).max(0);
            self.player.block = self.player.block.min(kept);
        }
        // Energized adds, Drained takes away; either way it is spent. You never start
        // below 0.
        let charge = self.player.statuses.get(Status::Energized);
        if charge != 0 {
            self.apply_status(Combatant::Player, Status::Energized, -charge);
        }
        self.player.energy =
            (self.energy_per_turn() + charge + mem::take(&mut self.relic_energy)).max(0);
        self.events.push(Event::EnergyChanged {
            energy: self.player.energy,
        });
        self.each_relic(|r, c| r.on_turn_start(c));
        self.reset_mush_hurt();
        let dawn = self.player.statuses.get(Status::Dawnward);
        if dawn > 0 {
            self.events.push(Event::PowerTriggered {
                status: Status::Dawnward,
            });
            self.gain_block(Combatant::Player, dawn);
        }
        let bracing = self.player.statuses.get(Status::Bracing);
        if bracing > 0 {
            self.events.push(Event::PowerTriggered {
                status: Status::Bracing,
            });
            self.apply_status(Combatant::Player, Status::Bracing, -bracing);
            self.gain_block(Combatant::Player, bracing);
        }
        let miasma = self.player.statuses.get(Status::Miasma);
        if miasma > 0 {
            self.events.push(Event::PowerTriggered {
                status: Status::Miasma,
            });
            let living = self.living_enemies();
            let poison = if living.is_empty() {
                miasma
            } else {
                self.poison_with_relics(miasma)
            };
            for i in living {
                self.apply_status(Combatant::Enemy(i), Status::Poison, poison);
            }
        }
        let mut draw = HAND_SIZE as i32;
        for id in self.relics.clone() {
            draw += id.def().bonus_draw(self);
        }
        // Torpor and its kin, from the turn before.
        // Still Water: fewer cards every turn (never below none).
        draw -= self.player.statuses.get(Status::StillWater).max(0);
        let draw = (draw.max(0) as u32).saturating_sub(mem::take(&mut self.draw_penalty));
        self.draw_cards(draw);
        // Powers that act on the fresh hand.
        let powers: Vec<(Status, i32)> = self.player.statuses.iter().collect();
        for (status, stacks) in powers {
            status.spec().on_hand_drawn(self, stacks);
        }
        self.phase = Phase::PlayerTurn;
    }

    fn enemy_act(&mut self, i: usize) {
        let mv: EnemyMove = self.enemies[i].intent;
        self.events.push(Event::EnemyActed { enemy: i, mv });
        for effect in mv.effects() {
            // Thorns can kill the attacker mid-move; a dead enemy does nothing more.
            if !self.enemies[i].is_alive() {
                break;
            }
            self.run_effect(Combatant::Enemy(i), effect, &[]);
        }
        // An attack spends the Power it was charged with; a move that hits nothing does not.
        let power = self.enemies[i].statuses.get(Status::Power);
        if power != 0
            && mv
                .effects()
                .iter()
                .any(|e| matches!(e, Effect::Damage { .. }))
        {
            self.apply_status(Combatant::Enemy(i), Status::Power, -power);
        }
    }

    /// What an enemy's move effect does: it hits, shields, and debuffs you, buffs itself
    /// and its allies, and clogs your deck.
    fn enemy_effect(&mut self, i: usize, effect: Effect) {
        match effect {
            Effect::Damage { amount, hits } => {
                for _ in 0..hits {
                    if self.player.hp <= 0 || !self.enemies[i].is_alive() {
                        break;
                    }
                    // Power: every hit of the move deals that much extra.
                    let power = self.enemies[i].statuses.get(Status::Power);
                    let d = calc_attack(
                        amount + power,
                        &self.enemies[i].statuses,
                        &self.player.statuses,
                    );
                    self.enemy_attack_hit(i, d);
                }
            }
            Effect::Block(n) => self.gain_block(Combatant::Enemy(i), n),
            Effect::Apply { status, amount } => {
                // Enemies can only drain your Strength so far, or a long fight
                // ends with attacks that do nothing.
                let amount = if status == Status::Strength && amount < 0 {
                    amount
                        .max(MIN_STRENGTH_FROM_ENEMIES - self.player.statuses.get(status))
                        .min(0)
                } else {
                    amount
                };
                if amount != 0 {
                    self.apply_status(Combatant::Player, status, amount)
                }
            }
            Effect::ApplySelf { status, amount } => {
                // Power is charged up to `amount`, not piled on.
                let amount = if status == Status::Power {
                    amount - self.enemies[i].statuses.get(status)
                } else {
                    amount
                };
                if amount != 0 {
                    self.apply_status(Combatant::Enemy(i), status, amount)
                }
            }
            Effect::ApplyAllies { status, amount } => {
                for j in self.living_enemies() {
                    if j != i {
                        self.apply_status(Combatant::Enemy(j), status, amount);
                    }
                }
            }
            Effect::AddToDiscard { card, count } => {
                for _ in 0..count {
                    let made = self.new_card(card);
                    self.discard.push(made);
                    self.events.push(Event::CardAdded { card: made });
                }
            }
            Effect::Custom(custom, arg) => (custom.run)(self, Combatant::Enemy(i), &[], arg),
            other => self.misfire("an enemy move cannot do that", &other),
        }
    }

    // ---- effects --------------------------------------------------------

    /// An effect ran for someone who cannot do it. Debug builds panic; a release build
    /// logs an [`Event::Misfire`] so it is not a silent no-op.
    fn misfire(&mut self, what: &'static str, effect: &Effect) {
        debug_assert!(false, "{what}: {effect:?}");
        self.events.push(Event::Misfire { what });
    }

    /// Run a card's effect (you act).
    fn resolve_effect(&mut self, effect: Effect, targets: &[usize]) {
        self.run_effect(Combatant::Player, effect, targets);
    }

    /// Run one effect for whoever acts: you with a card, or an enemy with a move.
    fn run_effect(&mut self, source: Combatant, effect: Effect, targets: &[usize]) {
        if let Combatant::Enemy(i) = source {
            return self.enemy_effect(i, effect);
        }
        match effect {
            Effect::Custom(custom, arg) => (custom.run)(self, source, targets, arg),
            Effect::ApplyAllies { .. } | Effect::AddToDiscard { .. } => {
                self.misfire("only an enemy move can do that", &effect)
            }
            Effect::MushAttack {
                amount,
                hp_multiplier,
                hits,
            } => {
                self.mush_attack(amount, hp_multiplier, hits, targets);
            }
            Effect::GrowMush(n) => self.grow_mush(n),
            Effect::HealMush(n) => self.heal_mush(n, true),
            Effect::HealMushFully => {
                if let Some(mush) = self.mush {
                    self.heal_mush(mush.max_hp - mush.hp, true);
                }
            }
            Effect::RemoveMush => self.remove_mush(),
            Effect::Apply {
                status: Status::Spore,
                amount,
            } => {
                for &i in targets {
                    self.apply_spore(i, amount);
                }
            }
            Effect::Damage { amount, hits } => {
                for &t in targets {
                    // Spore adds to every hit, read once; it halves after the last.
                    let spore = self.enemies[t].statuses.get(Status::Spore);
                    for _ in 0..hits {
                        if !self.enemies[t].is_alive() {
                            break;
                        }
                        let extra = self.bonus_damage;
                        let d = calc_attack(
                            amount + extra + spore,
                            &self.player.statuses,
                            &self.enemies[t].statuses,
                        );
                        self.spend_ward(t, d);
                        let lost = self.hit(Combatant::Enemy(t), d, false);
                        if !self.enemies[t].is_alive() {
                            self.card_killed = true;
                        }
                        self.fangs_bite(t, lost);
                        if self.mush().is_none() {
                            self.reflect_thorns(t);
                        }
                        if self.player.hp <= 0 {
                            return;
                        }
                    }
                    if spore > 0 && self.enemies[t].is_alive() {
                        self.apply_status(Combatant::Enemy(t), Status::Spore, spore / 2 - spore);
                    }
                    self.recoil_on_mush(t);
                }
            }
            Effect::DamageFromStatus {
                status,
                multiplier,
                base: flat,
            } => {
                for &t in targets {
                    if !self.enemies[t].is_alive() {
                        continue;
                    }
                    let base = self.enemies[t].statuses.get(status) * multiplier + flat;
                    if base <= 0 {
                        continue;
                    }
                    let extra = self.bonus_damage;
                    let d = calc_attack(
                        base + extra,
                        &self.player.statuses,
                        &self.enemies[t].statuses,
                    );
                    self.spend_ward(t, d);
                    let lost = self.hit(Combatant::Enemy(t), d, false);
                    self.fangs_bite(t, lost);
                    if self.mush().is_none() {
                        self.reflect_thorns(t);
                    }
                    self.recoil_on_mush(t);
                }
            }
            Effect::DoubleStatus { status } => {
                for &t in targets {
                    let current = self.enemies[t].statuses.get(status);
                    if self.enemies[t].is_alive() && current > 0 {
                        self.apply_status(Combatant::Enemy(t), status, current);
                    }
                }
            }
            Effect::AddToHand { card, count } => {
                for _ in 0..count {
                    self.add_to_hand(card);
                }
            }
            Effect::DiscardRandom(n) => {
                for _ in 0..n {
                    if self.hand.is_empty() {
                        break;
                    }
                    let idx = self.rng_shuffle.below(self.hand.len() as u32) as usize;
                    self.discard_from_hand(idx);
                }
            }
            Effect::Block(n) => self.gain_block(Combatant::Player, n),
            Effect::Apply { status, amount } => {
                let mut amount = amount;
                if status == Status::Poison && !targets.is_empty() {
                    amount = self.poison_with_relics(amount);
                }
                for &t in targets {
                    if self.enemies[t].is_alive() {
                        self.apply_status(Combatant::Enemy(t), status, amount);
                    }
                }
            }
            Effect::ApplySelf { status, amount } => {
                self.apply_status(Combatant::Player, status, amount)
            }
            Effect::Draw(n) => self.draw_cards(n),
            Effect::EnergyNext(n) => self.apply_status(Combatant::Player, Status::Energized, n),
            Effect::CutNextCard { amount } => self.next_card_cut += amount,
            Effect::CutCostHand { amount } => {
                for uid in self.hand.iter().map(|c| c.uid).collect::<Vec<_>>() {
                    self.cut_cost(uid, amount, CostUntil::EndOfTurn);
                }
            }
            Effect::CutCostRandom { amount } => self.cut_random_in_hand(amount),
            Effect::Energy(n) => {
                self.player.energy += n;
                self.events.push(Event::EnergyChanged {
                    energy: self.player.energy,
                });
            }
            Effect::Discard(n) => self.pending_discard += n,
            Effect::TakeDamage(n) => {
                self.hit(Combatant::Player, n, false);
            }
            Effect::LoseHp(n) => {
                self.hit(Combatant::Player, n, true);
            }
            Effect::DrawLess(n) => self.draw_penalty += n,
            Effect::Pin(n) => self.apply_status(Combatant::Player, Status::Pin, n),
            Effect::Borrow { energy, debt } => {
                self.player.energy += energy;
                self.events.push(Event::EnergyChanged {
                    energy: self.player.energy,
                });
                self.apply_status(Combatant::Player, Status::Debt, debt);
            }
            Effect::Owe(n) => self.apply_status(Combatant::Player, Status::Debt, n),
        }
    }

    /// Make a random card in hand that costs something cost less until the end of the turn.
    pub(crate) fn cut_random_in_hand(&mut self, amount: i32) {
        let worth_cutting: Vec<u32> = self
            .hand
            .iter()
            .filter(|c| !c.def().unplayable && self.cost_of(c) > 0)
            .map(|c| c.uid)
            .collect();
        if !worth_cutting.is_empty() {
            let at = self.rng_shuffle.below(worth_cutting.len() as u32) as usize;
            self.cut_cost(worth_cutting[at], amount, CostUntil::EndOfTurn);
        }
    }

    pub(crate) fn draw_cards(&mut self, n: u32) {
        for _ in 0..n {
            if self.hand.len() >= MAX_HAND {
                if !self.draw.is_empty() || !self.discard.is_empty() {
                    self.events.push(Event::HandFull);
                }
                break;
            }
            if self.draw.is_empty() {
                if self.discard.is_empty() {
                    break;
                }
                self.draw = mem::take(&mut self.discard);
                self.rng_shuffle.shuffle(&mut self.draw);
                self.events.push(Event::Shuffled);
                self.each_relic(|r, c| r.on_shuffle(c));
            }
            let card = self.draw.pop().expect("draw pile refilled above");
            self.hand.push(card);
            self.events.push(Event::CardDrawn { card });
            // Mortuary Bell: some cards are exhausted the moment you draw them.
            let def = card.def();
            let eater = self
                .relics
                .iter()
                .copied()
                .find(|r| r.def().exhausts_drawn(&def));
            if let Some(relic) = eater {
                self.hand.pop();
                self.relic_triggered(relic);
                self.exhaust_card(card);
            }
        }
    }

    // ---- primitives -----------------------------------------------------

    fn parts(&mut self, who: Combatant) -> (&mut i32, &mut i32, &mut Statuses) {
        match who {
            Combatant::Player => {
                let p = &mut self.player;
                (&mut p.hp, &mut p.block, &mut p.statuses)
            }
            Combatant::Enemy(i) => {
                let e = &mut self.enemies[i];
                (&mut e.hp, &mut e.block, &mut e.statuses)
            }
        }
    }

    fn statuses(&self, who: Combatant) -> &Statuses {
        match who {
            Combatant::Player => &self.player.statuses,
            Combatant::Enemy(i) => &self.enemies[i].statuses,
        }
    }

    /// Deal `amount` damage. Unblockable damage (poison) skips block.
    /// Returns the HP actually lost.
    pub(crate) fn hit(&mut self, target: Combatant, amount: i32, unblockable: bool) -> i32 {
        self.hit_with(target, amount, unblockable, true)
    }

    /// [`Combat::hit`]. `reducible` says whether relics that shave hits (Pewter Rod) may
    /// do so: not when the hit has been shaved already on its way here.
    fn hit_with(
        &mut self,
        target: Combatant,
        amount: i32,
        unblockable: bool,
        reducible: bool,
    ) -> i32 {
        let (_, block, _) = self.parts(target);
        let blocked = if unblockable { 0 } else { amount.min(*block) };
        *block -= blocked;
        let mut hp_loss = amount - blocked;
        if target == Combatant::Player {
            // Relics shave the whole hit first; only then does it take what HP is left
            // (clamping first let Pewter Rod keep you alive through a killing hit).
            hp_loss = self.player_hp_loss(hp_loss, reducible && !unblockable);
            hp_loss = self.last_stand(hp_loss);
        }
        let (hp, _, _) = self.parts(target);
        let was_alive = *hp > 0;
        hp_loss = hp_loss.min(*hp);
        let (hp, _, _) = self.parts(target);
        *hp -= hp_loss;
        let hp_left = *hp;
        self.events.push(Event::Damage {
            target,
            amount,
            blocked,
            hp_loss,
            hp_left,
        });
        if let Combatant::Enemy(enemy) = target {
            self.turn_damage += hp_loss;
            self.best_turn_damage = self.best_turn_damage.max(self.turn_damage);
            if hp_left == 0 {
                // Only the hit that kills it counts: a corpse does not die again.
                if was_alive {
                    self.events.push(Event::EnemyDied { enemy });
                    self.kills += 1;
                    self.on_enemy_died(enemy);
                }
            } else {
                self.update_phase(enemy);
            }
        }
        hp_loss
    }

    /// Fangs: a hit of yours that got past Block poisons what it hit.
    fn fangs_bite(&mut self, enemy: usize, hp_lost: i32) {
        let fangs = self.player.statuses.get(Status::Fangs);
        if fangs > 0 && hp_lost > 0 && self.enemies[enemy].is_alive() {
            self.events.push(Event::PowerTriggered {
                status: Status::Fangs,
            });
            let poison = self.poison_with_relics(fangs);
            self.apply_status(Combatant::Enemy(enemy), Status::Poison, poison);
        }
    }

    /// How much Poison you really apply, once relics like Adder Fang have had their say.
    /// For anything you do: cards, and powers like Miasma and Fangs alike.
    pub(crate) fn poison_with_relics(&mut self, amount: i32) -> i32 {
        let mut amount = amount;
        for id in self.relics.clone() {
            amount = id.def().on_apply_poison(self, amount);
        }
        amount
    }

    /// Everything that happens when an enemy dies.
    fn on_enemy_died(&mut self, dead: usize) {
        // A stolen card goes back to its owner.
        if let Some(card) = self.enemies[dead].stolen.take() {
            self.discard.push(card);
            self.events.push(Event::CardReturned { card });
        }
        let tally = self.player.statuses.get(Status::Tally);
        if tally > 0 && !self.enemies[dead].minion {
            self.events.push(Event::PowerTriggered {
                status: Status::Tally,
            });
            self.apply_status(Combatant::Player, Status::Strength, tally);
        }
        self.each_relic(|r, c| r.on_enemy_death(c, dead));
        let spec = self.enemies[dead].kind.spec();
        spec.on_death(self, dead);
    }

    /// Whatever an enemy does when it is hurt and lives on (a boss growing stronger).
    fn update_phase(&mut self, i: usize) {
        let spec = self.enemies[i].kind.spec();
        spec.on_hurt(self, i);
    }

    /// A hit of yours (a card or Mush) lands on a warded enemy: it uses up one Ward. The damage
    /// was already cut to 1 by [`calc_attack`].
    pub(crate) fn spend_ward(&mut self, enemy: usize, damage: i32) {
        if damage > 0 && self.enemies[enemy].statuses.get(Status::Ward) > 0 {
            self.apply_status(Combatant::Enemy(enemy), Status::Ward, -1);
        }
    }

    /// Thorns: attacking this enemy hurts you (your Block soaks it up).
    fn reflect_thorns(&mut self, t: usize) {
        let thorns = self.enemies[t].statuses.get(Status::Thorns);
        if thorns > 0 && self.player.hp > 0 {
            self.hit(Combatant::Player, thorns, false);
        }
    }

    fn ai_ctx(&self, i: usize) -> AiCtx {
        let e = &self.enemies[i];
        AiCtx {
            turns: e.turns,
            hp: e.hp,
            max_hp: e.max_hp,
            holding: e.stolen.is_some(),
            free_slots: self.free_slots(),
        }
    }

    /// Dead slots nothing is already about to fill.
    fn free_slots(&self) -> usize {
        self.enemies
            .iter()
            .enumerate()
            .filter(|(i, e)| !e.is_alive() && !self.pending_spawns.iter().any(|(s, ..)| s == i))
            .count()
    }

    /// A free place for an extra spawn: an empty slot, else a new one if the
    /// field is not yet full.
    pub(crate) fn extra_slot(&self) -> Option<usize> {
        if let Some(i) = self.free_slot() {
            return Some(i);
        }
        let len = self.enemies.len();
        let appended = self
            .pending_spawns
            .iter()
            .filter(|(s, ..)| *s >= len)
            .count();
        (len + appended < MAX_ENEMIES).then_some(len + appended)
    }

    fn is_stunned(&self, i: usize) -> bool {
        self.enemies[i].statuses.get(Status::Stunned) > 0
    }

    pub(crate) fn free_slot(&self) -> Option<usize> {
        (0..self.enemies.len()).find(|i| {
            !self.enemies[*i].is_alive() && !self.pending_spawns.iter().any(|(s, ..)| s == i)
        })
    }

    /// Bring the waiting spawns into their slots.
    fn flush_spawns(&mut self) {
        for (slot, kind, minion) in mem::take(&mut self.pending_spawns) {
            if slot < self.enemies.len() && self.enemies[slot].is_alive() {
                continue;
            }
            let (lo, hi) = kind.hp_range();
            let hp = self.rng_ai.range(lo, hi);
            let mut enemy = Enemy {
                kind,
                hp,
                max_hp: hp,
                block: 0,
                statuses: start_statuses(kind),
                intent: kind.first_move(&mut self.rng_ai),
                turns: 0,
                stolen: None,
                phase: 1,
                minion,
            };
            if minion {
                enemy.statuses.add(Status::Minion, 1);
            }
            if slot < self.enemies.len() {
                self.enemies[slot] = enemy;
            } else {
                // A new place on the field, past the last one.
                self.enemies.push(enemy);
            }
            self.events.push(Event::EnemySpawned { enemy: slot, kind });
            let intent = self.enemies[slot].intent;
            self.events.push(Event::EnemyIntent {
                enemy: slot,
                mv: intent,
            });
            // Whatever just appeared sits out its first turn.
            self.apply_status(Combatant::Enemy(slot), Status::Stunned, 1);
        }
    }

    pub(crate) fn gain_block(&mut self, who: Combatant, base: i32) {
        let amount = calc_block(base, self.statuses(who));
        let (_, block, _) = self.parts(who);
        *block += amount;
        self.events.push(Event::BlockGained { who, amount });
    }

    pub(crate) fn apply_status(&mut self, who: Combatant, status: Status, delta: i32) {
        let (_, _, statuses) = self.parts(who);
        let total = statuses.add(status, delta);
        self.events.push(Event::StatusChanged {
            who,
            status,
            delta,
            total,
        });
    }

    fn tick_poison(&mut self, who: Combatant) {
        let poison = self.statuses(who).get(Status::Poison);
        if poison > 0 {
            self.hit(who, poison, true);
            self.apply_status(who, Status::Poison, -1);
        }
    }

    /// Duration statuses lose a stack at the end of their owner's turn.
    fn decay(&mut self, who: Combatant) {
        for status in TIMED {
            if self.statuses(who).get(status) > 0 {
                self.apply_status(who, status, -1);
            }
        }
    }

    /// With the last of the non-minions gone, the minions run away. Returns
    /// true if any did (the fight is won).
    fn minions_flee(&mut self) -> bool {
        if self.enemies.iter().any(|e| e.is_alive() && !e.minion) {
            return false;
        }
        let fleeing = self.living_enemies();
        for &i in &fleeing {
            self.enemies[i].hp = 0;
            if let Some(card) = self.enemies[i].stolen.take() {
                self.discard.push(card);
                self.events.push(Event::CardReturned { card });
            }
            self.events.push(Event::EnemyFled { enemy: i });
        }
        !fleeing.is_empty()
    }

    /// Settle win/loss. Returns true if combat is over.
    fn check_end(&mut self) -> bool {
        self.flush_spawns();
        if self.is_over() {
            return true;
        }
        if self.player.hp <= 0 {
            self.phase = Phase::Lost;
            self.events.push(Event::Defeat);
            true
        } else if self.enemies.iter().all(|e| !e.is_alive()) || self.minions_flee() {
            self.phase = Phase::Won;
            self.events.push(Event::Victory);
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod debt_tests;
#[cfg(test)]
mod incense_tests;
#[cfg(test)]
mod pin_tests;
#[cfg(test)]
mod relic_fx_tests;
