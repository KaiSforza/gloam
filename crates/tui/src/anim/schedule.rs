//! Turning the combat events of one action into animation. One method per event
//! that needs more than a few lines; the clock cursor and the other state that
//! runs through the batch live in [`Sched`].

use super::*;
use gloam_core::combat::Mush;
use std::collections::VecDeque;

/// What runs through the events of one batch while they are scheduled.
struct Sched<'a> {
    events: &'a [Event],
    ctx: &'a SchedCtx<'a>,
    /// The clock cursor: where the next movement starts.
    t: Ms,
    exhausted_by_play: HashSet<u32>,
    enemy_acted: bool,
    /// When the hits of the move being played land, as its animation marks them; each of
    /// your damage events takes the next one.
    hit_marks: VecDeque<Ms>,
    /// Enemies that have acted and so show no intent until the next turn starts.
    hide_from: HashMap<usize, Ms>,
    // What is shown in the middle of the screen before it goes: the cards made in this
    // batch (except by a played card, which put them straight in the hand) and the
    // cards exhausted without being played, each group in order, side by side.
    quick_adds: HashSet<u32>,
    added: Vec<u32>,
    lone_exhausts: Vec<u32>,
}

impl<'a> Sched<'a> {
    fn new(t: Ms, events: &'a [Event], ctx: &'a SchedCtx<'a>) -> Self {
        let mut st = Sched {
            events,
            ctx,
            t,
            exhausted_by_play: HashSet::new(),
            enemy_acted: false,
            hit_marks: VecDeque::new(),
            hide_from: HashMap::new(),
            quick_adds: HashSet::new(),
            added: Vec::new(),
            lone_exhausts: Vec::new(),
        };
        st.sort_cards();
        st
    }

    /// Sort the cards of the batch into the groups that are shown together.
    fn sort_cards(&mut self) {
        let mut by_card = false;
        let mut played: HashSet<u32> = HashSet::new();
        for e in self.events {
            match e {
                Event::CardPlayed { card, .. } => {
                    by_card = true;
                    played.insert(card.uid);
                }
                Event::TurnStarted { .. }
                | Event::EnemyActed { .. }
                | Event::IncenseUsed { .. } => {
                    by_card = false;
                }
                Event::CardAdded { card } if by_card => {
                    self.quick_adds.insert(card.uid);
                }
                Event::CardAdded { card } => self.added.push(card.uid),
                Event::CardExhausted { card } if !played.contains(&card.uid) => {
                    self.lone_exhausts.push(card.uid);
                }
                _ => {}
            }
        }
    }

    /// Where a hand card sits now, or the middle of the hand if it is not there.
    fn hand_spot(&self, uid: u32) -> Anchor {
        let anchors = self.ctx.anchors;
        match anchors.hand_rect(uid) {
            Some(r) => Anchor::Rect(r),
            None => Anchor::Rect(centered_in(anchors.hand_area, CARD_SIZE.0, CARD_SIZE.1)),
        }
    }
}

