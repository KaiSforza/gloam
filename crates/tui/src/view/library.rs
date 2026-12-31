//! The library: every card, relic and enemy in the game.

use crate::app::{App, Hit, HitRegion, LIB_CARD_COLS, LIB_ROWS, LibFocus, LibTab};
use crate::icons;
use crate::theme::{self, bold, fg};
use crate::view::ancient_look::Pose;
use crate::view::clip::draw_clipped;
use crate::widgets::{
    CARD_H, CARD_W, CardLook, Tone, centered, draw_card, draw_tooltip_box, enemy_art, enemy_lines,
    plain_segments, player_lines, render_card, tooltip_lines,
};
use gloam_core::ancient::{Ancient, Boon, Tier};
use gloam_core::card::CardRef;
use gloam_core::character::Character;
use gloam_core::encounter::EncounterId;
use gloam_middle::library::Mark;
use gloam_middle::library::{EffectItem, EffectKind, effect_kind_name, reach_name, tier_name};
use gloam_middle::session::{
    action_text, boon_parts, effect_notes, found_in, incense_note, relic_found_text,
};
use ratatui::Frame;
use ratatui::layout::{Alignment, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Clear, Paragraph, Wrap};

/// The filter column, with its frame.
const FILTER_W: u16 = 20;
const LIST_W: u16 = 40;

pub fn draw(f: &mut Frame, area: Rect, app: &mut App) {
    if app.lib_ui.art {
        draw_ancient_art(f, area, app);
        return;
    }
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(fg(theme::ACCENT))
        .title(Line::styled(" Library ", bold(theme::TEXT)));
    let inner = block.inner(area);
    f.render_widget(block, area);

    draw_tabs(f, inner, app);
    let content = Rect::new(
        inner.x + 1,
        inner.y + 4,
        inner.width.saturating_sub(2),
        inner.height.saturating_sub(5),
    );
    // A tab with filters has them in a column on the left.
    let body = if app.lib_has_filters() {
        let side = Rect::new(content.x, content.y, FILTER_W, content.height);
        draw_filters(f, side, app);
        let x = content.x + FILTER_W + 2;
        Rect::new(
            x,
            content.y,
            content.right().saturating_sub(x),
            content.height,
        )
    } else {
        content
    };
    match app.session.library.tab {
        LibTab::Cards => draw_cards(f, body, app),
        LibTab::Relics => draw_relics(f, body, app),
        LibTab::Enemies => draw_enemies(f, body, app),
        LibTab::Ancients => draw_ancients(f, body, app),
        LibTab::Characters => draw_characters(f, body, app),
        LibTab::Incense => draw_incense(f, body, app),
        LibTab::Effects => draw_effects(f, body, app),
        LibTab::Encounters => draw_encounters(f, body, app),
        LibTab::Guide => draw_guide(f, body, app),
    }
    f.render_widget(
        Paragraph::new(Line::styled(
            match app.session.library.tab {
                _ if app.session.library.focus == LibFocus::Filters => {
                    "up/down move   space or Enter: in, out, off   c clear   f or right back to the list   Esc back"
                }
                LibTab::Cards => {
                    "Tab or 1-9 switch   arrows move   wheel scrolls   f filters   c clear   u upgraded cards   Esc back"
                }
                LibTab::Relics | LibTab::Incense | LibTab::Effects => {
                    "Tab or 1-9 switch   arrows move   wheel scrolls   f filters   c clear   Esc back"
                }
                LibTab::Enemies => {
                    "Tab or 1-9 switch   arrows move   a next animation   f filters   c clear   Esc back"
                }
                LibTab::Encounters => {
                    "Tab or 1-9 switch   arrows move   PgUp/PgDn scroll   f filters   c clear   Esc back"
                }
                LibTab::Guide => {
                    "Tab or 1-9 switch   up/down pick a page   PgUp/PgDn scroll   Esc back"
                }
                LibTab::Ancients => {
                    "Tab or 1-9 switch   arrows move   Enter shows the whole picture   Esc back"
                }
                LibTab::Characters => "Tab or 1-9 switch   arrows move   Esc back",
            },
            fg(theme::DIM),
        ))
        .alignment(Alignment::Center),
        Rect::new(inner.x, inner.bottom().saturating_sub(1), inner.width, 1),
    );
}

fn button(f: &mut Frame, rect: Rect, label: String, selected: bool) {
    let style = if selected {
        Style::new()
            .fg(Color::Black)
            .bg(theme::SELECT)
            .add_modifier(Modifier::BOLD)
    } else {
        fg(theme::TEXT)
    };
    let b = Block::bordered()
        .border_type(BorderType::Thick)
        .style(style);
    let inside = b.inner(rect);
    f.render_widget(b, rect);
    f.render_widget(
        Paragraph::new(Line::styled(label, style)).centered(),
        inside,
    );
}

/// What a tab's button says: its name and how many things it holds (the two tabs of
/// explanations just have their name).
fn tab_label(tab: LibTab) -> String {
    match tab {
        LibTab::Encounters | LibTab::Guide => tab.name().to_string(),
        _ => format!("{} ({})", tab.name(), tab.len()),
    }
}

