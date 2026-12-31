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

use crate::art::Pose;
use crate::icons;
use crate::theme;
use death::Exit;
use gloam_core::card::{Card, CardRef, CardTarget};
use gloam_core::effect::{CustomIntent, Effect as MoveEffect};
use gloam_core::enemy::{EnemyKind, EnemyMove};
use gloam_core::event::{Combatant, Event};
use gloam_core::status::{Status, Statuses};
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
    /// The middle of the whole screen, `dx` columns to the right (or left, if negative):
    /// where a created card is shown before it goes to its pile or hand.
    Display(i16),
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
    /// Every card in the hand, in order, with the rectangle it slides toward (its home).
    pub hand: Vec<(u32, Rect)>,
    /// The same cards where they are drawn now: a lifted card is higher and a card may be
    /// mid-slide. A card that flies to or from the hand uses this.
    pub hand_drawn: Vec<(u32, Rect)>,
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
const EXHAUST_PULSE_MS: Ms = 110;
/// How far left (draw pile) or right (discard pile) of the middle a new card is shown.
const SHOW_SHIFT: i16 = 16;

impl Anchors {
    pub fn hand_rect(&self, uid: u32) -> Option<Rect> {
        self.hand_drawn
            .iter()
            .find(|(u, _)| *u == uid)
            .map(|(_, r)| *r)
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
            Anchor::Display(dx) => {
                let mid = card_at(self.bounds);
                let right = self.bounds.right().saturating_sub(cw);
                let x = (i32::from(mid.x) + i32::from(dx)).clamp(
                    i32::from(self.bounds.x),
                    i32::from(right.max(self.bounds.x)),
                );
                Rect::new(x as u16, mid.y, mid.width, mid.height)
            }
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
            Anchor::Display(_) => self.resolve(anchor),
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
    /// Border color override.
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

    /// Linear time through an exhaust departure; the remaining time is the pile pulse.
    pub(crate) fn exhaust_progress(&self, now: Ms) -> f32 {
        (now.saturating_sub(self.start) as f32 / self.move_dur.max(1) as f32).min(1.0)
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
    /// An enemy gathering itself before a lunge: a step back and a hop.
    Windup,
    /// The player swinging at an enemy with an Attack: a step forward and back.
    Swing,
    /// Knocked back by a hit and settling again.
    Recoil,
    /// The picture changes to another pose of the character for a moment.
    Pose(Pose),
    /// An enemy making a move that is not an attack: it rises in place and settles,
    /// with no lunge.
    Pulse,
}

/// What an enemy's move is for, as far as how it is shown goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveKind {
    /// It hits something: the wind-up and lunge.
    Attack,
    /// It gains Block.
    Block,
    /// It strengthens itself, its allies, or brings in help.
    Buff,
    /// It harms you without a hit: a debuff, junk cards, a stolen card.
    Debuff,
    /// Anything else.
    Other,
}

impl MoveKind {
    pub fn of(mv: EnemyMove) -> MoveKind {
        let effects = mv.effects();
        let has = |f: fn(&MoveEffect) -> bool| effects.iter().any(f);
        if has(|e| {
            matches!(
                e,
                MoveEffect::Damage { .. }
                    | MoveEffect::DamageFromStatus { .. }
                    | MoveEffect::MushAttack { .. }
            )
        }) {
            MoveKind::Attack
        } else if has(|e| {
            matches!(
                e,
                MoveEffect::Apply { .. }
                    | MoveEffect::AddToDiscard { .. }
                    | MoveEffect::DrawLess(_)
                    | MoveEffect::TakeDamage(_)
                    | MoveEffect::LoseHp(_)
            ) || matches!(e, MoveEffect::Custom(c, _) if c.intent == CustomIntent::Steal)
        }) {
            MoveKind::Debuff
        } else if has(|e| matches!(e, MoveEffect::Block(_))) {
            MoveKind::Block
        } else if has(|e| {
            matches!(
                e,
                MoveEffect::ApplySelf { .. } | MoveEffect::ApplyAllies { .. }
            ) || matches!(e, MoveEffect::Custom(c, _) if c.intent == CustomIntent::Summon)
        }) {
            MoveKind::Buff
        } else {
            MoveKind::Other
        }
    }