impl Anim {
    /// Turn the events of one action (or the opening of a fight) into
    /// movements, placed after whatever is already playing.
    pub fn schedule_combat(&mut self, events: &[Event], ctx: &SchedCtx) {
        if !self.enabled() || events.is_empty() {
            return;
        }
        let mut st = Sched::new(self.now.max(self.cursor), events, ctx);
        for (i, ev) in events.iter().enumerate() {
            match ev {
                Event::TurnStarted { turn } => self.sched_turn_started(&mut st, *turn),
                Event::Shuffled => {
                    self.float("Shuffle", theme::DIM, Anchor::DrawPile, st.t, 700);
                    st.t += self.s(120);
                }
                Event::CardDrawn { card } => {
                    let move_dur = self.s(260);
                    self.push_flight(Flight {
                        card: card.card_ref(),
                        from: Anchor::DrawPile,
                        to: Anchor::HandCard(card.uid),
                        start: st.t,
                        move_dur,
                        dur: move_dur,
                        hides: Some(card.uid),
                        tint: None,
                    });
                    st.t += self.s(70);
                }
                Event::EnergyChanged { energy } => {
                    let to = *energy as f32;
                    let from = self
                        .energy
                        .last()
                        .map(|tw| tw.to)
                        .or(self.last_energy)
                        .unwrap_or(to);
                    self.energy.push(Tween {
                        start: st.t,
                        dur: self.s(150),
                        from,
                        to,
                    });
                    self.last_energy = Some(to);
                }
                Event::CardPlayed { card, target } => {
                    self.sched_card_played(&mut st, i, card, *target)
                }
                Event::CardDiscarded { card } => {
                    let leave = self.s(240);
                    self.push_flight(Flight {
                        card: card.card_ref(),
                        from: st.hand_spot(card.uid),
                        to: Anchor::DiscardPile,
                        start: st.t,
                        move_dur: leave,
                        dur: leave,
                        hides: None,
                        tint: None,
                    });
                    st.t += self.s(40);
                }
                Event::CardExhausted { card } => self.sched_card_exhausted(&mut st, card),
                Event::CardAdded { card } => self.sched_card_added(&mut st, card),
                Event::CardStolen { enemy, card } => {
                    let move_dur = self.s(320);
                    self.push_flight(Flight {
                        card: card.card_ref(),
                        from: Anchor::DrawPile,
                        to: Anchor::Enemy(*enemy),
                        start: st.t,
                        move_dur,
                        dur: move_dur,
                        hides: None,
                        tint: Some(theme::POWER),
                    });
                    self.float("Stolen!", theme::BAD, Anchor::Enemy(*enemy), st.t, 800);
                    st.t += self.s(200);
                }
                Event::CardReturned { card } => {
                    let move_dur = self.s(320);
                    self.push_flight(Flight {
                        card: card.card_ref(),
                        from: Anchor::Center,
                        to: Anchor::DiscardPile,
                        start: st.t,
                        move_dur,
                        dur: move_dur,
                        hides: None,
                        tint: Some(theme::GOOD),
                    });
                    st.t += self.s(100);
                }
                Event::MushChanged { before, after } => {
                    self.sched_mush_changed(&st, *before, *after)
                }
                Event::MushAttacked { .. } => {
                    let dur = self.s(200);
                    self.mush_swings.push(Tween {
                        start: st.t,
                        dur,
                        from: 0.0,
                        to: 1.0,
                    });
                    self.end = self.end.max(st.t + dur);
                    st.t += self.s(75);
                }
                Event::Damage {
                    target,
                    blocked,
                    hp_loss,
                    hp_left,
                    ..
                } => self.sched_damage(&mut st, *target, *blocked, *hp_loss, *hp_left),
                Event::BlockGained { who, amount } => {
                    self.sched_block_gained(&mut st, *who, *amount)
                }
                Event::StatusChanged {
                    who,
                    status,
                    delta,
                    total,
                } => self.sched_status_changed(&mut st, *who, *status, *delta, *total),
                Event::EnemyActed { enemy, mv } => self.sched_enemy_acted(&mut st, *enemy, *mv),
                Event::EnemyIntent { enemy, mv } => {
                    let from = self
                        .intents
                        .get(enemy)
                        .and_then(|v| v.last())
                        .map(|s| s.to)
                        .or_else(|| ctx.anchors.enemies.get(*enemy).map(|e| e.intent));
                    if let Some(from) = from {
                        self.intents.entry(*enemy).or_default().push(IntentStep {
                            at: st.t,
                            from,
                            to: *mv,
                        });
                        self.end = self.end.max(st.t + 1);
                    }
                }
                Event::EnemyDied { enemy } => self.sched_enemy_left(&mut st, *enemy, false),
                Event::EnemyFled { enemy } => self.sched_enemy_left(&mut st, *enemy, true),
                Event::EnemySpawned { enemy, .. } => self.sched_enemy_spawned(&mut st, *enemy),
                Event::PhaseChanged { enemy, phase } => {
                    self.sched_phase_changed(&mut st, *enemy, *phase)
                }
                Event::Enraged { enemy } => {
                    self.float("Enraged!", theme::BAD, Anchor::Enemy(*enemy), st.t, 900);
                    let sh = self.s(300);
                    self.push_effect(Effect {
                        who: Combatant::Enemy(*enemy),
                        fx: Fx::Shake,
                        start: st.t,
                        dur: sh,
                    });
                    st.t += self.s(200);
                }
                Event::RelicTriggered { relic } => {
                    self.float(relic.name(), theme::ACCENT, Anchor::Player, st.t, 900);
                    st.t += self.s(120);
                }
                Event::PowerTriggered { status } => {
                    self.float(status.name(), theme::POWER, Anchor::Player, st.t, 800);
                    st.t += self.s(100);
                }
                Event::HandFull => {
                    self.float("Hand is full...", theme::BAD, Anchor::Player, st.t, 900);
                    st.t += self.s(100);
                }
                // The card simply stays in the hand, which shows its pin mark.
                Event::CardKept { .. } => {}
                Event::IncenseUsed { id, target, .. } => {
                    let at = target.map_or(Anchor::Player, Anchor::Enemy);
                    self.float(id.name(), theme::ACCENT, at, st.t, 900);
                    st.t += self.s(150);
                }
                Event::IncenseDiscarded { id, .. } => {
                    self.float(
                        format!("{} discarded", id.name()),
                        theme::DIM,
                        Anchor::Player,
                        st.t,
                        800,
                    );
                    st.t += self.s(100);
                }
                Event::Healed { amount } => {
                    self.float(
                        format!("+{amount} HP"),
                        theme::HP,
                        Anchor::Player,
                        st.t,
                        800,
                    );
                    st.t += self.s(100);
                }
                Event::Misfire { .. } | Event::Victory | Event::Defeat => {}
            }
        }
        self.sched_finish(st);
    }

