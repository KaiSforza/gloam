//! The commands of a player who names things by the numbers a list shows: hand card 2,
//! enemy 1, incense slot 3, option 4, node 1. Numbers start at 1, as they are listed.
//!
//! Each command has a `check_*` (does the game take it now? the [`Refusal`] says why not,
//! in the order the game has always asked) and a `*_numbered` that does it. The words of a
//! refusal are the driver's; the rules behind it are here, so every driver (a text
//! harness, a key-driven screen) refuses the same things.

use super::{IncenseAct, IncenseTry, Mode, Screen, Session};
use crate::combat_session::{CombatSession, OFFERS};
use crate::command::{CombatCommand, Command};
use crate::event::GameEvent;
use gloam_core::character::Character;
use gloam_core::combat::Phase;
use gloam_core::incense::{IncenseId, Reach, SLOTS};
use gloam_core::seed::Seed;

/// What a fight waits for, when it is not simply the player's turn to play.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Awaiting {
    /// One of [`OFFERS`] cards offered by an incense, to take.
    Offer,
    /// A card of the hand to pick (Etching Needle).
    Card,
    /// An incense to pick (Second Breath).
    Incense,
    /// Cards of the hand to keep as the turn ends (Pin): `pick H` marks or unmarks one,
    /// `end` keeps the marked ones.
    Keep,
}

/// What kind of answer a command is to a fight's prompt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    /// Taking an offered card (or a line of a screen).
    Choose,
    /// Picking a card or an incense.
    Pick,
    /// Ending the turn (which, while keeping cards, is saying the marked ones are enough).
    End,
    /// Anything else.
    Other,
}

/// `play` and `discard` use the same input; the verb says which one is meant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlayVerb {
    Play,
    Discard,
}

/// What a `pick` picks, by what the game asks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PickWhat {
    Card,
    Incense,
}

/// What is done with an incense.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IncenseUse {
    Burn,
    Throw,
    Drop,
}

/// A line of a screen that a word names, so that numbers moving as lines are taken can't
/// pick the wrong one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineName {
    /// Quick Play: confirm the pool.
    Done,
    Gold,
    Card,
    Incense,
    Relic,
    /// Proceed, leave, onward, back out of the cards.
    Leave,
}

/// Why a command is not taken now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    NotInFight,
    /// The fight waits for something else first.
    Prompt(Awaiting),
    FightOver,
    FightNotOver,
    /// The game asks for a card to discard: `play` is not it.
    WaitingForDiscard,
    NothingToDiscard,
    /// No such card to play or discard (`size` cards in hand).
    NoCardToPlay {
        hand: usize,
        size: usize,
    },
    /// No such card to pick.
    NoHandCard {
        hand: usize,
        size: usize,
    },
    /// Cards that cost Energy could still be played: their numbers and names.
    CardsLeft {
        cards: Vec<(usize, String)>,
        energy: i32,
    },
    NotOnMap,
    NoSuchNode {
        count: usize,
    },
    /// An offered card is 1 to [`OFFERS`].
    OfferRange,
    ChooseOnMap,
    ChooseInFight,
    NoSuchOption {
        count: usize,
    },
    NothingToPick,
    /// An incense slot is 1 to [`SLOTS`].
    SlotRange,
    EmptySlot {
        slot: usize,
    },
    /// Aimed at Mush: it can't be picked again.
    AllyPick(IncenseId),
    /// A thrown incense can't be burned.
    IsThrown(IncenseId),
    /// A burned incense can't be thrown.
    IsBurned(IncenseId),
    NotInShop,
    NoGrayCard {
        n: usize,
    },
}

/// Why aiming at a target failed (the aim is cancelled).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AimError {
    /// There are several enemies and none was named. `living` are their places from 0.
    Needed { living: Vec<usize> },
    /// The enemy named is not alive or not there.
    NotThere { living: Vec<usize> },
}

/// How a run is going.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Won,
    Lost,
    Ongoing,
}

