//! The pictures, drawn from what the game says a thing is and does: a card's window shows
//! the first thing it does (a blade, a shield, a drop of poison...), so no two kinds of
//! card look alike and a new card is never without one. All of it is vector shapes in a
//! Vello scene.

use crate::theme::{self, Rgb};
use bevy::prelude::*;
use bevy_vello::prelude::*;
use gloam_core::card::{CardKind, CardRef};
use gloam_core::effect::Effect;
use gloam_core::status::Status;
use std::f64::consts::PI;

/// The art window of a card is 208 by 130 units.
/// Where the window's centre is, from the card's centre.
pub const WINDOW_AT: Vec2 = Vec2::new(0.0, 53.0);

/// What a card's picture is of.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Motif {
    Blade,
    Claws,
    Shield,
    Drop,
    Bolt,
    Fan,
    Star,
    Crack,
    Down,
    Plus,
    Spiral,
    Flame,
}

/// The first thing a card does, as a picture, and the colour of its glow.
fn motif_of(card: CardRef) -> (Motif, Rgb, Option<Motif>) {
    let def = card.def();
    let mut main: Option<(Motif, Rgb)> = None;
    let mut extra: Option<Motif> = None;
    for e in &def.effects {
        let found = match e {
            Effect::Damage { hits, .. } if *hits > 1 => Some((Motif::Claws, theme::ATTACK)),
            Effect::Damage { .. } | Effect::DamageFromStatus { .. } | Effect::MushAttack { .. } => {
                Some((Motif::Blade, theme::ATTACK))
            }
            Effect::Block(_) => Some((Motif::Shield, theme::BLOCK)),
            Effect::Apply { status, .. } | Effect::DoubleStatus { status } => {
                Some(status_motif(*status))
            }
            Effect::ApplySelf { status, .. } => {
                let (m, c) = status_motif(*status);
                Some(if def.kind == CardKind::Power {
                    (Motif::Star, c)
                } else {
                    (m, c)
                })
            }
            Effect::Draw(_) => Some((Motif::Fan, theme::SKILL)),
            Effect::Energy(_) | Effect::EnergyNext(_) => Some((Motif::Bolt, theme::ENERGY)),
            Effect::AddToHand { .. } | Effect::AddToDiscard { .. } => {
                Some((Motif::Plus, theme::KEYWORD))
            }
            Effect::TakeDamage(_) | Effect::LoseHp(_) => Some((Motif::Flame, theme::STATUS)),
            _ => None,
        };
        match (found, main) {
            (Some(f), None) => main = Some(f),
            (Some((m, _)), Some((mm, _))) if m != mm && extra.is_none() => extra = Some(m),
            _ => {}
        }
    }
    let (motif, color) = main.unwrap_or(match def.kind {
        CardKind::Power => (Motif::Star, theme::POWER),
        CardKind::StatusCard | CardKind::Curse => (Motif::Spiral, theme::CURSE),
        _ => (Motif::Plus, theme::DIM),
    });
    (motif, color, extra)
}

fn status_motif(s: Status) -> (Motif, Rgb) {
    match s {
        Status::Poison | Status::Miasma | Status::Fangs => (Motif::Drop, theme::GOOD),
        Status::Weak | Status::Frail => (Motif::Down, [150, 150, 170]),
        Status::Vulnerable => (Motif::Crack, [240, 130, 100]),
        Status::Strength | Status::Ritual => (Motif::Blade, theme::ATTACK),
        Status::Dexterity | Status::Murk | Status::Steadfast => (Motif::Shield, theme::BLOCK),
        Status::Energized => (Motif::Bolt, theme::ENERGY),
        _ => (Motif::Star, theme::POWER),
    }
}

/// A scene that draws things given in the card's units (y up).
pub struct Pen {
    pub scene: VelloScene2d,
}

pub fn pt(x: f64, y: f64) -> kurbo::Point {
    kurbo::Point::new(x, -y)
}