    /// After the last event: what stays hidden, and the Block that changed quietly.
    fn sched_finish(&mut self, st: Sched) {
        let t = st.t;
        let ctx = st.ctx;
        // No new turn followed (the fight ended): they stay hidden to the end.
        for (enemy, from) in st.hide_from {
            self.intents_hidden.push((enemy, from, t.max(from + 1)));
        }
        // Whatever else changed quietly ends up where it really is.
        self.block_to(Combatant::Player, ctx.player_block as f32, t, 250);
        for (i, b) in ctx.enemy_blocks.iter().enumerate() {
            self.block_to(Combatant::Enemy(i), *b as f32, t, 250);
        }
        self.cursor = t;
        self.end = self.end.max(t);
    }

    fn sched_turn_started(&mut self, st: &mut Sched, turn: u32) {
        let t = st.t;
        st.hit_marks.clear();
        for (enemy, from) in st.hide_from.drain() {
            self.intents_hidden.push((enemy, from, t));
        }
        if turn == 1 {
            // A new fight starts with nothing.
            self.last_block.clear();
            self.block.clear();
        } else {
            // Block wears off as your turn begins (some of it may be kept).
            let kept = self
                .shown_block(Combatant::Player)
                .min(st.ctx.player_block as f32);
            self.block_to(Combatant::Player, kept, t, 320);
        }
        let dur = self.s(800);
        self.push_floater(Floater {
            text: format!("Turn {turn}"),
            color: theme::TEXT,
            at: Anchor::Center,
            start: t,
            dur,
            big: true,
        });
        st.t += self.s(100);
    }

    fn sched_card_played(&mut self, st: &mut Sched, i: usize, card: &Card, target: Option<usize>) {
        let t = st.t;
        st.hit_marks.clear();
        let def = card.def();
        let dest = match target {
            Some(e) => Anchor::Enemy(e),
            None if def.target == CardTarget::AllEnemies => Anchor::Center,
            None => Anchor::Player,
        };
        let exhausts = st.events[i + 1..]
            .iter()
            .any(|e| matches!(e, Event::CardExhausted { card: c } if c.uid == card.uid));
        let (fate, tint) = if exhausts {
            st.exhausted_by_play.insert(card.uid);
            (Anchor::ExhaustPile, None)
        } else if def.kind == gloam_core::card::CardKind::Power {
            (Anchor::Player, Some(theme::POWER))
        } else {
            (Anchor::DiscardPile, None)
        };
        let reach = self.s(200);
        let hold = self.s(80);
        // You act along with the card: an Attack is a swing at the enemy; a
        // Skill does nothing to you and a Power glows as it reaches you.
        let me = Combatant::Player;
        match def.kind {
            gloam_core::card::CardKind::Attack if !def.attacks_with_mush() => {
                let dur = reach + self.s(60);
                self.push_effect(Effect {
                    who: me,
                    fx: Fx::Swing,
                    start: t,
                    dur,
                });
                self.push_effect(Effect {
                    who: me,
                    fx: Fx::Pose(Pose::Attacking),
                    start: t,
                    dur,
                });
            }
            // A Power is the one thing worth a glow, a brief one.
            gloam_core::card::CardKind::Power => {
                self.push_effect(Effect {
                    who: me,
                    fx: Fx::Flash(theme::kind_color(def.kind)),
                    start: t + reach,
                    dur: self.s(260),
                });
                self.push_effect(Effect {
                    who: me,
                    fx: Fx::Pose(Pose::Buffing),
                    start: t + reach,
                    dur: self.s(260),
                });
            }
            // A Skill, or an Attack Mush makes for you, is a flick of the wrist.
            _ => {
                self.push_effect(Effect {
                    who: me,
                    fx: Fx::Pose(Pose::Casting),
                    start: t,
                    dur: reach,
                });
            }
        }
        self.push_flight(Flight {
            card: card.card_ref(),
            from: st.hand_spot(card.uid),
            to: dest,
            start: t,
            move_dur: reach,
            dur: reach + hold,
            hides: None,
            tint: None,
        });
        let leave = self.s(240);
        let afterglow = if exhausts {
            self.s(EXHAUST_PULSE_MS)
        } else {
            0
        };
        self.push_flight(Flight {
            card: card.card_ref(),
            from: dest,
            to: fate,
            start: t + reach + hold,
            move_dur: leave,
            dur: leave + afterglow,
            hides: None,
            tint,
        });
        st.t += reach;
    }