/// How the run is going, or how it ended: what a result line says.
#[derive(Clone, Debug)]
pub struct Summary {
    pub outcome: Outcome,
    pub seed: Seed,
    pub character: Character,
    pub act: u32,
    /// In a fight the fight's HP (it counts before the run learns it), never below 0.
    pub hp: i32,
    pub max_hp: i32,
    /// `None` in Quick Play: gold is not given or used there.
    pub gold: Option<i32>,
    pub deck: usize,
    pub relics: usize,
    pub rooms: u32,
    pub enemies: u32,
    pub elites: u32,
    pub bosses: u32,
    /// The score without the speed bonus: no clock runs for a driver with no screen.
    pub score: i64,
    /// The fight's HP as it is, when a fight is on screen (not clamped).
    pub fight_hp: Option<i32>,
    /// No run is going on any more (it was left, or won and recorded).
    pub over: bool,
    /// The run is lost (the player is dead).
    pub dead: bool,
}

impl Session {
    /// Whether a run is going on (not the menus, and not a run that was left).
    pub fn in_run(&self) -> bool {
        self.mode == Mode::Run
    }

    fn fight(&self) -> Result<&CombatSession, Refusal> {
        self.combat.as_ref().ok_or(Refusal::NotInFight)
    }

    /// What the fight waits for, if it waits for more than a play.
    pub fn awaiting(&self) -> Option<Awaiting> {
        let ui = self.combat.as_ref()?;
        if ui.offered().is_some() {
            Some(Awaiting::Offer)
        } else if matches!(ui.combat.phase, Phase::PickingCard { .. }) {
            Some(Awaiting::Card)
        } else if ui.combat.phase == Phase::PickingIncense {
            Some(Awaiting::Incense)
        } else if matches!(ui.combat.phase, Phase::Keeping { .. }) {
            Some(Awaiting::Keep)
        } else {
            None
        }
    }

    /// Refuse a command that is not the answer to what the fight asks.
    pub fn check_prompt(&self, answer: Answer) -> Result<(), Refusal> {
        match (self.awaiting(), answer) {
            (Some(Awaiting::Offer), Answer::Choose) => Ok(()),
            (Some(Awaiting::Card | Awaiting::Incense), Answer::Pick) => Ok(()),
            (Some(Awaiting::Keep), Answer::Pick | Answer::End) => Ok(()),
            (Some(what), _) => Err(Refusal::Prompt(what)),
            (None, _) => Ok(()),
        }
    }

    /// Whether hand card `hand` can be played (or discarded) now.
    pub fn check_play(&self, verb: PlayVerb, hand: usize) -> Result<(), Refusal> {
        let discarding = self
            .fight()
            .is_ok_and(|ui| matches!(ui.combat.phase, Phase::Discarding { .. }));
        match (verb, discarding) {
            (PlayVerb::Play, true) => return Err(Refusal::WaitingForDiscard),
            (PlayVerb::Discard, false) => return Err(Refusal::NothingToDiscard),
            _ => {}
        }
        let ui = self.fight()?;
        if ui.is_over() {
            return Err(Refusal::FightOver);
        }
        let size = ui.combat.hand.len();
        if hand == 0 || hand > size {
            return Err(Refusal::NoCardToPlay { hand, size });
        }
        Ok(())
    }

    /// Whether the turn can be ended.
    pub fn check_end(&self) -> Result<(), Refusal> {
        if self.fight()?.is_over() {
            return Err(Refusal::FightOver);
        }
        Ok(())
    }

    /// Refuse when cards that cost Energy could still be played: ending the turn would lose
    /// them. Ending anyway is a plain choice, but it should be one: that is the driver's
    /// policy, not asking this.
    pub fn check_unspent(&self) -> Result<(), Refusal> {
        let c = &self.fight()?.combat;
        // The turn is over already when the game asks what to keep.
        if matches!(c.phase, Phase::Keeping { .. }) {
            return Ok(());
        }
        let cards: Vec<(usize, String)> = (0..c.hand.len())
            .filter(|&i| c.can_play(i) && c.cost_of(&c.hand[i]) > 0)
            .map(|i| (i + 1, c.hand[i].def().display_name()))
            .collect();
        if cards.is_empty() {
            Ok(())
        } else {
            Err(Refusal::CardsLeft {
                cards,
                energy: c.player.energy,
            })
        }
    }