    /// The colour its pulse glows.
    fn color(self) -> Color {
        match self {
            MoveKind::Attack | MoveKind::Other => theme::TEXT,
            MoveKind::Block => theme::BLOCK,
            MoveKind::Buff => theme::GOLD,
            MoveKind::Debuff => theme::POWER,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Effect {
    pub who: Combatant,
    pub fx: Fx,
    pub start: Ms,
    pub dur: Ms,
}

/// What an enemy's sprite shows right now: which of its frames, and how far the picture is
/// moved (columns to the right, rows down; negative is left and up).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnemyPose {
    pub frame: &'static str,
    pub dx: i16,
    pub dy: i16,
}

impl EnemyPose {
    /// Standing there: the `idle` frame, unmoved.
    pub const IDLE: EnemyPose = EnemyPose {
        frame: gloam_art::IDLE,
        dx: 0,
        dy: 0,
    };
}

/// One step of a played sprite animation, its time already scaled by the speed setting.
#[derive(Clone, Copy, Debug)]
struct PlayStep {
    frame: &'static str,
    dur: Ms,
    dx: i32,
    dy: i32,
    /// A hit lands as this step begins.
    hit: bool,
}

/// The times a hit lands in `steps` played from `start`.
fn hit_times(start: Ms, steps: &[PlayStep]) -> Vec<Ms> {
    let mut at = start;
    let mut out = Vec::new();
    for s in steps {
        if s.hit {
            out.push(at);
        }
        at += s.dur;
    }
    out
}

/// An enemy's sprite animation being played from `start`.
#[derive(Clone, Debug)]
struct Play {
    enemy: usize,
    start: Ms,
    steps: Vec<PlayStep>,
}

impl Play {
    fn end(&self) -> Ms {
        self.start + self.steps.iter().map(|s| s.dur).sum::<Ms>()
    }

    /// The step shown `now`, while it plays.
    fn at(&self, now: Ms) -> Option<EnemyPose> {
        if now < self.start {
            return None;
        }
        let mut t = self.start;
        for s in &self.steps {
            t += s.dur;
            if now < t {
                return Some(pose_of(s.frame, s.dx, s.dy));
            }
        }
        None
    }
}

fn pose_of(frame: &'static str, dx: i32, dy: i32) -> EnemyPose {
    EnemyPose {
        frame,
        dx: dx.clamp(-99, 99) as i16,
        dy: dy.clamp(-99, 99) as i16,
    }
}

/// The step an animation is at after `ms` milliseconds as written (looping if it is
/// asked to and it has run out).
fn animation_at(anim: &gloam_art::Animation, ms: u64) -> EnemyPose {
    let total: u64 = anim.steps.iter().map(|s| s.ms as u64).sum();
    let mut left = if anim.looped && total > 0 {
        ms % total
    } else {
        ms.min(total.saturating_sub(1))
    };
    for s in anim.steps {
        if left < s.ms as u64 {
            return pose_of(s.frame, s.dx, s.dy);
        }
        left -= s.ms as u64;
    }
    EnemyPose::IDLE
}

/// An enemy move's name as a sprite animation name: `move_` and the name in snake case.
/// The sprite of an enemy kind. Tests may put their own in its place (see `use_sprite`), so
/// they do not depend on which enemies have been given animations.
fn sprite_of(kind: EnemyKind) -> &'static gloam_art::Sprite {
    #[cfg(test)]
    if let Some(sprite) = sprite_override::get(kind) {
        return sprite;
    }
    crate::art::enemy_sprite(kind)
}

#[cfg(test)]
pub(crate) mod sprite_override {
    use gloam_art::Sprite;
    use gloam_core::enemy::EnemyKind;
    use std::cell::RefCell;

    // One per test thread, and every test runs in its own.
    thread_local! {
        static SPRITES: RefCell<Vec<(EnemyKind, &'static Sprite)>> = const { RefCell::new(Vec::new()) };
    }

    pub fn get(kind: EnemyKind) -> Option<&'static Sprite> {
        SPRITES.with(|s| {
            s.borrow()
                .iter()
                .rev()
                .find(|(k, _)| *k == kind)
                .map(|(_, s)| *s)
        })
    }