    fn sched_card_exhausted(&mut self, st: &mut Sched, card: &Card) {
        if st.exhausted_by_play.contains(&card.uid) {
            return;
        }
        // Shown in the middle for a moment, then it burns away.
        let k = st
            .lone_exhausts
            .iter()
            .position(|u| *u == card.uid)
            .unwrap_or(0);
        st.t = self.show_then_send(
            st.t,
            Showing {
                card: card.card_ref(),
                from: st.hand_spot(card.uid),
                dest: Anchor::ExhaustPile,
                side: 0,
                rank: (k, st.lone_exhausts.len()),
                hides: None,
                tint: None,
                pulse: self.s(EXHAUST_PULSE_MS),
            },
            st.ctx.anchors.bounds.width,
        );
    }

    fn sched_card_added(&mut self, st: &mut Sched, card: &Card) {
        let ctx = st.ctx;
        let in_hand = ctx.hand.iter().any(|c| c.uid == card.uid);
        if st.quick_adds.contains(&card.uid) {
            // A card that made it goes straight to where it belongs.
            let move_dur = self.s(280);
            self.push_flight(Flight {
                card: card.card_ref(),
                from: Anchor::Player,
                to: if in_hand {
                    Anchor::HandCard(card.uid)
                } else {
                    Anchor::DiscardPile
                },
                start: st.t,
                move_dur,
                dur: move_dur,
                hides: in_hand.then_some(card.uid),
                tint: Some(theme::STATUS),
            });
            st.t += self.s(80);
            return;
        }
        // A new card is shown in the middle of the screen first, the ones made
        // together side by side, and only then goes where it belongs: into
        // the hand (shown in the middle), or into the draw pile (shown a bit
        // to the left) or the discard pile (a bit to the right).
        let in_draw = ctx.draw.iter().any(|c| c.uid == card.uid);
        let (dest, side) = if in_hand {
            (Anchor::HandCard(card.uid), 0)
        } else if in_draw {
            (Anchor::DrawPile, -SHOW_SHIFT)
        } else {
            (Anchor::DiscardPile, SHOW_SHIFT)
        };
        let k = st.added.iter().position(|u| *u == card.uid).unwrap_or(0);
        st.t = self.show_then_send(
            st.t,
            Showing {
                card: card.card_ref(),
                from: Anchor::Player,
                dest,
                side,
                rank: (k, st.added.len()),
                hides: in_hand.then_some(card.uid),
                tint: Some(theme::STATUS),
                pulse: 0,
            },
            ctx.anchors.bounds.width,
        );
    }

    fn sched_mush_changed(&mut self, st: &Sched, before: Option<Mush>, after: Option<Mush>) {
        let t = st.t;
        let growing = after.is_some_and(|mush| before.is_none_or(|old| mush.max_hp > old.max_hp));
        let glow_until = t + if growing { self.s(250) } else { 0 };
        self.mush_changes.push(MushChange {
            at: t,
            before,
            after,
            glow_until,
        });
        self.end = self.end.max(glow_until);
    }

