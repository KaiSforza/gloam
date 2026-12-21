//! The library: every card, relic and enemy in the game.

use crate::app::{App, Hit, HitRegion, LIB_CARD_COLS, LIB_ROWS, LibFocus, LibTab};
use crate::icons;
use crate::libview::Mark;
use crate::libview::{
    EffectItem, EffectKind, effect_kind_name, enemy_home, enemy_tier, reach_name, tier_name,
};
use crate::theme::{self, bold, fg};
use crate::view::ancient_look::Pose;
use crate::widgets::{
    CARD_H, CARD_W, CardLook, Tone, centered, draw_card, draw_tooltip_box, enemy_art, enemy_lines,
    plain_segments, player_lines, tooltip_lines,
};
use gloam_core::ancient::{Ancient, Boon, Cost, Gain, Tier};
use gloam_core::character::Character;
use gloam_core::effect::Effect;
use gloam_core::encounter::EncounterId;
use gloam_core::enemy::EnemyKind;
use gloam_core::relic::{Drawback, Rarity, RelicId};
use gloam_core::rewards::RoomKind;
use ratatui::Frame;
use ratatui::layout::{Alignment, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Clear, Paragraph, Wrap};

const TAB_W: u16 = 16;
/// The filter column, with its frame.
const FILTER_W: u16 = 20;
const LIST_W: u16 = 40;