    /// Whether a finished fight can be left.
    pub fn check_continue(&self) -> Result<(), Refusal> {
        if !self.fight()?.is_over() {
            return Err(Refusal::FightNotOver);
        }
        Ok(())
    }

    /// Whether map node `n` (of [`Session::available_nodes`]) can be entered.
    pub fn check_node(&self, n: usize) -> Result<(), Refusal> {
        if self.screen() != Screen::Map {
            return Err(Refusal::NotOnMap);
        }
        let count = self.available_nodes().len();
        if n == 0 || n > count {
            return Err(Refusal::NoSuchNode { count });
        }
        Ok(())
    }

    /// Whether option `n` can be chosen: an offered card in a fight that offers, else a line
    /// of a screen that has lines.
    pub fn check_choose(&self, n: usize) -> Result<(), Refusal> {
        if self
            .combat
            .as_ref()
            .is_some_and(|ui| ui.offered().is_some())
        {
            if n == 0 || n > OFFERS {
                return Err(Refusal::OfferRange);
            }
            return Ok(());
        }
        match self.screen() {
            Screen::Map => return Err(Refusal::ChooseOnMap),
            Screen::Combat => return Err(Refusal::ChooseInFight),
            _ => {}
        }
        let count = self.entries().len();
        if n == 0 || n > count {
            return Err(Refusal::NoSuchOption { count });
        }
        Ok(())
    }

    /// What `pick n` would pick, if the game asks for a pick and `n` is there.
    pub fn check_pick(&self, n: usize) -> Result<PickWhat, Refusal> {
        let ui = self.fight()?;
        if ui.combat.phase == Phase::PickingIncense {
            let id = self.held(n)?;
            if id.reach() == Reach::Ally {
                return Err(Refusal::AllyPick(id));
            }
            return Ok(PickWhat::Incense);
        }
        if !matches!(
            ui.combat.phase,
            Phase::PickingCard { .. } | Phase::Keeping { .. }
        ) {
            return Err(Refusal::NothingToPick);
        }
        let size = ui.combat.hand.len();
        if n == 0 || n > size {
            return Err(Refusal::NoHandCard { hand: n, size });
        }
        Ok(PickWhat::Card)
    }

    /// The incense in `slot`.
    fn held(&self, slot: usize) -> Result<IncenseId, Refusal> {
        if slot == 0 || slot > SLOTS {
            return Err(Refusal::SlotRange);
        }
        self.incense_held()[slot - 1].ok_or(Refusal::EmptySlot { slot })
    }

    /// Whether the incense in `slot` can be burned, thrown or dropped as asked. (Whether it
    /// is the enemies' turn is for [`Session::incense_numbered`] to say.)
    pub fn check_incense(&self, slot: usize, how: IncenseUse) -> Result<(), Refusal> {
        let id = self.held(slot)?;
        if how == IncenseUse::Drop {
            return Ok(());
        }
        if self.fight()?.is_over() {
            return Err(Refusal::FightOver);
        }
        match (id.reach().is_thrown(), how) {
            (true, IncenseUse::Burn) => Err(Refusal::IsThrown(id)),
            (false, IncenseUse::Throw) => Err(Refusal::IsBurned(id)),
            _ => Ok(()),
        }
    }

    /// What the lines of this screen are, as a key: two keys are the same when the
    /// numbers `choose N` takes still name the same things. A driver that runs several
    /// commands without showing the screen in between uses it to tell that a number it was
    /// given is out of date.
    pub fn lines_key(&self) -> Vec<String> {
        self.entries()
            .iter()
            .map(|e| format!("{:?}|{}|{:?}|{}", e.choice, e.title, e.price, e.enabled))
            .collect()
    }