    fn sched_damage(
        &mut self,
        st: &mut Sched,
        target: Combatant,
        blocked: i32,
        hp_loss: i32,
        hp_left: i32,
    ) {
        // The next hit its animation marks is when this one lands. (Past the
        // last mark the rest keep their old spacing from it.)
        let mut marked = false;
        if target == Combatant::Player
            && let Some(mark) = st.hit_marks.pop_front()
        {
            st.t = st.t.max(mark);
            marked = true;
        }
        let t = st.t;
        let at = st.ctx.anchors.anchor_of(target);
        let (text, color, flash) = if hp_loss > 0 {
            (format!("-{hp_loss}"), theme::BAD, theme::BAD)
        } else if blocked > 0 {
            ("Blocked".to_string(), theme::BLOCK, theme::BLOCK)
        } else {
            ("0".to_string(), theme::DIM, theme::DIM)
        };
        self.float(text, color, at, t, 750);
        let dur = self.s(240);
        self.push_effect(Effect {
            who: target,
            fx: Fx::Flash(flash),
            start: t,
            dur,
        });
        if hp_loss > 0 {
            self.sched_hurt(st.ctx, target, t, dur);
        }
        let from = self
            .hp
            .get(&target)
            .and_then(|v| v.last())
            .map(|tw| tw.to)
            .unwrap_or((hp_left + hp_loss) as f32);
        let tween = Tween {
            start: t,
            dur: ((320.0 * self.speed.scale()).round() as Ms).max(1),
            from,
            to: hp_left as f32,
        };
        self.end = self.end.max(tween.end());
        self.hp.entry(target).or_default().push(tween);
        // The block that soaked it up is used up as it lands.
        if blocked > 0 {
            let left = (self.shown_block(target) - blocked as f32).max(0.0);
            self.block_to(target, left, t, 320);
        }
        // The next marked hit comes at its own time.
        if !(marked && !st.hit_marks.is_empty()) {
            st.t += self.s(130);
        }
    }

    /// How a hit that took Health shows on its target.
    fn sched_hurt(&mut self, ctx: &SchedCtx, target: Combatant, t: Ms, dur: Ms) {
        // You shudder; an enemy is knocked back and settles.
        // A sprite that has a `hit` animation flinches in it instead.
        let flinch = match target {
            Combatant::Enemy(i) => enemy_kind(ctx, i)
                .and_then(|k| self.sprite_steps(k, &["hit"]))
                .map(|steps| (i, steps)),
            Combatant::Player => None,
        };
        if let Some((i, steps)) = flinch {
            self.play(i, t, steps);
        } else {
            let (fx, dur) = match target {
                Combatant::Player => (Fx::Shake, dur),
                Combatant::Enemy(_) => (Fx::Recoil, self.s(RECOIL_MS)),
            };
            self.push_effect(Effect {
                who: target,
                fx,
                start: t,
                dur,
            });
        }
        if target == Combatant::Player {
            self.push_effect(Effect {
                who: target,
                fx: Fx::Pose(Pose::Hit),
                start: t,
                dur,
            });
        }
    }

    fn sched_block_gained(&mut self, st: &mut Sched, who: Combatant, amount: i32) {
        let t = st.t;
        let up = self.shown_block(who) + amount as f32;
        self.block_to(who, up, t, 200);
        self.float(
            format!("+{amount}"),
            theme::BLOCK,
            st.ctx.anchors.anchor_of(who),
            t,
            700,
        );
        let dur = self.s(200);
        self.push_effect(Effect {
            who,
            fx: Fx::Flash(theme::BLOCK),
            start: t,
            dur,
        });
        if who == Combatant::Player {
            self.push_effect(Effect {
                who,
                fx: Fx::Pose(Pose::Blocking),
                start: t,
                dur,
            });
        }
        st.t += self.s(90);
    }