pub fn draw(f: &mut Frame, area: Rect, app: &mut App) {
    if app.library.art {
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
    let body = if app.lib_filters().is_some() {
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
    match app.library.tab {
        LibTab::Cards => draw_cards(f, body, app),
        LibTab::Relics => draw_relics(f, body, app),
        LibTab::Enemies => draw_enemies(f, body, app),
        LibTab::Ancients => draw_ancients(f, body, app),
        LibTab::Characters => draw_characters(f, body, app),
        LibTab::Incense => draw_incense(f, body, app),
        LibTab::Effects => draw_effects(f, body, app),
    }
    f.render_widget(
        Paragraph::new(Line::styled(
            match app.library.tab {
                _ if app.library.focus == LibFocus::Filters => {
                    "up/down move   space or Enter: in, out, off   c clear   f or right back to the list   Esc back"
                }
                LibTab::Cards => {
                    "Tab or 1-7 switch   arrows move   wheel scrolls   f filters   c clear   u upgraded cards   Esc back"
                }
                LibTab::Relics | LibTab::Enemies | LibTab::Incense | LibTab::Effects => {
                    "Tab or 1-7 switch   arrows move   wheel scrolls   f filters   c clear   Esc back"
                }
                LibTab::Ancients => {
                    "Tab or 1-7 switch   arrows move   Enter shows the whole picture   Esc back"
                }
                LibTab::Characters => "Tab or 1-7 switch   arrows move   Esc back",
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

fn draw_tabs(f: &mut Frame, inner: Rect, app: &mut App) {
    for (i, tab) in LibTab::ALL.iter().enumerate() {
        let rect = Rect::new(inner.x + 1 + i as u16 * (TAB_W + 1), inner.y, TAB_W, 3);
        button(
            f,
            rect,
            format!("{} ({})", tab.name(), tab.len()),
            *tab == app.library.tab,
        );
        app.hits.push(HitRegion {
            rect,
            hit: Hit::LibTab(i),
        });
    }
    let w = 12;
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
    let focused = app.library.focus == LibFocus::Filters;
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(fg(if focused { theme::ACCENT } else { theme::DIM }))
        .title(Line::styled(" Filters ", bold(theme::TEXT)));
    let inner = block.inner(area);
    f.render_widget(block, area);
    let Some(filters) = app.lib_filters() else {
        return;
    };
    let groups = filters.groups();
    // The column scrolls when it is taller than the panel (the last row is the footer), so the
    // highlighted item is always in view. `line` counts from the top of the whole column.
    let view_h = inner.height.saturating_sub(1) as usize;
    let cursor_line = {
        let mut line = 0;
        let mut before = app.library.filter_cursor;
        for group in &groups {
            line += 1;
            if before < group.labels.len() {
                line += before;
                break;
            }
            before -= group.labels.len();
            line += group.labels.len() + 1;
        }
        line
    };
    let top = (cursor_line + 1).saturating_sub(view_h);
    let on_screen = |line: usize| line >= top && line - top < view_h;
    let row_y = |line: usize| inner.y + (line - top) as u16;
    let mut line = 0;
    let mut index = 0;
    let mut regions = Vec::new();
    for (g, group) in groups.iter().enumerate() {
        if on_screen(line) {
            f.render_widget(
                Paragraph::new(Line::styled(group.title, bold(theme::ACCENT))),
                Rect::new(inner.x + 1, row_y(line), inner.width.saturating_sub(1), 1),
            );
        }
        line += 1;
        for (i, label) in group.labels.iter().enumerate() {
            if !on_screen(line) {
                line += 1;
                index += 1;
                continue;
            }
            let mark = filters.mark(g, i);
            let row = Rect::new(inner.x, row_y(line), inner.width, 1);
            let (glyph, mut style) = match (group.radio, mark) {
                (true, Mark::In) => ("(•)", bold(theme::SELECT)),
                (true, _) => ("( )", fg(theme::TEXT)),
                (false, Mark::Off) => ("[ ]", fg(theme::TEXT)),
                (false, Mark::In) => ("[✓]", bold(theme::GOOD)),
                (false, Mark::Out) => ("[✗]", bold(theme::BAD).add_modifier(Modifier::CROSSED_OUT)),
            };
            let here = focused && index == app.library.filter_cursor;
            if here {
                style = Style::new()
                    .fg(Color::Black)
                    .bg(theme::SELECT)
                    .add_modifier(Modifier::BOLD);
            }
            let pad = (inner.width as usize).saturating_sub(label.chars().count() + 5);
            f.render_widget(
                Paragraph::new(Line::styled(
                    format!(" {glyph} {label}{}", " ".repeat(pad)),
                    style,
                )),
                row,
            );
            regions.push(HitRegion {
                rect: row,
                hit: Hit::LibFilter(index),
            });
            index += 1;
            line += 1;
        }
        line += 1;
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
    let upgraded = app.library.upgraded;
    let cards = app.library_cards();
    let first = app.library.scroll * LIB_CARD_COLS;
    for slot in 0..LIB_CARD_COLS * LIB_ROWS {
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
                selected: i == app.library.cursor,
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
                "No card matches these filters.",
                fg(theme::DIM),
            )),
            Rect::new(x0 + 1, area.y, grid_w, 1),
        );
    }

    // Under the grid: where you are, and whether upgrades are showing.
    let rows = cards.len().div_ceil(LIB_CARD_COLS);
    let mut status = vec![Span::styled(
        format!(
            "{} of {}   rows {}-{} of {rows}   ",
            (app.library.cursor + 1).min(cards.len()),
            cards.len(),
            (app.library.scroll + 1).min(rows),
            (app.library.scroll + LIB_ROWS).min(rows)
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
    if let Some(&card) = cards.get(app.library.cursor) {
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

// ---- lists ----------------------------------------------------------------

/// A one-line list on the left; clicking or hovering a row selects it.
fn draw_list(f: &mut Frame, area: Rect, app: &mut App, rows: Vec<(String, String, Color)>) {
    let w = LIST_W.min(area.width);
    // A long list scrolls only when the highlight leaves the rows in view.
    let height = area.height.max(1) as usize;
    let cursor = app.library.cursor;
    let mut top = app.library.list_top;
    if cursor < top {
        top = cursor;
    } else if cursor >= top + height {
        top = cursor + 1 - height;
    }
    top = top.min(rows.len().saturating_sub(height));
    app.library.list_top = top;
    for (i, (left, right, color)) in rows.into_iter().enumerate().skip(top) {
        let row = (i - top) as u16;
        if row >= area.height {
            break;
        }
        let selected = i == app.library.cursor;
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
                "No relic matches these filters.",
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
                theme::relic_rarity_name(r.rarity()).to_string(),
                theme::relic_rarity_color(r.rarity()),
            )
        })
        .collect();
    draw_list(f, list, app, rows);

    let Some(&relic) = relics.get(app.library.cursor) else {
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
                theme::relic_rarity_name(rarity),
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
    lines.push(Line::styled(
        match rarity {
            Rarity::Starter => "You begin every run with this.".to_string(),
            Rarity::Ancient => match gloam_core::ancient::Ancient::of_relic(relic) {
                Some(a) => match relic.character() {
                    Some(c) => format!("{} only. Offered by {}.", c.name(), a.name()),
                    None => format!("Only {} offers this, at the start of an act.", a.name()),
                },
                None => "Not obtainable yet.".to_string(),
            },
            _ if RelicId::OFFERABLE.contains(&relic) => format!(
                "{}Dropped by elites and found in shops.",
                relic
                    .character()
                    .map_or_else(String::new, |c| format!("{} only. ", c.name())),
            ),
            _ => "Not obtainable yet.".to_string(),
        },
        fg(theme::DIM),
    ));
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

fn action_text(effect: Effect) -> String {
    match effect {
        Effect::Damage { amount, hits } if hits > 1 => {
            format!("Deal {amount} damage {hits} times")
        }
        Effect::Damage { amount, .. } => format!("Deal {amount} damage"),
        Effect::Block(n) => format!("Gain {n} Block"),
        Effect::Apply { status, amount } => {
            format!("Apply {amount} {} to you", status.name())
        }
        Effect::ApplySelf { status, amount } => format!("Gain {amount} {}", status.name()),
        Effect::ApplyAllies { status, amount } => {
            format!("Allies gain {amount} {}", status.name())
        }
        Effect::AddToDiscard { card, count } => {
            let name = card.def().name;
            if count == 1 {
                format!("Add a {name} to your discard pile")
            } else {
                format!("Add {count} {name}s to your discard pile")
            }
        }
        Effect::Custom(custom, arg) => (custom.text)(arg),
        other => format!("{other:?}"),
    }
}

/// Where an enemy shows up, as "Leech Pair (fight)" and so on.
fn found_in(kind: EnemyKind) -> Vec<String> {
    EncounterId::ALL
        .iter()
        .filter(|id| id.enemies().contains(&kind))
        .map(|id| {
            let what = match id.tier() {
                RoomKind::Normal => "fight",
                RoomKind::Elite => "elite",
                RoomKind::Boss => "boss",
            };
            format!("{} ({what})", id.name())
        })
        .collect()
}

fn draw_enemies(f: &mut Frame, area: Rect, app: &mut App) {
    let (list, detail) = split_list_and_detail(area);
    let enemies = app.library_enemies();
    if enemies.is_empty() {
        f.render_widget(
            Paragraph::new(Line::styled(
                "No enemy matches these filters.",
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

    let Some(&kind) = enemies.get(app.library.cursor) else {
        return;
    };
    let block = detail_block(kind.name());
    let inner = block.inner(detail);
    f.render_widget(block, detail);

    let art = enemy_art(kind);
    let art_h = art.len() as u16;
    // The picture stands on the left (the big ones are 18 rows), the text beside it.
    let pic_w = 30.min(inner.width);
    let art_w = art.iter().map(|r| r.chars().count()).max().unwrap_or(0) as u16;
    let art_rect = Rect::new(inner.x + 1, inner.y + 1, pic_w, art_h.min(inner.height));
    f.render_widget(
        Paragraph::new(enemy_lines(art, kind, Tone::Normal)),
        centered(art_rect, art_w.min(pic_w), art_h.min(inner.height)),
    );
    let text_x = inner.x + pic_w + 3;

    let (lo, hi) = kind.hp_range();
    let home = enemy_home(kind);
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
            Span::styled(
                format!("   {}", tier_name(enemy_tier(kind))),
                fg(theme::TEXT),
            ),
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
    let Some(&who) = Ancient::ALL.get(app.library.cursor) else {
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

    let Some(&who) = Character::ALL.get(app.library.cursor) else {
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
            Span::styled(format!("{} ", relic.icon()), bold(theme::GOLD)),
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
                "No incense matches these filters.",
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
                format!("{} {}", i.icon(), i.name()),
                i.verb().to_string(),
                theme::incense_color(*i),
            )
        })
        .collect();
    draw_list(f, list, app, rows);

    let Some(&id) = all.get(app.library.cursor) else {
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
            Span::styled(format!("{}  ", id.icon()), bold(color)),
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
    lines.push(Line::styled(
        format!(
            "You carry up to {} incense. Each is used once: {}, or throw it away unused at any time but the enemies' turn. Found as a reward and in shops.",
            gloam_core::incense::SLOTS,
            if id.reach().is_thrown() {
                "thrown at one target"
            } else {
                "burned, and it works on everything it reaches"
            },
        ),
        fg(theme::DIM),
    ));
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

// ---- effects --------------------------------------------------------------

fn draw_effects(f: &mut Frame, area: Rect, app: &mut App) {
    let (list, detail) = split_list_and_detail(area);
    let all = app.library_effects();
    if all.is_empty() {
        f.render_widget(
            Paragraph::new(Line::styled(
                "No effect matches these filters.",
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

    let Some(&effect) = all.get(app.library.cursor) else {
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
    if let EffectItem::Status(s) = effect {
        let mut notes: Vec<String> = Vec::new();
        if s.decays() {
            notes.push("Counts down by 1 at the end of its owner's turn.".to_string());
        }
        if s.spec().signed() {
            notes.push("Can go below zero, and then it is a debuff.".to_string());
        }
        let example = s.describe(3);
        if example != s.explain() {
            notes.push(format!("At 3: {example}"));
        }
        if !notes.is_empty() {
            lines.push(Line::raw(""));
        }
        for n in notes {
            for l in crate::widgets::wrap_text(&n, width) {
                lines.push(Line::styled(l, fg(theme::DIM)));
            }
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

/// What a bargain takes, without a run to measure it against.
fn cost_text(cost: Cost) -> String {
    match cost {
        Cost::Gold(n) => format!("{n} gold"),
        Cost::HpPercent(p) => format!("{p}% HP"),
        Cost::MaxHpPercent(p) => format!("{p}% max HP"),
    }
}

/// One thing an ancient offers: its icon and name, what it does, and what it takes.
fn boon_line(boon: Boon) -> Line<'static> {
    let (icon, name, what, price) = match boon.gain {
        Gain::Relic(r) => {
            let (what, price) = r.split_description();
            // A max HP price reads like the ancients' own, in brackets; any other is
            // the relic's own words.
            let price = match r.def().drawback() {
                Some(Drawback::MaxHp(n)) => Some(format!("({n} max HP)")),
                _ => price.map(str::to_string),
            };
            (
                format!("{} ", icons::relic(r)),
                r.name().to_string(),
                what.to_string(),
                price,
            )
        }
        _ => (String::new(), boon.name(), String::new(), None),
    };
    let mut spans = vec![
        Span::styled(format!("  {icon}"), bold(theme::ACCENT)),
        Span::styled(name, bold(theme::TEXT)),
    ];
    if !what.is_empty() {
        spans.push(Span::styled(format!("  {what}"), fg(theme::DIM)));
    }
    // What it costs is red: the ancient's price, or the one built into the relic.
    if let Some(cost) = boon.cost {
        spans.push(Span::styled(
            format!("  ({})", cost_text(cost)),
            fg(theme::BAD),
        ));
    }
    if let Some(price) = price {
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

    let Some(&who) = Ancient::ALL.get(app.library.cursor) else {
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
            gloam_core::ancient::EMBLEM_H as u16,
        ),
    );

    // The whole picture is a click away.
    let button_row = Rect::new(
        inner.x + 2,
        inner.y + gloam_core::ancient::EMBLEM_H as u16 + 1,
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
    let top = inner.y + gloam_core::ancient::EMBLEM_H as u16 + 3;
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
