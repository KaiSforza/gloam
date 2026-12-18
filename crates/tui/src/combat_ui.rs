//! UI-side state for a fight: which card is selected, targeting, and the
//! text log. All rules stay in `gloam_core::combat`.

use gloam_core::card::{CardRef, Segment};
use gloam_core::combat::{Action, ActionError, Combat, Phase};
use gloam_core::encounter::EncounterId;
use gloam_core::event::{Combatant, Event};
use gloam_core::rewards::RoomKind;

const LOG_LIMIT: usize = 200;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Targeting {
    pub hand_index: usize,
    /// Enemy index currently highlighted.
    pub cursor: usize,
}

#[derive(Clone, Debug)]
pub struct CombatUi {
    pub combat: Combat,
    pub kind: RoomKind,
    pub encounter: EncounterId,
    pub selected: usize,
    pub targeting: Option<Targeting>,
    pub log: Vec<String>,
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
    }
}

/// "Mire Leech", or "Mire Leech B" when several of a kind are present.
pub fn enemy_label(combat: &Combat, index: usize) -> String {
    let kind = combat.enemies[index].kind;
    let same: Vec<usize> = combat
        .enemies
        .iter()
        .enumerate()
        .filter(|(_, e)| e.kind == kind)
        .map(|(i, _)| i)
        .collect();
    if same.len() > 1 {
        let n = same.iter().position(|&i| i == index).unwrap_or(0);
        format!("{} {}", kind.name(), (b'A' + n as u8) as char)
    } else {
        kind.name().to_string()
    }
}

fn who(combat: &Combat, c: Combatant) -> String {
    match c {
        Combatant::Player => "You".to_string(),
        Combatant::Enemy(i) => enemy_label(combat, i),
    }
}