fn draw_tabs(f: &mut Frame, inner: Rect, app: &mut App) {
    let w = 12;
    let labels: Vec<String> = LibTab::ALL.iter().map(|t| tab_label(*t)).collect();
    let chars: usize = labels.iter().map(|l| l.chars().count()).sum();
    let avail = inner.width.saturating_sub(1 + w + 1) as usize;
    // Roomy if it fits, then snug, then touching.
    let (pad, gap) = [(4, 1), (2, 1), (2, 0)]
        .into_iter()
        .find(|(pad, gap)| chars + labels.len() * pad + (labels.len() - 1) * gap <= avail)
        .unwrap_or((2, 0));
    let mut x = inner.x + 1;
    for (i, tab) in LibTab::ALL.iter().enumerate() {
        let width = (labels[i].chars().count() + pad) as u16;
        let rect = Rect::new(x, inner.y, width, 3);
        x += width + gap as u16;
        button(f, rect, labels[i].clone(), *tab == app.session.library.tab);
        app.hits.push(HitRegion {
            rect,
            hit: Hit::LibTab(i),
        });
    }
    let back = Rect::new(inner.right().saturating_sub(w), inner.y, w, 3);
    button(f, back, "Back (Esc)".to_string(), false);
    app.hits.push(HitRegion {
        rect: back,
        hit: Hit::LibBack,
    });
}

// ---- filters --------------------------------------------------------------

/// The filter column: groups of boxes (off, in, out) and radio buttons for the sort.
fn draw_filters(f: &mut Frame, area: Rect, app: &mut App) {
    let focused = app.session.library.focus == LibFocus::Filters;
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(fg(if focused { theme::ACCENT } else { theme::DIM }))
        .title(Line::styled(" Filters ", bold(theme::TEXT)));
    let inner = block.inner(area);
    f.render_widget(block, area);
    let rows = app.session.library_filter_rows();
    // Each row's line in the whole column: a blank line sits before every group but the first.
    let mut line = 0usize;
    let mut lines = Vec::new();
    for (n, row) in rows.iter().enumerate() {
        if row.group && n > 0 {
            line += 1;
        }
        lines.push(line);
        line += 1;
    }
    // The column scrolls when it is taller than the panel (the last row is the footer), so the
    // highlighted item is always in view.
    let view_h = inner.height.saturating_sub(1) as usize;
    let cursor_line = rows
        .iter()
        .zip(&lines)
        .find(|(r, _)| r.index == Some(app.session.library.filter_cursor))
        .map_or(line, |(_, l)| *l);
    let top = (cursor_line + 1).saturating_sub(view_h);
    let on_screen = |line: usize| line >= top && line - top < view_h;
    let row_y = |line: usize| inner.y + (line - top) as u16;
    let mut regions = Vec::new();
    for (row, &line) in rows.iter().zip(&lines) {
        if !on_screen(line) {
            continue;
        }
        let Some(index) = row.index else {
            f.render_widget(
                Paragraph::new(Line::styled(row.label.clone(), bold(theme::ACCENT))),
                Rect::new(inner.x + 1, row_y(line), inner.width.saturating_sub(1), 1),
            );
            continue;
        };
        let rect = Rect::new(inner.x, row_y(line), inner.width, 1);
        let (glyph, mut style) = match (row.radio, row.mark) {
            (true, Mark::In) => ("(•)", bold(theme::SELECT)),
            (true, _) => ("( )", fg(theme::TEXT)),
            (false, Mark::Off) => ("[ ]", fg(theme::TEXT)),
            (false, Mark::In) => ("[✓]", bold(theme::GOOD)),
            (false, Mark::Out) => ("[✗]", bold(theme::BAD).add_modifier(Modifier::CROSSED_OUT)),
        };
        if focused && index == app.session.library.filter_cursor {
            style = Style::new()
                .fg(Color::Black)
                .bg(theme::SELECT)
                .add_modifier(Modifier::BOLD);
        }
        let pad = (inner.width as usize).saturating_sub(row.label.chars().count() + 5);
        f.render_widget(
            Paragraph::new(Line::styled(
                format!(" {glyph} {}{}", row.label, " ".repeat(pad)),
                style,
            )),
            rect,
        );
        regions.push(HitRegion {
            rect,
            hit: Hit::LibFilter(index),
        });
    }
    app.hits.extend(regions);
    f.render_widget(
        Paragraph::new(Line::styled("c: clear filters", fg(theme::DIM))),
        Rect::new(
            inner.x + 1,
            inner.bottom().saturating_sub(1),
            inner.width.saturating_sub(1),
            1,
        ),
    );
}

// ---- cards --------------------------------------------------------------