    pub fn set(kind: EnemyKind, sprite: &'static Sprite) {
        SPRITES.with(|s| s.borrow_mut().push((kind, sprite)));
    }
}

/// The kind of the enemy in a slot: as the combat has it now, else as it was last drawn.
fn enemy_kind(ctx: &SchedCtx<'_>, enemy: usize) -> Option<EnemyKind> {
    ctx.kinds
        .get(enemy)
        .copied()
        .or_else(|| ctx.anchors.enemies.get(enemy).map(|e| e.kind))
}

fn move_animation(mv: EnemyMove) -> String {
    let mut name = String::from("move_");
    for c in mv.name().chars() {
        if c.is_ascii_alphanumeric() {
            name.push(c.to_ascii_lowercase());
        } else if !name.ends_with('_') {
            name.push('_');
        }
    }
    name.trim_end_matches('_').to_string()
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

/// A status changing: when, and its stacks before and after.
#[derive(Clone, Copy, Debug)]
struct StatusStep {
    at: Ms,
    before: i32,
    after: i32,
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
    Prior { at: Ms, kind: EnemyKind },
    Dying {
        at: Ms,
        dur: Ms,
        kind: EnemyKind,
        exit: Exit,
        /// The sprite's own `death` animation plays, not the crumbling.
        sprite: bool,
    },
    /// An empty slot.
    Hidden { at: Ms },
    Appearing {
        at: Ms,
        dur: Ms,
        /// The sprite's own `spawn` animation plays, not the fade-in.
        sprite: bool,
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
    /// The enemy that is leaving, `dissolve` of the way gone (0 = intact), by dying (in its
    /// act's way, see `death`) or by running off.
    Ghost {
        kind: EnemyKind,
        dissolve: f32,
        exit: Exit,
    },
    /// The enemy that is dying, in its sprite's own `death` animation: this frame, this far
    /// moved. (Its panel shows nothing else.)
    Death { kind: EnemyKind, pose: EnemyPose },
    /// Nothing there yet.
    Vacant,
    /// The new enemy fading in.
    Appearing { dissolve: f32 },
}

/// The intro that plays on the way into a run.
#[derive(Clone, Debug)]
struct IntroPlay {
    start: Ms,
    dur: Ms,
    from: Buffer,
}

#[derive(Clone, Debug)]
struct Transition {
    start: Ms,
    dur: Ms,
    from: Buffer,
}

const PULSE_MS: Ms = 260;
const TRANSITION_MS: Ms = 300;

/// An enemy's action: the wind-up before the lunge, how long the lunge takes, how far
/// into it the hit lands, and the pause before the next enemy starts.
const WINDUP_MS: Ms = 110;
const LUNGE_MS: Ms = 300;
const HIT_AFTER_LUNGE_MS: Ms = 120;
const ENEMY_GAP_MS: Ms = 200;
/// A move that is not an attack: how long the pulse takes, and how far into it what the
/// move does shows.
const MOVE_PULSE_MS: Ms = 360;
const MOVE_PULSE_EFFECT_MS: Ms = 160;
/// How long a hit knocks its target back.
const RECOIL_MS: Ms = 260;
/// A character's idle blink: eyes shut for a moment every so often, never on a beat. Time
/// is cut into slots with one blink in each, somewhere in the middle of it, so one blink
/// follows another no sooner than 2.2 s and no later than 4.6 s. Now and then one is a
/// quick double.
const BLINK_SLOT_MS: u64 = 3400;
const BLINK_EARLIEST_MS: u64 = 1100;
const BLINK_SPREAD_MS: u64 = 1200;
/// A share of blinks that come twice, in a row.
const BLINK_DOUBLE: u64 = 4;
/// The shortest a blink lasts; each is up to 70 ms longer.
const BLINK_MS: u64 = 130;
/// Standing there, a character settles into its other stance for this long, then back.
const SWAY_MS: u64 = 1100;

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
    /// The enemies' sprite animations (`windup`, `attack`, `hit`...) being played.
    plays: Vec<Play>,
    hp: HashMap<Combatant, Vec<Tween>>,
    /// Block as it is shown: it grows, soaks up hits and wears off over time, instead
    /// of jumping to what it is once the whole turn has been worked out.
    block: HashMap<Combatant, Vec<Tween>>,
    /// Where each shown block was heading when last scheduled.
    last_block: HashMap<Combatant, f32>,
    /// Status stacks as they are shown: a step at each change (when it was, what it was
    /// before and after), so Poison that arrives as the turn ends is not on the enemy
    /// from the moment you press End Turn.
    statuses: HashMap<(Combatant, Status), Vec<StatusStep>>,
    energy: Vec<Tween>,
    last_energy: Option<f32>,
    intents: HashMap<usize, Vec<IntentStep>>,
    /// When an enemy's intent is not shown: from the moment it acts until your next turn
    /// begins, so a fresh intent does not appear right after it attacked. (Enemy, from, to.)
    intents_hidden: Vec<(usize, Ms, Ms)>,
    slots: HashMap<usize, Vec<SlotStep>>,
    /// Smoothed x of each hand card, so the rest slide when one leaves.
    hand_x: HashMap<u32, f32>,
    sliding: bool,
    transition: Option<Transition>,
    intro: Option<IntroPlay>,
    pulses: Vec<(usize, Ms)>,
    last_cursor: Option<(u8, usize)>,
    /// Runs on whenever animations are on, so idle motion never restarts or counts as
    /// something playing.
    idle_ms: u64,
    mush_changes: Vec<MushChange>,
    mush_swings: Vec<Tween>,
}

#[derive(Clone, Debug)]
struct MushChange {
    at: Ms,
    before: Option<gloam_core::combat::Mush>,
    after: Option<gloam_core::combat::Mush>,
    glow_until: Ms,
}

/// A card to be shown in the middle of the screen before it goes on.
struct Showing {
    card: CardRef,
    from: Anchor,
    dest: Anchor,
    /// Columns to the right of the middle (left, if negative).
    side: i16,
    /// Its place among the cards shown together, and how many there are.
    rank: (usize, usize),
    hides: Option<u32>,
    tint: Option<Color>,
    /// How long the arrival pile pulses afterwards (Exhaust).
    pulse: Ms,
}

/// What scheduling needs to know about the fight.
pub struct SchedCtx<'a> {
    pub anchors: &'a Anchors,
    /// The hand as it is now (after the events).
    pub hand: &'a [Card],
    /// The draw pile as it is now.
    pub draw: &'a [Card],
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
        self.idle_ms = self.idle_ms.wrapping_add(dt);
        if self
            .mush_changes
            .iter()
            .all(|step| self.now > step.glow_until)
        {
            self.mush_changes.clear();
        }
        self.mush_swings.retain(|swing| self.now < swing.end());
        self.slide_hand(dt, anchors);
        if self.now >= self.end {
            self.finish_scripts();
        }
    }

