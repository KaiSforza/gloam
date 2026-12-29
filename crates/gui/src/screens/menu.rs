//! Any screen that is a list of choices: ancients, spoils, rest sites, shops, events and the
//! ends of a run. It has the heading the session gives it, a button for each choice, and what
//! the choice looked at gives or takes shown beside it.

use super::{Ctx, Face, card_tint};
use crate::theme::{self, Rgb};
use crate::ui::{Click, Hover, Reach, panel, txt};
use bevy::prelude::*;
use gloam_middle::command::Command;
use gloam_middle::entry::{Entry, Preview};
use gloam_middle::play_text::{card_rules, gain_note};

const LIST_X: f32 = -200.0;
const LIST_W: f32 = 780.0;
const SIDE_X: f32 = 420.0;
const GAP: f32 = 8.0;

/// The commands that are the way out of a screen: Esc and the right button do the first of
/// them the screen offers.
fn way_out(entries: &[Entry]) -> Option<Command> {
    entries
        .iter()
        .find(|e| {
            e.enabled
                && matches!(
                    e.choice,
                    Command::BackFromPick
                        | Command::Leave
                        | Command::Proceed
                        | Command::CloseCards
                        | Command::CloseSpoils
                )
        })
        .map(|e| e.choice)
}

pub fn draw(ctx: &mut Ctx) {
    let entries = ctx.session.entries();
    let heading = ctx.session.heading();

    // The heading: its title and the lines under it.
    let mut y = 285.0;
    if !heading.title.is_empty() {
        ctx.text(
            txt(heading.title.clone()).size(40.0).bold(),
            Vec2::new(0.0, y),
        );
        y -= 42.0;
    }
    for line in &heading.lines {
        if line.text.is_empty() {
            y -= 14.0;
            continue;
        }
        let rows = line.text.chars().count().div_ceil(105).max(1) as f32;
        let mut t = txt(line.text.clone())
            .size(20.0)
            .color(theme::tone(line.tone))
            .wrap(1000.0);
        if line.bold {
            t = t.bold();
        }
        ctx.text(t, Vec2::new(0.0, y - 12.0 * (rows - 1.0)));
        y -= 26.0 * rows;
    }
    if let Some(score) = &heading.score {
        for [label, detail, points] in &score.rows {
            ctx.text(txt(label.clone()).size(20.0).left(), Vec2::new(-260.0, y));
            ctx.text(
                txt(detail.clone()).size(20.0).color(theme::DIM).left(),
                Vec2::new(-90.0, y),
            );
            ctx.text(
                txt(points.clone())
                    .size(20.0)
                    .bold()
                    .color(theme::GOLD)
                    .left(),
                Vec2::new(120.0, y),
            );
            y -= 25.0;
        }
        ctx.text(
            txt("Score").size(22.0).bold().color(theme::SELECT).left(),
            Vec2::new(-260.0, y),
        );
        ctx.text(
            txt(score.total.to_string())
                .size(22.0)
                .bold()
                .color(theme::SELECT)
                .left(),
            Vec2::new(120.0, y),
        );
        y -= 28.0;
        ctx.text(
            txt(score.note.clone()).size(18.0).color(theme::DIM),
            Vec2::new(0.0, y),
        );
        y -= 30.0;
    }

    let looked = ctx.session.look.filter(|i| *i < entries.len());
    if entries.iter().any(is_card) {
        shelf(ctx, &entries, y, looked);
        keys(ctx, &entries, looked);
        return;
    }

    // The choices, in a column that is squeezed to fit.
    let n = entries.len().max(1) as f32;
    let top = y - 10.0;
    let bottom = -335.0;
    let h = ((top - bottom) / n - GAP).clamp(34.0, 66.0);
    for (i, e) in entries.iter().enumerate() {
        let cy = top - h / 2.0 - i as f32 * (h + GAP);
        row(
            ctx,
            e,
            i,
            Vec2::new(LIST_X, cy),
            Vec2::new(LIST_W, h),
            looked == Some(i),
        );
    }
    if let Some(e) = looked.and_then(|i| entries.get(i)) {
        previews(ctx, e);
        let detail = e
            .why_not
            .map(str::to_string)
            .unwrap_or_else(|| e.detail.clone());
        if detail.chars().count() > 85 {
            ctx.text(txt(detail).size(19.0).wrap(1100.0), Vec2::new(0.0, -332.0));
        }
    }

    keys(ctx, &entries, looked);
}