fn draw_cards(f: &mut Frame, area: Rect, app: &mut App) {
    let step = CARD_W + 1;
    let grid_w = LIB_CARD_COLS as u16 * step - 1;
    let x0 = area.x;
    let upgraded = app.session.library.upgraded;
    let cards = app.library_cards();
    let first = app.session.library.scroll * LIB_CARD_COLS;
    let smooth = app.session.options.scroll_smooth();
    if smooth {
        draw_cards_smooth(f, area, app, &cards);
    }
    for slot in 0..if smooth { 0 } else { LIB_CARD_COLS * LIB_ROWS } {
        let i = first + slot;
        let Some(&card) = cards.get(i) else {
            break;
        };
        let (col, row) = (slot % LIB_CARD_COLS, slot / LIB_CARD_COLS);
        let rect = Rect::new(
            x0 + col as u16 * step,
            area.y + row as u16 * CARD_H,
            CARD_W,
            CARD_H,
        );
        draw_card(
            f,
            rect,
            card,
            CardLook {
                selected: i == app.session.library.cursor,
                playable: true,
            },
            &plain_segments(card),
        );
        app.hits.push(HitRegion {
            rect,
            hit: Hit::LibItem(i),
        });
    }
    if cards.is_empty() {
        f.render_widget(
            Paragraph::new(Line::styled(
                app.session.library_empty_text(),
                fg(theme::DIM),
            )),
            Rect::new(x0 + 1, area.y, grid_w, 1),
        );
    }

    // Under the grid: where you are, and whether upgrades are showing.
    let rows = cards.len().div_ceil(LIB_CARD_COLS);
    let (first_row, last_row) = if smooth {
        let g = &app.session.library.grid;
        (
            g.offset / CARD_H as usize,
            (g.offset + g.view()).div_ceil(CARD_H as usize),
        )
    } else {
        (
            app.session.library.scroll,
            app.session.library.scroll + LIB_ROWS,
        )
    };
    let mut status = vec![Span::styled(
        format!(
            "{} of {}   rows {}-{} of {rows}   ",
            (app.session.library.cursor + 1).min(cards.len()),
            cards.len(),
            (first_row + 1).min(rows),
            last_row.min(rows)
        ),
        fg(theme::DIM),
    )];
    status.push(if upgraded {
        Span::styled("u: showing upgraded cards", bold(theme::GOOD))
    } else {
        Span::styled("u: show upgraded cards", fg(theme::DIM))
    });
    f.render_widget(
        Paragraph::new(Line::from(status)),
        Rect::new(x0, area.y + LIB_ROWS as u16 * CARD_H, grid_w, 1),
    );

    // The selected card, explained, in a panel beside the grid.
    if let Some(&card) = cards.get(app.session.library.cursor) {
        let px = x0 + grid_w + 2;
        let panel = Rect::new(
            px,
            area.y,
            area.right().saturating_sub(px),
            LIB_ROWS as u16 * CARD_H,
        );
        let lines = tooltip_lines(card, panel.width.saturating_sub(4) as usize);
        let h = (lines.len() as u16 + 2).min(panel.height);
        draw_tooltip_box(f, Rect::new(panel.x, panel.y, panel.width, h), card, lines);
    }
}

/// The cards scrolled by text rows: those with a row in view, cut off at the top and the
/// bottom of the grid, each clickable where it shows.
fn draw_cards_smooth(f: &mut Frame, area: Rect, app: &mut App, cards: &[CardRef]) {
    let step = CARD_W + 1;
    let grid_w = LIB_CARD_COLS as u16 * step - 1;
    let viewport = Rect::new(area.x, area.y, grid_w, LIB_ROWS as u16 * CARD_H);
    let scroll = &mut app.session.library.grid;
    scroll.report(
        viewport.height as usize,
        cards.len(),
        LIB_CARD_COLS,
        CARD_H as usize,
    );
    let cursor = app.session.library.cursor;
    for i in app.session.library.grid.visible_items(cards.len()) {
        let scroll = &app.session.library.grid;
        let Some(clip) = scroll.clip(scroll.item_top(i), CARD_H as usize) else {
            continue;
        };
        let card = cards[i];
        let x = area.x + (i % LIB_CARD_COLS) as u16 * step;
        let look = CardLook {
            selected: i == cursor,
            playable: true,
        };
        let rect = draw_clipped(f, viewport, x, CARD_W, CARD_H, clip, |buf, at| {
            render_card(buf, at, card, look, &plain_segments(card), None)
        });
        app.hits.push(HitRegion {
            rect,
            hit: Hit::LibItem(i),
        });
    }
}

// ---- lists ----------------------------------------------------------------

/// A one-line list on the left; clicking or hovering a row selects it.
fn draw_list(f: &mut Frame, area: Rect, app: &mut App, rows: Vec<(String, String, Color)>) {
    let w = LIST_W.min(area.width);
    // A long list scrolls only when the highlight leaves the rows in view.
    let height = area.height.max(1) as usize;
    let cursor = app.session.library.cursor;
    let mut top = app.lib_ui.list_top;
    if cursor < top {
        top = cursor;
    } else if cursor >= top + height {
        top = cursor + 1 - height;
    }
    top = top.min(rows.len().saturating_sub(height));
    app.lib_ui.list_top = top;
    for (i, (left, right, color)) in rows.into_iter().enumerate().skip(top) {
        let row = (i - top) as u16;
        if row >= area.height {
            break;
        }
        let selected = i == app.session.library.cursor;
        let rect = Rect::new(area.x, area.y + row, w, 1);
        let style = if selected {
            Style::new()
                .fg(Color::Black)
                .bg(theme::SELECT)
                .add_modifier(Modifier::BOLD)
        } else {
            bold(color)
        };
        let marker = if selected { "> " } else { "  " };
        let used = marker.chars().count() + left.chars().count() + right.chars().count();
        let pad = (w as usize).saturating_sub(used + 1);
        f.render_widget(
            Paragraph::new(Line::styled(
                format!("{marker}{left}{}{right} ", " ".repeat(pad)),
                style,
            )),
            rect,
        );
        app.hits.push(HitRegion {
            rect,
            hit: Hit::LibItem(i),
        });
    }
}

