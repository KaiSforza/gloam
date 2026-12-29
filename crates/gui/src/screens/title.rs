//! The main menu.

use super::Ctx;
use crate::theme;
use crate::ui::txt;
use bevy::prelude::*;
use gloam_core::score::format_time;
use gloam_middle::command::Command;

const ROW_W: f32 = 760.0;
const ROW_H: f32 = 74.0;
const GAP: f32 = 10.0;

pub fn draw(ctx: &mut Ctx) {
    ctx.text(
        txt("Gloam").size(80.0).bold().color(theme::ACCENT),
        Vec2::new(0.0, 305.0),
    );
    ctx.text(
        txt("a deck-building roguelike")
            .size(22.0)
            .color(theme::DIM),
        Vec2::new(0.0, 240.0),
    );
    ctx.text(
        txt("They walk the Mire alone.").size(24.0),
        Vec2::new(0.0, 208.0),
    );

    let asking = ctx.session.confirm_new;
    let entries = ctx.session.entries();
    for (i, e) in entries.iter().enumerate() {
        let y = 130.0 - (ROW_H + GAP) * i as f32;
        // With the question up, the menu behind it can't be clicked.
        let edge = theme::tone(e.color);
        ctx.row(
            &e.title,
            &e.detail,
            Vec2::new(0.0, y),
            Vec2::new(ROW_W, ROW_H),
            edge,
            (!asking).then_some(e.choice),
        );
        if i < 9 && !asking {
            ctx.pointer.keys.push((digit(i), e.choice));
        }
    }
    if !asking {
        ctx.pointer.keys.push((KeyCode::KeyQ, Command::Quit));
    }

    best_runs(ctx);
    if asking {
        confirm_new(ctx);
    }
}

fn digit(i: usize) -> KeyCode {
    [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
        KeyCode::Digit5,
        KeyCode::Digit6,
        KeyCode::Digit7,
        KeyCode::Digit8,
        KeyCode::Digit9,
    ][i]
}

/// The best finished runs, to the right of the menu.
fn best_runs(ctx: &mut Ctx) {
    let scores = &ctx.session.scores;
    if scores.is_empty() {
        return;
    }
    ctx.text(
        txt("Best runs").size(24.0).bold().left(),
        Vec2::new(365.0, 110.0),
    );
    for (i, e) in scores.iter().enumerate() {
        let (mark, color) = if e.won {
            ("W", theme::GOOD)
        } else {
            ("L", theme::BAD)
        };
        let y = 70.0 - 32.0 * i as f32;
        let score = txt(format!("{}", e.score))
            .size(20.0)
            .bold()
            .color(theme::GOLD);
        ctx.text(score.left(), Vec2::new(365.0, y));
        ctx.text(
            txt(mark).size(20.0).bold().color(color).left(),
            Vec2::new(425.0, y),
        );
        ctx.text(
            txt(e.seed.to_string()).size(20.0).left(),
            Vec2::new(450.0, y),
        );
        let time = txt(format_time(e.secs)).size(20.0).color(theme::DIM);
        ctx.text(time.left(), Vec2::new(570.0, y));
    }
}

/// \"Start a new run?\" when a saved run would be lost.
fn confirm_new(ctx: &mut Ctx) {
    ctx.pointer.back = Some(Command::AnswerNewRun(false));
    ctx.pointer
        .keys
        .push((KeyCode::KeyY, Command::AnswerNewRun(true)));
    ctx.pointer
        .keys
        .push((KeyCode::KeyN, Command::AnswerNewRun(false)));
    let saved = ctx
        .session
        .resume
        .as_ref()
        .map(|s| {
            format!(
                "Your saved run (seed {}, act {}) will be lost.",
                s.run.seed, s.run.act
            )
        })
        .unwrap_or_default();
    ctx.shade();
    ctx.dialog(Vec2::new(760.0, 320.0), "Start a new run?");
    ctx.text(
        txt("Are you sure you want to start a new run?")
            .size(26.0)
            .bold(),
        Vec2::new(0.0, 40.0),
    );
    ctx.text(txt(saved).size(22.0).color(theme::BAD), Vec2::new(0.0, 0.0));
    ctx.text(
        txt("Continue run keeps it.").size(20.0).color(theme::DIM),
        Vec2::new(0.0, -34.0),
    );
    ctx.button(
        "Yes (y)",
        Vec2::new(-130.0, -100.0),
        Vec2::new(200.0, 60.0),
        theme::BAD,
        Command::AnswerNewRun(true),
    );
    ctx.button(
        "No (n)",
        Vec2::new(130.0, -100.0),
        Vec2::new(200.0, 60.0),
        theme::GOOD,
        Command::AnswerNewRun(false),
    );
}