    /// The number of the line on this screen that `name` names.
    pub fn named_line(&self, name: LineName) -> Option<usize> {
        let wanted = |c: Command| match name {
            LineName::Done => matches!(c, Command::PoolConfirm),
            LineName::Gold => matches!(c, Command::Gold | Command::RewardGoldInstead),
            LineName::Card => matches!(c, Command::RewardCards),
            LineName::Incense => matches!(c, Command::RewardIncense),
            LineName::Relic => matches!(c, Command::RewardRelic),
            LineName::Leave => matches!(
                c,
                Command::Proceed
                    | Command::Leave
                    | Command::NextAct
                    | Command::CloseCards
                    | Command::BackFromPick
            ),
        };
        self.entries()
            .iter()
            .position(|e| wanted(e.choice))
            .map(|i| i + 1)
    }

    /// The number of the line that buys the shop's gray card `n`.
    pub fn gray_line(&self, n: usize) -> Result<usize, Refusal> {
        if self.screen() != Screen::Shop {
            return Err(Refusal::NotInShop);
        }
        self.entries()
            .iter()
            .position(|e| n > 0 && e.choice == Command::BuyGray(n - 1))
            .map(|i| i + 1)
            .ok_or(Refusal::NoGrayCard { n })
    }

    // ---- doing -----------------------------------------------------------------

    /// Aim what waits for a target (a card, or an incense being thrown) at enemy `target`,
    /// or at the only one alive when none is named, and let it go. Nothing waiting: nothing
    /// to do. A refusal cancels the aim.
    pub fn aim(&mut self, target: Option<usize>) -> Result<(), AimError> {
        if let Some(pick) = self.aim_at(target)? {
            self.apply(Command::Combat(CombatCommand::Target(pick)));
            self.apply(Command::Combat(CombatCommand::ConfirmTarget));
        }
        Ok(())
    }

    /// Which enemy (from 0) what waits for a target is aimed at, for a driver that points
    /// and lets go itself (a screen with a cursor): `None` when nothing waits. A refusal
    /// cancels the aim, as [`Session::aim`] does.
    pub fn aim_at(&mut self, target: Option<usize>) -> Result<Option<usize>, AimError> {
        let Some(ui) = self.combat.as_ref() else {
            return Ok(None);
        };
        if ui.targeting.is_none() {
            return Ok(None);
        }
        let living = ui.combat.living_enemies();
        match (target, living.as_slice()) {
            (Some(t), _) if t >= 1 && living.contains(&(t - 1)) => Ok(Some(t - 1)),
            (None, [only]) => Ok(Some(*only)),
            (Some(_), _) => {
                self.apply(Command::Combat(CombatCommand::CancelTargeting));
                Err(AimError::NotThere { living })
            }
            (None, _) => {
                self.apply(Command::Combat(CombatCommand::CancelTargeting));
                Err(AimError::Needed { living })
            }
        }
    }

    /// Play (while discarding, discard) hand card `hand`, aimed at enemy `target` when it
    /// needs one.
    pub fn play_numbered(&mut self, hand: usize, target: Option<usize>) -> Result<(), AimError> {
        let Some(index) = hand.checked_sub(1) else {
            return Ok(());
        };
        self.apply(Command::Combat(CombatCommand::Play(index)));
        // With "Confirm choices" on, the card now waits for a confirmation: a driver that
        // plays a numbered card means it, so it is confirmed here, as an aim is let go.
        if self
            .combat
            .as_ref()
            .is_some_and(|ui| ui.confirming.is_some())
        {
            self.apply(Command::Combat(CombatCommand::ConfirmTarget));
        }
        // A card that is not aimed, that costs too much, or that is a discard leaves nothing
        // waiting for a target: aiming then does nothing.
        self.aim(target)
    }

    /// Enter map node `n`.
    pub fn enter_node_numbered(&mut self, n: usize) -> Vec<GameEvent> {
        match self.check_node(n) {
            Ok(()) => {
                let id = self.available_nodes()[n - 1];
                self.apply(Command::EnterNode(id))
            }
            Err(_) => Vec::new(),
        }
    }