fn detail_block(title: &str) -> Block<'static> {
    Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(fg(theme::DIM))
        .title(Line::styled(format!(" {title} "), bold(theme::TEXT)))
}

fn split_list_and_detail(area: Rect) -> (Rect, Rect) {
    let list = Rect::new(area.x, area.y, LIST_W.min(area.width), area.height);
    let x = area.x + LIST_W + 2;
    let detail = Rect::new(x, area.y, area.right().saturating_sub(x), area.height);
    (list, detail)
}

// ---- relics ---------------------------------------------------------------

fn draw_relics(f: &mut Frame, area: Rect, app: &mut App) {
    let (list, detail) = split_list_and_detail(area);
    let relics = app.library_relics();
    if relics.is_empty() {
        f.render_widget(
            Paragraph::new(Line::styled(
                app.session.library_empty_text(),
                fg(theme::DIM),
            )),
            list,
        );
        return;
    }
    let rows = relics
        .iter()
        .map(|r| {
            (
                format!("{} {}", icons::relic(*r), r.name()),
                gloam_middle::library::relic_rarity_name(r.rarity()).to_string(),
                theme::relic_rarity_color(r.rarity()),
            )
        })
        .collect();
    draw_list(f, list, app, rows);

    let Some(&relic) = relics.get(app.session.library.cursor) else {
        return;
    };
    let block = detail_block(relic.name());
    let inner = block.inner(detail);
    f.render_widget(block, detail);
    let rarity = relic.rarity();
    let mut lines = vec![
        Line::from(vec![
            Span::styled(
                format!("{}  ", icons::relic(relic)),
                bold(theme::relic_rarity_color(rarity)),
            ),
            Span::styled(
                gloam_middle::library::relic_rarity_name(rarity),
                bold(theme::relic_rarity_color(rarity)),
            ),
        ]),
        Line::raw(""),
    ];
    lines.extend(crate::widgets::relic_text_lines(
        relic,
        inner.width.saturating_sub(4) as usize,
        fg(theme::TEXT),
    ));
    lines.push(Line::raw(""));
    lines.push(Line::styled(relic_found_text(relic), fg(theme::DIM)));
    f.render_widget(
        Paragraph::new(lines).wrap(Wrap { trim: true }),
        Rect::new(
            inner.x + 2,
            inner.y + 1,
            inner.width.saturating_sub(4),
            inner.height.saturating_sub(1),
        ),
    );
}

// ---- enemies ----------------------------------------------------------------

/// The frame and offset an animation shows `t` ms after it started. A looping one repeats; the
/// others play once, hold their last step a moment, and start over.
pub(crate) fn anim_step_at(anim: &gloam_art::Animation, t: u64) -> (&'static str, i32, i32) {
    let total: u64 = anim
        .steps
        .iter()
        .map(|s| u64::from(s.ms))
        .sum::<u64>()
        .max(1);
    let t = if anim.looped {
        t % total
    } else {
        t % (total + 900)
    };
    let mut at = 0;
    for s in anim.steps {
        at += u64::from(s.ms);
        if t < at {
            return (s.frame, s.dx, s.dy);
        }
    }
    anim.steps
        .last()
        .map_or(("idle", 0, 0), |s| (s.frame, s.dx, s.dy))
}