/// Keys: the numbers choose, Up and Down look, Enter takes what is looked at.
fn keys(ctx: &mut Ctx, entries: &[Entry], looked: Option<usize>) {
    ctx.pointer.back = way_out(entries);
    for (i, e) in entries.iter().enumerate().take(9) {
        if e.enabled {
            ctx.pointer.keys.push((super::digit(i), e.choice));
        }
    }
    if !entries.is_empty() {
        let at = looked.unwrap_or(0);
        let next = |d: isize| Some((at as isize + d).rem_euclid(entries.len() as isize) as usize);
        ctx.pointer
            .keys
            .push((KeyCode::ArrowDown, Command::Look(next(1))));
        ctx.pointer
            .keys
            .push((KeyCode::ArrowUp, Command::Look(next(-1))));
        if let Some(e) = looked.and_then(|i| entries.get(i)).filter(|e| e.enabled) {
            ctx.pointer.keys.push((KeyCode::Enter, e.choice));
        }
    }
}

/// A card to buy or to take: shown as the card itself.
fn is_card(e: &Entry) -> bool {
    matches!(
        e.choice,
        Command::BuyCard(_) | Command::BuyGray(_) | Command::RewardCard(_)
    ) && e.previews.iter().any(|p| matches!(p, Preview::Card(_)))
}

/// The cards laid out as cards in a row, with their prices under them, and everything else
/// as buttons below.
fn shelf(ctx: &mut Ctx, entries: &[Entry], top: f32, looked: Option<usize>) {
    let cards: Vec<(usize, &Entry)> = entries
        .iter()
        .enumerate()
        .filter(|(_, e)| is_card(e))
        .collect();
    let n = cards.len() as f32;
    let scale = if cards.len() <= 4 { 0.85 } else { 0.6 };
    let (w, h) = (240.0 * scale, 340.0 * scale);
    let step = w + 14.0;
    let cy = top - h / 2.0 - 10.0;
    for (k, (i, e)) in cards.iter().enumerate() {
        let Some(Preview::Card(card)) = e.previews.first().copied() else {
            continue;
        };
        let def = card.def();
        let x = (k as f32 - (n - 1.0) / 2.0) * step;
        let face = Face {
            name: def.display_name(),
            cost: def.cost_label(),
            rules: card_rules(card),
            tint: card_tint(def.kind),
            usable: e.enabled,
        };
        let z = ctx.layer + 4.0 + if looked == Some(*i) { 20.0 } else { 0.0 };
        let mut card_e = ctx.card(&face, Vec3::new(x, cy, z), scale);
        card_e.insert(Hover(Command::Look(Some(*i))));
        if e.enabled {
            card_e.insert(Click(e.choice));
        }
        if let Some(price) = e.price {
            let color = if e.enabled { theme::GOLD } else { theme::DIM };
            let label = if e.title.starts_with("SOLD") {
                "SOLD".to_string()
            } else {
                price.to_string()
            };
            ctx.text(
                txt(label).size(24.0).bold().color(color),
                Vec2::new(x, cy - h / 2.0 - 20.0),
            );
        }
    }
    // The rest, in two columns of buttons.
    let rest: Vec<(usize, &Entry)> = entries
        .iter()
        .enumerate()
        .filter(|(_, e)| !is_card(e))
        .collect();
    let rows = rest.len().div_ceil(2) as f32;
    let (bw, bh) = (600.0, 40.0);
    let base = (cy - h / 2.0 - 70.0).max(-330.0 + (rows - 1.0) * (bh + 8.0));
    for (k, (i, e)) in rest.iter().enumerate() {
        let (col, line) = ((k % 2) as f32, (k / 2) as f32);
        let at = Vec2::new(-310.0 + 620.0 * col, base - line * (bh + 8.0));
        row(ctx, e, *i, at, Vec2::new(bw, bh), looked == Some(*i));
    }
    // What the one looked at says, when it is not a card.
    if let Some(e) = looked.and_then(|i| entries.get(i)).filter(|e| !is_card(e)) {
        let detail = e
            .why_not
            .map(str::to_string)
            .unwrap_or_else(|| e.detail.clone());
        ctx.text(txt(detail).size(19.0).wrap(1100.0), Vec2::new(0.0, -332.0));
    }
}