    fn sched_status_changed(
        &mut self,
        st: &mut Sched,
        who: Combatant,
        status: Status,
        delta: i32,
        total: i32,
    ) {
        let t = st.t;
        // Poison and the timed debuffs tick down every turn;
        // that isn't news. Only say so when one runs out.
        let ticking = delta < 0
            && matches!(
                status,
                Status::Poison
                    | Status::Weak
                    | Status::Vulnerable
                    | Status::Frail
                    | Status::Stunned
            );
        self.statuses
            .entry((who, status))
            .or_default()
            .push(StatusStep {
                at: t,
                before: total - delta,
                after: total,
            });
        let at = st.ctx.anchors.anchor_of(who);
        if ticking {
            if total <= 0 {
                self.float(
                    format!("{} wore off", icons::status_glyphs(status)),
                    theme::DIM,
                    at,
                    t,
                    800,
                );
                st.t += self.s(90);
            }
        } else {
            let sign = if delta >= 0 { "+" } else { "" };
            self.float(
                format!("{sign}{delta} {}", icons::status_glyphs(status)),
                theme::status_color(status),
                at,
                t,
                800,
            );
            st.t += self.s(90);
        }
    }

    fn sched_enemy_acted(&mut self, st: &mut Sched, enemy: usize, mv: EnemyMove) {
        // A pause between one enemy and the next.
        if st.enemy_acted {
            st.t += self.s(ENEMY_GAP_MS);
        }
        st.enemy_acted = true;
        let t = st.t;
        st.hide_from.entry(enemy).or_insert(t);
        let who = Combatant::Enemy(enemy);
        // An enemy's Block is gone when its own turn comes round.
        self.block_to(who, 0.0, t, 250);
        let kind = MoveKind::of(mv);
        // What the enemy's sprite has to show for this move, if anything: the
        // move's own animation first, then the one of its kind.
        let sprite = enemy_kind(st.ctx, enemy);
        let own = move_animation(mv);
        let own_steps = sprite.and_then(|k| self.sprite_steps(k, &[own.as_str()]));
        if kind != MoveKind::Attack {
            self.sched_enemy_nonattack(st, enemy, mv, kind, own_steps);
            return;
        }
        // It gathers itself, then strikes; the hit lands as it reaches you. A
        // sprite that has a `windup` or an `attack` animation plays it in place
        // of the step back and the lunge; the hit lands as much into it.
        // The times its animation says a hit lands, if it says.
        let mut marks = Vec::new();
        let (windup, hit_after) = if let Some(steps) = own_steps {
            marks = hit_times(t, &steps);
            let total = self.play(enemy, t, steps);
            let lands = self.s(WINDUP_MS + HIT_AFTER_LUNGE_MS);
            (total.min(lands), 0)
        } else {
            let windup_steps = sprite.and_then(|k| self.sprite_steps(k, &["windup"]));
            let attack_steps = sprite.and_then(|k| self.sprite_steps(k, &["attack"]));
            let windup = match windup_steps {
                Some(steps) => self.play(enemy, t, steps),
                None => {
                    let windup = self.s(WINDUP_MS);
                    self.push_effect(Effect {
                        who,
                        fx: Fx::Windup,
                        start: t,
                        dur: windup,
                    });
                    windup
                }
            };
            let hit_after = match attack_steps {
                Some(steps) => {
                    marks = hit_times(t + windup, &steps);
                    let total = self.play(enemy, t + windup, steps);
                    total.min(self.s(HIT_AFTER_LUNGE_MS))
                }
                None => {
                    let dur = self.s(LUNGE_MS);
                    self.push_effect(Effect {
                        who,
                        fx: Fx::Lunge,
                        start: t + windup,
                        dur,
                    });
                    self.s(HIT_AFTER_LUNGE_MS)
                }
            };
            (windup, hit_after)
        };
        self.float(mv.name(), theme::DIM, Anchor::Enemy(enemy), t, 650);
        match marks.first() {
            // The first hit lands at the first mark, the rest at theirs.
            Some(first) => {
                st.t = *first;
                st.hit_marks = marks.into();
            }
            None => st.t += windup + hit_after,
        }
    }