fn draw_enemies(f: &mut Frame, area: Rect, app: &mut App) {
    let (list, detail) = split_list_and_detail(area);
    let enemies = app.library_enemies();
    if enemies.is_empty() {
        f.render_widget(
            Paragraph::new(Line::styled(
                app.session.library_empty_text(),
                fg(theme::DIM),
            )),
            list,
        );
        return;
    }
    let rows = enemies
        .iter()
        .map(|k| {
            let (lo, hi) = k.hp_range();
            (k.name().to_string(), format!("HP {lo}-{hi}"), theme::TEXT)
        })
        .collect();
    draw_list(f, list, app, rows);

    let Some(&kind) = enemies.get(app.session.library.cursor) else {
        return;
    };
    let block = detail_block(kind.name());
    let inner = block.inner(detail);
    f.render_widget(block, detail);

    let idle = enemy_art(kind);
    let sprite = crate::art::enemy_sprite(kind);
    // `idle` comes first, so it is what shows until `a` is pressed.
    let mut names: Vec<&str> = sprite.animations.iter().map(|a| a.name).collect();
    names.sort_by_key(|n| *n != "idle");
    let pick = names
        .get(app.lib_ui.enemy_anim % names.len().max(1))
        .copied();
    let (art, dx, dy) = match pick.and_then(|n| sprite.animation(n)) {
        Some(anim) if app.anim.enabled() => {
            let (frame, dx, dy) =
                anim_step_at(anim, app.clock.saturating_sub(app.lib_ui.enemy_anim_t0));
            (sprite.try_frame(frame).map_or(idle, |fr| fr.art), dx, dy)
        }
        _ => (idle, 0, 0),
    };
    let stage_h = idle.len() as u16;
    let art_h = art.len() as u16;
    // The picture stands on the left (the big ones are 18 rows), the text beside it.
    let pic_w = 30.min(inner.width);
    let art_w = art.iter().map(|r| r.chars().count()).max().unwrap_or(0) as u16;
    let idle_w = idle.iter().map(|r| r.chars().count()).max().unwrap_or(0) as u16;
    let stage = Rect::new(inner.x + 1, inner.y + 1, pic_w, stage_h.min(inner.height));
    let base = centered(stage, idle_w.min(pic_w), stage.height);
    // A shorter frame (a dying one) sits on the ground line; the lunge moves it sideways.
    let x = (i32::from(base.x) + dx).clamp(
        i32::from(stage.x),
        i32::from(stage.x + pic_w)
            .saturating_sub(i32::from(art_w))
            .max(i32::from(stage.x)),
    );
    let y = (i32::from(base.y + base.height) - i32::from(art_h) + dy).max(i32::from(stage.y));
    // Clip to the picture box: a wide frame, a tall one or a lunge never reaches the text
    // column or the animation's label.
    let clip = stage.intersection(inner);
    let rect = Rect::new(x as u16, y as u16, art_w, art_h).intersection(clip);
    f.render_widget(Paragraph::new(enemy_lines(art, kind, Tone::Normal)), rect);
    if let Some(name) = pick {
        f.render_widget(
            Paragraph::new(Line::from(vec![
                Span::styled(format!("{name} "), fg(theme::DIM)),
                Span::styled("(a: next)", fg(theme::DIM)),
            ])),
            Rect::new(
                inner.x + 1,
                (stage.y + stage.height).min(inner.y + inner.height.saturating_sub(1)),
                pic_w,
                1,
            ),
        );
    }
    let text_x = inner.x + pic_w + 3;

    let (lo, hi) = kind.hp_range();
    let home = kind.home();
    let mut lines = vec![
        Line::from(vec![
            Span::styled("HP ", fg(theme::DIM)),
            Span::styled(format!("{lo}-{hi}"), bold(theme::HP)),
        ]),
        Line::from(vec![
            Span::styled("Met in ", fg(theme::DIM)),
            Span::styled(
                format!("act {}, {} ({})", home.act(), home.place(), home.name()),
                bold(theme::ACCENT),
            ),
            Span::styled(format!("   {}", tier_name(kind.tier())), fg(theme::TEXT)),
        ]),
        Line::styled(kind.blurb(), fg(theme::TEXT)),
        Line::raw(""),
        Line::styled("Moves", bold(theme::TEXT)),
    ];
    for mv in kind.moves() {
        let text = mv
            .effects()
            .into_iter()
            .map(action_text)
            .collect::<Vec<_>>()
            .join(". ");
        lines.push(Line::from(vec![
            Span::styled(format!("  {:<8}", mv.name()), bold(theme::ATTACK)),
            Span::styled(format!("{text}."), fg(theme::TEXT)),
        ]));
    }
    lines.push(Line::raw(""));
    lines.push(Line::styled("Found in", bold(theme::TEXT)));
    for place in found_in(kind) {
        lines.push(Line::styled(format!("  {place}"), fg(theme::DIM)));
    }
    f.render_widget(
        Paragraph::new(lines).wrap(Wrap { trim: false }),
        Rect::new(
            text_x,
            inner.y + 1,
            (inner.x + inner.width).saturating_sub(text_x + 2),
            inner.height.saturating_sub(2),
        ),
    );
}

/// The ancient's whole picture, full screen, with its weather and its idle motions. Esc,
/// Enter, Backspace, `q`, Space or a click goes back.
fn draw_ancient_art(f: &mut Frame, area: Rect, app: &App) {
    let Some(&who) = Ancient::ALL.get(app.session.library.cursor) else {
        return;
    };
    f.render_widget(Clear, area);
    let pose = Pose {
        clock: app.clock,
        live: app.anim.enabled(),
        glance_ms: app.clock,
        plant_ms: None,
    };
    super::ancient::draw_picture(f, area, who, &pose);
    f.render_widget(
        Paragraph::new(vec![
            Line::styled(who.name(), bold(theme::ACCENT)),
            Line::styled(
                format!("Act {}, {}", who.act(), who.place()),
                fg(theme::TEXT),
            ),
            Line::styled("Esc, Enter or a click goes back", fg(theme::DIM)),
        ])
        .alignment(Alignment::Center),
        Rect::new(area.x, area.y, area.width, 3),
    );
}

// ---- characters -----------------------------------------------------------

fn draw_characters(f: &mut Frame, area: Rect, app: &mut App) {
    let (list, detail) = split_list_and_detail(area);
    let rows = Character::ALL
        .iter()
        .map(|c| {
            (
                c.name().to_string(),
                format!("HP {}", c.spec().starting_hp()),
                theme::character_color(*c),
            )
        })
        .collect();
    draw_list(f, list, app, rows);

    let Some(&who) = Character::ALL.get(app.session.library.cursor) else {
        return;
    };
    let color = theme::character_color(who);
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(fg(color))
        .title(Line::styled(format!(" {} ", who.name()), bold(color)));
    let inner = block.inner(detail);
    f.render_widget(block, detail);

    // The whole figure, head to hem.
    const ART_W: u16 = 26;
    f.render_widget(
        Paragraph::new(player_lines(who, Tone::Normal)),
        Rect::new(
            inner.x + 2,
            inner.y + 1,
            ART_W.min(inner.width),
            inner.height.saturating_sub(1),
        ),
    );

    let relic = who.starter_relic();
    let mut lines = vec![
        Line::styled(who.tagline(), fg(theme::TEXT)),
        Line::raw(""),
        Line::from(vec![
            Span::styled("Health  ", fg(theme::DIM)),
            Span::styled(who.spec().starting_hp().to_string(), bold(theme::GOOD)),
        ]),
        Line::from(vec![
            Span::styled("Energy  ", fg(theme::DIM)),
            Span::styled(format!("{} a turn", who.base_energy()), bold(theme::SELECT)),
        ]),
        Line::raw(""),
        Line::styled("Starting relic", fg(theme::DIM)),
        Line::from(vec![
            Span::styled(format!("{} ", icons::relic(relic)), bold(theme::GOLD)),
            Span::styled(relic.name(), bold(theme::TEXT)),
        ]),
        Line::styled(relic.description(), fg(theme::TEXT)),
        Line::raw(""),
    ];
    lines.extend(super::new_run::starting_deck_lines(who));
    let x = inner.x + 2 + ART_W + 2;
    f.render_widget(
        Paragraph::new(lines).wrap(Wrap { trim: false }),
        Rect::new(
            x,
            inner.y + 1,
            inner.right().saturating_sub(x + 1),
            inner.height.saturating_sub(1),
        ),
    );
}

