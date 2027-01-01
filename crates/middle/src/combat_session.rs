//! The input half of a fight: which card is selected, targeting, and the text log.
//! All rules stay in `gloam_core::combat`.

use crate::text::{action_error_text, describe};
use gloam_core::card::{CardRef, Segment};
use gloam_core::combat::{Action, ActionError, Combat, Phase, PickPurpose};
use gloam_core::encounter::EncounterId;
use gloam_core::enemy::EnemyKind;
use gloam_core::event::Event;
use gloam_core::rewards::RoomKind;

const LOG_LIMIT: usize = 1000;

/// What the fight is waiting for, when it is not simply the player's turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PromptKind {
    /// A card is being aimed at an enemy.
    Aiming,
    /// A card that needs no target waits for the player to confirm it ("Confirm choices").
    Confirming,
    /// An incense is being thrown at an enemy.
    Throwing,
    /// A card must be discarded.
    Discarding,
    /// An incense must be picked (Second Breath).
    PickingIncense,
    /// A card of the hand must be picked (Etching Needle).
    PickingCard,
    /// One of three offered cards must be taken.
    Choosing,
    /// Up to Pin's number of cards of the hand are kept as the turn ends.
    Keeping,
}

/// A message for the state a fight waits in: a word for the state, and what is asked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Prompt {
    pub kind: PromptKind,
    /// The state in one word, as a label ("AIMING").
    pub tag: &'static str,
    /// What the player is asked to do, as a sentence without the keys that do it.
    pub text: String,
}

/// How many cards an incense offers.
pub const OFFERS: usize = 3;

