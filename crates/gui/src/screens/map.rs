//! The act map: rooms climbed from the bottom to the boss, and what is known about the one
//! being looked at.

use super::Ctx;
use crate::theme::{self, Rgb};
use crate::ui::{Click, Drawn, Hover, Reach, txt};
use bevy::prelude::*;
use bevy_vello::prelude::*;
use gloam_core::map::{NodeKind, WIDTH};
use gloam_core::run::{Room, RunMode};
use gloam_middle::command::Command;
use gloam_middle::text::{room_blurb, shown_floor};

/// The map's centre across, and the space between columns and between floors.
const MAP_X: f32 = -340.0;
const COL: f32 = 78.0;
const TOP: f32 = 285.0;
const BOTTOM: f32 = -268.0;
/// The side panel's left edge.
const SIDE: f32 = 130.0;

const KINDS: [NodeKind; 7] = [
    NodeKind::Fight,
    NodeKind::Elite,
    NodeKind::Rest,
    NodeKind::Shop,
    NodeKind::Event,
    NodeKind::Treasure,
    NodeKind::Boss,
];

fn color(kind: NodeKind) -> Rgb {
    match kind {
        NodeKind::Fight => theme::TEXT,
        NodeKind::Elite => theme::BAD,
        NodeKind::Rest => theme::GOOD,
        NodeKind::Shop => theme::GOLD,
        NodeKind::Event => theme::KEYWORD,
        NodeKind::Treasure => theme::ACCENT,
        NodeKind::Boss => theme::POWER,
    }
}

/// A room's mark, until there are pictures.
fn mark(kind: NodeKind) -> &'static str {
    match kind {
        NodeKind::Fight => "F",
        NodeKind::Elite => "E",
        NodeKind::Rest => "R",
        NodeKind::Shop => "$",
        NodeKind::Event => "?",
        NodeKind::Treasure => "T",
        NodeKind::Boss => "B",
    }
}

fn dim(c: Rgb, by: f32) -> Rgb {
    c.map(|v| (v as f32 * by) as u8)
}

pub fn draw(ctx: &mut Ctx) {
    show(ctx, false);
}

/// The map over another screen: to look at, not to walk.
pub fn overlay(ctx: &mut Ctx) {
    show(ctx, true);
}