    /// Jump to the end of everything. Any key or click does this, so
    /// animations never make you wait. The hand's sideways slide is not part of it: it is
    /// short, and it is how the cards close up and re-center after you play one.
    pub fn finish_all(&mut self) {
        self.finish_scripts();
    }

    fn finish_scripts(&mut self) {
        self.now = 0;
        self.cursor = 0;
        self.end = 0;
        self.flights.clear();
        self.floaters.clear();
        self.effects.clear();
        self.plays.clear();
        self.hp.clear();
        self.block.clear();
        self.statuses.clear();
        self.energy.clear();
        self.intents.clear();
        self.intents_hidden.clear();
        self.slots.clear();
        self.transition = None;
        self.intro = None;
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

    /// Show a card in the middle of the screen for a moment, then send it on. Cards shown
    /// together (`rank` is its place and how many there are) sit side by side, arrive one
    /// after another and leave one after another once the last has had its moment.
    /// Returns when whatever comes next may start: after the last of them is on its way.
    fn show_then_send(&mut self, t: Ms, s: Showing, screen_w: u16) -> Ms {
        let (k, n) = (s.rank.0 as i16, s.rank.1.max(1) as i16);
        // A row of ten would not fit: squeeze it.
        let full = CARD_SIZE.0 as i16 + 1;
        let step = if n > 1 {
            full.min((screen_w as i16 - CARD_SIZE.0 as i16 - 2) / (n - 1))
        } else {
            full
        };
        let spot = Anchor::Display((2 * k - (n - 1)) * step / 2 + s.side);
        let enter = self.s(240);
        let stagger = self.s(110);
        let leave = self.s(280);
        // Everyone leaves one after another, after the last one has been looked at.
        let hold = self.s(650) + (n - 1 - k) as Ms * stagger + k as Ms * self.s(60);
        self.push_flight(Flight {
            card: s.card,
            from: s.from,
            to: spot,
            start: t,
            move_dur: enter,
            dur: enter + hold,
            hides: s.hides,
            tint: s.tint,
        });
        let go = t + enter + hold;
        self.push_flight(Flight {
            card: s.card,
            from: spot,
            to: s.dest,
            start: go,
            move_dur: leave,
            dur: leave + s.pulse,
            hides: s.hides,
            tint: s.tint,
        });
        // The rest of the turn waits while the last of them is shown.
        if k == n - 1 {
            go + self.s(120)
        } else {
            t + stagger
        }
    }

    fn push_floater(&mut self, f: Floater) {
        self.end = self.end.max(f.start + f.dur);
        self.floaters.push(f);
    }

    /// The first of the animations `names` that the enemy's sprite defines, its steps with
    /// their times scaled by the speed setting (none when animations are off).
    fn sprite_steps(&self, kind: EnemyKind, names: &[&str]) -> Option<Vec<PlayStep>> {
        if !self.enabled() {
            return None;
        }
        let sprite = sprite_of(kind);
        let anim = names.iter().find_map(|name| sprite.animation(name))?;
        Some(
            anim.steps
                .iter()
                .map(|s| PlayStep {
                    frame: s.frame,
                    dur: self.s(s.ms as Ms),
                    dx: s.dx,
                    dy: s.dy,
                    hit: s.hit,
                })
                .collect(),
        )
    }

    /// Play `steps` on an enemy from `start`; how long they take.
    fn play(&mut self, enemy: usize, start: Ms, steps: Vec<PlayStep>) -> Ms {
        let play = Play {
            enemy,
            start,
            steps,
        };
        let dur = play.end() - start;
        self.end = self.end.max(play.end());
        self.plays.push(play);
        dur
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
        let mut enemy_acted = false;
        // When the hits of the move being played land, as its animation marks them; each of
        // your damage events takes the next one.
        let mut hit_marks: std::collections::VecDeque<Ms> = std::collections::VecDeque::new();
        // Enemies that have acted and so show no intent until the next turn starts.
        let mut hide_from: HashMap<usize, Ms> = HashMap::new();
        let anchors = ctx.anchors;
        // What is shown in the middle of the screen before it goes: the cards made in this
        // batch (except by a played card, which put them straight in the hand) and the
        // cards exhausted without being played, each group in order, side by side.
        let mut by_card = false;
        let mut quick_adds: HashSet<u32> = HashSet::new();
        let mut added: Vec<u32> = Vec::new();
        let mut lone_exhausts: Vec<u32> = Vec::new();
        let mut played: HashSet<u32> = HashSet::new();
        for e in events {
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
                    quick_adds.insert(card.uid);
                }
                Event::CardAdded { card } => added.push(card.uid),
                Event::CardExhausted { card } if !played.contains(&card.uid) => {
                    lone_exhausts.push(card.uid);
                }
                _ => {}
            }
        }
        let hand_spot = |uid: u32| -> Anchor {
            match anchors.hand_rect(uid) {
                Some(r) => Anchor::Rect(r),
                None => Anchor::Rect(centered_in(anchors.hand_area, CARD_SIZE.0, CARD_SIZE.1)),
            }
        };