/// What an attack of `per_hit` damage, `hits` times, takes off after `block` has soaked up
/// what it can.
pub fn damage_through_block(per_hit: i32, hits: u32, block: i32) -> i32 {
    (per_hit * hits as i32 - block).max(0)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Targeting {
    /// The card being aimed (meaningless while aiming an incense).
    pub hand_index: usize,
    /// Enemy index currently highlighted.
    pub cursor: usize,
    /// The incense slot being thrown, if it is an incense that is being aimed.
    pub incense: Option<usize>,
}

/// The fight, as a [`CombatSession`] holds it. Reading goes straight to the [`Combat`];
/// taking it mutably says first (`touch`) that a saved preview may be stale, so a write to
/// one of its public fields cannot skip that.
#[derive(Clone, Debug)]
pub struct Watched(Combat);

impl std::ops::Deref for Watched {
    type Target = Combat;
    fn deref(&self) -> &Combat {
        &self.0
    }
}

impl std::ops::DerefMut for Watched {
    fn deref_mut(&mut self) -> &mut Combat {
        self.0.touch();
        &mut self.0
    }
}

#[derive(Clone, Debug)]
pub struct CombatSession {
    pub combat: Watched,
    pub kind: RoomKind,
    pub encounter: EncounterId,
    pub selected: usize,
    /// Whether the selected card is being pointed at, by the mouse or a key. When it is
    /// not, no card is lifted and the whole hand rests. A front end reads it; selecting,
    /// moving the selection or playing a card from the hand sets it.
    pub focused: bool,
    pub targeting: Option<Targeting>,
    /// Whether every card that is played waits to be confirmed (the "Confirm choices"
    /// option). The session sets it before each command.
    pub confirm_cards: bool,
    /// The hand index of a card that needs no target and waits to be confirmed. Cards
    /// aimed at an enemy wait in `targeting` instead.
    pub confirming: Option<usize>,
    /// Which of the three offered cards is highlighted while choosing.
    pub offer_cursor: usize,
    pub log: Vec<String>,
    /// The kind in each enemy slot as the log last left it, so a line about a hit is
    /// worded with who was hit, not whoever took the slot afterwards.
    slot_kinds: Vec<EnemyKind>,
    /// Events not yet handed to the animator.
    events: Vec<Event>,
    /// Whether the run settles a Debt when this fight is won (not in Quick Play). The
    /// session sets it; without it the log says nothing of the debt.
    pub pays_debt: bool,
}

impl CombatSession {
    /// The fight, to write to its public fields (a test sets one up this way); writing
    /// through `ui.combat` does the same, and says the saved preview may be stale.
    pub fn combat_mut(&mut self) -> &mut Combat {
        &mut self.combat
    }

    pub fn new(mut combat: Combat, kind: RoomKind, encounter: EncounterId) -> CombatSession {
        let opening = combat.take_events();
        let mut ui = CombatSession {
            combat: Watched(combat),
            kind,
            encounter,
            selected: 0,
            focused: false,
            targeting: None,
            confirm_cards: false,
            confirming: None,
            offer_cursor: 0,
            log: vec![format!("{} bars the way.", encounter.name())],
            slot_kinds: Vec::new(),
            events: Vec::new(),
            pays_debt: true,
        };
        // Names as the fight opened, before anything has happened to them.
        ui.slot_kinds = ui.combat.enemies.iter().map(|e| e.kind).collect();
        ui.log_events(&opening);
        ui
    }

    pub fn is_over(&self) -> bool {
        self.combat.is_over()
    }

    /// Whether the fight still takes input: once it is over, only leaving it (
    /// [`Command::LeaveFight`](crate::command::Command::LeaveFight)) does anything.
    pub fn input_open(&self) -> bool {
        !self.is_over()
    }

    /// The events since the last call, for the animator.
    pub fn take_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }

    /// The events not yet handed to the animator, without handing them over.
    pub fn queued_events(&self) -> &[Event] {
        &self.events
    }

    fn log_events(&mut self, events: &[Event]) {
        self.events.extend_from_slice(events);
        let mut kinds = self.slot_kinds.clone();
        for e in events {
            if let Some(line) = describe(&kinds, e) {
                self.log.push(line);
            }
            // A newcomer takes its slot from here on.
            if let Event::EnemySpawned { enemy, kind } = e {
                if *enemy < kinds.len() {
                    kinds[*enemy] = *kind;
                } else {
                    kinds.push(*kind);
                }
            }
        }
        self.slot_kinds = kinds;
        let owed = self
            .combat
            .player
            .statuses
            .get(gloam_core::status::Status::Debt);
        if owed > 0 && self.pays_debt && events.contains(&Event::Victory) {
            self.log.push(crate::text::debt_due_line(owed));
        }
        if self.log.len() > LOG_LIMIT {
            let extra = self.log.len() - LOG_LIMIT;
            self.log.drain(..extra);
        }
    }

    fn clamp_selection(&mut self) {
        self.selected = self.selected.min(self.combat.hand.len().saturating_sub(1));
    }

    pub fn select(&mut self, index: usize) {
        self.selected = index.min(self.combat.hand.len().saturating_sub(1));
        self.focused = true;
    }

    pub fn move_selection(&mut self, delta: i32) {
        let len = self.combat.hand.len();
        if len == 0 {
            return;
        }
        let next = (self.selected as i32 + delta).clamp(0, len as i32 - 1);
        self.selected = next as usize;
        self.focused = true;
    }

    /// The three cards an incense offers, while the player is choosing one.
    pub fn offered(&self) -> Option<[gloam_core::card::CardId; 3]> {
        match self.combat.phase {
            Phase::Choosing { choices } => Some(choices),
            _ => None,
        }
    }

    pub fn move_offer(&mut self, delta: i32) {
        self.offer_cursor = (self.offer_cursor as i32 + delta).clamp(0, OFFERS as i32 - 1) as usize;
    }

    /// The pointer is over the offered card at `index`.
    pub fn hover_offer(&mut self, index: usize) {
        self.offer_cursor = index.min(OFFERS - 1);
    }

    /// The pointer is over the hand card at `index`: it is lifted, unless an enemy is being
    /// aimed at or the fight is over.
    pub fn hover_card(&mut self, index: usize) {
        if self.targeting.is_none() && self.confirming.is_none() && !self.is_over() {
            self.select(index);
        }
    }

    /// The pointer is over nothing of the hand: no card is lifted (while aiming or
    /// confirming, the card stays up).
    pub fn hover_away(&mut self) {
        if self.targeting.is_none() && self.confirming.is_none() {
            self.focused = false;
        }
    }

    /// Whether the player is still standing: a fight that is over was won if so, else lost.
    pub fn victorious(&self) -> bool {
        self.combat.player.hp > 0
    }

    /// Whether the enemy in slot `index` is alive (a dead one can be neither pointed at nor
    /// aimed at).
    pub fn enemy_alive(&self, index: usize) -> bool {
        self.combat.enemies.get(index).is_some_and(|e| e.is_alive())
    }

    pub fn choose_selected(&mut self) {
        self.choose(self.offer_cursor);
    }

    /// Take the offered card at `index`.
    pub fn choose(&mut self, index: usize) {
        self.targeting = None;
        self.confirming = None;
        if self.offered().is_none() || index >= OFFERS {
            return;
        }
        self.offer_cursor = 0;
        self.run(Action::ChooseCard { index });
    }

    pub fn play_selected(&mut self) {
        self.play(self.selected);
    }

    /// Play (or, while discarding, discard) the card at `hand_index`.
    pub fn play(&mut self, hand_index: usize) {
        // The card that waits for a confirmation is played by asking for it again.
        if self.confirming == Some(hand_index) {
            self.confirm_target();
            return;
        }
        self.targeting = None;
        self.confirming = None;
        if hand_index >= self.combat.hand.len() {
            return;
        }
        self.selected = hand_index;
        self.focused = true;
        if matches!(self.combat.phase, Phase::Discarding { .. }) {
            self.run(Action::Discard { hand_index });
            return;
        }
        if matches!(self.combat.phase, Phase::PickingCard { .. }) {
            self.run(Action::PickCard(hand_index));
            return;
        }
        if matches!(self.combat.phase, Phase::Keeping { .. }) {
            self.run(Action::Keep { hand_index });
            return;
        }
        if self.combat.phase != Phase::PlayerTurn {
            return;
        }
        if !self.combat.can_play(hand_index) {
            let def = self.combat.hand[hand_index].def();
            if def.requires_mush() && self.combat.mush().is_none() {
                self.log
                    .push("! Mush must be alive to play that card.".into());
                return;
            }
            let why = self.combat.unplayable_reason(hand_index);
            self.log.push(format!("! {}", action_error_text(why)));
            return;
        }
        let def = self.combat.hand[hand_index].def();
        match def.target {
            gloam_core::card::CardTarget::Enemy => {
                // Always ask, even with a single enemy: the player confirms
                // the target (and sees the damage preview) before it's spent.
                if let Some(&first) = self.combat.living_enemies().first() {
                    self.targeting = Some(Targeting {
                        hand_index,
                        cursor: first,
                        incense: None,
                    });
                }
            }
            _ if self.confirm_cards => self.confirming = Some(hand_index),
            _ => self.run(Action::PlayCard {
                hand_index,
                target: None,
            }),
        }
    }

    pub fn end_turn(&mut self) {
        self.targeting = None;
        self.confirming = None;
        // While Pin asks what to keep, ending the turn says the marked cards are enough.
        if matches!(self.combat.phase, Phase::Keeping { .. }) {
            self.run(Action::KeepDone);
            return;
        }
        if matches!(self.combat.phase, Phase::Discarding { .. }) {
            self.log
                .push("! Choose a card to discard first.".to_string());
            return;
        }
        if self.offered().is_some() {
            self.log.push("! Choose a card to take first.".to_string());
            return;
        }
        if matches!(self.combat.phase, Phase::PickingCard { .. }) {
            self.log
                .push("! Choose a card in your hand first.".to_string());
            return;
        }
        if self.combat.phase == Phase::PickingIncense {
            self.log.push("! Choose an incense first.".to_string());
            return;
        }
        self.run(Action::EndTurn);
    }

    /// Move the target highlight to the next/previous living enemy.
    pub fn move_target(&mut self, delta: i32) {
        let living = self.combat.living_enemies();
        let Some(t) = self.targeting.as_mut() else {
            return;
        };
        if living.is_empty() {
            return;
        }
        let pos = living.iter().position(|&i| i == t.cursor).unwrap_or(0) as i32;
        let next = (pos + delta).rem_euclid(living.len() as i32) as usize;
        t.cursor = living[next];
    }

    /// Play what waits: the card that waits to be confirmed, or the one (or the incense)
    /// that is aimed at the highlighted enemy.
    pub fn confirm_target(&mut self) {
        if let Some(hand_index) = self.confirming.take() {
            if hand_index < self.combat.hand.len() {
                self.run(Action::PlayCard {
                    hand_index,
                    target: None,
                });
            }
            return;
        }
        if let Some(t) = self.targeting {
            self.targeting = None;
            match t.incense {
                Some(slot) => self.run(Action::UseIncense {
                    slot,
                    target: Some(t.cursor),
                }),
                None => self.run(Action::PlayCard {
                    hand_index: t.hand_index,
                    target: Some(t.cursor),
                }),
            }
        }
    }

    /// Burn the incense in `slot`, or begin to throw it: the ones aimed at one enemy ask
    /// for the target first, the others go at once.
    pub fn use_incense(&mut self, slot: usize) {
        self.targeting = None;
        self.confirming = None;
        let Some(id) = self.combat.incense.get(slot).copied().flatten() else {
            return;
        };
        if self.combat.phase != Phase::PlayerTurn {
            self.log
                .push(format!("! {}", action_error_text(ActionError::WrongPhase)));
            return;
        }
        if id.reach() == gloam_core::incense::Reach::Enemy {
            if let Some(&first) = self.combat.living_enemies().first() {
                self.targeting = Some(Targeting {
                    hand_index: 0,
                    cursor: first,
                    incense: Some(slot),
                });
            }
            return;
        }
        self.run(Action::UseIncense { slot, target: None });
    }

    /// Pick the incense in `slot` while the game asks for one (Second Breath).
    pub fn pick_incense(&mut self, slot: usize) {
        self.targeting = None;
        self.confirming = None;
        self.run(Action::PickIncense(slot));
    }

    /// Throw the incense in `slot` away unused.
    pub fn discard_incense(&mut self, slot: usize) {
        self.targeting = None;
        self.confirming = None;
        self.run(Action::DiscardIncense { slot });
    }

    /// What the card that waits to be confirmed is aimed at.
    pub fn confirming_target(&self) -> Option<gloam_core::card::CardTarget> {
        let card = self.combat.hand.get(self.confirming?)?;
        Some(card.def().target)
    }

    /// The card waiting to be confirmed does something to you alone (block, a power, a
    /// buff): you are what is clicked to play it.
    pub fn confirm_hits_player(&self) -> bool {
        self.confirming_target() == Some(gloam_core::card::CardTarget::None)
    }

    /// The card waiting to be confirmed hits every enemy, and this one is alive to be hit:
    /// it is lit, and a click on it plays the card.
    pub fn confirm_hits_enemy(&self, enemy: usize) -> bool {
        self.confirming_target() == Some(gloam_core::card::CardTarget::AllEnemies)
            && self.enemy_alive(enemy)
    }

    /// Clicking yourself plays the card that waits to be confirmed, if it is one that does
    /// something to you; with nothing like that waiting it does nothing.
    pub fn click_player(&mut self) {
        if self.confirm_hits_player() {
            self.confirm_target();
        }
    }

    /// Clicking an enemy while targeting plays the card on it; while an attack on all of
    /// them waits to be confirmed, it plays that.
    pub fn click_enemy(&mut self, enemy: usize) {
        if self.confirm_hits_enemy(enemy) {
            self.confirm_target();
            return;
        }
        if let Some(t) = self.targeting.as_mut()
            && self.combat.enemies.get(enemy).is_some_and(|e| e.is_alive())
        {
            t.cursor = enemy;
            self.confirm_target();
        }
    }

    /// Put away what waits: the aim, or the card waiting to be confirmed. The card stays
    /// in the hand.
    pub fn cancel_targeting(&mut self) {
        self.targeting = None;
        self.confirming = None;
    }

    fn run(&mut self, action: Action) {
        // The hand changes: an index that waited for a confirmation may point at another
        // card.
        self.confirming = None;
        match self.combat.apply(action) {
            Ok(events) => {
                self.log_events(&events);
                self.clamp_selection();
            }
            Err(e) => self.log.push(format!("! {}", action_error_text(e))),
        }
    }

    /// Rules text for the card at `hand_index`, with the player's statuses
    /// applied. While that card is being aimed, the highlighted enemy's
    /// Vulnerable counts too.
    pub fn card_segments(&self, hand_index: usize) -> Vec<Segment> {
        let Some(card) = self.combat.hand.get(hand_index) else {
            return Vec::new();
        };
        let target = self
            .targeting
            .filter(|t| t.incense.is_none() && t.hand_index == hand_index)
            .and_then(|t| self.combat.enemies.get(t.cursor))
            .map(|e| &e.statuses);
        self.combat
            .def_of(card)
            .segments(&self.combat.player.statuses, target)
    }

    /// What the card being aimed would do to `enemy`, if it is the highlighted
    /// target: (damage per hit, printed damage, hits).
    pub fn target_preview(&self, enemy: usize) -> Option<(i32, i32, u32)> {
        // An attack on every enemy that waits to be confirmed shows on each of them.
        if self.confirm_hits_enemy(enemy) {
            let card = self.combat.hand.get(self.confirming?)?;
            return self.combat.card_damage_preview(&card.def(), enemy);
        }
        let t = self
            .targeting
            .filter(|t| t.cursor == enemy && t.incense.is_none())?;
        let card = self.combat.hand.get(t.hand_index)?;
        self.combat.card_damage_preview(&card.def(), enemy)
    }

    /// The cards in a pile: 0 is the draw pile, 1 the discard pile and 2
    /// the exhaust pile.
    pub fn pile_refs(&self, which: usize) -> Vec<CardRef> {
        self.pile_costs(which).into_iter().map(|(c, _)| c).collect()
    }

    /// What the fight is asking of the player, if it is asking something other than a play.
    pub fn prompt(&self) -> Option<Prompt> {
        let say = |kind, tag, text: String| Some(Prompt { kind, tag, text });
        if let Some(t) = self.targeting {
            return if t.incense.is_some() {
                say(PromptKind::Throwing, "THROWING", "Choose a target".into())
            } else {
                say(PromptKind::Aiming, "AIMING", "Choose a target".into())
            };
        }
        if self.confirming.is_some() {
            let how = if self.confirm_hits_player() {
                "Confirm to play this card: click yourself, or press Enter"
            } else if self.confirming_target() == Some(gloam_core::card::CardTarget::AllEnemies) {
                "Confirm to hit every enemy: click one, or press Enter"
            } else {
                "Confirm to play this card"
            };
            return say(PromptKind::Confirming, "PLAY", how.into());
        }
        if let Phase::Discarding { count } = self.combat.phase {
            let what = if count == 1 {
                "a card".to_string()
            } else {
                format!("{count} cards")
            };
            return say(
                PromptKind::Discarding,
                "DISCARD",
                format!("Choose {what} to throw away: this is not a play."),
            );
        }
        if self.combat.phase == Phase::PickingIncense {
            return say(
                PromptKind::PickingIncense,
                "PICK",
                "Choose an incense to use again and keep.".into(),
            );
        }
        if let Phase::PickingCard {
            purpose: PickPurpose::CostCut { amount },
        } = self.combat.phase
        {
            return say(
                PromptKind::PickingCard,
                "PICK",
                format!("Choose a card: it costs {amount} less this fight."),
            );
        }
        if let Phase::Keeping { max } = self.combat.phase {
            let what = if max == 1 {
                "1 card".to_string()
            } else {
                format!("up to {max} cards")
            };
            return say(
                PromptKind::Keeping,
                "KEEP",
                format!(
                    "Choose {what} to keep in your hand ({} of {max} chosen), then finish.",
                    self.combat.kept.len()
                ),
            );
        }
        if self.offered().is_some() {
            return say(
                PromptKind::Choosing,
                "CHOOSE",
                "Take 1 of these cards for this combat.".into(),
            );
        }
        None
    }

    /// A pile as the viewer shows it: always sorted by name, so a pile doesn't give away
    /// what comes next.
    pub fn pile_view(&self, which: usize) -> Vec<(CardRef, Option<i32>)> {
        let mut v = self.pile_costs(which);
        v.sort_by_key(|(c, _)| (c.id.def().name, c.upgraded));
        v
    }

    /// Whether the card at `hand_index` can be chosen now: played, or while the game asks
    /// for a card to discard or pick, any card in hand will do.
    pub fn card_usable(&self, hand_index: usize) -> bool {
        hand_index < self.combat.hand.len()
            && (matches!(
                self.combat.phase,
                Phase::Discarding { .. } | Phase::PickingCard { .. } | Phase::Keeping { .. }
            ) || self.combat.can_play(hand_index))
    }

    /// Whether the card at `hand_index` is marked to be kept: while Pin asks, or after it
    /// has kept the card, until the next turn ends.
    pub fn is_kept(&self, hand_index: usize) -> bool {
        self.combat
            .hand
            .get(hand_index)
            .is_some_and(|c| self.combat.kept.contains(&c.uid))
    }

    /// [`CombatSession::pile_refs`], each with what the card costs now.
    pub fn pile_costs(&self, which: usize) -> Vec<(CardRef, Option<i32>)> {
        let pile = match which {
            0 => &self.combat.draw,
            1 => &self.combat.discard,
            _ => &self.combat.exhaust,
        };
        pile.iter()
            .map(|c| (c.card_ref(), Some(self.combat.cost_of(c))))
            .collect()
    }
}

#[cfg(test)]
mod tests;
