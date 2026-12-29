//! The run history: every finished run kept in the store, and the one looked at in full.

use super::Ctx;
use crate::theme;
use crate::ui::{Click, Reach, panel, txt};
use bevy::prelude::*;
use gloam_core::run::RunMode;
use gloam_core::score::format_time;
use gloam_middle::command::Command;
use gloam_middle::history::{format_date, run_detail};
use gloam_middle::save::RunSummary;
use gloam_middle::session::Session;

const ROW_H: f32 = 30.0;
const TOP: f32 = 180.0;
const LEFT: f32 = -620.0;
/// The columns of the list, from the left edge of it.
const COLS: [f32; 6] = [10.0, 190.0, 260.0, 340.0, 410.0, 470.0];
const SEED_X: f32 = 540.0;
const LIST_W: f32 = 790.0;
const DETAIL_X: f32 = 412.0;
const DETAIL_W: f32 = 430.0;

pub fn draw(ctx: &mut Ctx) {
    let s = ctx.session;
    ctx.text(txt("Run history").size(36.0).bold(), Vec2::new(0.0, 305.0));
    ctx.button(
        "Back (Esc)",
        Vec2::new(560.0, 305.0),
        Vec2::new(150.0, 38.0),
        theme::DIM,
        Command::CloseScreen,
    );

    // The chips: sort, result and the seed search.
    for i in 0..3 {
        let (mut label, active) = s.history.view.label(i);
        let typing = i == 2 && s.history.searching;
        if typing {
            label = format!("Seed: {}|", s.history.view.search);
        }
        let edge = if active || typing {
            theme::SELECT
        } else {
            theme::DIM
        };
        ctx.button(
            &label,
            Vec2::new(-520.0 + 210.0 * i as f32, 250.0),
            Vec2::new(200.0, 36.0),
            edge,
            Command::HistoryChip(i),
        );
    }

    let runs = s.history_runs();
    let total = s.history.rows.len();
    let header = ["Finished (UTC)", "Result", "Score", "Time", "Act", "Rooms"];
    for (x, h) in COLS.iter().zip(header) {
        ctx.text(
            txt(h).size(16.0).color(theme::DIM).left(),
            Vec2::new(LEFT + x, TOP + 24.0),
        );
    }
    ctx.text(
        txt("Seed").size(16.0).color(theme::DIM).left(),
        Vec2::new(LEFT + SEED_X, TOP + 24.0),
    );
    if runs.is_empty() {
        let text = if total == 0 {
            "No runs yet. A run is kept when it ends."
        } else {
            "No run matches these filters. Press x to clear them."
        };
        ctx.text(
            txt(text).size(20.0).color(theme::DIM).left(),
            Vec2::new(LEFT + 10.0, TOP - 20.0),
        );
    }

    let cursor = s.history.cursor;
    let scroll = s.history.scroll;
    for (slot, run) in runs
        .iter()
        .skip(scroll)
        .take(Session::HISTORY_ROWS)
        .enumerate()
    {
        let i = scroll + slot;
        row(
            ctx,
            run,
            i,
            i == cursor,
            TOP - ROW_H / 2.0 - slot as f32 * ROW_H,
        );
    }
    if !runs.is_empty() {
        ctx.text(
            txt(format!(
                "{} of {}   ({total} kept in all)",
                (cursor + 1).min(runs.len()),
                runs.len()
            ))
            .size(16.0)
            .color(theme::DIM)
            .left(),
            Vec2::new(
                LEFT + 10.0,
                TOP - ROW_H * Session::HISTORY_ROWS as f32 - 14.0,
            ),
        );
    }
    if let Some(run) = runs.get(cursor) {
        detail(ctx, run);
    }
    ctx.text(
        txt("Arrows, PgUp/PgDn, wheel scroll   S sort   F result   / seed   X clear   Esc back")
            .size(16.0)
            .color(theme::DIM),
        Vec2::new(0.0, -345.0),
    );

    // Keys. While a seed is typed, the keys are the typing's (see `type_seed`).
    if s.history.searching {
        ctx.pointer.back = Some(Command::SearchDone);
        return;
    }
    ctx.pointer.back = Some(Command::CloseScreen);
    let page = Session::HISTORY_ROWS as i32;
    let keys = [
        (KeyCode::ArrowUp, Command::HistoryMove(-1)),
        (KeyCode::ArrowDown, Command::HistoryMove(1)),
        (KeyCode::PageUp, Command::HistoryMove(-page)),
        (KeyCode::PageDown, Command::HistoryMove(page)),
        (KeyCode::Home, Command::HistoryMove(-i32::MAX / 2)),
        (KeyCode::End, Command::HistoryMove(i32::MAX / 2)),
        (KeyCode::KeyS, Command::HistoryChip(0)),
        (KeyCode::KeyF, Command::HistoryChip(1)),
        (KeyCode::Slash, Command::HistoryChip(2)),
        (KeyCode::KeyX, Command::HistoryClear),
    ];
    ctx.pointer.keys.extend(keys);
}