// ---- incense --------------------------------------------------------------

fn draw_incense(f: &mut Frame, area: Rect, app: &mut App) {
    let (list, detail) = split_list_and_detail(area);
    let all = app.library_incense();
    if all.is_empty() {
        f.render_widget(
            Paragraph::new(Line::styled(
                app.session.library_empty_text(),
                fg(theme::DIM),
            )),
            list,
        );
        return;
    }
    let rows = all
        .iter()
        .map(|i| {
            (
                format!("{} {}", icons::incense(*i), i.name()),
                i.verb().to_string(),
                theme::incense_color(*i),
            )
        })
        .collect();
    draw_list(f, list, app, rows);

    let Some(&id) = all.get(app.session.library.cursor) else {
        return;
    };
    let color = theme::incense_color(id);
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(fg(color))
        .title(Line::styled(format!(" {} ", id.name()), bold(color)));
    let inner = block.inner(detail);
    f.render_widget(block, detail);

    let width = inner.width.saturating_sub(4) as usize;
    let mut lines = vec![
        Line::from(vec![
            Span::styled(format!("{}  ", icons::incense(id)), bold(color)),
            Span::styled(format!("{} incense", id.verb()), bold(color)),
        ]),
        Line::raw(""),
    ];
    lines.extend(
        crate::widgets::wrap_text(id.description(), width)
            .into_iter()
            .map(|l| crate::widgets::keyworded(&l, fg(theme::TEXT))),
    );
    lines.push(Line::raw(""));
    lines.push(Line::from(vec![
        Span::styled("Reaches  ", fg(theme::DIM)),
        Span::styled(reach_name(id.reach()), bold(theme::TEXT)),
    ]));
    lines.push(Line::from(vec![
        Span::styled("Belongs to  ", fg(theme::DIM)),
        Span::styled(
            id.character().map_or("Everyone", |c| c.name()),
            bold(id.character().map_or(theme::TEXT, theme::character_color)),
        ),
    ]));
    lines.push(Line::raw(""));
    lines.push(Line::styled(incense_note(id), fg(theme::DIM)));
    f.render_widget(
        Paragraph::new(lines).wrap(Wrap { trim: false }),
        Rect::new(
            inner.x + 2,
            inner.y + 1,
            inner.width.saturating_sub(4),
            inner.height.saturating_sub(1),
        ),
    );
}

// ---- encounters and the guide -----------------------------------------------

/// The lines of the entry under the cursor, coloured, from `skip` lines down.
fn detail_lines(app: &App) -> Vec<Line<'static>> {
    app.session
        .library_detail()
        .lines
        .into_iter()
        .map(|l| {
            let style = fg(theme::tone_color(l.tone));
            Line::styled(
                l.text,
                if l.bold {
                    style.add_modifier(Modifier::BOLD)
                } else {
                    style
                },
            )
        })
        .collect()
}

/// Draw the open entry's detail text in `area`, scrolled to the session's line.
fn draw_scrolled(f: &mut Frame, area: Rect, app: &App) {
    let lines = detail_lines(app);
    let top = app
        .session
        .library
        .detail_scroll
        .min(lines.len().saturating_sub(1));
    f.render_widget(
        Paragraph::new(lines)
            .wrap(Wrap { trim: false })
            .scroll((top as u16, 0)),
        area,
    );
}

