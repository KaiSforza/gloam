//! Animation. Purely visual: the game state is always already final, and
//! this layer replays combat events as short movements on top of it.
//!
//! Everything is driven by [`Anim::tick`] with a number of milliseconds, so
//! tests can step time by hand. With [`AnimSpeed::Off`] nothing is ever
//! scheduled and the screen behaves exactly as it did before animations.
//!
//! Positions are described with [`Anchor`]s ("the third hand card", "enemy 1",
//! "the discard pile") and turned into screen rectangles by [`Anchors`], which
//! each frame's drawing fills in. That way a moving card follows its target
//! even if the layout changes under it.

use crate::icons;
use crate::theme;
use gloam_core::card::{Card, CardRef, CardTarget};
use gloam_core::enemy::{EnemyKind, EnemyMove};
use gloam_core::event::{Combatant, Event};
use gloam_core::status::Status;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::Color;
use std::collections::{HashMap, HashSet};

pub type Ms = u64;

/// How much to animate.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AnimSpeed {
    #[default]
    Off,
    Fast,
    Normal,
}

impl AnimSpeed {
    pub const ALL: [AnimSpeed; 3] = [AnimSpeed::Off, AnimSpeed::Fast, AnimSpeed::Normal];

    pub fn name(self) -> &'static str {
        match self {
            AnimSpeed::Off => "Off",
            AnimSpeed::Fast => "Fast",
            AnimSpeed::Normal => "Normal",
        }
    }

    /// Multiplier on every duration.
    pub fn scale(self) -> f32 {
        match self {
            AnimSpeed::Off => 0.0,
            AnimSpeed::Fast => 0.5,
            AnimSpeed::Normal => 1.0,
        }
    }

    pub fn next(self) -> AnimSpeed {
        match self {
            AnimSpeed::Off => AnimSpeed::Fast,
            AnimSpeed::Fast => AnimSpeed::Normal,
            AnimSpeed::Normal => AnimSpeed::Off,
        }
    }

    pub fn parse(s: &str) -> Option<AnimSpeed> {
        match s.to_ascii_lowercase().as_str() {
            "off" | "none" | "no" | "false" => Some(AnimSpeed::Off),
            "fast" => Some(AnimSpeed::Fast),
            "normal" | "on" | "true" => Some(AnimSpeed::Normal),
            _ => None,
        }
    }
}

// ---- small math ---------------------------------------------------------

pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t.clamp(0.0, 1.0)
}

/// Fast start, gentle landing.
pub fn ease_out(t: f32) -> f32 {
    let u = 1.0 - t.clamp(0.0, 1.0);
    1.0 - u * u * u
}

pub fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Blend two colors. Only RGB colors can be blended; anything else switches
/// over halfway.
pub fn mix(a: Color, b: Color, t: f32) -> Color {
    match (a, b) {
        (Color::Rgb(r1, g1, b1), Color::Rgb(r2, g2, b2)) => Color::Rgb(
            lerp(r1 as f32, r2 as f32, t).round() as u8,
            lerp(g1 as f32, g2 as f32, t).round() as u8,
            lerp(b1 as f32, b2 as f32, t).round() as u8,
        ),
        _ => {
            if t < 0.5 {
                a
            } else {
                b
            }
        }
    }
}

pub fn lerp_rect(a: Rect, b: Rect, t: f32) -> Rect {
    let f = |x: u16, y: u16| lerp(x as f32, y as f32, t).round().max(0.0) as u16;
    Rect::new(
        f(a.x, b.x),
        f(a.y, b.y),
        f(a.width, b.width),
        f(a.height, b.height),
    )
}

fn center_of(r: Rect) -> (u16, u16) {
    (r.x + r.width / 2, r.y + r.height / 2)
}

/// A `w` x `h` rect centered on the middle of `r`.
fn centered_in(r: Rect, w: u16, h: u16) -> Rect {
    let (cx, cy) = center_of(r);
    Rect::new(cx.saturating_sub(w / 2), cy.saturating_sub(h / 2), w, h)
}

// ---- where things are ----------------------------------------------------

/// A place on screen, resolved to a rectangle by [`Anchors`] at draw time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Anchor {
    /// A fixed rectangle (where a card was when it was played).
    Rect(Rect),
    /// A card's slot in the hand.
    HandCard(u32),
    Enemy(usize),
    Player,
    DrawPile,
    DiscardPile,
    ExhaustPile,
    /// The middle of the stage.
    Center,
    /// The deck count in the top bar.
    Deck,
    Gold,
    Relics,
}

/// What an enemy panel looked like in the last frame.
#[derive(Clone, Copy, Debug)]
pub struct EnemySnap {
    pub rect: Rect,
    pub kind: EnemyKind,
    pub intent: EnemyMove,
}

/// The layout of the last frame, filled in by drawing.
#[derive(Clone, Debug, Default)]
pub struct Anchors {
    pub bounds: Rect,
    pub hand_area: Rect,
    /// Every card in the hand, in order, with its (unshifted) rectangle.
    pub hand: Vec<(u32, Rect)>,
    pub enemies: Vec<EnemySnap>,
    pub player: Rect,
    pub draw_pile: Rect,
    pub discard_pile: Rect,
    pub exhaust_pile: Rect,
    pub center: Rect,
    pub deck: Rect,
    pub gold: Rect,
    pub relics: Rect,
}

pub const CARD_SIZE: (u16, u16) = (crate::widgets::CARD_W, crate::widgets::CARD_H);
const PILE_SIZE: (u16, u16) = (8, 3);

impl Anchors {
    pub fn hand_rect(&self, uid: u32) -> Option<Rect> {
        self.hand.iter().find(|(u, _)| *u == uid).map(|(_, r)| *r)
    }

    /// The rectangle a card should occupy when it arrives at `anchor`.
    pub fn resolve(&self, anchor: Anchor) -> Rect {
        let (cw, ch) = CARD_SIZE;
        let card_at = |r: Rect| centered_in(r, cw, ch);
        let pile = |r: Rect| centered_in(r, PILE_SIZE.0, PILE_SIZE.1);
        match anchor {
            Anchor::Rect(r) => r,
            Anchor::HandCard(uid) => self
                .hand_rect(uid)
                .unwrap_or_else(|| centered_in(self.hand_area, cw, ch)),
            Anchor::Enemy(i) => self
                .enemies
                .get(i)
                .map(|e| card_at(e.rect))
                .unwrap_or_else(|| card_at(self.center)),
            Anchor::Player => card_at(self.player),
            Anchor::DrawPile => pile(self.draw_pile),
            Anchor::DiscardPile => pile(self.discard_pile),
            Anchor::ExhaustPile => pile(self.exhaust_pile),
            Anchor::Center => card_at(self.center),
            Anchor::Deck => pile(self.deck),
            Anchor::Gold => pile(self.gold),
            Anchor::Relics => pile(self.relics),
        }
    }

    /// Where a floating label sits for `anchor`: the top middle of its area.
    pub fn label_spot(&self, anchor: Anchor) -> (u16, u16) {
        let area = match anchor {
            Anchor::Rect(r) => r,
            Anchor::HandCard(uid) => self.hand_rect(uid).unwrap_or(self.hand_area),
            Anchor::Enemy(i) => self.enemies.get(i).map(|e| e.rect).unwrap_or(self.center),
            Anchor::Player => self.player,
            Anchor::DrawPile => self.draw_pile,
            Anchor::DiscardPile => self.discard_pile,
            Anchor::ExhaustPile => self.exhaust_pile,
            Anchor::Center => self.center,
            Anchor::Deck => self.deck,
            Anchor::Gold => self.gold,
            Anchor::Relics => self.relics,
        };
        let (cx, _) = center_of(area);
        // Over the face of a panel; on the line of a counter.
        let y = match anchor {
            Anchor::Enemy(_) | Anchor::Player | Anchor::Center => area.y + 3,
            _ => area.y,
        };
        (cx, y)
    }

    pub fn anchor_of(&self, who: Combatant) -> Anchor {
        match who {
            Combatant::Player => Anchor::Player,
            Combatant::Enemy(i) => Anchor::Enemy(i),
        }
    }
}

// ---- the things that move -----------------------------------------------

#[derive(Clone, Debug)]
pub struct Flight {
    pub card: CardRef,
    pub from: Anchor,
    pub to: Anchor,
    pub start: Ms,
    /// How long the movement itself takes.
    pub move_dur: Ms,
    /// How long the sprite stays on screen (it rests at `to` after moving).
    pub dur: Ms,
    /// A hand card that stays hidden until this flight ends.
    pub hides: Option<u32>,
    /// Border color override (exhaust, steal, ...).
    pub tint: Option<Color>,
}

impl Flight {
    pub fn end(&self) -> Ms {
        self.start + self.dur.max(self.move_dur)
    }

