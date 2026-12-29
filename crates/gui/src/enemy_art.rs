//! The pictures of the enemies, in broad strokes: the shape follows what kind of creature
//! it is, the colours follow the place it lives in, and the details follow its name.

use crate::art::{Pen, pt};
use crate::theme::Rgb;
use bevy_vello::prelude::*;
use gloam_core::enemy::EnemyKind;
use gloam_core::rewards::RoomKind;

/// What an enemy looks like, in broad strokes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Body {
    Blob,
    Wisp,
    Hound,
    Insect,
    Robed,
    Bird,
    Golem,
    Beast,
}

fn body_of(kind: EnemyKind) -> Body {
    use EnemyKind::*;
    match kind {
        MireLeech | LanternToad | SporeCluster | Sporeling | GutterRat | MireMidge | EmberImp
        | WindingSheet => Body::Blob,
        BogWisp | SootSprite | HailWisp | StaticWisp | ReedShade | CandleWraith | Thunderhead
        | AshenTempest => Body::Wisp,
        RotHound | CinderHound | HexedStag => Body::Hound,
        CinderMoth | MarshCrawler | CairnCrawler | SlagBeetle | ShroudWidow => Body::Insect,
        HollowPilgrim | GraveDigger | WakeMourner | Pallbearer | Sexton | AshWretch
        | HollowPenitent | Lampwright | SootHag | CharredZealot | GravelGhoul | TombWight
        | BonePiper => Body::Robed,
        BarrowCrow | GaleHarrier => Body::Bird,
        GlassGolem | OssuaryKnight | Mortsafe | ObsidianSentinel | Reliquary | CoffinMimic
        | DrownedWarden | TwinBell | CairnKing => Body::Golem,
        TallowBrute | CinderColossus | SlagTitan | MotherMire | SmokeDrake => Body::Beast,
    }
}