fn alpha(c: Rgb, a: f32) -> peniko::Color {
    peniko::Color::new([
        c[0] as f32 / 255.0,
        c[1] as f32 / 255.0,
        c[2] as f32 / 255.0,
        a,
    ])
}

impl Pen {
    pub fn new() -> Self {
        Pen {
            scene: VelloScene2d::new(),
        }
    }

    pub fn fill(&mut self, shape: &impl kurbo::Shape, c: Rgb, a: f32) {
        self.scene.fill(
            peniko::Fill::NonZero,
            kurbo::Affine::IDENTITY,
            alpha(c, a),
            None,
            shape,
        );
    }

    pub fn line(&mut self, shape: &impl kurbo::Shape, c: Rgb, w: f64, a: f32) {
        self.scene.stroke(
            &kurbo::Stroke::new(w)
                .with_caps(kurbo::Cap::Round)
                .with_join(kurbo::Join::Round),
            kurbo::Affine::IDENTITY,
            alpha(c, a),
            None,
            shape,
        );
    }

    fn poly(&self, points: &[(f64, f64)]) -> kurbo::BezPath {
        let mut p = kurbo::BezPath::new();
        for (i, (x, y)) in points.iter().enumerate() {
            if i == 0 {
                p.move_to(pt(*x, *y));
            } else {
                p.line_to(pt(*x, *y));
            }
        }
        p.close_path();
        p
    }
}

/// The picture for a card's window: a glow in the colour of what it does, and the motif.
pub fn card_art(card: CardRef) -> VelloScene2d {
    let def = card.def();
    let (motif, color, extra) = motif_of(card);
    let mut pen = Pen {
        scene: VelloScene2d::new(),
    };
    // The glow: nested ellipses, brightest at the middle.
    for (i, a) in [0.05, 0.07, 0.09, 0.12].iter().enumerate() {
        let k = 1.0 - i as f64 * 0.2;
        pen.fill(
            &kurbo::Ellipse::new(pt(0.0, 0.0), (92.0 * k, 56.0 * k), 0.0),
            color,
            *a,
        );
    }
    // A power is ringed, a curse is darker.
    match def.kind {
        CardKind::Power => {
            pen.line(
                &kurbo::Circle::new(pt(0.0, 0.0), 54.0),
                theme::POWER,
                2.0,
                0.6,
            );
        }
        CardKind::Curse | CardKind::StatusCard => {
            pen.fill(
                &kurbo::Rect::new(-104.0, -65.0, 104.0, 65.0),
                [0, 0, 0],
                0.25,
            );
        }
        _ => {}
    }
    draw(&mut pen, motif, color, (0.0, 0.0), 1.0);
    if let Some(m) = extra {
        let c = match m {
            Motif::Drop => theme::GOOD,
            Motif::Shield => theme::BLOCK,
            Motif::Blade | Motif::Claws => theme::ATTACK,
            Motif::Bolt => theme::ENERGY,
            _ => theme::TEXT,
        };
        draw(&mut pen, m, c, (66.0, -34.0), 0.38);
    }
    // Exhaust cards have an ember at the corner; retained ones a pin.
    if def.exhaust {
        pen.fill(
            &kurbo::Circle::new(pt(-88.0, -48.0), 5.0),
            theme::STATUS,
            0.9,
        );
    }
    pen.scene
}