    pub fn active(&self, now: Ms) -> bool {
        now >= self.start && now < self.end()
    }

    /// 0 at the start of the movement, 1 once it has arrived.
    pub fn progress(&self, now: Ms) -> f32 {
        if now <= self.start {
            0.0
        } else if self.move_dur == 0 || now >= self.start + self.move_dur {
            1.0
        } else {
            ease_out((now - self.start) as f32 / self.move_dur as f32)
        }
    }
}

#[derive(Clone, Debug)]
pub struct Floater {
    pub text: String,
    pub color: Color,
    pub at: Anchor,
    pub start: Ms,
    pub dur: Ms,
    pub big: bool,
}

impl Floater {
    /// 0..1 through its life, if it is on screen now.
    pub fn life(&self, now: Ms) -> Option<f32> {
        (now >= self.start && now < self.start + self.dur)
            .then(|| (now - self.start) as f32 / self.dur.max(1) as f32)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fx {
    Flash(Color),
    Shake,
    /// An enemy lunging toward the player.
    Lunge,
}

#[derive(Clone, Copy, Debug)]
pub struct Effect {
    pub who: Combatant,
    pub fx: Fx,
    pub start: Ms,
    pub dur: Ms,
}

/// A number moving smoothly from one value to another.
#[derive(Clone, Copy, Debug)]
pub struct Tween {
    pub start: Ms,
    pub dur: Ms,
    pub from: f32,
    pub to: f32,
}

impl Tween {
    pub fn at(&self, now: Ms) -> f32 {
        if now <= self.start {
            self.from
        } else if now >= self.start + self.dur {
            self.to
        } else {
            lerp(
                self.from,
                self.to,
                smooth((now - self.start) as f32 / self.dur as f32),
            )
        }
    }

    fn end(&self) -> Ms {
        self.start + self.dur
    }
}

/// The value of a chain of tweens, or `real` if there is no chain.
fn track_value(track: &[Tween], now: Ms, real: f32) -> f32 {
    match track.iter().rev().find(|t| t.start <= now) {
        Some(t) => t.at(now),
        None => track.first().map(|t| t.from).unwrap_or(real),
    }
}

#[derive(Clone, Copy, Debug)]
struct IntentStep {
    at: Ms,
    from: EnemyMove,
    to: EnemyMove,
}

/// What an enemy slot looks like over time.
#[derive(Clone, Copy, Debug)]
enum SlotStep {
    /// Still the old enemy, alive on screen.
    Prior {
        at: Ms,
        kind: EnemyKind,
    },
    Dying {
        at: Ms,
        dur: Ms,
        kind: EnemyKind,
    },
    /// An empty slot.
    Hidden {
        at: Ms,
    },
    Appearing {
        at: Ms,
        dur: Ms,
    },
}

impl SlotStep {
    fn at(&self) -> Ms {
        match *self {
            SlotStep::Prior { at, .. }
            | SlotStep::Dying { at, .. }
            | SlotStep::Hidden { at }
            | SlotStep::Appearing { at, .. } => at,
        }
    }
}

/// How to draw an enemy slot right now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SlotView {
    /// Whatever the game state says.
    Normal,
    /// The enemy that is leaving, `dissolve` of the way gone (0 = intact).
    Ghost { kind: EnemyKind, dissolve: f32 },
    /// Nothing there yet.
    Vacant,
    /// The new enemy fading in.
    Appearing { dissolve: f32 },
}

#[derive(Clone, Debug)]
struct Transition {
    start: Ms,
    dur: Ms,
    from: Buffer,
}

const PULSE_MS: Ms = 260;
const TRANSITION_MS: Ms = 300;

#[derive(Clone, Debug, Default)]
pub struct Anim {
    speed: AnimSpeed,
    now: Ms,
    /// End of the sequential timeline: where the next event is placed.
    cursor: Ms,
    /// End of everything scheduled.
    end: Ms,
    flights: Vec<Flight>,
    floaters: Vec<Floater>,
    effects: Vec<Effect>,
    hp: HashMap<Combatant, Vec<Tween>>,
    /// Block as it is shown: it grows, soaks up hits and wears off over time, instead
    /// of jumping to what it is once the whole turn has been worked out.
    block: HashMap<Combatant, Vec<Tween>>,
    /// Where each shown block was heading when last scheduled.
    last_block: HashMap<Combatant, f32>,
    energy: Vec<Tween>,
    last_energy: Option<f32>,
    intents: HashMap<usize, Vec<IntentStep>>,
    slots: HashMap<usize, Vec<SlotStep>>,
    /// Smoothed x of each hand card, so the rest slide when one leaves.
    hand_x: HashMap<u32, f32>,
    sliding: bool,
    transition: Option<Transition>,
    pulses: Vec<(usize, Ms)>,
    last_cursor: Option<(u8, usize)>,
}

/// What scheduling needs to know about the fight.
pub struct SchedCtx<'a> {
    pub anchors: &'a Anchors,
    /// The hand as it is now (after the events).
    pub hand: &'a [Card],
    /// The enemy kinds as they are now.
    pub kinds: &'a [EnemyKind],
    /// The player's Block as it is now (after the events).
    pub player_block: i32,
    /// Each enemy's Block as it is now.
    pub enemy_blocks: &'a [i32],
}

impl Anim {
    pub fn new(speed: AnimSpeed) -> Anim {
        Anim {
            speed,
            ..Anim::default()
        }
    }

    pub fn speed(&self) -> AnimSpeed {
        self.speed
    }

    pub fn enabled(&self) -> bool {
        self.speed != AnimSpeed::Off
    }

    pub fn set_speed(&mut self, speed: AnimSpeed) {
        self.speed = speed;
        self.clear();
    }

    /// Drop everything in flight.
    pub fn clear(&mut self) {
        let speed = self.speed;
        *self = Anim::new(speed);
    }

    pub fn now(&self) -> Ms {
        self.now
    }

    /// Something is still moving (or about to).
    pub fn busy(&self) -> bool {
        self.enabled() && (self.now < self.end || self.sliding)
    }

    /// Scale a duration by the speed setting.
    fn s(&self, ms: Ms) -> Ms {
        ((ms as f32 * self.speed.scale()).round() as Ms).max(1)
    }

    // ---- time ----------------------------------------------------------

    /// Advance by `dt` milliseconds. `anchors` is the last frame's layout,
    /// used to slide hand cards toward their places.
    pub fn tick(&mut self, dt: Ms, anchors: &Anchors) {
        if !self.enabled() {
            return;
        }
        self.now += dt;
        self.slide_hand(dt, anchors);
        if self.now >= self.end {
            self.finish_scripts();
        }
    }

    /// Jump to the end of everything. Any key or click does this, so
    /// animations never make you wait.
    pub fn finish_all(&mut self) {
        self.finish_scripts();
        self.hand_x.clear();
        self.sliding = false;
    }

    fn finish_scripts(&mut self) {
        self.now = 0;
        self.cursor = 0;
        self.end = 0;
        self.flights.clear();
        self.floaters.clear();
        self.effects.clear();
        self.hp.clear();
        self.block.clear();
        self.energy.clear();
        self.intents.clear();
        self.slots.clear();
        self.transition = None;
        self.pulses.clear();
    }

    fn slide_hand(&mut self, dt: Ms, anchors: &Anchors) {
        let k = 1.0 - (-(dt as f32) / 70.0).exp();
        let live: HashSet<u32> = anchors.hand.iter().map(|(u, _)| *u).collect();
        self.hand_x.retain(|u, _| live.contains(u));
        let mut moving = false;
        for (uid, rect) in &anchors.hand {
            let target = rect.x as f32;
            let x = self.hand_x.entry(*uid).or_insert(target);
            *x += (target - *x) * k;
            if (target - *x).abs() > 0.5 {
                moving = true;
            } else {
                *x = target;
            }
        }
        self.sliding = moving;
    }

    // ---- scheduling helpers ---------------------------------------------

    fn push_flight(&mut self, f: Flight) {
        self.end = self.end.max(f.end());
        self.flights.push(f);
    }

    fn push_floater(&mut self, f: Floater) {
        self.end = self.end.max(f.start + f.dur);
        self.floaters.push(f);
    }

    fn push_effect(&mut self, e: Effect) {
        self.end = self.end.max(e.start + e.dur);
        self.effects.push(e);
    }

    fn float(&mut self, text: impl Into<String>, color: Color, at: Anchor, start: Ms, dur: Ms) {
        let dur = self.s(dur);
        self.push_floater(Floater {
            text: text.into(),
            color,
            at,
            start,
            dur,
            big: false,
        });
    }