fn draw_encounters(f: &mut Frame, area: Rect, app: &mut App) {
    let (list, detail) = split_list_and_detail(area);
    let all = app.session.library.encounters.apply();
    if all.is_empty() {
        f.render_widget(
            Paragraph::new(Line::styled(
                app.session.library_empty_text(),
                fg(theme::DIM),
            )),
            list,
        );
        return;
    }
    let rows = all
        .iter()
        .map(|e| {
            let color = match e.tier() {
                gloam_core::rewards::RoomKind::Normal => theme::TEXT,
                gloam_core::rewards::RoomKind::Elite => theme::GOLD,
                gloam_core::rewards::RoomKind::Boss => theme::BAD,
            };
            (
                e.name().to_string(),
                format!("{} - act {}", tier_name(e.tier()), e.ancient().act()),
                color,
            )
        })
        .collect();
    draw_list(f, list, app, rows);

    let Some(&id) = all.get(app.session.library.cursor) else {
        return;
    };
    let block = detail_block(id.name());
    let inner = block.inner(detail);
    f.render_widget(block, detail);

    // The enemies stand in a row on top, as many as fit (and are not too tall to leave room).
    let max_h = (inner.height / 2).saturating_sub(1);
    let mut x = inner.x + 2;
    let mut art_h = 0;
    let mut seen = Vec::new();
    for &kind in id.enemies() {
        if seen.contains(&kind) {
            continue;
        }
        seen.push(kind);
        let art = enemy_art(kind);
        let (w, h) = (
            art.iter().map(|r| r.chars().count()).max().unwrap_or(0) as u16,
            art.len() as u16,
        );
        if h > max_h || x + w + 2 > inner.right() {
            continue;
        }
        f.render_widget(
            Paragraph::new(enemy_lines(art, kind, Tone::Normal)),
            Rect::new(x, inner.y + 1, w, h),
        );
        x += w + 3;
        art_h = art_h.max(h);
    }
    let top = inner.y + 1 + if art_h > 0 { art_h + 1 } else { 0 };
    draw_scrolled(
        f,
        Rect::new(
            inner.x + 2,
            top,
            inner.width.saturating_sub(4),
            inner.bottom().saturating_sub(top),
        ),
        app,
    );
}

fn draw_guide(f: &mut Frame, area: Rect, app: &mut App) {
    let (list, detail) = split_list_and_detail(area);
    let rows = gloam_middle::guide::entries()
        .into_iter()
        .map(|e| {
            let color = match e.section {
                gloam_middle::guide::Section::Guide => theme::TEXT,
                gloam_middle::guide::Section::Rules => theme::ACCENT,
            };
            (e.title, e.section.name().to_string(), color)
        })
        .collect();
    draw_list(f, list, app, rows);
    let title = app.session.library_detail().title;
    let block = detail_block(&title);
    let inner = block.inner(detail);
    f.render_widget(block, detail);
    draw_scrolled(
        f,
        Rect::new(
            inner.x + 2,
            inner.y + 1,
            inner.width.saturating_sub(4),
            inner.height.saturating_sub(1),
        ),
        app,
    );
}

// ---- effects --------------------------------------------------------------

fn draw_effects(f: &mut Frame, area: Rect, app: &mut App) {
    let (list, detail) = split_list_and_detail(area);
    let all = app.library_effects();
    if all.is_empty() {
        f.render_widget(
            Paragraph::new(Line::styled(
                app.session.library_empty_text(),
                fg(theme::DIM),
            )),
            list,
        );
        return;
    }
    let rows = all
        .iter()
        .map(|e| {
            let (icon, color) = match e {
                EffectItem::Status(s) => (icons::status_glyphs(*s), theme::status_color(*s)),
                EffectItem::Word(_) => ("  ".to_string(), theme::ACCENT),
            };
            (
                format!("{icon} {}", e.name()),
                effect_kind_name(e.kind()).to_string(),
                color,
            )
        })
        .collect();
    draw_list(f, list, app, rows);

    let Some(&effect) = all.get(app.session.library.cursor) else {
        return;
    };
    let block = detail_block(effect.name());
    let inner = block.inner(detail);
    f.render_widget(block, detail);

    let width = inner.width.saturating_sub(4) as usize;
    let mut head = Vec::new();
    if let EffectItem::Status(s) = effect {
        for (glyph, color) in icons::status(s) {
            head.push(Span::styled(format!("{glyph} "), bold(color)));
        }
    }
    head.push(Span::styled(
        effect_kind_name(effect.kind()),
        bold(match effect.kind() {
            EffectKind::Debuff => theme::BAD,
            EffectKind::Buff => theme::GOOD,
            EffectKind::PowerCard => theme::POWER,
            EffectKind::CardWord => theme::ACCENT,
        }),
    ));
    let mut lines = vec![Line::from(head), Line::raw("")];
    lines.extend(
        crate::widgets::wrap_text(effect.explain(), width)
            .into_iter()
            .map(|l| crate::widgets::keyworded(&l, fg(theme::TEXT))),
    );
    let notes = effect_notes(effect);
    if !notes.is_empty() {
        lines.push(Line::raw(""));
    }
    for n in notes {
        for l in crate::widgets::wrap_text(&n, width) {
            lines.push(Line::styled(l, fg(theme::DIM)));
        }
    }
    f.render_widget(
        Paragraph::new(lines).wrap(Wrap { trim: false }),
        Rect::new(
            inner.x + 2,
            inner.y + 1,
            inner.width.saturating_sub(4),
            inner.height.saturating_sub(1),
        ),
    );
}

// ---- ancients ---------------------------------------------------------------

/// One thing an ancient offers: its icon and name, what it does, and what it takes.
fn boon_line(boon: Boon) -> Line<'static> {
    let p = boon_parts(boon);
    let icon = p
        .relic
        .map_or(String::new(), |r| format!("{} ", icons::relic(r)));
    let mut spans = vec![
        Span::styled(format!("  {icon}"), bold(theme::ACCENT)),
        Span::styled(p.name, bold(theme::TEXT)),
    ];
    if !p.what.is_empty() {
        spans.push(Span::styled(format!("  {}", p.what), fg(theme::DIM)));
    }
    // What it costs is red: the ancient's price, or the one built into the relic.
    if let Some(cost) = p.cost {
        spans.push(Span::styled(format!("  {cost}"), fg(theme::BAD)));
    }
    if let Some(price) = p.price {
        spans.push(Span::styled(format!(" {price}"), fg(theme::BAD)));
    }
    Line::from(spans)
}