    /// An enemy move that is not a strike.
    fn sched_enemy_nonattack(
        &mut self,
        st: &mut Sched,
        enemy: usize,
        mv: EnemyMove,
        kind: MoveKind,
        own_steps: Option<Vec<PlayStep>>,
    ) {
        let t = st.t;
        let who = Combatant::Enemy(enemy);
        let sprite = enemy_kind(st.ctx, enemy);
        // Not a strike: it rises where it stands and glows in the colour
        // of what it does; what it does shows as the glow peaks.
        let dur = self.s(MOVE_PULSE_MS);
        let steps = own_steps.or_else(|| {
            let name = match kind {
                MoveKind::Block => "block",
                MoveKind::Buff => "buff",
                MoveKind::Debuff => "debuff",
                _ => "other",
            };
            sprite.and_then(|k| self.sprite_steps(k, &[name]))
        });
        match steps {
            Some(steps) => {
                self.play(enemy, t, steps);
            }
            None => self.push_effect(Effect {
                who,
                fx: Fx::Pulse,
                start: t,
                dur,
            }),
        }
        self.push_effect(Effect {
            who,
            fx: Fx::Flash(kind.color()),
            start: t,
            dur,
        });
        if kind == MoveKind::Debuff {
            // You are the one it is aimed at.
            let at = t + self.s(MOVE_PULSE_EFFECT_MS);
            let dur = self.s(240);
            self.push_effect(Effect {
                who: Combatant::Player,
                fx: Fx::Flash(theme::POWER),
                start: at,
                dur,
            });
        }
        self.float(mv.name(), theme::DIM, Anchor::Enemy(enemy), t, 650);
        st.t += self.s(MOVE_PULSE_EFFECT_MS);
    }

    /// An enemy that died or (`fled`) ran off the stage.
    fn sched_enemy_left(&mut self, st: &mut Sched, enemy: usize, fled: bool) {
        let t = st.t;
        let kind = st
            .ctx
            .anchors
            .enemies
            .get(enemy)
            .map(|e| e.kind)
            .or_else(|| st.ctx.kinds.get(enemy).copied());
        if let Some(kind) = kind {
            // An enemy that runs away does not die: it runs off the stage.
            let (exit, ms) = if fled {
                (Exit::Flees, death::FLEE_MS)
            } else {
                (Exit::Dies, death::duration_ms(kind))
            };
            // A sprite with a `death` animation dies in that, not by crumbling.
            let own = (exit == Exit::Dies)
                .then(|| self.sprite_steps(kind, &["death"]))
                .flatten();
            let sprite = own.is_some();
            let dur = match own {
                Some(steps) => steps.iter().map(|s| s.dur).sum(),
                None => self.s(ms),
            };
            let now = self.now;
            let steps = self.slots.entry(enemy).or_default();
            if steps.is_empty() {
                steps.push(SlotStep::Prior { at: now, kind });
            }
            steps.push(SlotStep::Dying {
                at: t,
                dur,
                kind,
                exit,
                sprite,
            });
            self.end = self.end.max(t + dur);
        }
        st.t += self.s(150);
    }

    fn sched_enemy_spawned(&mut self, st: &mut Sched, enemy: usize) {
        let t = st.t;
        let now = self.now;
        // A sprite with a `spawn` animation appears in that, not by fading in.
        let own = enemy_kind(st.ctx, enemy).and_then(|k| self.sprite_steps(k, &["spawn"]));
        let sprite = own.is_some();
        let appear = match &own {
            Some(steps) => steps.iter().map(|s| s.dur).sum(),
            None => self.s(400),
        };
        let steps = self.slots.entry(enemy).or_default();
        let gone_at = steps
            .iter()
            .rev()
            .find_map(|s| match s {
                SlotStep::Dying { at, dur, .. } => Some(at + dur),
                _ => None,
            })
            .unwrap_or(t);
        if steps.is_empty() {
            steps.push(SlotStep::Hidden { at: now });
        }
        steps.push(SlotStep::Hidden { at: gone_at });
        let start = gone_at.max(t) + 60;
        steps.push(SlotStep::Appearing {
            at: start,
            dur: appear,
            sprite,
        });
        if let Some(own) = own {
            self.play(enemy, start, own);
        }
        self.end = self.end.max(start + appear);
        st.t += self.s(100);
    }

    fn sched_phase_changed(&mut self, st: &mut Sched, enemy: usize, phase: u8) {
        let t = st.t;
        let dur = self.s(1100);
        self.push_floater(Floater {
            text: format!("PHASE {phase}"),
            color: theme::GOLD,
            at: Anchor::Enemy(enemy),
            start: t,
            dur,
            big: true,
        });
        let sh = self.s(400);
        self.push_effect(Effect {
            who: Combatant::Enemy(enemy),
            fx: Fx::Shake,
            start: t,
            dur: sh,
        });
        self.push_effect(Effect {
            who: Combatant::Enemy(enemy),
            fx: Fx::Flash(theme::GOLD),
            start: t,
            dur: sh,
        });
        st.t += self.s(350);
    }
}
