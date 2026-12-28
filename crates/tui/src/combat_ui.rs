//! UI-side state for a fight: which card is selected, targeting, and the
//! text log. All rules stay in `gloam_core::combat`.

use gloam_core::card::{CardRef, Segment};
use gloam_core::combat::{Action, ActionError, Combat, Phase};
use gloam_core::encounter::EncounterId;
use gloam_core::enemy::EnemyKind;
use gloam_core::event::{Combatant, Event};
use gloam_core::rewards::RoomKind;
use gloam_core::status::Status;

const LOG_LIMIT: usize = 1000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Targeting {
    /// The card being aimed (meaningless while aiming an incense).
    pub hand_index: usize,
    /// Enemy index currently highlighted.
    pub cursor: usize,
    /// The incense slot being thrown, if it is an incense that is being aimed.
    pub incense: Option<usize>,
}

#[derive(Clone, Debug)]
pub struct CombatUi {
    pub combat: Combat,
    pub kind: RoomKind,
    pub encounter: EncounterId,
    pub selected: usize,
    /// Whether the selected card is being pointed at, by the mouse or a key. When it is not,
    /// no card is lifted and the whole hand rests.
    pub focused: bool,
    pub targeting: Option<Targeting>,
    /// Which of the three offered cards is highlighted while choosing.
    pub offer_cursor: usize,
    pub log: Vec<String>,
    /// The kind in each enemy slot as the log last left it, so a line about a hit is
    /// worded with who was hit, not whoever took the slot afterwards.
    slot_kinds: Vec<EnemyKind>,
    /// Events not yet handed to the animator.
    events: Vec<Event>,
}

pub fn action_error_text(e: ActionError) -> &'static str {
    match e {
        ActionError::WrongPhase => "You can't do that right now.",
        ActionError::BadHandIndex => "No such card.",
        ActionError::NotEnoughEnergy => "Not enough energy.",
        ActionError::NeedsTarget => "Choose a target.",
        ActionError::BadTarget => "That target is gone.",
        ActionError::Unplayable => "That card can't be played.",
        ActionError::NoIncense => "There is no incense there.",
        ActionError::NoMush => "Mush has to be out for that.",
    }
}

/// "Mire Leech", or "Mire Leech B" when several of a kind are present.
pub fn enemy_label(combat: &Combat, index: usize) -> String {
    let kinds: Vec<EnemyKind> = combat.enemies.iter().map(|e| e.kind).collect();
    label_in(&kinds, index)
}

/// [`enemy_label`] for slots as they were at some moment: the kind in each.
fn label_in(kinds: &[EnemyKind], index: usize) -> String {
    let kind = kinds[index];
    let same: Vec<usize> = kinds
        .iter()
        .enumerate()
        .filter(|(_, k)| **k == kind)
        .map(|(i, _)| i)
        .collect();
    if same.len() > 1 {
        let n = same.iter().position(|&i| i == index).unwrap_or(0);
        format!("{} {}", kind.name(), (b'A' + n as u8) as char)
    } else {
        kind.name().to_string()
    }
}

fn who(kinds: &[EnemyKind], c: Combatant) -> String {
    match c {
        Combatant::Player => "You".to_string(),
        Combatant::Enemy(i) => label_in(kinds, i),
    }
}