fn show(ctx: &mut Ctx, read_only: bool) {
    let run = &ctx.session.run;
    let map = &run.map;
    let floors = map.floor_count();
    let step = (TOP - BOTTOM) / floors as f32;
    let place = |id: usize| -> Vec2 {
        let n = map.node(id);
        let y = if n.floor >= floors {
            TOP
        } else {
            BOTTOM + step * n.floor as f32
        };
        Vec2::new(MAP_X + (n.col as f32 - (WIDTH as f32 - 1.0) / 2.0) * COL, y)
    };
    // The emblem of the ancient sits under the first floor.
    let emblem = Vec2::new(MAP_X, BOTTOM - 36.0);

    let available = run.available_nodes();
    let looked = ctx.session.map_peek.or_else(|| available.first().copied());
    let lit = ctx
        .session
        .map_peek
        .map(|p| run.path_to(p))
        .unwrap_or_default();
    let glow = if ctx.session.map_peek.is_none_or(|p| available.contains(&p)) {
        theme::SELECT
    } else {
        theme::KEYWORD
    };

    // The roads, then the rooms, in one picture.
    let mut scene = VelloScene2d::new();
    let at = |p: Vec2| kurbo::Point::new(p.x as f64, -p.y as f64);
    let mut road = |a: Vec2, b: Vec2, c: Rgb, w: f64| {
        scene.stroke(
            &kurbo::Stroke::new(w),
            kurbo::Affine::IDENTITY,
            theme::vello(c),
            None,
            &kurbo::Line::new(at(a), at(b)),
        );
    };
    for (id, node) in map.nodes.iter().enumerate() {
        for &next in &node.next {
            let walked = run.visited.contains(&id) && run.visited.contains(&next);
            let (c, w) = if lit.contains(&id) && lit.contains(&next) {
                (glow, 5.0)
            } else if walked {
                (theme::ACCENT, 4.0)
            } else if run.position == Some(id) {
                (theme::TEXT, 3.0)
            } else {
                ([78, 78, 100], 2.0)
            };
            road(place(id), place(next), c, w);
        }
    }
    for id in map.start_nodes() {
        let (c, w) = if run.visited.contains(&id) {
            (theme::ACCENT, 4.0)
        } else if run.position.is_none() {
            (theme::TEXT, 3.0)
        } else {
            ([78, 78, 100], 2.0)
        };
        road(emblem, place(id), c, w);
    }
    for (id, node) in map.nodes.iter().enumerate() {
        let p = place(id);
        let boss = node.kind == NodeKind::Boss;
        let r = if boss { 26.0 } else { 17.0 };
        let visited = run.visited.contains(&id);
        let here = run.position == Some(id);
        let ready = available.contains(&id);
        let base = color(node.kind);
        let (fill, edge) = if here {
            (dim(base, 0.5), theme::SELECT)
        } else if lit.contains(&id) {
            (dim(base, 0.5), glow)
        } else if visited {
            ([40, 38, 50], theme::DIM)
        } else if ready {
            (dim(base, 0.45), base)
        } else {
            (dim(base, 0.18), dim(base, 0.5))
        };
        let shape = kurbo::Circle::new(at(p), r);
        scene.fill(
            peniko::Fill::NonZero,
            kurbo::Affine::IDENTITY,
            theme::vello(fill),
            None,
            &shape,
        );
        scene.stroke(
            &kurbo::Stroke::new(if ready || here { 4.0 } else { 2.5 }),
            kurbo::Affine::IDENTITY,
            theme::vello(edge),
            None,
            &shape,
        );
    }
    ctx.commands
        .spawn((Drawn, scene, Transform::from_xyz(0.0, 0.0, ctx.layer + 1.0)));

    // The marks, and what can be pointed at.
    for (id, node) in map.nodes.iter().enumerate() {
        let p = place(id);
        let boss = node.kind == NodeKind::Boss;
        let r = if boss { 26.0 } else { 17.0 };
        let ready = available.contains(&id);
        let tint = if run.visited.contains(&id) {
            theme::DIM
        } else if ready || lit.contains(&id) {
            color(node.kind)
        } else {
            dim(color(node.kind), 0.55)
        };
        let fonts = ctx.fonts;
        let mut e = ctx.commands.spawn((
            Drawn,
            Transform::from_xyz(p.x, p.y, ctx.layer + 3.0),
            Visibility::default(),
            Reach(Vec2::splat(r + 6.0)),
            Hover(Command::PeekRoom(Some(id))),
        ));
        if ready && !read_only {
            e.insert(Click(Command::EnterNode(id)));
        }
        e.with_children(|c| {
            c.spawn(
                txt(mark(node.kind))
                    .size(if boss { 28.0 } else { 20.0 })
                    .bold()
                    .color(tint)
                    .build(fonts),
            );
        });
    }
    ctx.text(
        txt(run.ancient.name()).size(18.0).color(theme::DIM),
        emblem - Vec2::new(0.0, 28.0),
    );
    ctx.pointer.away = Some(Command::PeekRoom(None));

    side(ctx, looked);

    // Keys: the cursor goes along the rooms ahead.
    let at_i = looked.and_then(|l| available.iter().position(|a| *a == l));
    let n = available.len();
    if let (Some(i), true, false) = (at_i, n > 0, read_only) {
        let keys = &mut ctx.pointer.keys;
        keys.push((
            KeyCode::ArrowLeft,
            Command::PeekRoom(Some(available[(i + n - 1) % n])),
        ));
        keys.push((
            KeyCode::ArrowRight,
            Command::PeekRoom(Some(available[(i + 1) % n])),
        ));
        keys.push((KeyCode::Enter, Command::EnterNode(available[i])));
    }
    if !read_only && (ctx.session.run.rewards.is_some() || ctx.session.run.left_room.is_some()) {
        ctx.pointer.keys.push((KeyCode::KeyR, Command::GoBack));
    }
}

