//! The library: every card, relic, enemy, ancient, character, incense and effect, with the
//! filters of the tab at the left and the one looked at in full at the right.

use super::{Ctx, Face, card_tint, digit};
use crate::theme;
use crate::ui::{Click, Reach, panel, txt};
use bevy::prelude::*;
use gloam_middle::command::Command;
use gloam_middle::play_text::card_rules;
use gloam_middle::session::{LibTab, LibraryScreen};

const TOP: f32 = 215.0;
const FILTER_X: f32 = -625.0;
const FILTER_W: f32 = 235.0;

const LIST_LEFT: f32 = -375.0;
const ROW_H: f32 = 26.0;
const ROWS: usize = 19;

pub fn draw(ctx: &mut Ctx) {
    let s = ctx.session;
    ctx.text(txt("Library").size(34.0).bold(), Vec2::new(-520.0, 305.0));
    ctx.button(
        "Back (Esc)",
        Vec2::new(560.0, 305.0),
        Vec2::new(150.0, 38.0),
        theme::DIM,
        Command::CloseScreen,
    );
    for (i, tab) in LibTab::ALL.iter().enumerate() {
        let edge = if *tab == s.library.tab {
            theme::SELECT
        } else {
            theme::DIM
        };
        ctx.button(
            &format!("{} {}", i + 1, tab.name()),
            Vec2::new((i as f32 - 3.0) * 170.0, 255.0),
            Vec2::new(160.0, 34.0),
            edge,
            Command::LibraryTab(i),
        );
        ctx.pointer.keys.push((digit(i), Command::LibraryTab(i)));
    }

    filters(ctx);
    let len = s.library_len();
    if len == 0 {
        ctx.text(
            txt(s.library_empty_text()).size(20.0).color(theme::DIM),
            Vec2::new(-90.0, 100.0),
        );
    } else if s.library.tab == LibTab::Cards {
        grid(ctx);
    } else {
        list(ctx);
    }
    if len > 0 {
        detail(ctx);
    }
    ctx.text(
        txt("Arrows, PgUp/PgDn, wheel move   1-7 tabs   U upgraded   X clear filters   Esc back")
            .size(16.0)
            .color(theme::DIM),
        Vec2::new(0.0, -345.0),
    );

    ctx.pointer.back = Some(Command::CloseScreen);
    let cards = s.library.tab == LibTab::Cards;
    let across = if cards {
        LibraryScreen::CARD_COLS as i32
    } else {
        1
    };
    let page = if cards {
        (LibraryScreen::CARD_COLS * LibraryScreen::CARD_ROWS) as i32
    } else {
        ROWS as i32
    };
    let mut keys = vec![
        (KeyCode::ArrowDown, Command::LibraryMove(across)),
        (KeyCode::ArrowUp, Command::LibraryMove(-across)),
        (KeyCode::PageDown, Command::LibraryMove(page)),
        (KeyCode::PageUp, Command::LibraryMove(-page)),
        (KeyCode::Home, Command::LibraryMove(-i32::MAX / 2)),
        (KeyCode::End, Command::LibraryMove(i32::MAX / 2)),
        (KeyCode::KeyU, Command::LibraryUpgraded),
        (KeyCode::KeyX, Command::LibraryClearFilters),
    ];
    if cards {
        keys.push((KeyCode::ArrowRight, Command::LibraryMove(1)));
        keys.push((KeyCode::ArrowLeft, Command::LibraryMove(-1)));
    }
    ctx.pointer.keys.extend(keys);
}

/// The column of filters: titles, and the boxes under them.
fn filters(ctx: &mut Ctx) {
    let rows = ctx.session.library_filter_rows();
    if rows.is_empty() {
        return;
    }
    let mut y = TOP;
    for r in rows {
        let at = Vec2::new(FILTER_X + FILTER_W / 2.0, y);
        if r.group {
            ctx.text(
                txt(r.label).size(16.0).bold().color(theme::ACCENT).left(),
                Vec2::new(FILTER_X, y),
            );
        } else {
            let on = r.mark != gloam_middle::library::Mark::Off || (r.radio && r.value == "(*)");
            let color = if on { theme::SELECT } else { theme::TEXT };
            let size = Vec2::new(FILTER_W, 22.0);
            let z = ctx.layer + 2.0;
            let mut e = ctx.commands.spawn((
                crate::ui::Drawn,
                Transform::from_translation(at.extend(z)),
                Visibility::default(),
                Reach(size / 2.0),
            ));
            if let Some(i) = r.index {
                e.insert(Click(Command::LibraryFilter(i)));
            }
            ctx.text(
                txt(format!("{} {}", r.value, r.label))
                    .size(15.0)
                    .color(color)
                    .left(),
                Vec2::new(FILTER_X + 6.0, y),
            );
        }
        y -= 21.0;
    }
}