        for (i, ev) in events.iter().enumerate() {
            match ev {
                Event::TurnStarted { turn } => {
                    hit_marks.clear();
                    for (enemy, from) in hide_from.drain() {
                        self.intents_hidden.push((enemy, from, t));
                    }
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
                    hit_marks.clear();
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
                        from: hand_spot(card.uid),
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
                    if exhausted_by_play.contains(&card.uid) {
                        continue;
                    }
                    // Shown in the middle for a moment, then it burns away.
                    let k = lone_exhausts
                        .iter()
                        .position(|u| *u == card.uid)
                        .unwrap_or(0);
                    t = self.show_then_send(
                        t,
                        Showing {
                            card: card.card_ref(),
                            from: hand_spot(card.uid),
                            dest: Anchor::ExhaustPile,
                            side: 0,
                            rank: (k, lone_exhausts.len()),
                            hides: None,
                            tint: None,
                            pulse: self.s(EXHAUST_PULSE_MS),
                        },
                        anchors.bounds.width,
                    );
                }
                Event::CardAdded { card } => {
                    let in_hand = ctx.hand.iter().any(|c| c.uid == card.uid);
                    if quick_adds.contains(&card.uid) {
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
                            start: t,
                            move_dur,
                            dur: move_dur,
                            hides: in_hand.then_some(card.uid),
                            tint: Some(theme::STATUS),
                        });
                        t += self.s(80);
                        continue;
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
                    let k = added.iter().position(|u| *u == card.uid).unwrap_or(0);
                    t = self.show_then_send(
                        t,
                        Showing {
                            card: card.card_ref(),
                            from: Anchor::Player,
                            dest,
                            side,
                            rank: (k, added.len()),
                            hides: in_hand.then_some(card.uid),
                            tint: Some(theme::STATUS),
                            pulse: 0,
                        },
                        anchors.bounds.width,
                    );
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
                Event::MushChanged { before, after } => {
                    let growing =
                        after.is_some_and(|mush| before.is_none_or(|old| mush.max_hp > old.max_hp));
                    let glow_until = t + if growing { self.s(250) } else { 0 };
                    self.mush_changes.push(MushChange {
                        at: t,
                        before: *before,
                        after: *after,
                        glow_until,
                    });
                    self.end = self.end.max(glow_until);
                }
                Event::MushAttacked { .. } => {
                    let dur = self.s(200);
                    self.mush_swings.push(Tween {
                        start: t,
                        dur,
                        from: 0.0,
                        to: 1.0,
                    });
                    self.end = self.end.max(t + dur);
                    t += self.s(75);
                }
                Event::Damage {
                    target,
                    blocked,
                    hp_loss,
                    hp_left,
                    ..
                } => {
                    // The next hit its animation marks is when this one lands. (Past the
                    // last mark the rest keep their old spacing from it.)
                    let mut marked = false;
                    if *target == Combatant::Player
                        && let Some(mark) = hit_marks.pop_front()
                    {
                        t = t.max(mark);
                        marked = true;
                    }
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
                        // You shudder; an enemy is knocked back and settles.
                        // A sprite that has a `hit` animation flinches in it instead.
                        let flinch = match target {
                            Combatant::Enemy(i) => enemy_kind(ctx, *i)
                                .and_then(|k| self.sprite_steps(k, &["hit"]))
                                .map(|steps| (*i, steps)),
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
                                who: *target,
                                fx,
                                start: t,
                                dur,
                            });
                        }
                        if *target == Combatant::Player {
                            self.push_effect(Effect {
                                who: *target,
                                fx: Fx::Pose(Pose::Hit),
                                start: t,
                                dur,
                            });
                        }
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
                    // The next marked hit comes at its own time.
                    if !(marked && !hit_marks.is_empty()) {
                        t += self.s(130);
                    }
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
                    if *who == Combatant::Player {
                        self.push_effect(Effect {
                            who: *who,
                            fx: Fx::Pose(Pose::Blocking),
                            start: t,
                            dur,
                        });
                    }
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
                    self.statuses
                        .entry((*who, *status))
                        .or_default()
                        .push(StatusStep {
                            at: t,
                            before: *total - *delta,
                            after: *total,
                        });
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
                    // A pause between one enemy and the next.
                    if enemy_acted {
                        t += self.s(ENEMY_GAP_MS);
                    }
                    enemy_acted = true;
                    hide_from.entry(*enemy).or_insert(t);
                    let who = Combatant::Enemy(*enemy);
                    // An enemy's Block is gone when its own turn comes round.
                    self.block_to(who, 0.0, t, 250);
                    let kind = MoveKind::of(*mv);
                    // What the enemy's sprite has to show for this move, if anything: the
                    // move's own animation first, then the one of its kind.
                    let sprite = enemy_kind(ctx, *enemy);
                    let own = move_animation(*mv);
                    let own_steps = sprite.and_then(|k| self.sprite_steps(k, &[own.as_str()]));
                    if kind != MoveKind::Attack {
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
                                self.play(*enemy, t, steps);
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
                        self.float(mv.name(), theme::DIM, Anchor::Enemy(*enemy), t, 650);
                        t += self.s(MOVE_PULSE_EFFECT_MS);
                        continue;
                    }
                    // It gathers itself, then strikes; the hit lands as it reaches you. A
                    // sprite that has a `windup` or an `attack` animation plays it in place
                    // of the step back and the lunge; the hit lands as much into it.
                    // The times its animation says a hit lands, if it says.
                    let mut marks = Vec::new();
                    let (windup, hit_after) = if let Some(steps) = own_steps {
                        marks = hit_times(t, &steps);
                        let total = self.play(*enemy, t, steps);
                        let lands = self.s(WINDUP_MS + HIT_AFTER_LUNGE_MS);
                        (total.min(lands), 0)
                    } else {
                        let windup_steps = sprite.and_then(|k| self.sprite_steps(k, &["windup"]));
                        let attack_steps = sprite.and_then(|k| self.sprite_steps(k, &["attack"]));
                        let windup = match windup_steps {
                            Some(steps) => self.play(*enemy, t, steps),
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
                                let total = self.play(*enemy, t + windup, steps);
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
                    self.float(mv.name(), theme::DIM, Anchor::Enemy(*enemy), t, 650);
                    match marks.first() {
                        // The first hit lands at the first mark, the rest at theirs.
                        Some(first) => {
                            t = *first;
                            hit_marks = marks.into();
                        }
                        None => t += windup + hit_after,
                    }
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
                        // An enemy that runs away does not die: it runs off the stage.
                        let (exit, ms) = match ev {
                            Event::EnemyFled { .. } => (Exit::Flees, death::FLEE_MS),
                            _ => (Exit::Dies, death::duration_ms(kind)),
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
                        let steps = self.slots.entry(*enemy).or_default();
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
                    t += self.s(150);
                }
                Event::EnemySpawned { enemy, .. } => {
                    let now = self.now;
                    // A sprite with a `spawn` animation appears in that, not by fading in.
                    let own =
                        enemy_kind(ctx, *enemy).and_then(|k| self.sprite_steps(k, &["spawn"]));
                    let sprite = own.is_some();
                    let appear = match &own {
                        Some(steps) => steps.iter().map(|s| s.dur).sum(),
                        None => self.s(400),
                    };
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
                        sprite,
                    });
                    if let Some(own) = own {
                        self.play(*enemy, start, own);
                    }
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
                Event::HandFull => {
                    self.float("Hand is full...", theme::BAD, Anchor::Player, t, 900);
                    t += self.s(100);
                }
                // The card simply stays in the hand, which shows its pin mark.
                Event::CardKept { .. } => {}
                Event::IncenseUsed { id, target, .. } => {
                    let at = target.map_or(Anchor::Player, Anchor::Enemy);
                    self.float(id.name(), theme::ACCENT, at, t, 900);
                    t += self.s(150);
                }
                Event::IncenseDiscarded { id, .. } => {
                    self.float(
                        format!("{} discarded", id.name()),
                        theme::DIM,
                        Anchor::Player,
                        t,
                        800,
                    );
                    t += self.s(100);
                }
                Event::Healed { amount } => {
                    self.float(format!("+{amount} HP"), theme::HP, Anchor::Player, t, 800);
                    t += self.s(100);
                }
                Event::Victory | Event::Defeat => {}
            }
        }
        // No new turn followed (the fight ended): they stay hidden to the end.
        for (enemy, from) in hide_from {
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

    /// Count cards as they land and flash the pile briefly after each arrival.
    pub(crate) fn exhaust_pile(&self, actual: usize) -> (usize, f32) {
        let mut count = actual;
        let mut pulse: f32 = 0.0;
        for flight in self.flights.iter().filter(|f| f.to == Anchor::ExhaustPile) {
            let arrival = flight.start + flight.move_dur;
            if self.now < arrival {
                count = count.saturating_sub(1);
            } else if self.now < flight.end() {
                pulse =
                    pulse.max(1.0 - (self.now - arrival) as f32 / (flight.end() - arrival) as f32);
            }
        }
        (count, pulse)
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

    /// The statuses of one fighter as they should be shown right now: each one steps when its
    /// event plays, not when the whole turn has been worked out.
    pub fn statuses(&self, who: Combatant, real: &Statuses) -> Statuses {
        if !self.enabled() {
            return real.clone();
        }
        let mut shown = Statuses::default();
        let mut seen: Vec<Status> = real.iter().map(|(s, _)| s).collect();
        for (w, s) in self.statuses.keys() {
            if *w == who && !seen.contains(s) {
                seen.push(*s);
            }
        }
        for s in seen {
            let n = match self.statuses.get(&(who, s)) {
                Some(steps) => match steps.iter().rev().find(|st| st.at <= self.now) {
                    Some(st) => st.after,
                    None => steps.first().map_or(real.get(s), |st| st.before),
                },
                None => real.get(s),
            };
            if n != 0 {
                shown.add(s, n);
            }
        }
        shown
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

    /// This enemy shows no intent right now: it has acted and your next turn has not begun.
    /// Never with animations off (the new turn is simply there).
    pub fn intent_hidden(&self, enemy: usize) -> bool {
        self.enabled()
            && self
                .intents_hidden
                .iter()
                .any(|&(e, from, to)| e == enemy && from <= self.now && self.now < to)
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
                exit: Exit::Dies,
            },
            SlotStep::Dying {
                at,
                dur,
                kind,
                exit,
                sprite,
            } => {
                if now < at + dur && sprite {
                    let p = (now - at) as f32 / dur.max(1) as f32;
                    let anim = sprite_of(kind).animation("death");
                    SlotView::Death {
                        kind,
                        pose: anim.map_or(EnemyPose::IDLE, |a| {
                            let total: u64 = a.steps.iter().map(|s| s.ms as u64).sum();
                            animation_at(a, (p * total as f32) as u64)
                        }),
                    }
                } else if now < at + dur {
                    SlotView::Ghost {
                        kind,
                        dissolve: (now - at) as f32 / dur.max(1) as f32,
                        exit,
                    }
                } else {
                    SlotView::Normal
                }
            }
            SlotStep::Hidden { .. } => SlotView::Vacant,
            SlotStep::Appearing { at, dur, sprite } => {
                if now < at + dur {
                    SlotView::Appearing {
                        // Its own `spawn` animation does the appearing.
                        dissolve: if sprite {
                            0.0
                        } else {
                            1.0 - (now - at) as f32 / dur.max(1) as f32
                        },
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
                // Back, away from you, and home again.
                Fx::Windup => {
                    dx += (3.0 * (std::f32::consts::PI * p).sin()).round() as i16;
                }
                // Toward the enemies, and back.
                Fx::Swing => {
                    dx += (3.0 * (std::f32::consts::PI * p).sin()).round() as i16;
                }
                Fx::Recoil => {
                    dx += (3.0 * (1.0 - p)).round() as i16;
                }
                Fx::Flash(_) | Fx::Pose(_) | Fx::Pulse => {}
            }
        }
        dx
    }

    /// Which pose a character's picture is in: what it is doing right now, or standing
    /// there, swaying a little every so often.
    pub fn pose(&self, who: Combatant) -> Pose {
        if !self.enabled() {
            return Pose::Normal;
        }
        let acting = self
            .effects
            .iter()
            .filter(|e| e.who == who && self.now >= e.start && self.now < e.start + e.dur)
            .filter_map(|e| match e.fx {
                Fx::Pose(p) => Some((e.start, p)),
                _ => None,
            })
            .max_by_key(|(start, _)| *start);
        if let Some((_, pose)) = acting {
            return pose;
        }
        let offset = match who {
            Combatant::Player => 0,
            Combatant::Enemy(i) => (i as u64 + 1) * 700,
        };
        if (self.idle_ms + offset) % (2 * SWAY_MS) >= SWAY_MS {
            Pose::Sway
        } else {
            Pose::Normal
        }
    }

    pub fn mush(
        &self,
        actual: Option<gloam_core::combat::Mush>,
    ) -> (Option<gloam_core::combat::Mush>, bool) {
        let Some(first) = self.mush_changes.first() else {
            return (actual, false);
        };
        let latest = self
            .mush_changes
            .iter()
            .rev()
            .find(|step| step.at <= self.now);
        match latest {
            Some(step) => (
                step.after,
                self.mush_changes
                    .iter()
                    .any(|step| step.at <= self.now && self.now < step.glow_until),
            ),
            None => (first.before, false),
        }
    }

    pub fn mush_nudge(&self) -> usize {
        self.mush_swings
            .iter()
            .rev()
            .find(|swing| self.now >= swing.start && self.now < swing.end())
            .map(|swing| {
                let phase = (self.now - swing.start) as f32 / swing.dur as f32;
                (3.0 * (std::f32::consts::PI * phase).sin()).round() as usize
            })
            .unwrap_or(0)
    }

    /// How many rows a combatant's picture is raised: a hop while winding up or swinging.
    pub fn lift(&self, who: Combatant) -> usize {
        if !self.enabled() {
            return 0;
        }
        let acting = self.effects.iter().filter(|e| e.who == who).any(|e| {
            if self.now < e.start || self.now >= e.start + e.dur {
                return false;
            }
            let p = (self.now - e.start) as f32 / e.dur.max(1) as f32;
            match e.fx {
                Fx::Windup => true,
                Fx::Swing => p < 0.5,
                // Up for the middle of the pulse.
                Fx::Pulse => (0.15..0.75).contains(&p),
                _ => false,
            }
        });
        usize::from(acting)
    }

    /// What an enemy's sprite shows right now: the step of the animation it is playing
    /// (`windup`, `attack`, `hit`...), else its `idle` animation if it has one (each enemy
    /// out of step), else the `idle` frame. With animations off it is always the `idle` frame.
    pub fn enemy_pose(&self, enemy: usize, kind: EnemyKind) -> EnemyPose {
        if !self.enabled() {
            return EnemyPose::IDLE;
        }
        let playing = self
            .plays
            .iter()
            .filter(|p| p.enemy == enemy)
            .filter_map(|p| p.at(self.now).map(|pose| (p.start, pose)))
            .max_by_key(|(start, _)| *start);
        if let Some((_, pose)) = playing {
            return pose;
        }
        let Some(idle) = sprite_of(kind).animation(gloam_art::IDLE) else {
            return EnemyPose::IDLE;
        };
        let total: u64 = idle.steps.iter().map(|s| s.ms as u64).sum();
        let scaled = ((total as f32 * self.speed.scale()).round() as u64).max(1);
        let offset = (enemy as u64 + 1) * 700;
        let at = (self.idle_ms + offset) % scaled;
        animation_at(idle, (at as f32 / self.speed.scale().max(0.01)) as u64)
    }

    /// Its eyes are shut: an idle blink every few seconds, each one out of step.
    pub fn blink(&self, who: Combatant) -> bool {
        if !self.enabled() {
            return false;
        }
        // Time is cut into slots; each gets a blink at a place and length of its own
        // (within a normal range), now and then a quick double, so no two look alike.
        let seed = match who {
            Combatant::Player => 0,
            Combatant::Enemy(i) => (i as u64 + 1) * 0x5851_F42D,
        };
        let (slot, at) = (self.idle_ms / BLINK_SLOT_MS, self.idle_ms % BLINK_SLOT_MS);
        let mut z = (slot ^ seed).wrapping_add(0x9E37_79B9_7F4A_7C15);
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        let start = BLINK_EARLIEST_MS + (z >> 8) % BLINK_SPREAD_MS;
        let len = BLINK_MS + (z >> 20) % 70;
        let shut = |from: u64| (from..from + len).contains(&at);
        shut(start) || ((z >> 32) % 100 < BLINK_DOUBLE && shut(start + len + 140))
    }

    /// The animation clock, for what flickers; none with animations off.
    pub fn clock(&self) -> Option<u64> {
        self.enabled().then_some(self.idle_ms)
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

    /// Start the way into a run: the bog intro, from the picture of the screen the player
    /// came from. It takes the place of the wipe.
    pub fn begin_intro(&mut self, from: Buffer) {
        if !self.enabled() {
            return;
        }
        let dur = self.s(crate::view::intro::INTRO_MS);
        self.intro = Some(IntroPlay {
            start: self.now,
            dur,
            from,
        });
        self.end = self.end.max(self.now + dur);
    }

    pub fn in_intro(&self) -> bool {
        self.intro.is_some()
    }

    /// Replace `buf` (the finished screen) with the intro's picture for this moment.
    /// `clock_ms` keeps running, for the flicker of the lantern.
    pub fn apply_intro(&self, buf: &mut Buffer, clock_ms: u64) {
        let Some(intro) = &self.intro else {
            return;
        };
        let elapsed = self.now.saturating_sub(intro.start).min(intro.dur);
        let to = buf.clone();
        crate::view::intro::draw(buf, &intro.from, &to, elapsed, intro.dur, clock_ms);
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

pub mod death;

#[cfg(test)]
mod tests;