    fn fly(&mut self, card: CardRef, from: Anchor, to: Anchor, start: Ms, move_ms: Ms) {
        let move_dur = self.s(move_ms);
        self.push_flight(Flight {
            card,
            from,
            to,
            start,
            move_dur,
            dur: move_dur,
            hides: None,
            tint: None,
        });
    }

    /// A reward card flying into the deck (or any one-off flight).
    pub fn fly_to_deck(&mut self, card: CardRef, from: Rect) {
        if !self.enabled() {
            return;
        }
        let start = self.now;
        self.fly(card, Anchor::Rect(from), Anchor::Deck, start, 380);
    }

    /// A short label near the gold, relics, or anywhere else.
    pub fn float_at(&mut self, text: impl Into<String>, color: Color, at: Anchor) {
        if !self.enabled() {
            return;
        }
        let start = self.now;
        self.float(text, color, at, start, 900);
    }

    // ---- scheduling combat events -----------------------------------------

    /// Turn the events of one action (or the opening of a fight) into
    /// movements, placed after whatever is already playing.
    pub fn schedule_combat(&mut self, events: &[Event], ctx: &SchedCtx) {
        if !self.enabled() || events.is_empty() {
            return;
        }
        let mut t = self.now.max(self.cursor);
        let mut exhausted_by_play: HashSet<u32> = HashSet::new();
        let anchors = ctx.anchors;
        let hand_spot = |uid: u32| -> Anchor {
            match anchors.hand_rect(uid) {
                Some(r) => Anchor::Rect(r),
                None => Anchor::Rect(centered_in(anchors.hand_area, CARD_SIZE.0, CARD_SIZE.1)),
            }
        };

        for (i, ev) in events.iter().enumerate() {
            match ev {
                Event::TurnStarted { turn } => {
                    if *turn == 1 {
                        // A new fight starts with nothing.
                        self.last_block.clear();
                        self.block.clear();
                    } else {
                        // Block wears off as your turn begins (some of it may be kept).
                        let kept = self
                            .shown_block(Combatant::Player)
                            .min(ctx.player_block as f32);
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
                    t += self.s(100);
                }
                Event::Shuffled => {
                    self.float("Shuffle", theme::DIM, Anchor::DrawPile, t, 700);
                    t += self.s(120);
                }
                Event::CardDrawn { card } => {
                    let move_dur = self.s(260);
                    self.push_flight(Flight {
                        card: card.card_ref(),
                        from: Anchor::DrawPile,
                        to: Anchor::HandCard(card.uid),
                        start: t,
                        move_dur,
                        dur: move_dur,
                        hides: Some(card.uid),
                        tint: None,
                    });
                    t += self.s(70);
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
                        start: t,
                        dur: self.s(150),
                        from,
                        to,
                    });
                    self.last_energy = Some(to);
                }
                Event::CardPlayed { card, target } => {
                    let def = card.def();
                    let dest = match target {
                        Some(e) => Anchor::Enemy(*e),
                        None if def.target == CardTarget::AllEnemies => Anchor::Center,
                        None => Anchor::Player,
                    };
                    let exhausts = events[i + 1..].iter().any(
                        |e| matches!(e, Event::CardExhausted { card: c } if c.uid == card.uid),
                    );
                    let (fate, tint) = if exhausts {
                        exhausted_by_play.insert(card.uid);
                        (Anchor::ExhaustPile, Some(theme::STATUS))
                    } else if def.kind == gloam_core::card::CardKind::Power {
                        (Anchor::Player, Some(theme::POWER))
                    } else {
                        (Anchor::DiscardPile, None)
                    };
                    let reach = self.s(200);
                    let hold = self.s(80);
                    self.push_flight(Flight {
                        card: card.card_ref(),
                        from: hand_spot(card.uid),
                        to: dest,
                        start: t,
                        move_dur: reach,
                        dur: reach + hold,
                        hides: None,
                        tint: None,
                    });
                    let leave = self.s(240);
                    self.push_flight(Flight {
                        card: card.card_ref(),
                        from: dest,
                        to: fate,
                        start: t + reach + hold,
                        move_dur: leave,
                        dur: leave,
                        hides: None,
                        tint,
                    });
                    t += reach;
                }
                Event::CardDiscarded { card } => {
                    let leave = self.s(240);
                    self.push_flight(Flight {
                        card: card.card_ref(),
                        from: hand_spot(card.uid),
                        to: Anchor::DiscardPile,
                        start: t,
                        move_dur: leave,
                        dur: leave,
                        hides: None,
                        tint: None,
                    });
                    t += self.s(40);
                }
                Event::CardExhausted { card } => {
                    if !exhausted_by_play.contains(&card.uid) {
                        let leave = self.s(260);
                        self.push_flight(Flight {
                            card: card.card_ref(),
                            from: hand_spot(card.uid),
                            to: Anchor::ExhaustPile,
                            start: t,
                            move_dur: leave,
                            dur: leave,
                            hides: None,
                            tint: Some(theme::STATUS),
                        });
                        t += self.s(40);
                    }
                }
                Event::CardAdded { card } => {
                    let in_hand = ctx.hand.iter().any(|c| c.uid == card.uid);
                    let move_dur = self.s(280);
                    self.push_flight(Flight {
                        card: card.card_ref(),
                        from: Anchor::Player,
                        to: if in_hand {
                            Anchor::HandCard(card.uid)
                        } else {
                            Anchor::DiscardPile
                        },
                        start: t,
                        move_dur,
                        dur: move_dur,
                        hides: in_hand.then_some(card.uid),
                        tint: Some(theme::STATUS),
                    });
                    t += self.s(80);
                }
                Event::CardStolen { enemy, card } => {
                    let move_dur = self.s(320);
                    self.push_flight(Flight {
                        card: card.card_ref(),
                        from: Anchor::DrawPile,
                        to: Anchor::Enemy(*enemy),
                        start: t,
                        move_dur,
                        dur: move_dur,
                        hides: None,
                        tint: Some(theme::POWER),
                    });
                    self.float("Stolen!", theme::BAD, Anchor::Enemy(*enemy), t, 800);
                    t += self.s(200);
                }
                Event::CardReturned { card } => {
                    let move_dur = self.s(320);
                    self.push_flight(Flight {
                        card: card.card_ref(),
                        from: Anchor::Center,
                        to: Anchor::DiscardPile,
                        start: t,
                        move_dur,
                        dur: move_dur,
                        hides: None,
                        tint: Some(theme::GOOD),
                    });
                    t += self.s(100);
                }
                Event::Damage {
                    target,
                    blocked,
                    hp_loss,
                    hp_left,
                    ..
                } => {
                    let at = anchors.anchor_of(*target);
                    let (text, color, flash) = if *hp_loss > 0 {
                        (format!("-{hp_loss}"), theme::BAD, theme::BAD)
                    } else if *blocked > 0 {
                        ("Blocked".to_string(), theme::BLOCK, theme::BLOCK)
                    } else {
                        ("0".to_string(), theme::DIM, theme::DIM)
                    };
                    self.float(text, color, at, t, 750);
                    let dur = self.s(240);
                    self.push_effect(Effect {
                        who: *target,
                        fx: Fx::Flash(flash),
                        start: t,
                        dur,
                    });
                    if *hp_loss > 0 {
                        self.push_effect(Effect {
                            who: *target,
                            fx: Fx::Shake,
                            start: t,
                            dur,
                        });
                    }
                    let from = self
                        .hp
                        .get(target)
                        .and_then(|v| v.last())
                        .map(|tw| tw.to)
                        .unwrap_or((*hp_left + *hp_loss) as f32);
                    let tween = Tween {
                        start: t,
                        dur: ((320.0 * self.speed.scale()).round() as Ms).max(1),
                        from,
                        to: *hp_left as f32,
                    };
                    self.end = self.end.max(tween.end());
                    self.hp.entry(*target).or_default().push(tween);
                    // The block that soaked it up is used up as it lands.
                    if *blocked > 0 {
                        let left = (self.shown_block(*target) - *blocked as f32).max(0.0);
                        self.block_to(*target, left, t, 320);
                    }
                    t += self.s(130);
                }
                Event::BlockGained { who, amount } => {
                    let up = self.shown_block(*who) + *amount as f32;
                    self.block_to(*who, up, t, 200);
                    self.float(
                        format!("+{amount}"),
                        theme::BLOCK,
                        anchors.anchor_of(*who),
                        t,
                        700,
                    );
                    let dur = self.s(200);
                    self.push_effect(Effect {
                        who: *who,
                        fx: Fx::Flash(theme::BLOCK),
                        start: t,
                        dur,
                    });
                    t += self.s(90);
                }
                Event::StatusChanged {
                    who,
                    status,
                    delta,
                    total,
                } => {
                    // Poison and the timed debuffs tick down every turn;
                    // that isn't news. Only say so when one runs out.
                    let ticking = *delta < 0
                        && matches!(
                            status,
                            Status::Poison
                                | Status::Weak
                                | Status::Vulnerable
                                | Status::Frail
                                | Status::Stunned
                        );
                    let at = anchors.anchor_of(*who);
                    if ticking {
                        if *total <= 0 {
                            self.float(
                                format!("{} wore off", icons::status_glyphs(*status)),
                                theme::DIM,
                                at,
                                t,
                                800,
                            );
                            t += self.s(90);
                        }
                    } else {
                        let sign = if *delta >= 0 { "+" } else { "" };
                        self.float(
                            format!("{sign}{delta} {}", icons::status_glyphs(*status)),
                            theme::status_color(*status),
                            at,
                            t,
                            800,
                        );
                        t += self.s(90);
                    }
                }
                Event::EnemyActed { enemy, mv } => {
                    // An enemy's Block is gone when its own turn comes round.
                    self.block_to(Combatant::Enemy(*enemy), 0.0, t, 250);
                    let dur = self.s(320);
                    self.push_effect(Effect {
                        who: Combatant::Enemy(*enemy),
                        fx: Fx::Lunge,
                        start: t,
                        dur,
                    });
                    self.float(mv.name(), theme::DIM, Anchor::Enemy(*enemy), t, 650);
                    t += self.s(200);
                }
                Event::EnemyIntent { enemy, mv } => {
                    let from = self
                        .intents
                        .get(enemy)
                        .and_then(|v| v.last())
                        .map(|s| s.to)
                        .or_else(|| anchors.enemies.get(*enemy).map(|e| e.intent));
                    if let Some(from) = from {
                        self.intents.entry(*enemy).or_default().push(IntentStep {
                            at: t,
                            from,
                            to: *mv,
                        });
                        self.end = self.end.max(t + 1);
                    }
                }
                Event::EnemyDied { enemy } | Event::EnemyFled { enemy } => {
                    let kind = anchors
                        .enemies
                        .get(*enemy)
                        .map(|e| e.kind)
                        .or_else(|| ctx.kinds.get(*enemy).copied());
                    if let Some(kind) = kind {
                        let dur = self.s(450);
                        let now = self.now;
                        let steps = self.slots.entry(*enemy).or_default();
                        if steps.is_empty() {
                            steps.push(SlotStep::Prior { at: now, kind });
                        }
                        steps.push(SlotStep::Dying { at: t, dur, kind });
                        self.end = self.end.max(t + dur);
                    }
                    t += self.s(150);
                }
                Event::EnemySpawned { enemy, .. } => {
                    let now = self.now;
                    let appear = self.s(400);
                    let steps = self.slots.entry(*enemy).or_default();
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
                    });
                    self.end = self.end.max(start + appear);
                    t += self.s(100);
                }
                Event::PhaseChanged { enemy, phase } => {
                    let dur = self.s(1100);
                    self.push_floater(Floater {
                        text: format!("PHASE {phase}"),
                        color: theme::GOLD,
                        at: Anchor::Enemy(*enemy),
                        start: t,
                        dur,
                        big: true,
                    });
                    let sh = self.s(400);
                    self.push_effect(Effect {
                        who: Combatant::Enemy(*enemy),
                        fx: Fx::Shake,
                        start: t,
                        dur: sh,
                    });
                    self.push_effect(Effect {
                        who: Combatant::Enemy(*enemy),
                        fx: Fx::Flash(theme::GOLD),
                        start: t,
                        dur: sh,
                    });
                    t += self.s(350);
                }
                Event::Enraged { enemy } => {
                    self.float("Enraged!", theme::BAD, Anchor::Enemy(*enemy), t, 900);
                    let sh = self.s(300);
                    self.push_effect(Effect {
                        who: Combatant::Enemy(*enemy),
                        fx: Fx::Shake,
                        start: t,
                        dur: sh,
                    });
                    t += self.s(200);
                }
                Event::RelicTriggered { relic } => {
                    self.float(relic.name(), theme::ACCENT, Anchor::Player, t, 900);
                    t += self.s(120);
                }
                Event::PowerTriggered { status } => {
                    self.float(status.name(), theme::POWER, Anchor::Player, t, 800);
                    t += self.s(100);
                }
                Event::Victory | Event::Defeat => {}
            }
        }
        // Whatever else changed quietly ends up where it really is.
        self.block_to(Combatant::Player, ctx.player_block as f32, t, 250);
        for (i, b) in ctx.enemy_blocks.iter().enumerate() {
            self.block_to(Combatant::Enemy(i), *b as f32, t, 250);
        }
        self.cursor = t;
        self.end = self.end.max(t);
    }

    /// Where the shown Block of who is heading: the end of its tween chain.
    fn shown_block(&self, who: Combatant) -> f32 {
        self.block
            .get(&who)
            .and_then(|v| v.last())
            .map(|tw| tw.to)
            .or_else(|| self.last_block.get(&who).copied())
            .unwrap_or(0.0)
    }

    /// Move the shown Block of who to the value given, starting at start, over ms.
    fn block_to(&mut self, who: Combatant, to: f32, start: Ms, ms: u64) {
        let from = self.shown_block(who);
        self.last_block.insert(who, to);
        if (from - to).abs() < f32::EPSILON {
            return;
        }
        let tween = Tween {
            start,
            dur: self.s(ms),
            from,
            to,
        };
        self.end = self.end.max(tween.end());
        self.block.entry(who).or_default().push(tween);
    }

    // ---- what the drawing asks ---------------------------------------------

    /// A hand card still in the air on its way in: draw nothing for it yet.
    pub fn hidden(&self, uid: u32) -> bool {
        self.enabled()
            && self
                .flights
                .iter()
                .any(|f| f.hides == Some(uid) && self.now < f.end())
    }

    pub fn flights(&self) -> impl Iterator<Item = &Flight> + '_ {
        let now = self.now;
        self.flights.iter().filter(move |f| f.active(now))
    }

    pub fn floaters(&self) -> impl Iterator<Item = (&Floater, f32)> + '_ {
        let now = self.now;
        self.floaters
            .iter()
            .filter_map(move |f| f.life(now).map(|l| (f, l)))
    }

    /// HP as it should be shown right now.
    pub fn hp(&self, who: Combatant, real: i32) -> i32 {
        match self.hp.get(&who) {
            Some(track) if self.enabled() => {
                track_value(track, self.now, real as f32).round() as i32
            }
            _ => real,
        }
    }

    /// Block as it should be shown right now.
    pub fn block(&self, who: Combatant, real: i32) -> i32 {
        match self.block.get(&who) {
            Some(track) if self.enabled() => {
                track_value(track, self.now, real as f32).round() as i32
            }
            _ => real,
        }
    }

    pub fn energy(&self, real: i32) -> i32 {
        if self.enabled() && !self.energy.is_empty() {
            track_value(&self.energy, self.now, real as f32).round() as i32
        } else {
            real
        }
    }

    pub fn intent(&self, enemy: usize, real: EnemyMove) -> EnemyMove {
        match self.intents.get(&enemy) {
            Some(steps) if self.enabled() => match steps.iter().rev().find(|s| s.at <= self.now) {
                Some(s) => s.to,
                None => steps.first().map(|s| s.from).unwrap_or(real),
            },
            _ => real,
        }
    }

    pub fn slot(&self, enemy: usize) -> SlotView {
        let Some(steps) = self.slots.get(&enemy).filter(|_| self.enabled()) else {
            return SlotView::Normal;
        };
        let now = self.now;
        let Some(step) = steps.iter().rev().find(|s| s.at() <= now) else {
            return SlotView::Normal;
        };
        match *step {
            SlotStep::Prior { kind, .. } => SlotView::Ghost {
                kind,
                dissolve: 0.0,
            },
            SlotStep::Dying { at, dur, kind } => {
                if now < at + dur {
                    SlotView::Ghost {
                        kind,
                        dissolve: (now - at) as f32 / dur.max(1) as f32,
                    }
                } else {
                    SlotView::Normal
                }
            }
            SlotStep::Hidden { .. } => SlotView::Vacant,
            SlotStep::Appearing { at, dur } => {
                if now < at + dur {
                    SlotView::Appearing {
                        dissolve: 1.0 - (now - at) as f32 / dur.max(1) as f32,
                    }
                } else {
                    SlotView::Normal
                }
            }
        }
    }

    /// Horizontal nudge for a combatant's panel: a shake after a hit, or an
    /// enemy lunging at you.
    pub fn nudge(&self, who: Combatant) -> i16 {
        if !self.enabled() {
            return 0;
        }
        let mut dx = 0i16;
        for e in self.effects.iter().filter(|e| e.who == who) {
            if self.now < e.start || self.now >= e.start + e.dur {
                continue;
            }
            let p = (self.now - e.start) as f32 / e.dur.max(1) as f32;
            match e.fx {
                Fx::Shake => {
                    let beat = (self.now - e.start) / 45;
                    dx += if beat.is_multiple_of(2) { 1 } else { -1 };
                }
                Fx::Lunge => {
                    dx -= (4.0 * (std::f32::consts::PI * p).sin()).round() as i16;
                }
                Fx::Flash(_) => {}
            }
        }
        dx
    }

    /// A color the panel border flashes, if any.
    pub fn flash(&self, who: Combatant) -> Option<Color> {
        if !self.enabled() {
            return None;
        }
        self.effects
            .iter()
            .filter(|e| e.who == who)
            .filter(|e| self.now >= e.start && self.now < e.start + e.dur)
            .find_map(|e| match e.fx {
                Fx::Flash(c) => Some(c),
                _ => None,
            })
    }

    /// Where a hand card is drawn: its place, or somewhere on the way to it.
    pub fn hand_x(&self, uid: u32, target: u16) -> u16 {
        if !self.enabled() {
            return target;
        }
        self.hand_x
            .get(&uid)
            .map(|x| x.round().max(0.0) as u16)
            .unwrap_or(target)
    }

    // ---- menu pulses ------------------------------------------------------

    /// Note which entry of which screen the cursor is on; a change makes
    /// the new entry pulse.
    pub fn observe_cursor(&mut self, screen: u8, cursor: usize) {
        if !self.enabled() {
            return;
        }
        if self.last_cursor != Some((screen, cursor)) {
            if self.last_cursor.is_some_and(|(s, _)| s == screen) {
                self.pulses.push((cursor, self.now));
                self.end = self.end.max(self.now + PULSE_MS);
            }
            self.last_cursor = Some((screen, cursor));
        }
    }

    /// 1.0 right after the cursor lands on `entry`, fading to 0.
    pub fn pulse(&self, entry: usize) -> f32 {
        if !self.enabled() {
            return 0.0;
        }
        self.pulses
            .iter()
            .filter(|(e, _)| *e == entry)
            .filter(|(_, at)| self.now >= *at && self.now < at + PULSE_MS)
            .map(|(_, at)| 1.0 - (self.now - at) as f32 / PULSE_MS as f32)
            .fold(0.0, f32::max)
    }

    // ---- screen transitions ---------------------------------------------------

    /// Start a wipe from the previous screen's picture to the new one.
    pub fn begin_transition(&mut self, from: Buffer) {
        if !self.enabled() {
            return;
        }
        let dur = self.s(TRANSITION_MS);
        self.transition = Some(Transition {
            start: self.now,
            dur,
            from,
        });
        self.end = self.end.max(self.now + dur);
    }

    pub fn in_transition(&self) -> bool {
        self.transition.is_some()
    }

    /// Blend the old picture over `buf` where the wipe has not reached yet.
    /// The wipe sweeps diagonally from the top left, with a soft edge.
    pub fn apply_transition(&self, buf: &mut Buffer) {
        let Some(t) = &self.transition else {
            return;
        };
        let p = ((self.now.saturating_sub(t.start)) as f32 / t.dur.max(1) as f32).clamp(0.0, 1.0);
        let area = buf.area;
        if t.from.area != area {
            return;
        }
        let reach = (area.width as f32 + 2.0 * area.height as f32) + 10.0;
        let front = p * reach;
        for y in area.y..area.bottom() {
            for x in area.x..area.right() {
                let d = (x - area.x) as f32 + 2.0 * (y - area.y) as f32;
                if d > front {
                    buf[(x, y)] = t.from[(x, y)].clone();
                } else if d > front - 5.0 {
                    let cell = &mut buf[(x, y)];
                    cell.set_symbol(if d > front - 2.0 { "▒" } else { "░" });
                    cell.set_fg(theme::ACCENT);
                }
            }
        }
    }
}