fn grid(ctx: &mut Ctx) {
    let s = ctx.session;
    let rows = s.library_rows();
    let (cols, shown) = (LibraryScreen::CARD_COLS, LibraryScreen::CARD_ROWS);
    let scale = 0.5;
    let (w, h) = (240.0 * scale, 340.0 * scale);
    let (sx, sy) = (w + 10.0, h + 14.0);
    let first = s.library.scroll * cols;
    for (slot, row) in rows.iter().skip(first).take(cols * shown).enumerate() {
        let i = first + slot;
        let Some(card) = row.card else { continue };
        let def = card.def();
        let (r, c) = (slot / cols, slot % cols);
        let x = LIST_LEFT + w / 2.0 + c as f32 * sx;
        let y = TOP - h / 2.0 - r as f32 * sy;
        let face = Face {
            art: Some(card),
            name: def.display_name(),
            cost: def.cost_label(),
            rules: card_rules(card),
            tint: card_tint(def.kind),
            usable: true,
        };
        let z = ctx.layer + 4.0;
        ctx.card(&face, Vec3::new(x, y, z), scale)
            .insert(Click(Command::LibrarySelect(i)));
        if i == s.library.cursor {
            let size = Vec2::new(w + 8.0, h + 8.0);
            ctx.commands.spawn(panel(
                size,
                theme::SELECT,
                theme::SELECT,
                14.0,
                Vec3::new(x, y, z - 1.0),
            ));
        }
    }
    ctx.text(
        txt(format!("{} of {}", s.library.cursor + 1, rows.len()))
            .size(16.0)
            .color(theme::DIM)
            .left(),
        Vec2::new(LIST_LEFT, TOP - 2.0 * sy - 6.0),
    );
}

fn list(ctx: &mut Ctx) {
    let s = ctx.session;
    let rows = s.library_rows();
    let cursor = s.library.cursor;
    let top = cursor / ROWS * ROWS;
    for (slot, row) in rows.iter().skip(top).take(ROWS).enumerate() {
        let i = top + slot;
        let y = TOP - ROW_H / 2.0 - slot as f32 * ROW_H;
        let size = Vec2::new(500.0, ROW_H - 2.0);
        let lit = i == cursor;
        let (fill, edge) = if lit {
            (theme::PANEL_LIT, theme::SELECT)
        } else {
            (theme::PAGE, theme::PAGE)
        };
        let z = ctx.layer + 2.0;
        ctx.commands.spawn((
            panel(
                size,
                fill,
                edge,
                6.0,
                Vec3::new(LIST_LEFT + size.x / 2.0, y, z),
            ),
            Reach(size / 2.0),
            Click(Command::LibrarySelect(i)),
        ));
        ctx.text(
            txt(row.title.clone())
                .size(18.0)
                .color(theme::tone(row.tone))
                .left(),
            Vec2::new(LIST_LEFT + 10.0, y),
        );
        ctx.text(
            txt(row.sub.clone()).size(16.0).color(theme::DIM).left(),
            Vec2::new(LIST_LEFT + 260.0, y),
        );
    }
    ctx.text(
        txt(format!("{} of {}", cursor + 1, rows.len()))
            .size(16.0)
            .color(theme::DIM)
            .left(),
        Vec2::new(LIST_LEFT, TOP - ROW_H * ROWS as f32 - 14.0),
    );
}

fn detail(ctx: &mut Ctx) {
    let s = ctx.session;
    // The cards fill the middle, so their panel is narrow; the others' is wide.
    let wide = s.library.tab != LibTab::Cards;
    let (detail_w, detail_x, size, per_row, line_h) = if wide {
        (500.0, 390.0, 14.0, 60, 18.0)
    } else {
        (340.0, 470.0, 16.0, 36, 20.0)
    };
    let d = s.library_detail();
    let z = ctx.layer + 2.0;
    let h = 500.0;
    ctx.commands.spawn(panel(
        Vec2::new(detail_w, h),
        theme::PANEL,
        theme::DIM,
        12.0,
        Vec3::new(detail_x, TOP - h / 2.0, z),
    ));
    let x = detail_x - detail_w / 2.0 + 18.0;
    let mut y = TOP - 28.0;
    ctx.text(
        txt(d.title)
            .size(24.0)
            .bold()
            .color(theme::tone(d.tone))
            .wrap(detail_w - 36.0)
            .left(),
        Vec2::new(x, y),
    );
    y -= 34.0;
    for line in d.lines {
        if line.text.is_empty() {
            y -= 10.0;
            continue;
        }
        let rows = line.text.chars().count().div_ceil(per_row).max(1) as f32;
        let mut t = txt(line.text)
            .size(size)
            .color(theme::tone(line.tone))
            .wrap(detail_w - 36.0)
            .left();
        if line.bold {
            t = t.bold();
        }
        ctx.text(t, Vec2::new(x, y - line_h / 2.0 * (rows - 1.0)));
        y -= line_h * rows;
    }
}