    /// Take option `n`: an offered card in a fight that offers, else a line of the screen.
    /// A line that is shut says so in [`Session::notice`], as it does for a click.
    pub fn choose_numbered(&mut self, n: usize) -> Vec<GameEvent> {
        let Some(index) = n.checked_sub(1) else {
            return Vec::new();
        };
        if self
            .combat
            .as_ref()
            .is_some_and(|ui| ui.offered().is_some())
        {
            return self.apply(Command::Combat(CombatCommand::ChooseOffered(index)));
        }
        let events = self.choose(index).unwrap_or_default();
        // A text driver picks a card to remove in one action: select, then confirm.
        if self.removal_selected().is_some()
            && events
                .iter()
                .any(|e| matches!(e, GameEvent::PreviewShown(_)))
        {
            return self.choose(index).unwrap_or_default();
        }
        events
    }

    /// Pick hand card `n` while the game asks for a card.
    pub fn pick_card_numbered(&mut self, n: usize) -> Vec<GameEvent> {
        match n.checked_sub(1) {
            Some(index) => self.apply(Command::Combat(CombatCommand::PickCard(index))),
            None => Vec::new(),
        }
    }

    /// Do `act` from the menu of the incense in `slot`, the row that is it. A pending aim is
    /// put away first, as opening the menu does.
    pub fn incense_numbered(&mut self, slot: usize, act: IncenseAct) -> IncenseTry {
        let Some(slot) = slot.checked_sub(1) else {
            return IncenseTry::Missing;
        };
        self.apply(Command::Combat(CombatCommand::CancelTargeting));
        match self
            .incense_rows(slot)
            .iter()
            .position(|(row, ..)| *row == act)
        {
            Some(row) => self.incense_row(slot, row),
            None => IncenseTry::Missing,
        }
    }

    /// How the run is going, or how it ended.
    pub fn summary(&self) -> Summary {
        let run = &self.run;
        // In a fight the HP that counts is the fight itself; the run learns it when the fight
        // ends. A fight that is lost is a run that is lost, before it is left.
        let fight = self
            .combat
            .as_ref()
            .filter(|_| self.screen() == Screen::Combat);
        let hp = fight.map_or(run.hp, |ui| ui.combat.player.hp.max(0));
        let fight_lost = fight.is_some_and(|ui| ui.combat.phase == Phase::Lost);
        let outcome = if fight_lost || !self.in_run() || run.dead || run.won {
            if run.won { Outcome::Won } else { Outcome::Lost }
        } else {
            Outcome::Ongoing
        };
        let score = gloam_core::score::score_for(
            &run.stats,
            run.won,
            hp,
            u64::MAX / 2,
            run.bosses_to_win(),
        );
        Summary {
            outcome,
            seed: run.seed,
            character: run.character,
            act: run.act,
            hp,
            max_hp: run.max_hp,
            gold: (run.mode != gloam_core::run::RunMode::Quick).then_some(run.gold),
            deck: run.deck.len(),
            relics: run.relics.len(),
            rooms: run.stats.rooms,
            enemies: run.stats.enemies,
            elites: run.stats.elites,
            bosses: run.stats.bosses,
            score: score.total,
            fight_hp: fight.map(|ui| ui.combat.player.hp),
            over: !self.in_run(),
            dead: run.dead,
        }
    }

    // ---- reading what a command said -------------------------------------------

    /// How long the fight's log is, if there is a fight: take it before a command, and
    /// [`Session::log_since`] gives what the command added.
    pub fn log_len(&self) -> Option<usize> {
        self.combat.as_ref().map(|ui| ui.log.len())
    }

    /// The fight's log lines added since it was `from` long (none without a fight, or when
    /// `from` is not a length it had).
    pub fn log_since(&self, from: Option<usize>) -> &[String] {
        match (from, self.combat.as_ref()) {
            (Some(from), Some(ui)) if ui.log.len() >= from => &ui.log[from..],
            _ => &[],
        }
    }

    /// What each living enemy is about to do (nothing without a fight).
    pub fn enemy_intents(&self) -> crate::play_text::Intents {
        self.combat
            .as_ref()
            .map(|ui| crate::play_text::intents(&ui.combat))
            .unwrap_or_default()
    }
}