fn row(ctx: &mut Ctx, run: &RunSummary, i: usize, lit: bool, y: f32) {
    let size = Vec2::new(LIST_W, ROW_H - 2.0);
    let at = Vec2::new(LEFT + LIST_W / 2.0, y);
    let fill = if lit { theme::PANEL_LIT } else { theme::PAGE };
    let edge = if lit { theme::SELECT } else { fill };
    let z = ctx.layer + 2.0;
    ctx.commands.spawn((
        panel(size, fill, edge, 6.0, at.extend(z)),
        Reach(size / 2.0),
        Click(Command::HistoryRow(i)),
    ));
    let (result, color) = if run.won {
        ("Won", theme::GOOD)
    } else {
        ("Died", theme::BAD)
    };
    let seed = format!(
        "{}{}",
        run.seed,
        if run.mode == RunMode::Quick {
            "  Quick"
        } else {
            ""
        }
    );
    let cells = [
        format_date(run.finished_at),
        result.to_string(),
        run.score.to_string(),
        format_time(run.secs),
        run.act.to_string(),
        run.rooms.to_string(),
    ];
    for (x, cell) in COLS.iter().zip(cells) {
        ctx.text(
            txt(cell).size(18.0).color(color).left(),
            Vec2::new(LEFT + x, y),
        );
    }
    ctx.text(
        txt(seed).size(18.0).color(color).left(),
        Vec2::new(LEFT + SEED_X, y),
    );
}

fn detail(ctx: &mut Ctx, run: &RunSummary) {
    let d = run_detail(run);
    let z = ctx.layer + 2.0;
    let h = 560.0;
    ctx.commands.spawn(panel(
        Vec2::new(DETAIL_W, h),
        theme::PANEL,
        theme::DIM,
        12.0,
        Vec3::new(DETAIL_X, 0.0 - 20.0, z),
    ));
    let x = DETAIL_X - DETAIL_W / 2.0 + 20.0;
    let mut y = h / 2.0 - 20.0 - 20.0;
    let color = if d.won { theme::GOOD } else { theme::BAD };
    ctx.text(
        txt(format!("{}   Seed {}", d.result, run.seed))
            .size(22.0)
            .bold()
            .color(color)
            .left(),
        Vec2::new(x, y),
    );
    y -= 30.0;
    for (label, value) in &d.facts {
        ctx.text(
            txt(*label).size(17.0).color(theme::DIM).left(),
            Vec2::new(x, y),
        );
        ctx.text(txt(value.clone()).size(17.0).left(), Vec2::new(x + 90.0, y));
        y -= 22.0;
    }
    y -= 8.0;
    ctx.text(txt("Score").size(18.0).bold().left(), Vec2::new(x, y));
    y -= 22.0;
    for (label, detail, points) in &d.score {
        ctx.text(txt(label.clone()).size(16.0).left(), Vec2::new(x + 8.0, y));
        ctx.text(
            txt(detail.clone()).size(16.0).color(theme::DIM).left(),
            Vec2::new(x + 160.0, y),
        );
        ctx.text(
            txt(points.clone()).size(16.0).left(),
            Vec2::new(x + 340.0, y),
        );
        y -= 20.0;
    }
    ctx.text(
        txt("Total").size(17.0).bold().color(theme::GOLD).left(),
        Vec2::new(x + 8.0, y),
    );
    ctx.text(
        txt(d.total.clone())
            .size(17.0)
            .bold()
            .color(theme::GOLD)
            .left(),
        Vec2::new(x + 340.0, y),
    );
    y -= 30.0;
    ctx.text(
        txt(d.relics_title.clone()).size(18.0).bold().left(),
        Vec2::new(x, y),
    );
    y -= 20.0;
    let rows = d.relics.chars().count().div_ceil(48).max(1) as f32;
    ctx.text(
        txt(d.relics.clone())
            .size(16.0)
            .color(theme::ACCENT)
            .wrap(DETAIL_W - 40.0)
            .left(),
        Vec2::new(x, y - 10.0 * (rows - 1.0)),
    );
    y -= 20.0 * rows + 14.0;
    ctx.text(
        txt(d.deck_title.clone()).size(18.0).bold().left(),
        Vec2::new(x, y),
    );
    y -= 20.0;
    let rows = d.deck.chars().count().div_ceil(48).max(1) as f32;
    ctx.text(
        txt(d.deck.clone())
            .size(16.0)
            .color(theme::DIM)
            .wrap(DETAIL_W - 40.0)
            .left(),
        Vec2::new(x, y - 10.0 * (rows - 1.0)),
    );
}