fn row(ctx: &mut Ctx, e: &Entry, i: usize, at: Vec2, size: Vec2, lit: bool) {
    let fonts = ctx.fonts;
    let tone: Rgb = if e.enabled {
        theme::tone(e.color)
    } else {
        theme::DIM
    };
    let edge = if lit { theme::SELECT } else { tone };
    let z = ctx.layer + 2.0;
    let mut row = ctx.commands.spawn((
        panel(size, theme::PANEL_LIT, edge, 12.0, at.extend(z)),
        Reach(size / 2.0),
        Hover(Command::Look(Some(i))),
    ));
    if e.enabled {
        row.insert(Click(e.choice));
    }
    let big = size.y > 44.0;
    row.with_children(|p| {
        p.spawn(
            txt(format!("{}  {}", i + 1, e.title))
                .size(if big { 24.0 } else { 20.0 })
                .bold()
                .color(tone)
                .left()
                .at(
                    -size.x / 2.0 + 18.0,
                    if big && !e.detail.is_empty() {
                        11.0
                    } else {
                        0.0
                    },
                )
                .build(fonts),
        );
        let detail = e
            .why_not
            .map(str::to_string)
            .unwrap_or_else(|| e.detail.clone());
        // A long one is said under the list, for the entry looked at.
        if big && !detail.is_empty() && detail.chars().count() <= 85 {
            p.spawn(
                txt(detail)
                    .size(if big { 17.0 } else { 15.0 })
                    .color(theme::DIM)
                    .wrap(size.x - 60.0)
                    .left()
                    .at(-size.x / 2.0 + 18.0, if big { -13.0 } else { -2.0 })
                    .build(fonts),
            );
        }
        if let Some(price) = e.price {
            p.spawn(
                txt(price.to_string())
                    .size(24.0)
                    .bold()
                    .color(theme::GOLD)
                    .at(size.x / 2.0 - 45.0, 0.0)
                    .build(fonts),
            );
        }
    });
}

/// What the entry looked at gives or takes, at the right.
fn previews(ctx: &mut Ctx, e: &Entry) {
    let mut y = 120.0;
    for p in &e.previews {
        match *p {
            Preview::Card(card) => {
                let def = card.def();
                let face = Face {
                    name: def.display_name(),
                    cost: def.cost_label(),
                    rules: card_rules(card),
                    tint: card_tint(def.kind),
                    usable: true,
                };
                let z = ctx.layer + 5.0;
                ctx.card(&face, Vec3::new(SIDE_X, y, z), 0.95);
                y -= 200.0;
            }
            Preview::Relic(r) => {
                ctx.text(
                    txt(r.name()).size(26.0).bold().color(theme::ACCENT),
                    Vec2::new(SIDE_X, y + 60.0),
                );
                ctx.text(
                    txt(r.description()).size(19.0).wrap(380.0),
                    Vec2::new(SIDE_X, y),
                );
                y -= 120.0;
            }
            Preview::Note(gain) => {
                let (title, tone, body) = gain_note(gain, 1);
                ctx.text(
                    txt(title).size(26.0).bold().color(theme::tone(tone)),
                    Vec2::new(SIDE_X, y + 60.0),
                );
                ctx.text(txt(body).size(19.0).wrap(380.0), Vec2::new(SIDE_X, y));
                y -= 120.0;
            }
        }
    }
}