fn poly(points: &[(f64, f64)]) -> kurbo::BezPath {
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

/// A smooth path through the given points, three at a time (two handles and an end).
fn curve(pts: &[(f64, f64)]) -> kurbo::BezPath {
    let mut p = kurbo::BezPath::new();
    p.move_to(pt(pts[0].0, pts[0].1));
    for c in pts[1..].chunks(3) {
        if let [a, b, e] = c {
            p.curve_to(pt(a.0, a.1), pt(b.0, b.1), pt(e.0, e.1));
        } else if let Some(e) = c.last() {
            p.line_to(pt(e.0, e.1));
        }
    }
    p
}

fn closed(mut p: kurbo::BezPath) -> kurbo::BezPath {
    p.close_path();
    p
}

/// The picture of an enemy in a box 200 units across, standing on the line 80 below its
/// centre.
pub fn enemy_art(kind: EnemyKind) -> VelloScene2d {
    let (body, edge): (Rgb, Rgb) = match kind.home().act() {
        1 => ([26, 42, 40], [112, 190, 150]),
        2 => ([38, 32, 50], [190, 176, 224]),
        _ => ([48, 30, 28], [232, 122, 66]),
    };
    let elite = kind.tier() != RoomKind::Normal;
    let edge: Rgb = if elite { [236, 196, 96] } else { edge };
    let eyes: Rgb = [236, 216, 110];
    let h = kind as usize;
    let mut pen = Pen::new();
    pen.fill(
        &kurbo::Ellipse::new(pt(0.0, -82.0), (62.0, 9.0), 0.0),
        [0, 0, 0],
        0.35,
    );
    let shape = |pen: &mut Pen, path: &kurbo::BezPath| {
        pen.fill(path, body, 1.0);
        pen.line(path, edge, 4.5, 1.0);
    };
    let eye = |pen: &mut Pen, x: f64, y: f64, r: f64| {
        pen.fill(&kurbo::Circle::new(pt(x, y), r), eyes, 1.0);
    };
    match body_of(kind) {
        Body::Blob => {
            let w = 54.0 + (h % 4) as f64 * 6.0;
            let p = closed(curve(&[
                (-w, -80.0),
                (-w - 26.0, 0.0),
                (-w + 16.0, 76.0),
                (0.0, 76.0),
                (w - 16.0, 76.0),
                (w + 26.0, 0.0),
                (w, -80.0),
            ]));
            shape(&mut pen, &p);
            eye(&mut pen, -20.0, 14.0, 9.0);
            eye(&mut pen, 20.0, 14.0, 9.0);
            if h.is_multiple_of(3) {
                eye(&mut pen, 0.0, 38.0, 6.0);
            }
            let mouth = curve(&[(-26.0, -20.0), (-10.0, -40.0), (10.0, -40.0), (26.0, -20.0)]);
            pen.line(&mouth, edge, 4.0, 1.0);
        }
        Body::Wisp => {
            let p = closed(curve(&[
                (0.0, 78.0),
                (46.0, 30.0),
                (46.0, -24.0),
                (14.0, -50.0),
                (22.0, -66.0),
                (-6.0, -62.0),
                (-22.0, -80.0),
                (-20.0, -50.0),
                (-46.0, -24.0),
                (-46.0, 30.0),
                (0.0, 78.0),
            ]));
            shape(&mut pen, &p);
            eye(&mut pen, 0.0, 14.0, 14.0);
            pen.fill(&kurbo::Circle::new(pt(0.0, 14.0), 6.0), [20, 16, 24], 1.0);
        }
        Body::Hound => {
            let torso = kurbo::Ellipse::new(pt(0.0, -10.0), (62.0, 34.0), 0.0);
            pen.fill(&torso, body, 1.0);
            pen.line(&torso, edge, 4.5, 1.0);
            for x in [-44.0, -18.0, 22.0, 48.0] {
                let leg = kurbo::Line::new(pt(x, -34.0), pt(x - 4.0, -80.0));
                pen.line(&leg, edge, 8.0, 1.0);
            }
            let head = closed(curve(&[
                (34.0, 4.0),
                (60.0, 40.0),
                (92.0, 36.0),
                (92.0, 8.0),
                (88.0, -6.0),
                (60.0, -8.0),
                (34.0, 4.0),
            ]));
            shape(&mut pen, &head);
            shape(&mut pen, &poly(&[(46.0, 30.0), (52.0, 62.0), (66.0, 34.0)]));
            eye(&mut pen, 70.0, 22.0, 6.0);
            if kind == EnemyKind::HexedStag {
                for s in [-1.0, 1.0] {
                    let horn = curve(&[
                        (62.0 + s * 4.0, 36.0),
                        (62.0 + s * 14.0, 70.0),
                        (66.0 + s * 30.0, 78.0),
                        (70.0 + s * 28.0, 94.0),
                    ]);
                    pen.line(&horn, edge, 5.0, 1.0);
                }
            }
            let tail = curve(&[(-60.0, 0.0), (-84.0, 10.0), (-90.0, 30.0), (-96.0, 40.0)]);
            pen.line(&tail, edge, 5.0, 1.0);
        }
        Body::Insect => {
            let legs = if kind == EnemyKind::ShroudWidow { 4 } else { 3 };
            for s in [-1.0, 1.0] {
                for i in 0..legs {
                    let y = 10.0 - i as f64 * 20.0;
                    let leg = curve(&[
                        (s * 20.0, y),
                        (s * 54.0, y + 30.0),
                        (s * 72.0, y - 10.0),
                        (s * 74.0, -78.0),
                    ]);
                    pen.line(&leg, edge, 4.5, 1.0);
                }
            }
            let abdomen = kurbo::Ellipse::new(pt(0.0, -20.0), (34.0, 42.0), 0.0);
            pen.fill(&abdomen, body, 1.0);
            pen.line(&abdomen, edge, 4.5, 1.0);
            let head = kurbo::Circle::new(pt(0.0, 36.0), 24.0);
            pen.fill(&head, body, 1.0);
            pen.line(&head, edge, 4.5, 1.0);
            eye(&mut pen, -9.0, 40.0, 6.0);
            eye(&mut pen, 9.0, 40.0, 6.0);
            for s in [-1.0, 1.0] {
                let a = curve(&[
                    (s * 8.0, 56.0),
                    (s * 14.0, 76.0),
                    (s * 30.0, 84.0),
                    (s * 36.0, 90.0),
                ]);
                pen.line(&a, edge, 3.0, 1.0);
            }
        }
        Body::Robed => {
            let robe = closed(curve(&[
                (-18.0, 40.0),
                (-58.0, -10.0),
                (-62.0, -80.0),
                (0.0, -80.0),
                (62.0, -80.0),
                (58.0, -10.0),
                (18.0, 40.0),
            ]));
            shape(&mut pen, &robe);
            let hood = kurbo::Circle::new(pt(0.0, 48.0), 30.0);
            pen.fill(&hood, body, 1.0);
            pen.line(&hood, edge, 4.5, 1.0);
            pen.fill(&kurbo::Circle::new(pt(0.0, 46.0), 20.0), [8, 6, 12], 1.0);
            eye(&mut pen, -8.0, 48.0, 4.5);
            eye(&mut pen, 8.0, 48.0, 4.5);
            for s in [-1.0, 1.0] {
                let arm = kurbo::Line::new(pt(s * 36.0, 12.0), pt(s * 54.0, -34.0));
                pen.line(&arm, edge, 6.0, 1.0);
            }
            if matches!(
                kind,
                EnemyKind::Lampwright | EnemyKind::Sexton | EnemyKind::HollowPilgrim
            ) {
                let staff = kurbo::Line::new(pt(66.0, -80.0), pt(66.0, 64.0));
                pen.line(&staff, [140, 110, 80], 4.0, 1.0);
                pen.fill(&kurbo::Circle::new(pt(66.0, 70.0), 9.0), eyes, 0.95);
            }
        }
        Body::Bird => {
            let torso = kurbo::Ellipse::new(pt(0.0, -6.0), (40.0, 52.0), 0.4);
            pen.fill(&torso, body, 1.0);
            pen.line(&torso, edge, 4.5, 1.0);
            for s in [-1.0, 1.0] {
                let wing = closed(curve(&[
                    (s * 24.0, 20.0),
                    (s * 90.0, 40.0),
                    (s * 96.0, -10.0),
                    (s * 70.0, -40.0),
                    (s * 52.0, -20.0),
                    (s * 24.0, -20.0),
                ]));
                shape(&mut pen, &wing);
            }
            let head = kurbo::Circle::new(pt(14.0, 56.0), 20.0);
            pen.fill(&head, body, 1.0);
            pen.line(&head, edge, 4.5, 1.0);
            pen.fill(
                &poly(&[(30.0, 58.0), (56.0, 50.0), (30.0, 46.0)]),
                edge,
                1.0,
            );
            eye(&mut pen, 18.0, 62.0, 4.5);
            for x in [-8.0, 12.0] {
                let leg = kurbo::Line::new(pt(x, -52.0), pt(x, -80.0));
                pen.line(&leg, edge, 4.0, 1.0);
            }
        }
        Body::Golem => {
            let torso = poly(&[
                (-56.0, -80.0),
                (-64.0, 20.0),
                (-36.0, 40.0),
                (36.0, 40.0),
                (64.0, 20.0),
                (56.0, -80.0),
            ]);
            shape(&mut pen, &torso);
            shape(
                &mut pen,
                &poly(&[(-26.0, 44.0), (-26.0, 84.0), (26.0, 84.0), (26.0, 44.0)]),
            );
            // The eyes of a golem are a slit across the head.
            pen.fill(&kurbo::Rect::new(-16.0, -66.0, 16.0, -60.0), eyes, 1.0);
            let crack = curve(&[(-30.0, 10.0), (-10.0, -10.0), (-20.0, -30.0), (4.0, -60.0)]);
            pen.line(&crack, edge, 2.5, 0.8);
            if h.is_multiple_of(2) {
                let crown = curve(&[
                    (-26.0, 84.0),
                    (-18.0, 100.0),
                    (-8.0, 86.0),
                    (0.0, 102.0),
                    (8.0, 86.0),
                    (18.0, 100.0),
                    (26.0, 84.0),
                ]);
                pen.line(&crown, edge, 3.5, 1.0);
            }
        }
        Body::Beast => {
            let torso = closed(curve(&[
                (-80.0, -80.0),
                (-96.0, 0.0),
                (-60.0, 62.0),
                (0.0, 70.0),
                (60.0, 62.0),
                (96.0, 0.0),
                (80.0, -80.0),
            ]));
            shape(&mut pen, &torso);
            for s in [-1.0, 1.0] {
                let horn = curve(&[
                    (s * 40.0, 60.0),
                    (s * 62.0, 84.0),
                    (s * 86.0, 80.0),
                    (s * 94.0, 104.0),
                ]);
                pen.line(&horn, edge, 7.0, 1.0);
                eye(&mut pen, s * 26.0, 32.0, 9.0);
            }
            let maw = curve(&[(-34.0, -10.0), (-14.0, -34.0), (14.0, -34.0), (34.0, -10.0)]);
            pen.line(&maw, edge, 5.0, 1.0);
            for i in 0..4 {
                let x = -21.0 + i as f64 * 14.0;
                let fang = poly(&[(x, -14.0), (x + 5.0, -28.0), (x + 10.0, -14.0)]);
                pen.fill(&fang, [226, 222, 210], 1.0);
            }
        }
    }
    pen.scene
}