fn draw(pen: &mut Pen, motif: Motif, c: Rgb, (ox, oy): (f64, f64), k: f64) {
    let p = |x: f64, y: f64| (ox + x * k, oy + y * k);
    let w = 5.0 * k.max(0.5);
    match motif {
        Motif::Blade => {
            // A long blade on the diagonal, with a guard and a grip.
            let blade = pen.poly(&[
                p(-44.0, -44.0),
                p(-36.0, -52.0),
                p(46.0, 38.0),
                p(52.0, 52.0),
                p(38.0, 46.0),
            ]);
            pen.fill(&blade, [210, 214, 228], 0.95);
            pen.line(&blade, c, w * 0.6, 1.0);
            let guard = kurbo::Line::new(
                pt(ox + -30.0 * k, oy + -8.0 * k),
                pt(ox + -8.0 * k, oy + -30.0 * k),
            );
            pen.line(&guard, c, w * 1.3, 1.0);
            let grip = kurbo::Line::new(
                pt(ox + -26.0 * k, oy + -26.0 * k),
                pt(ox + -44.0 * k, oy + -44.0 * k),
            );
            pen.line(&grip, [120, 90, 70], w * 1.2, 1.0);
        }
        Motif::Claws => {
            for i in 0..3 {
                let dx = (i as f64 - 1.0) * 26.0;
                let mut path = kurbo::BezPath::new();
                let (a, b) = (p(-30.0 + dx, 50.0), p(10.0 + dx, -50.0));
                path.move_to(pt(a.0, a.1));
                let m = p(-6.0 + dx, 6.0);
                path.quad_to(pt(m.0 + 16.0 * k, m.1), pt(b.0, b.1));
                pen.line(&path, c, w * 1.4, 1.0);
            }
        }
        Motif::Shield => {
            let mut s = kurbo::BezPath::new();
            for (i, (x, y)) in [(0.0, 52.0)].iter().enumerate() {
                let q = p(*x, *y);
                let _ = i;
                s.move_to(pt(q.0, q.1));
            }
            let (l, r, bottom) = (p(-40.0, 38.0), p(40.0, 38.0), p(0.0, -54.0));
            s.line_to(pt(r.0, r.1));
            s.curve_to(
                pt(p(42.0, -8.0).0, p(42.0, -8.0).1),
                pt(p(20.0, -38.0).0, p(20.0, -38.0).1),
                pt(bottom.0, bottom.1),
            );
            s.curve_to(
                pt(p(-20.0, -38.0).0, p(-20.0, -38.0).1),
                pt(p(-42.0, -8.0).0, p(-42.0, -8.0).1),
                pt(l.0, l.1),
            );
            s.close_path();
            pen.fill(&s, c, 0.35);
            pen.line(&s, c, w, 1.0);
            let mid = kurbo::Line::new(
                pt(p(0.0, 40.0).0, p(0.0, 40.0).1),
                pt(p(0.0, -40.0).0, p(0.0, -40.0).1),
            );
            pen.line(&mid, c, w * 0.5, 0.7);
        }
        Motif::Drop => {
            let mut d = kurbo::BezPath::new();
            let top = p(0.0, 54.0);
            d.move_to(pt(top.0, top.1));
            let (a, b, e) = (p(34.0, 10.0), p(30.0, -40.0), p(0.0, -44.0));
            d.curve_to(pt(a.0, a.1), pt(b.0, b.1), pt(e.0, e.1));
            let (f, g, h) = (p(-30.0, -40.0), p(-34.0, 10.0), p(0.0, 54.0));
            d.curve_to(pt(f.0, f.1), pt(g.0, g.1), pt(h.0, h.1));
            d.close_path();
            pen.fill(&d, c, 0.85);
            pen.line(&d, [255, 255, 255], w * 0.4, 0.5);
            let shine = kurbo::Circle::new(pt(p(-10.0, -14.0).0, p(-10.0, -14.0).1), 6.0 * k);
            pen.fill(&shine, [255, 255, 255], 0.5);
        }
        Motif::Bolt => {
            let b = pen.poly(&[
                p(8.0, 56.0),
                p(-30.0, -4.0),
                p(-4.0, -4.0),
                p(-14.0, -56.0),
                p(32.0, 8.0),
                p(4.0, 8.0),
            ]);
            pen.fill(&b, c, 0.95);
            pen.line(&b, [255, 255, 255], w * 0.4, 0.6);
        }
        Motif::Fan => {
            for i in 0..3 {
                let ang = (i as f64 - 1.0) * 0.38;
                let (s, co) = ang.sin_cos();
                let rot = |x: f64, y: f64| p(x * co - y * s - ang * 20.0, x * s + y * co - 6.0);
                let pts = [
                    rot(-26.0, -40.0),
                    rot(26.0, -40.0),
                    rot(26.0, 40.0),
                    rot(-26.0, 40.0),
                ];
                let path = pen.poly(&pts.map(|q| q));
                pen.fill(&path, [34, 30, 48], 1.0);
                pen.line(&path, c, w * 0.7, 1.0);
            }
        }
        Motif::Star => {
            let mut pts = Vec::new();
            for i in 0..10 {
                let r = if i % 2 == 0 { 54.0 } else { 22.0 };
                let a = PI / 2.0 + i as f64 * PI / 5.0;
                pts.push(p(r * a.cos(), r * a.sin()));
            }
            let s = pen.poly(&pts);
            pen.fill(&s, c, 0.55);
            pen.line(&s, c, w * 0.8, 1.0);
        }
        Motif::Crack => {
            let ring = kurbo::Circle::new(pt(ox, oy), 44.0 * k);
            pen.line(&ring, c, w, 1.0);
            let z = pen.poly(&[
                p(-4.0, 44.0),
                p(10.0, 14.0),
                p(-8.0, 4.0),
                p(8.0, -20.0),
                p(-2.0, -44.0),
                p(2.0, -44.0),
                p(12.0, -20.0),
                p(-4.0, 4.0),
                p(14.0, 14.0),
                p(0.0, 44.0),
            ]);
            pen.fill(&z, c, 0.9);
        }
        Motif::Down => {
            let a = pen.poly(&[p(-34.0, 14.0), p(34.0, 14.0), p(0.0, -40.0)]);
            pen.fill(&a, c, 0.7);
            pen.line(&a, c, w * 0.6, 1.0);
            let bar = kurbo::Line::new(
                pt(p(0.0, 50.0).0, p(0.0, 50.0).1),
                pt(p(0.0, 20.0).0, p(0.0, 20.0).1),
            );
            pen.line(&bar, c, w * 1.6, 1.0);
        }
        Motif::Plus => {
            let v = kurbo::Line::new(
                pt(p(0.0, 40.0).0, p(0.0, 40.0).1),
                pt(p(0.0, -40.0).0, p(0.0, -40.0).1),
            );
            let h = kurbo::Line::new(
                pt(p(-40.0, 0.0).0, p(-40.0, 0.0).1),
                pt(p(40.0, 0.0).0, p(40.0, 0.0).1),
            );
            pen.line(&v, c, w * 1.6, 1.0);
            pen.line(&h, c, w * 1.6, 1.0);
        }
        Motif::Spiral => {
            let mut s = kurbo::BezPath::new();
            for i in 0..=90 {
                let t = i as f64 / 90.0;
                let a = t * 3.0 * 2.0 * PI;
                let r = 8.0 + t * 46.0;
                let q = p(r * a.cos(), r * a.sin());
                if i == 0 {
                    s.move_to(pt(q.0, q.1));
                } else {
                    s.line_to(pt(q.0, q.1));
                }
            }
            pen.line(&s, c, w * 0.9, 0.9);
        }
        Motif::Flame => {
            let mut f = kurbo::BezPath::new();
            let a = p(0.0, 56.0);
            f.move_to(pt(a.0, a.1));
            for (c1, c2, e) in [
                ((26.0, 30.0), (40.0, -10.0), (18.0, -40.0)),
                ((10.0, -58.0), (-14.0, -58.0), (-22.0, -36.0)),
                ((-46.0, -6.0), (-20.0, 22.0), (0.0, 56.0)),
            ] {
                let (c1, c2, e) = (p(c1.0, c1.1), p(c2.0, c2.1), p(e.0, e.1));
                f.curve_to(pt(c1.0, c1.1), pt(c2.0, c2.1), pt(e.0, e.1));
            }
            f.close_path();
            pen.fill(&f, c, 0.85);
            let inner = kurbo::Circle::new(pt(p(0.0, -22.0).0, p(0.0, -22.0).1), 12.0 * k);
            pen.fill(&inner, [255, 230, 150], 0.8);
        }
    }
}