// ---- dissolving art ---------------------------------------------------------

/// `art` with a share `p` (0..1) of its glyphs blanked out, in a fixed
/// scattered order, so the picture crumbles away rather than fading.
pub fn dissolve(art: &[&str], p: f32) -> Vec<String> {
    art.iter()
        .enumerate()
        .map(|(y, line)| {
            line.chars()
                .enumerate()
                .map(|(x, c)| {
                    let h = (x as u32)
                        .wrapping_mul(73_856_093)
                        .wrapping_add((y as u32).wrapping_mul(19_349_663))
                        .wrapping_mul(2_654_435_761)
                        % 1000;
                    if (h as f32 / 1000.0) < p { ' ' } else { c }
                })
                .collect()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use gloam_core::card::CardId;

    fn card(uid: u32, id: CardId) -> Card {
        Card {
            uid,
            id,
            upgraded: false,
        }
    }

    fn anchors() -> Anchors {
        Anchors {
            bounds: Rect::new(0, 0, 150, 40),
            hand_area: Rect::new(0, 23, 150, 16),
            hand: vec![
                (1, Rect::new(30, 24, 14, 15)),
                (2, Rect::new(45, 24, 14, 15)),
                (3, Rect::new(60, 24, 14, 15)),
            ],
            enemies: vec![
                EnemySnap {
                    rect: Rect::new(40, 2, 30, 17),
                    kind: EnemyKind::MireLeech,
                    intent: EnemyMove::LeechBite,
                },
                EnemySnap {
                    rect: Rect::new(75, 2, 30, 17),
                    kind: EnemyKind::SporeCluster,
                    intent: EnemyMove::SporeBurst,
                },
            ],
            player: Rect::new(2, 2, 30, 17),
            draw_pile: Rect::new(1, 38, 8, 1),
            discard_pile: Rect::new(14, 38, 12, 1),
            exhaust_pile: Rect::new(30, 38, 12, 1),
            center: Rect::new(0, 1, 150, 20),
            deck: Rect::new(100, 0, 8, 1),
            gold: Rect::new(80, 0, 8, 1),
            relics: Rect::new(120, 0, 8, 1),
        }
    }

    fn ctx<'a>(a: &'a Anchors, hand: &'a [Card], kinds: &'a [EnemyKind]) -> SchedCtx<'a> {
        SchedCtx {
            anchors: a,
            hand,
            kinds,
            player_block: 0,
            enemy_blocks: &[],
        }
    }

    fn live(speed: AnimSpeed) -> Anim {
        Anim::new(speed)
    }

    #[test]
    fn off_schedules_nothing_and_never_hides_anything() {
        let mut a = live(AnimSpeed::Off);
        let an = anchors();
        let evs = [Event::CardDrawn {
            card: card(9, CardId::Cut),
        }];
        a.schedule_combat(&evs, &ctx(&an, &[], &[]));
        assert!(!a.busy());
        assert!(!a.hidden(9));
        assert_eq!(a.flights().count(), 0);
        assert_eq!(a.hp(Combatant::Player, 40), 40);
        assert_eq!(a.nudge(Combatant::Player), 0);
        assert_eq!(a.slot(0), SlotView::Normal);
        assert_eq!(a.hand_x(1, 33), 33);
    }

    #[test]
    fn speed_names_cycle_and_parse() {
        assert_eq!(AnimSpeed::Off.next(), AnimSpeed::Fast);
        assert_eq!(AnimSpeed::Fast.next(), AnimSpeed::Normal);
        assert_eq!(AnimSpeed::Normal.next(), AnimSpeed::Off);
        for s in AnimSpeed::ALL {
            assert_eq!(AnimSpeed::parse(s.name()), Some(s));
        }
        assert_eq!(AnimSpeed::parse("NORMAL"), Some(AnimSpeed::Normal));
        assert_eq!(AnimSpeed::parse("sideways"), None);
        assert!(AnimSpeed::Fast.scale() < AnimSpeed::Normal.scale());
    }

    #[test]
    fn a_drawn_card_is_hidden_until_it_lands() {
        let mut a = live(AnimSpeed::Normal);
        let an = anchors();
        let c = card(7, CardId::Cut);
        a.schedule_combat(&[Event::CardDrawn { card: c }], &ctx(&an, &[c], &[]));
        assert!(a.busy());
        assert!(a.hidden(7));
        assert!(!a.hidden(8));
        a.tick(100, &an);
        assert!(a.hidden(7), "still in the air");
        let f = a.flights().next().unwrap();
        assert_eq!((f.from, f.to), (Anchor::DrawPile, Anchor::HandCard(7)));
        a.tick(400, &an);
        assert!(!a.hidden(7));
        assert!(!a.busy());
    }

    #[test]
    fn draws_are_staggered() {
        let mut a = live(AnimSpeed::Normal);
        let an = anchors();
        let cs = [
            card(1, CardId::Cut),
            card(2, CardId::Shroud),
            card(3, CardId::Fade),
        ];
        let evs: Vec<Event> = cs.iter().map(|c| Event::CardDrawn { card: *c }).collect();
        a.schedule_combat(&evs, &ctx(&an, &cs, &[]));
        let starts: Vec<Ms> = a.flights.iter().map(|f| f.start).collect();
        assert!(starts[0] < starts[1] && starts[1] < starts[2], "{starts:?}");
        // The second card is not visible yet when time starts.
        assert!(a.flights().count() == 1);
    }

    #[test]
    fn a_played_card_flies_to_its_target_then_to_the_discard_pile() {
        let mut a = live(AnimSpeed::Normal);
        let an = anchors();
        let c = card(2, CardId::Cut);
        a.schedule_combat(
            &[Event::CardPlayed {
                card: c,
                target: Some(1),
            }],
            &ctx(&an, &[], &[]),
        );
        assert_eq!(a.flights.len(), 2);
        assert_eq!(a.flights[0].from, Anchor::Rect(Rect::new(45, 24, 14, 15)));
        assert_eq!(a.flights[0].to, Anchor::Enemy(1));
        assert_eq!(
            (a.flights[1].from, a.flights[1].to),
            (Anchor::Enemy(1), Anchor::DiscardPile)
        );
        assert!(
            a.flights[1].start >= a.flights[0].end(),
            "one after the other"
        );
    }

    #[test]
    fn exhausting_cards_go_to_the_exhaust_pile_and_only_once() {
        let mut a = live(AnimSpeed::Normal);
        let an = anchors();
        let c = card(2, CardId::Siphon);
        a.schedule_combat(
            &[
                Event::CardPlayed {
                    card: c,
                    target: None,
                },
                Event::CardExhausted { card: c },
            ],
            &ctx(&an, &[], &[]),
        );
        assert_eq!(a.flights.len(), 2, "no extra flight for the exhaust event");
        assert_eq!(a.flights[1].to, Anchor::ExhaustPile);
        assert!(a.flights[1].tint.is_some());
        assert_eq!(
            a.flights[0].to,
            Anchor::Player,
            "self-targeted cards go to you"
        );
    }

    #[test]
    fn powers_vanish_into_the_player_and_area_cards_to_the_middle() {
        let mut a = live(AnimSpeed::Normal);
        let an = anchors();
        a.schedule_combat(
            &[Event::CardPlayed {
                card: card(1, CardId::Miasma),
                target: None,
            }],
            &ctx(&an, &[], &[]),
        );
        assert_eq!(a.flights[1].to, Anchor::Player);
        let mut a = live(AnimSpeed::Normal);
        a.schedule_combat(
            &[Event::CardPlayed {
                card: card(1, CardId::Gale),
                target: None,
            }],
            &ctx(&an, &[], &[]),
        );
        assert_eq!(a.flights[0].to, Anchor::Center);
    }

    #[test]
    fn a_hit_floats_a_number_shakes_the_target_and_drains_its_hp() {
        let mut a = live(AnimSpeed::Normal);
        let an = anchors();
        let who = Combatant::Enemy(0);
        a.schedule_combat(
            &[Event::Damage {
                target: who,
                amount: 6,
                blocked: 0,
                hp_loss: 6,
                hp_left: 4,
            }],
            &ctx(&an, &[], &[]),
        );
        // Right away the bar still shows the old HP.
        assert_eq!(a.hp(who, 4), 10);
        let (f, _) = a.floaters().next().unwrap();
        assert_eq!(f.text, "-6");
        assert!(a.flash(who).is_some());
        a.tick(60, &an);
        assert_ne!(a.nudge(who), 0, "shaking");
        a.tick(80, &an);
        let mid = a.hp(who, 4);
        assert!((4..=10).contains(&mid), "{mid}");
        a.tick(600, &an);
        assert_eq!(a.hp(who, 4), 4);
        assert_eq!(a.nudge(who), 0);
        assert!(a.flash(who).is_none());
    }

    #[test]
    fn a_blocked_hit_says_so_and_flashes_blue() {
        let mut a = live(AnimSpeed::Normal);
        let an = anchors();
        a.schedule_combat(
            &[Event::Damage {
                target: Combatant::Player,
                amount: 5,
                blocked: 5,
                hp_loss: 0,
                hp_left: 40,
            }],
            &ctx(&an, &[], &[]),
        );
        let (f, _) = a.floaters().next().unwrap();
        assert_eq!(f.text, "Blocked");
        assert_eq!(a.flash(Combatant::Player), Some(theme::BLOCK));
        assert_eq!(a.nudge(Combatant::Player), 0, "no shake without damage");
    }

    #[test]
    fn consecutive_hits_chain_the_hp_track() {
        let mut a = live(AnimSpeed::Normal);
        let an = anchors();
        let who = Combatant::Player;
        let evs: Vec<Event> = [(30, 24), (24, 18)]
            .iter()
            .map(|(before, after)| Event::Damage {
                target: who,
                amount: before - after,
                blocked: 0,
                hp_loss: before - after,
                hp_left: *after,
            })
            .collect();
        a.schedule_combat(&evs, &ctx(&an, &[], &[]));
        assert_eq!(a.hp(who, 18), 30);
        a.tick(140, &an);
        a.tick(1000, &an);
        assert_eq!(a.hp(who, 18), 18);
    }

    #[test]
    fn events_are_sequenced_not_simultaneous() {
        let mut a = live(AnimSpeed::Normal);
        let an = anchors();
        a.schedule_combat(
            &[
                Event::EnemyActed {
                    enemy: 0,
                    mv: EnemyMove::LeechBite,
                },
                Event::Damage {
                    target: Combatant::Player,
                    amount: 5,
                    blocked: 0,
                    hp_loss: 5,
                    hp_left: 35,
                },
                Event::EnemyActed {
                    enemy: 1,
                    mv: EnemyMove::SporeBurst,
                },
            ],
            &ctx(&an, &[], &[]),
        );
        let lunges: Vec<(usize, Ms)> = a
            .effects
            .iter()
            .filter(|e| e.fx == Fx::Lunge)
            .map(|e| match e.who {
                Combatant::Enemy(i) => (i, e.start),
                _ => unreachable!(),
            })
            .collect();
        assert_eq!(lunges.len(), 2);
        assert!(lunges[0].1 < lunges[1].1, "{lunges:?}");
        let dmg = a.floaters.iter().find(|f| f.text == "-5").unwrap().start;
        assert!(
            lunges[0].1 < dmg && dmg < lunges[1].1,
            "the hit lands mid-turn"
        );
    }

    #[test]
    fn a_lunge_moves_the_enemy_left_and_back() {
        let mut a = live(AnimSpeed::Normal);
        let an = anchors();
        let who = Combatant::Enemy(0);
        a.schedule_combat(
            &[Event::EnemyActed {
                enemy: 0,
                mv: EnemyMove::LeechBite,
            }],
            &ctx(&an, &[], &[]),
        );
        assert_eq!(a.nudge(who), 0);
        a.tick(160, &an);
        assert!(a.nudge(who) < -2, "{}", a.nudge(who));
        a.tick(400, &an);
        assert_eq!(a.nudge(who), 0);
    }

    #[test]
    fn energy_orbs_follow_the_events() {
        let mut a = live(AnimSpeed::Normal);
        let an = anchors();
        a.schedule_combat(&[Event::EnergyChanged { energy: 3 }], &ctx(&an, &[], &[]));
        assert_eq!(a.energy(3), 3);
        a.finish_all();
        a.last_energy = Some(3.0);
        a.schedule_combat(&[Event::EnergyChanged { energy: 2 }], &ctx(&an, &[], &[]));
        assert_eq!(a.energy(2), 3, "still the old value for a moment");
        a.tick(300, &an);
        assert_eq!(a.energy(2), 2);
    }

    #[test]
    fn intents_change_when_the_enemy_has_acted() {
        let mut a = live(AnimSpeed::Normal);
        let an = anchors();
        a.schedule_combat(
            &[
                Event::EnemyActed {
                    enemy: 0,
                    mv: EnemyMove::LeechBite,
                },
                Event::EnemyIntent {
                    enemy: 0,
                    mv: EnemyMove::LeechLatch,
                },
            ],
            &ctx(&an, &[], &[]),
        );
        assert_eq!(a.intent(0, EnemyMove::LeechLatch), EnemyMove::LeechBite);
        a.tick(300, &an);
        assert_eq!(a.intent(0, EnemyMove::LeechLatch), EnemyMove::LeechLatch);
        assert_eq!(
            a.intent(1, EnemyMove::WispZap),
            EnemyMove::WispZap,
            "others untouched"
        );
    }

    #[test]
    fn a_dying_enemy_dissolves_and_then_a_new_one_appears() {
        let mut a = live(AnimSpeed::Normal);
        let an = anchors();
        a.schedule_combat(
            &[
                Event::EnemyDied { enemy: 1 },
                Event::EnemySpawned {
                    enemy: 1,
                    kind: EnemyKind::Sporeling,
                },
            ],
            &ctx(&an, &[], &[EnemyKind::Sporeling]),
        );
        // At first the old one is still there, intact.
        assert_eq!(
            a.slot(1),
            SlotView::Ghost {
                kind: EnemyKind::SporeCluster,
                dissolve: 0.0
            }
        );
        a.tick(220, &an);
        match a.slot(1) {
            SlotView::Ghost { kind, dissolve } => {
                assert_eq!(kind, EnemyKind::SporeCluster);
                assert!(dissolve > 0.2 && dissolve < 0.8, "{dissolve}");
            }
            other => panic!("{other:?}"),
        }
        a.tick(260, &an);
        assert_eq!(a.slot(1), SlotView::Vacant, "an empty moment between");
        a.tick(100, &an);
        assert!(
            matches!(a.slot(1), SlotView::Appearing { .. }),
            "{:?}",
            a.slot(1)
        );
        a.tick(700, &an);
        assert_eq!(a.slot(1), SlotView::Normal);
        assert_eq!(a.slot(0), SlotView::Normal);
    }

    #[test]
    fn a_death_without_a_replacement_just_ends_normally() {
        let mut a = live(AnimSpeed::Normal);
        let an = anchors();
        a.schedule_combat(&[Event::EnemyDied { enemy: 0 }], &ctx(&an, &[], &[]));
        assert!(matches!(a.slot(0), SlotView::Ghost { .. }));
        a.tick(2000, &an);
        assert_eq!(a.slot(0), SlotView::Normal);
        assert!(!a.busy());
    }

    #[test]
    fn a_summon_into_an_old_slot_shows_it_empty_first() {
        let mut a = live(AnimSpeed::Normal);
        let an = anchors();
        a.schedule_combat(
            &[Event::EnemySpawned {
                enemy: 0,
                kind: EnemyKind::MireLeech,
            }],
            &ctx(&an, &[], &[]),
        );
        assert_eq!(a.slot(0), SlotView::Vacant);
        a.tick(1000, &an);
        assert_eq!(a.slot(0), SlotView::Normal);
    }

    #[test]
    fn skipping_finishes_everything_at_once() {
        let mut a = live(AnimSpeed::Normal);
        let an = anchors();
        let c = card(1, CardId::Cut);
        a.schedule_combat(
            &[
                Event::CardDrawn { card: c },
                Event::Damage {
                    target: Combatant::Player,
                    amount: 5,
                    blocked: 0,
                    hp_loss: 5,
                    hp_left: 35,
                },
                Event::EnemyDied { enemy: 0 },
            ],
            &ctx(&an, &[c], &[]),
        );
        assert!(a.busy() && a.hidden(1));
        a.finish_all();
        assert!(!a.busy());
        assert!(!a.hidden(1));
        assert_eq!(a.hp(Combatant::Player, 35), 35);
        assert_eq!(a.slot(0), SlotView::Normal);
        assert_eq!(a.flights().count() + a.floaters().count(), 0);
    }

    #[test]
    fn new_actions_queue_after_the_current_ones() {
        let mut a = live(AnimSpeed::Normal);
        let an = anchors();
        let c1 = card(1, CardId::Cut);
        let c2 = card(2, CardId::Cut);
        a.schedule_combat(
            &[Event::CardPlayed {
                card: c1,
                target: Some(0),
            }],
            &ctx(&an, &[], &[]),
        );
        let first_end = a.cursor;
        a.schedule_combat(
            &[Event::CardPlayed {
                card: c2,
                target: Some(0),
            }],
            &ctx(&an, &[], &[]),
        );
        assert!(
            a.flights[2].start >= first_end,
            "{} {}",
            a.flights[2].start,
            first_end
        );
    }

    fn ctx_with_block<'a>(
        a: &'a Anchors,
        player_block: i32,
        enemy_blocks: &'a [i32],
    ) -> SchedCtx<'a> {
        SchedCtx {
            player_block,
            enemy_blocks,
            ..ctx(a, &[], &[])
        }
    }

    #[test]
    fn block_builds_up_instead_of_appearing() {
        let mut a = live(AnimSpeed::Normal);
        let an = anchors();
        a.schedule_combat(
            &[
                Event::TurnStarted { turn: 1 },
                Event::BlockGained {
                    who: Combatant::Player,
                    amount: 8,
                },
            ],
            &ctx_with_block(&an, 8, &[0, 0]),
        );
        assert_eq!(a.block(Combatant::Player, 8), 0, "not there yet");
        a.tick(150, &an);
        let mid = a.block(Combatant::Player, 8);
        assert!((0..8).contains(&mid), "{mid}");
        a.tick(2000, &an);
        assert_eq!(a.block(Combatant::Player, 8), 8);
    }

    #[test]
    fn block_stays_until_the_hit_lands_then_wears_off_with_the_turn() {
        let mut a = live(AnimSpeed::Normal);
        let an = anchors();
        // You ended the turn holding 5 Block; the enemy hits for 8: 5 soaked, 3 through.
        a.last_block.insert(Combatant::Player, 5.0);
        a.schedule_combat(
            &[
                Event::EnemyActed {
                    enemy: 0,
                    mv: EnemyMove::WispFlicker,
                },
                Event::Damage {
                    target: Combatant::Player,
                    amount: 8,
                    blocked: 5,
                    hp_loss: 3,
                    hp_left: 37,
                },
                Event::TurnStarted { turn: 2 },
            ],
            // After it all, the block is gone.
            &ctx_with_block(&an, 0, &[0, 0]),
        );
        assert_eq!(
            a.block(Combatant::Player, 0),
            5,
            "the block is still up when the enemy starts to act"
        );
        // The attack lands around 200 ms in; just before it, the block is still whole.
        a.tick(150, &an);
        assert_eq!(a.block(Combatant::Player, 0), 5);
        // It is used up over a moment, not at once.
        let mut seen = std::collections::BTreeSet::new();
        for _ in 0..100 {
            a.tick(10, &an);
            seen.insert(a.block(Combatant::Player, 0));
        }
        assert!(seen.len() > 2, "block should drain in steps: {seen:?}");
        assert!(seen.iter().all(|b| (0..=5).contains(b)), "{seen:?}");
        a.tick(5000, &an);
        assert_eq!(a.block(Combatant::Player, 0), 0);
    }

    #[test]
    fn block_you_keep_stays_and_an_enemys_wears_off_before_it_acts() {
        let mut a = live(AnimSpeed::Normal);
        let an = anchors();
        a.last_block.insert(Combatant::Player, 4.0);
        a.last_block.insert(Combatant::Enemy(0), 6.0);
        a.schedule_combat(
            &[
                Event::EnemyActed {
                    enemy: 0,
                    mv: EnemyMove::WispFlicker,
                },
                Event::TurnStarted { turn: 2 },
            ],
            // Barricade-like: 4 is kept. The enemy has none left.
            &ctx_with_block(&an, 4, &[0, 0]),
        );
        assert_eq!(a.block(Combatant::Enemy(0), 0), 6, "still there at first");
        a.tick(5000, &an);
        assert_eq!(a.block(Combatant::Enemy(0), 0), 0);
        assert_eq!(a.block(Combatant::Player, 4), 4);
    }

    #[test]
    fn a_new_fight_forgets_the_last_ones_block() {
        let mut a = live(AnimSpeed::Normal);
        let an = anchors();
        a.last_block.insert(Combatant::Player, 9.0);
        a.schedule_combat(
            &[Event::TurnStarted { turn: 1 }],
            &ctx_with_block(&an, 0, &[0, 0]),
        );
        assert_eq!(a.block(Combatant::Player, 0), 0);
    }

    #[test]
    fn block_is_just_the_real_number_with_animations_off() {
        let mut a = live(AnimSpeed::Off);
        let an = anchors();
        a.schedule_combat(
            &[Event::BlockGained {
                who: Combatant::Player,
                amount: 3,
            }],
            &ctx_with_block(&an, 3, &[0, 0]),
        );
        assert_eq!(a.block(Combatant::Player, 3), 3);
    }

    #[test]
    fn fast_is_quicker_than_normal() {
        let an = anchors();
        let events = [Event::Damage {
            target: Combatant::Player,
            amount: 5,
            blocked: 0,
            hp_loss: 5,
            hp_left: 35,
        }];
        let end = |s| {
            let mut a = live(s);
            a.schedule_combat(&events, &ctx(&an, &[], &[]));
            a.end
        };
        assert!(end(AnimSpeed::Fast) < end(AnimSpeed::Normal));
    }

    #[test]
    fn labels_for_other_events() {
        let mut a = live(AnimSpeed::Normal);
        let an = anchors();
        a.schedule_combat(
            &[
                Event::StatusChanged {
                    who: Combatant::Enemy(0),
                    status: Status::Weak,
                    delta: 2,
                    total: 2,
                },
                Event::BlockGained {
                    who: Combatant::Player,
                    amount: 7,
                },
                Event::PhaseChanged { enemy: 1, phase: 2 },
                Event::Enraged { enemy: 0 },
                Event::Shuffled,
            ],
            &ctx(&an, &[], &[]),
        );
        let texts: Vec<&str> = a.floaters.iter().map(|f| f.text.as_str()).collect();
        let weak = format!("+2 {}", icons::status_glyphs(Status::Weak));
        for want in [weak.as_str(), "+7", "PHASE 2", "Enraged!", "Shuffle"] {
            assert!(texts.contains(&want), "{want} in {texts:?}");
        }
    }

    #[test]
    fn ticking_statuses_stay_quiet_until_they_wear_off() {
        let mut a = live(AnimSpeed::Normal);
        let an = anchors();
        let who = Combatant::Enemy(0);
        let tick = |status, delta, total| Event::StatusChanged {
            who,
            status,
            delta,
            total,
        };
        a.schedule_combat(
            &[
                tick(Status::Poison, -1, 3),
                tick(Status::Weak, -1, 1),
                tick(Status::Vulnerable, -1, 2),
                tick(Status::Frail, -1, 1),
            ],
            &ctx(&an, &[], &[]),
        );
        assert_eq!(a.floaters.len(), 0, "nothing for a plain tick down");

        a.schedule_combat(
            &[tick(Status::Poison, -1, 0), tick(Status::Weak, -1, 0)],
            &ctx(&an, &[], &[]),
        );
        let texts: Vec<&str> = a.floaters.iter().map(|f| f.text.as_str()).collect();
        let g = |s| icons::status_glyphs(s);
        assert_eq!(
            texts,
            vec![
                format!("{} wore off", g(Status::Poison)),
                format!("{} wore off", g(Status::Weak))
            ]
        );
    }

    #[test]
    fn gaining_and_losing_other_statuses_still_shows() {
        let mut a = live(AnimSpeed::Normal);
        let an = anchors();
        let ev = |status, delta, total| Event::StatusChanged {
            who: Combatant::Player,
            status,
            delta,
            total,
        };
        a.schedule_combat(
            &[
                ev(Status::Poison, 4, 4),
                ev(Status::Weak, 2, 2),
                // Strength drained below zero is not wearing off.
                ev(Status::Strength, -1, -1),
                ev(Status::Strength, -1, 0),
            ],
            &ctx(&an, &[], &[]),
        );
        let texts: Vec<&str> = a.floaters.iter().map(|f| f.text.as_str()).collect();
        let g = |s| icons::status_glyphs(s);
        assert_eq!(
            texts,
            vec![
                format!("+4 {}", g(Status::Poison)),
                format!("+2 {}", g(Status::Weak)),
                format!("-1 {}", g(Status::Strength)),
                format!("-1 {}", g(Status::Strength)),
            ]
        );
    }

    #[test]
    fn hand_cards_slide_into_place() {
        let mut a = live(AnimSpeed::Normal);
        let mut an = anchors();
        a.tick(16, &an); // seeds positions
        assert_eq!(a.hand_x(2, 45), 45);
        // The first card leaves: the others' targets shift left.
        an.hand = vec![
            (2, Rect::new(30, 24, 14, 15)),
            (3, Rect::new(45, 24, 14, 15)),
        ];
        a.tick(16, &an);
        let x = a.hand_x(2, 30);
        assert!(x > 30 && x < 45, "{x}");
        assert!(a.busy(), "sliding counts as busy");
        for _ in 0..60 {
            a.tick(16, &an);
        }
        assert_eq!(a.hand_x(2, 30), 30);
        assert!(!a.busy());
    }

    #[test]
    fn menu_entries_pulse_when_the_cursor_lands() {
        let mut a = live(AnimSpeed::Normal);
        a.observe_cursor(1, 0);
        assert_eq!(a.pulse(0), 0.0, "no pulse on first sight");
        a.observe_cursor(1, 2);
        assert!(a.pulse(2) > 0.9);
        assert_eq!(a.pulse(0), 0.0);
        a.tick(130, &anchors());
        let mid = a.pulse(2);
        assert!(mid > 0.2 && mid < 0.8, "{mid}");
        a.tick(300, &anchors());
        assert_eq!(a.pulse(2), 0.0);
        // A different screen starts fresh.
        a.observe_cursor(2, 3);
        assert_eq!(a.pulse(3), 0.0);
    }

    #[test]
    fn transitions_reveal_the_new_screen_from_the_top_left() {
        use ratatui::buffer::Cell;
        let area = Rect::new(0, 0, 40, 10);
        let mut old = Buffer::empty(area);
        for y in 0..10 {
            for x in 0..40 {
                old[(x, y)] = Cell::new("O");
            }
        }
        let mut a = live(AnimSpeed::Normal);
        a.begin_transition(old);
        assert!(a.in_transition() && a.busy());
        let fresh = || {
            let mut b = Buffer::empty(area);
            for y in 0..10 {
                for x in 0..40 {
                    b[(x, y)] = Cell::new("N");
                }
            }
            b
        };
        let mut b = fresh();
        a.apply_transition(&mut b);
        assert_eq!(
            b[(39, 9)].symbol(),
            "O",
            "far corner still old at the start"
        );
        a.tick(150, &anchors());
        let mut b = fresh();
        a.apply_transition(&mut b);
        assert_eq!(b[(0, 0)].symbol(), "N", "near corner already new");
        assert_eq!(b[(39, 9)].symbol(), "O");
        a.tick(300, &anchors());
        assert!(!a.in_transition());
        let mut b = fresh();
        a.apply_transition(&mut b);
        assert_eq!(b[(39, 9)].symbol(), "N");
    }

    #[test]
    fn dissolving_blanks_a_growing_share_of_the_art() {
        let art = ["██████████", "██████████"];
        let count = |p: f32| -> usize {
            dissolve(&art, p)
                .iter()
                .map(|l| l.chars().filter(|c| *c != ' ').count())
                .sum()
        };
        assert_eq!(count(0.0), 20);
        assert_eq!(count(1.0), 0);
        assert!(count(0.5) < count(0.2) && count(0.5) > 0);
        // Same input, same picture.
        assert_eq!(dissolve(&art, 0.4), dissolve(&art, 0.4));
        // Lengths survive.
        assert!(dissolve(&art, 0.6).iter().all(|l| l.chars().count() == 10));
    }

    #[test]
    fn anchors_resolve_to_sensible_rectangles() {
        let an = anchors();
        let r = an.resolve(Anchor::HandCard(2));
        assert_eq!(r, Rect::new(45, 24, 14, 15));
        // A card arriving on an enemy sits in the middle of its panel.
        let e = an.resolve(Anchor::Enemy(0));
        assert_eq!((e.width, e.height), CARD_SIZE);
        assert!(e.x >= 40 && e.right() <= 70);
        // Piles are small.
        let p = an.resolve(Anchor::DiscardPile);
        assert!(p.width < 10 && p.height <= 3);
        // Unknown things fall back to somewhere on screen.
        assert!(an.resolve(Anchor::HandCard(99)).width > 0);
        assert!(an.resolve(Anchor::Enemy(9)).width > 0);
    }

    #[test]
    fn rect_lerp_hits_both_ends() {
        let a = Rect::new(10, 20, 14, 15);
        let b = Rect::new(50, 2, 8, 3);
        assert_eq!(lerp_rect(a, b, 0.0), a);
        assert_eq!(lerp_rect(a, b, 1.0), b);
        let m = lerp_rect(a, b, 0.5);
        assert_eq!((m.x, m.y), (30, 11));
    }

    #[test]
    fn colors_mix_only_when_they_can() {
        let a = Color::Rgb(0, 0, 0);
        let b = Color::Rgb(200, 100, 50);
        assert_eq!(mix(a, b, 0.5), Color::Rgb(100, 50, 25));
        assert_eq!(mix(Color::Red, Color::Blue, 0.2), Color::Red);
        assert_eq!(mix(Color::Red, Color::Blue, 0.8), Color::Blue);
    }

    #[test]
    fn set_speed_clears_whatever_was_playing() {
        let mut a = live(AnimSpeed::Normal);
        let an = anchors();
        a.schedule_combat(&[Event::Shuffled], &ctx(&an, &[], &[]));
        assert!(a.busy());
        a.set_speed(AnimSpeed::Off);
        assert!(!a.busy());
        assert_eq!(a.speed(), AnimSpeed::Off);
    }
}