/// One line of log text for an event, or `None` if it isn't worth showing.
pub fn describe(kinds: &[EnemyKind], event: &Event) -> Option<String> {
    Some(match event {
        Event::TurnStarted { turn } => format!("-- Turn {turn} --"),
        Event::Shuffled => "The discard pile is shuffled into your draw pile.".to_string(),
        Event::CardPlayed { card, .. } => format!("You play {}.", card.def().display_name()),
        Event::CardDiscarded { card } => format!("You discard {}.", card.def().display_name()),
        Event::CardExhausted { card } => format!("{} is exhausted.", card.def().display_name()),
        Event::Damage {
            target,
            blocked,
            hp_loss,
            ..
        } => {
            let name = who(kinds, *target);
            let verb = if *target == Combatant::Player {
                "take"
            } else {
                "takes"
            };
            let name = if *target == Combatant::Player {
                "You".to_string()
            } else {
                name
            };
            if *blocked > 0 {
                format!("{name} {verb} {hp_loss} damage ({blocked} blocked).")
            } else {
                format!("{name} {verb} {hp_loss} damage.")
            }
        }
        Event::BlockGained { who: w, amount } => {
            let verb = if *w == Combatant::Player {
                "gain"
            } else {
                "gains"
            };
            format!("{} {verb} {amount} Block.", who(kinds, *w))
        }
        Event::StatusChanged {
            who: w,
            status,
            delta,
            total,
        } => {
            // Spore only goes down when an attack spends half of it.
            if *status == Status::Spore && *delta < 0 {
                return Some(format!(
                    "{}: {delta} Spore (the attack spent half of {}).",
                    who(kinds, *w),
                    total - delta
                ));
            }
            let sign = if *delta >= 0 { "+" } else { "" };
            format!("{}: {sign}{delta} {}.", who(kinds, *w), status.name())
        }
        Event::EnemyActed { enemy, mv } => {
            format!("{} uses {}.", label_in(kinds, *enemy), mv.name())
        }
        Event::EnemyDied { enemy } => format!("{} dies.", label_in(kinds, *enemy)),
        Event::EnemyFled { enemy } => format!("{} runs away.", label_in(kinds, *enemy)),
        Event::RelicTriggered { relic } => format!("{} glows.", relic.name()),
        Event::CardAdded { card, .. } => format!("{} is created.", card.def().display_name()),
        Event::PowerTriggered { status } => format!("{} stirs.", status.name()),
        Event::MushChanged { before, after } => match (before, after) {
            (None, Some(mush)) => format!("Mush sprouts at {}/{} HP.", mush.hp, mush.max_hp),
            (Some(_), None) => "Mush is gone.".into(),
            (Some(before), Some(after)) if after.max_hp > before.max_hp => {
                format!("Mush grows to {}/{} HP.", after.hp, after.max_hp)
            }
            (Some(before), Some(after)) if after.hp != before.hp => {
                format!("Mush: {:+} HP.", after.hp - before.hp)
            }
            _ => return None,
        },
        Event::MushAttacked { enemy } => format!("Mush strikes {}.", label_in(kinds, *enemy)),
        Event::CardStolen { enemy, card } => format!(
            "{} steals {} from your draw pile.",
            label_in(kinds, *enemy),
            card.def().display_name()
        ),
        Event::CardReturned { card } => {
            format!(
                "{} is returned to your discard pile.",
                card.def().display_name()
            )
        }
        Event::EnemySpawned { kind, .. } => format!("A {} appears.", kind.name()),
        Event::PhaseChanged { enemy, phase } => {
            format!("{} enters phase {phase}!", label_in(kinds, *enemy))
        }
        Event::Enraged { enemy } => format!("{} flies into a rage!", label_in(kinds, *enemy)),
        Event::HandFull => format!(
            "Your hand is full ({} cards)...",
            gloam_core::combat::MAX_HAND
        ),
        Event::IncenseUsed { id, target, .. } => match target {
            Some(enemy) => format!("You throw {} at {}.", id.name(), label_in(kinds, *enemy)),
            None if id.reach().is_thrown() => format!("You throw {}.", id.name()),
            None => format!("You burn {}.", id.name()),
        },
        Event::IncenseDiscarded { id, .. } => format!("You discard {}.", id.name()),
        Event::Healed { amount } => format!("You heal {amount} HP."),
        Event::Victory => "Victory!".to_string(),
        Event::Defeat => "You are defeated.".to_string(),
        Event::CardDrawn { .. } | Event::EnergyChanged { .. } | Event::EnemyIntent { .. } => {
            return None;
        }
    })
}

impl CombatUi {
    pub fn new(mut combat: Combat, kind: RoomKind, encounter: EncounterId) -> CombatUi {
        let opening = combat.take_events();
        let mut ui = CombatUi {
            combat,
            kind,
            encounter,
            selected: 0,
            focused: false,
            targeting: None,
            offer_cursor: 0,
            log: vec![format!("{} bars the way.", encounter.name())],
            slot_kinds: Vec::new(),
            events: Vec::new(),
        };
        // Names as the fight opened, before anything has happened to them.
        ui.slot_kinds = ui.combat.enemies.iter().map(|e| e.kind).collect();
        ui.log_events(&opening);
        ui
    }

    pub fn is_over(&self) -> bool {
        self.combat.is_over()
    }

    /// The events since the last call, for the animator.
    pub fn take_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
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
        self.offer_cursor = (self.offer_cursor as i32 + delta).clamp(0, 2) as usize;
    }

    pub fn choose_selected(&mut self) {
        self.choose(self.offer_cursor);
    }

    /// Take the offered card at `index`.
    pub fn choose(&mut self, index: usize) {
        self.targeting = None;
        if self.offered().is_none() || index > 2 {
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
        self.targeting = None;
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
            _ => self.run(Action::PlayCard {
                hand_index,
                target: None,
            }),
        }
    }

    pub fn end_turn(&mut self) {
        self.targeting = None;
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

    pub fn confirm_target(&mut self) {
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
        self.run(Action::PickIncense(slot));
    }

    /// Throw the incense in `slot` away unused.
    pub fn discard_incense(&mut self, slot: usize) {
        self.targeting = None;
        self.run(Action::DiscardIncense { slot });
    }

    /// Clicking an enemy while targeting plays the card on it.
    pub fn click_enemy(&mut self, enemy: usize) {
        if let Some(t) = self.targeting.as_mut()
            && self.combat.enemies.get(enemy).is_some_and(|e| e.is_alive())
        {
            t.cursor = enemy;
            self.confirm_target();
        }
    }

    pub fn cancel_targeting(&mut self) {
        self.targeting = None;
    }

    fn run(&mut self, action: Action) {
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

    /// [`CombatUi::pile_refs`], each with what the card costs now.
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