fn side(ctx: &mut Ctx, looked: Option<usize>) {
    let run = &ctx.session.run;
    let x = SIDE;
    ctx.text(
        txt("Choose your path").size(32.0).bold().left(),
        Vec2::new(x, 280.0),
    );
    ctx.text(
        txt(format!("Under the eye of {}", run.ancient.name()))
            .size(20.0)
            .color(theme::DIM)
            .left(),
        Vec2::new(x, 245.0),
    );
    match looked {
        Some(id) => {
            let node = run.map.node(id);
            ctx.text(
                txt(format!(
                    "{}  (floor {})",
                    node.kind.name(),
                    shown_floor(node.floor)
                ))
                .size(26.0)
                .bold()
                .color(color(node.kind))
                .left(),
                Vec2::new(x, 190.0),
            );
            let quick = run.mode == RunMode::Quick;
            ctx.text(
                txt(room_blurb(node.kind, quick))
                    .size(20.0)
                    .wrap(480.0)
                    .left(),
                Vec2::new(x, 135.0),
            );
        }
        None => ctx.text(
            txt("The path is closed.")
                .size(22.0)
                .color(theme::DIM)
                .left(),
            Vec2::new(x, 190.0),
        ),
    }
    ctx.text(
        txt("Left/Right choose   Enter go")
            .size(17.0)
            .color(theme::DIM)
            .left(),
        Vec2::new(x, 85.0),
    );

    let mut y = 45.0;
    if let Some(rw) = &run.rewards {
        let mut what: Vec<&str> = Vec::new();
        if rw.gold.is_some() {
            what.push("gold");
        }
        if rw.cards.is_some() {
            what.push("a card");
        }
        if rw.relic.is_some() {
            what.push("a relic");
        }
        ctx.text(
            txt(format!("Unclaimed rewards: {}", what.join(", ")))
                .size(20.0)
                .bold()
                .color(theme::GOLD)
                .left(),
            Vec2::new(x, y),
        );
        ctx.button(
            "Go back for them (r)",
            Vec2::new(x + 190.0, y - 40.0),
            Vec2::new(380.0, 46.0),
            theme::GOLD,
            Command::GoBack,
        );
        y -= 100.0;
    }
    if let Some(room) = &run.left_room {
        let what = match room {
            Room::Shop(_) | Room::QuickShop(_) => "the shop",
            _ => "the rest site",
        };
        ctx.text(
            txt(format!("You left {what}"))
                .size(20.0)
                .bold()
                .color(theme::GOLD)
                .left(),
            Vec2::new(x, y),
        );
        ctx.button(
            "Go back in (r)",
            Vec2::new(x + 190.0, y - 40.0),
            Vec2::new(380.0, 46.0),
            theme::GOLD,
            Command::ReturnToRoom,
        );
        y -= 100.0;
    }

    ctx.text(txt("Legend").size(20.0).bold().left(), Vec2::new(x, y));
    for (i, kind) in KINDS.iter().enumerate() {
        let (cx, row) = (x + 190.0 * (i / 4) as f32, (i % 4) as f32);
        ctx.text(
            txt(format!("{}  {}", mark(*kind), kind.name()))
                .size(18.0)
                .color(color(*kind))
                .left(),
            Vec2::new(cx, y - 28.0 - 26.0 * row),
        );
    }
    y -= 150.0;
    ctx.text(txt("Relics").size(20.0).bold().left(), Vec2::new(x, y));
    for (i, r) in run.relics.iter().enumerate() {
        let (what, _) = r.split_description();
        ctx.text(
            txt(format!("{}: {}", r.name(), what))
                .size(16.0)
                .wrap(480.0)
                .left(),
            Vec2::new(x, y - 30.0 - 46.0 * i as f32),
        );
    }
    ctx.text(
        txt(format!("Deck: {} cards", run.deck.len()))
            .size(20.0)
            .left(),
        Vec2::new(x, -335.0),
    );
}