fn draw_ancients(f: &mut Frame, area: Rect, app: &mut App) {
    let (list, detail) = split_list_and_detail(area);
    let rows = Ancient::ALL
        .iter()
        .enumerate()
        .map(|(i, a)| (a.name().to_string(), format!("Act {}", i + 1), theme::TEXT))
        .collect();
    draw_list(f, list, app, rows);

    let Some(&who) = Ancient::ALL.get(app.session.library.cursor) else {
        return;
    };
    let block = detail_block(who.name());
    let inner = block.inner(detail);
    f.render_widget(block, detail);

    // Their emblem, as on the map.
    let ew = super::emblem::width(who);
    let ex = inner.x + 2;
    super::emblem::draw(f, ex, inner.y + 1, who, false);

    // Beside it: when you meet them, and who waits at the end of their act.
    let act = Ancient::ALL.iter().position(|a| *a == who).unwrap_or(0) + 1;
    let bosses: Vec<&str> = EncounterId::bosses(who).iter().map(|b| b.name()).collect();
    let head = vec![
        Line::from(vec![
            Span::styled("Offers boons at the start of ", fg(theme::DIM)),
            Span::styled(format!("act {act}"), bold(theme::ACCENT)),
        ]),
        Line::from(vec![
            Span::styled("Boss at the end: ", fg(theme::DIM)),
            Span::styled(bosses.join(" or "), bold(theme::ATTACK)),
        ]),
        Line::styled(
            "One gift and two bargains are offered. A gift is free; a bargain has a price.",
            fg(theme::DIM),
        ),
    ];
    let hx = ex + ew + 3;
    f.render_widget(
        Paragraph::new(head).wrap(Wrap { trim: true }),
        Rect::new(
            hx,
            inner.y + 1,
            inner.right().saturating_sub(hx + 2),
            crate::art::EMBLEM_H as u16,
        ),
    );

    // The whole picture is a click away.
    let button_row = Rect::new(
        inner.x + 2,
        inner.y + crate::art::EMBLEM_H as u16 + 1,
        34.min(inner.width.saturating_sub(4)),
        1,
    );
    f.render_widget(
        Paragraph::new(Line::styled(
            "[ See the whole picture (Enter) ]",
            bold(theme::SELECT),
        )),
        button_row,
    );
    app.hits.push(HitRegion {
        rect: button_row,
        hit: Hit::LibArt,
    });

    let mut lines = vec![Line::styled("Gifts", bold(theme::GOOD))];
    lines.extend(who.pool(Tier::Gift).into_iter().map(boon_line));
    lines.push(Line::raw(""));
    lines.push(Line::styled("Bargains", bold(theme::ATTACK)));
    lines.extend(who.pool(Tier::Bargain).into_iter().map(boon_line));
    let top = inner.y + crate::art::EMBLEM_H as u16 + 3;
    f.render_widget(
        Paragraph::new(lines).wrap(Wrap { trim: false }),
        Rect::new(
            inner.x + 2,
            top,
            inner.width.saturating_sub(4),
            inner.bottom().saturating_sub(top),
        ),
    );
}

#[cfg(test)]
mod tests {
    use super::anim_step_at;
    use gloam_art::{Animation, Step};

    const fn step(frame: &'static str, ms: u32, dx: i32) -> Step {
        Step {
            frame,
            ms,
            dx,
            dy: 0,
            hit: false,
        }
    }

    const STEPS: &[Step] = &[step("a", 100, 0), step("b", 200, 3)];

    fn anim(looped: bool) -> Animation {
        Animation {
            name: "x",
            looped,
            steps: STEPS,
        }
    }

    #[test]
    fn anim_step_at_picks_the_step_by_time() {
        let a = anim(true);
        assert_eq!(anim_step_at(&a, 0), ("a", 0, 0));
        assert_eq!(anim_step_at(&a, 99), ("a", 0, 0));
        assert_eq!(anim_step_at(&a, 100), ("b", 3, 0));
        assert_eq!(anim_step_at(&a, 299), ("b", 3, 0));
    }

    #[test]
    fn anim_step_at_loops_a_looping_animation() {
        let a = anim(true);
        assert_eq!(anim_step_at(&a, 300), ("a", 0, 0));
        assert_eq!(anim_step_at(&a, 450), ("b", 3, 0));
    }

    #[test]
    fn anim_step_at_holds_the_last_step_of_a_one_shot_then_restarts() {
        let a = anim(false);
        assert_eq!(anim_step_at(&a, 299), ("b", 3, 0));
        assert_eq!(anim_step_at(&a, 300), ("b", 3, 0));
        assert_eq!(anim_step_at(&a, 1199), ("b", 3, 0));
        assert_eq!(anim_step_at(&a, 1200), ("a", 0, 0));
    }

    #[test]
    fn anim_step_at_without_steps_is_idle() {
        let a = Animation {
            name: "x",
            looped: true,
            steps: &[],
        };
        assert_eq!(anim_step_at(&a, 5), ("idle", 0, 0));
    }
}