/// One line of log text for an event, or `None` if it isn't worth showing.
pub fn describe(combat: &Combat, event: &Event) -> Option<String> {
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
            let name = who(combat, *target);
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
            format!("{} {verb} {amount} Block.", who(combat, *w))
        }
        Event::StatusChanged {
            who: w,
            status,
            delta,
            ..
        } => {
            let sign = if *delta >= 0 { "+" } else { "" };
            format!("{}: {sign}{delta} {}.", who(combat, *w), status.name())
        }
        Event::EnemyActed { enemy, mv } => {
            format!("{} uses {}.", enemy_label(combat, *enemy), mv.name())
        }
        Event::EnemyDied { enemy } => format!("{} dies.", enemy_label(combat, *enemy)),
        Event::EnemyFled { enemy } => format!("{} runs away.", enemy_label(combat, *enemy)),
        Event::RelicTriggered { relic } => format!("{} glows.", relic.name()),
        Event::CardAdded { card, .. } => format!("{} is created.", card.def().display_name()),
        Event::PowerTriggered { status } => format!("{} stirs.", status.name()),
        Event::CardStolen { enemy, card } => format!(
            "{} steals {} from your draw pile.",
            enemy_label(combat, *enemy),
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
            format!("{} enters phase {phase}!", enemy_label(combat, *enemy))
        }
        Event::Enraged { enemy } => format!("{} flies into a rage!", enemy_label(combat, *enemy)),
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
            targeting: None,
            log: vec![format!("{} bars the way.", encounter.name())],
            events: Vec::new(),
        };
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
        for e in events {
            if let Some(line) = describe(&self.combat, e) {
                self.log.push(line);
            }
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
    }

    pub fn move_selection(&mut self, delta: i32) {
        let len = self.combat.hand.len();
        if len == 0 {
            return;
        }
        let next = (self.selected as i32 + delta).clamp(0, len as i32 - 1);
        self.selected = next as usize;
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
        if matches!(self.combat.phase, Phase::Discarding { .. }) {
            self.run(Action::Discard { hand_index });
            return;
        }
        if self.combat.phase != Phase::PlayerTurn {
            return;
        }
        if !self.combat.can_play(hand_index) {
            self.log.push(format!(
                "! {}",
                action_error_text(ActionError::NotEnoughEnergy)
            ));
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
            self.run(Action::PlayCard {
                hand_index: t.hand_index,
                target: Some(t.cursor),
            });
        }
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
            .filter(|t| t.hand_index == hand_index)
            .and_then(|t| self.combat.enemies.get(t.cursor))
            .map(|e| &e.statuses);
        card.def().segments(&self.combat.player.statuses, target)
    }

    /// What the card being aimed would do to `enemy`, if it is the highlighted
    /// target: (damage per hit, printed damage, hits).
    pub fn target_preview(&self, enemy: usize) -> Option<(i32, i32, u32)> {
        let t = self.targeting.filter(|t| t.cursor == enemy)?;
        let card = self.combat.hand.get(t.hand_index)?;
        let e = self.combat.enemies.get(enemy)?;
        card.def()
            .damage_preview(&self.combat.player.statuses, &e.statuses)
    }

    /// How many of each distinct card (upgraded ones counted apart), by name.
    pub fn pile_counts(cards: &[gloam_core::card::Card]) -> Vec<(CardRef, usize)> {
        Self::count_refs(cards.iter().map(|c| c.card_ref()))
    }

    /// The cards in a pile: 0 is the draw pile, 1 the discard pile and 2
    /// the exhaust pile.
    pub fn pile_refs(&self, which: usize) -> Vec<CardRef> {
        let pile = match which {
            0 => &self.combat.draw,
            1 => &self.combat.discard,
            _ => &self.combat.exhaust,
        };
        pile.iter().map(|c| c.card_ref()).collect()
    }

    pub fn count_refs(cards: impl IntoIterator<Item = CardRef>) -> Vec<(CardRef, usize)> {
        let mut counts: Vec<(CardRef, usize)> = Vec::new();
        for c in cards {
            match counts.iter_mut().find(|(r, _)| *r == c) {
                Some((_, n)) => *n += 1,
                None => counts.push((c, 1)),
            }
        }
        counts.sort_by_key(|(r, _)| (r.id.def().name, r.upgraded));
        counts
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gloam_core::card::{Card, CardId, haunter_starter_deck};
    use gloam_core::enemy::EnemyKind;
    use gloam_core::seed::Seed;

    fn ui(enemies: &[EnemyKind]) -> CombatUi {
        let c = Combat::new(
            Seed::from_bits(1),
            0,
            &haunter_starter_deck(),
            70,
            70,
            enemies,
        );
        CombatUi::new(c, RoomKind::Normal, EncounterId::LeechPair)
    }

    fn set_hand(ui: &mut CombatUi, cards: &[CardId]) {
        ui.combat.hand = cards
            .iter()
            .enumerate()
            .map(|(i, &id)| Card {
                uid: 500 + i as u32,
                id,
                upgraded: false,
            })
            .collect();
    }

    const LEECH: EnemyKind = EnemyKind::MireLeech;

    #[test]
    fn labels_disambiguate_duplicates() {
        let u = ui(&[LEECH, EnemyKind::BogWisp, LEECH]);
        assert_eq!(enemy_label(&u.combat, 0), "Mire Leech A");
        assert_eq!(enemy_label(&u.combat, 1), "Bog Wisp");
        assert_eq!(enemy_label(&u.combat, 2), "Mire Leech B");
    }

    #[test]
    fn a_single_enemy_still_has_to_be_chosen() {
        let mut u = ui(&[LEECH]);
        set_hand(&mut u, &[CardId::Cut]);
        let hp = u.combat.enemies[0].hp;
        u.play_selected();
        assert_eq!(u.targeting.map(|t| t.cursor), Some(0));
        assert_eq!(
            u.combat.enemies[0].hp, hp,
            "nothing is spent until confirmed"
        );
        assert_eq!(u.combat.hand.len(), 1);
        u.confirm_target();
        assert!(u.targeting.is_none());
        assert_eq!(u.combat.enemies[0].hp, hp - 6);
    }

    #[test]
    fn several_enemies_ask_for_a_target() {
        let mut u = ui(&[LEECH, LEECH]);
        set_hand(&mut u, &[CardId::Cut]);
        u.play_selected();
        assert_eq!(u.targeting.map(|t| t.cursor), Some(0));
        assert_eq!(u.combat.hand.len(), 1, "nothing is spent yet");
        u.move_target(1);
        u.confirm_target();
        assert!(u.targeting.is_none());
        assert!(u.combat.enemies[1].hp < u.combat.enemies[1].max_hp);
        assert_eq!(u.combat.enemies[0].hp, u.combat.enemies[0].max_hp);
    }

    #[test]
    fn target_cycling_skips_the_dead_and_wraps() {
        let mut u = ui(&[LEECH, LEECH, LEECH]);
        u.combat.enemies[1].hp = 0;
        set_hand(&mut u, &[CardId::Cut]);
        u.play_selected();
        u.move_target(1);
        assert_eq!(u.targeting.unwrap().cursor, 2);
        u.move_target(1);
        assert_eq!(u.targeting.unwrap().cursor, 0);
        u.move_target(-1);
        assert_eq!(u.targeting.unwrap().cursor, 2);
    }

    #[test]
    fn cancelling_targeting_keeps_the_card() {
        let mut u = ui(&[LEECH, LEECH]);
        set_hand(&mut u, &[CardId::Cut]);
        u.play_selected();
        u.cancel_targeting();
        assert!(u.targeting.is_none());
        assert_eq!(u.combat.hand.len(), 1);
    }

    #[test]
    fn clicking_an_enemy_plays_the_card_on_it() {
        let mut u = ui(&[LEECH, LEECH]);
        set_hand(&mut u, &[CardId::Cut]);
        u.click_enemy(1); // not targeting: ignored
        assert_eq!(u.combat.hand.len(), 1);
        u.play_selected();
        u.click_enemy(1);
        assert!(u.combat.hand.is_empty());
        assert!(u.combat.enemies[1].hp < u.combat.enemies[1].max_hp);
    }

    fn numbers(segs: &[Segment]) -> Vec<(i32, i32)> {
        segs.iter()
            .filter_map(|s| match s {
                Segment::Number { shown, base } => Some((*shown, *base)),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn card_text_follows_the_players_statuses() {
        let mut u = ui(&[LEECH]);
        set_hand(&mut u, &[CardId::Cut, CardId::Shroud]);
        assert_eq!(numbers(&u.card_segments(0)), vec![(6, 6)]);
        u.combat
            .player
            .statuses
            .add(gloam_core::status::Status::Strength, 2);
        u.combat
            .player
            .statuses
            .add(gloam_core::status::Status::Dexterity, -1);
        assert_eq!(numbers(&u.card_segments(0)), vec![(8, 6)]);
        assert_eq!(numbers(&u.card_segments(1)), vec![(4, 5)]);
        assert!(u.card_segments(9).is_empty());
    }

    #[test]
    fn aiming_at_a_vulnerable_enemy_shows_the_real_damage() {
        let mut u = ui(&[LEECH, LEECH]);
        u.combat.enemies[1]
            .statuses
            .add(gloam_core::status::Status::Vulnerable, 1);
        set_hand(&mut u, &[CardId::Cut, CardId::Cut]);
        u.play(0);
        // Aiming at the plain enemy: no change.
        assert_eq!(numbers(&u.card_segments(0)), vec![(6, 6)]);
        assert_eq!(u.target_preview(0), Some((6, 6, 1)));
        assert_eq!(u.target_preview(1), None, "only the aimed enemy previews");
        // Move to the vulnerable one: 6 -> 9.
        u.move_target(1);
        assert_eq!(numbers(&u.card_segments(0)), vec![(9, 6)]);
        assert_eq!(u.target_preview(1), Some((9, 6, 1)));
        // The other card in hand isn't being aimed, so it isn't affected.
        assert_eq!(numbers(&u.card_segments(1)), vec![(6, 6)]);
        // Confirming really does 9.
        let hp = u.combat.enemies[1].hp;
        u.confirm_target();
        assert_eq!(u.combat.enemies[1].hp, hp - 9);
    }

    #[test]
    fn no_preview_when_not_aiming() {
        let mut u = ui(&[LEECH]);
        set_hand(&mut u, &[CardId::Cut]);
        assert_eq!(u.target_preview(0), None);
        u.play_selected();
        assert!(u.target_preview(0).is_some());
        u.cancel_targeting();
        assert_eq!(u.target_preview(0), None);
    }

    #[test]
    fn untargeted_cards_play_immediately() {
        let mut u = ui(&[LEECH, LEECH]);
        set_hand(&mut u, &[CardId::Shroud]);
        u.play_selected();
        assert_eq!(u.combat.player.block, 5);
    }

    #[test]
    fn unaffordable_cards_explain_themselves() {
        let mut u = ui(&[LEECH]);
        set_hand(&mut u, &[CardId::Cut]);
        u.combat.player.energy = 0;
        u.play_selected();
        assert_eq!(u.combat.hand.len(), 1);
        assert!(u.log.last().unwrap().starts_with("! Not enough"));
    }

    #[test]
    fn discard_phase_discards_the_chosen_card() {
        let mut u = ui(&[LEECH]);
        set_hand(&mut u, &[CardId::Fade, CardId::Cut, CardId::Shroud]);
        u.play_selected();
        assert!(matches!(u.combat.phase, Phase::Discarding { count: 1 }));
        u.select(1);
        u.play_selected();
        assert_eq!(u.combat.phase, Phase::PlayerTurn);
        assert_eq!(u.combat.hand.len(), 1);
        // Hand was [Cut, Shroud] after playing Fade; index 1 (Shroud) went.
        assert_eq!(u.combat.hand[0].id, CardId::Cut);
    }

    #[test]
    fn selection_moves_and_stays_in_bounds() {
        let mut u = ui(&[LEECH]);
        set_hand(&mut u, &[CardId::Cut, CardId::Cut, CardId::Cut]);
        u.select(0);
        u.move_selection(-1);
        assert_eq!(u.selected, 0);
        u.move_selection(5);
        assert_eq!(u.selected, 2);
        u.select(99);
        assert_eq!(u.selected, 2);
    }

    #[test]
    fn selection_clamps_after_the_hand_shrinks() {
        let mut u = ui(&[LEECH]);
        set_hand(&mut u, &[CardId::Shroud, CardId::Shroud]);
        u.select(1);
        u.play_selected();
        assert_eq!(u.selected, 0);
    }

    #[test]
    fn log_describes_the_action() {
        let mut u = ui(&[LEECH]);
        set_hand(&mut u, &[CardId::Cut]);
        u.play_selected();
        u.confirm_target();
        let text = u.log.join("\n");
        assert!(text.contains("You play Cut."), "{text}");
        assert!(text.contains("Mire Leech takes 6 damage."), "{text}");
    }

    #[test]
    fn end_turn_logs_enemy_actions() {
        let mut u = ui(&[LEECH]);
        u.end_turn();
        let text = u.log.join("\n");
        assert!(text.contains("Mire Leech uses"), "{text}");
        assert!(text.contains("-- Turn 2 --"), "{text}");
    }

    #[test]
    fn pile_counts_are_grouped_and_sorted() {
        let cards: Vec<Card> = [CardId::Shroud, CardId::Cut, CardId::Shroud]
            .iter()
            .enumerate()
            .map(|(i, &id)| Card {
                uid: i as u32,
                id,
                upgraded: false,
            })
            .collect();
        assert_eq!(
            CombatUi::pile_counts(&cards),
            vec![
                (CardRef::new(CardId::Cut), 1),
                (CardRef::new(CardId::Shroud), 2)
            ]
        );
    }

    #[test]
    fn nothing_happens_after_the_fight_is_over() {
        let mut u = ui(&[LEECH]);
        u.combat.enemies[0].hp = 1;
        set_hand(&mut u, &[CardId::Cut, CardId::Cut]);
        u.play_selected();
        u.confirm_target();
        assert!(u.is_over());
        let before = u.combat.hand.len();
        u.play_selected();
        u.end_turn();
        assert_eq!(u.combat.hand.len(), before);
    }
}
