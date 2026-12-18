//! The library: every card, relic and enemy in the game.

use crate::app::{App, Hit, HitRegion, LIB_COLS, LIB_ROWS, LibTab};
use crate::libview::{enemy_home, enemy_tier, tier_name};
use crate::theme::{self, bold, fg};
use crate::widgets::{
    CARD_H, CARD_W, CardLook, Tone, centered, draw_card, draw_tooltip_box, enemy_art, enemy_lines,
    plain_segments, tooltip_lines,
};
use gloam_core::encounter::EncounterId;
use gloam_core::enemy::{EnemyKind, MoveAction};
use gloam_core::relic::{Rarity, RelicId};
use gloam_core::rewards::RoomKind;
use gloam_core::shop::relic_price;
use ratatui::Frame;
use ratatui::layout::{Alignment, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Paragraph, Wrap};

const TAB_W: u16 = 15;
const LIST_W: u16 = 40;

pub fn draw(f: &mut Frame, area: Rect, app: &mut App) {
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
    match app.library.tab {
        LibTab::Cards => draw_cards(f, content, app),
        LibTab::Relics => draw_relics(f, content, app),
        LibTab::Enemies => draw_enemies(f, content, app),
    }
    f.render_widget(
        Paragraph::new(Line::styled(
            match app.library.tab {
                LibTab::Cards => {
                    "Tab or 1-3 switch   arrows move   wheel scrolls   s sort   f type   r rarity   u upgraded cards   Esc back"
                }
                LibTab::Relics => {
                    "Tab or 1-3 switch   arrows move   wheel scrolls   r rarity   f for   a ancient   Esc back"
                }
                LibTab::Enemies => {
                    "Tab or 1-3 switch   arrows move   wheel scrolls   p place   t tier   s sort   Esc back"
                }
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
            format!("{} ({}) ", tab.name(), tab.len()),
            *tab == app.library.tab,
        );
        app.hits.push(HitRegion {
            rect,
            hit: Hit::LibTab(i),
        });
    }
    let labels: Vec<(String, bool)> = (0..3)
        .map(|i| match app.library.tab {
            LibTab::Cards => app.library.view.label(i),
            LibTab::Relics => app.library.relics.label(i),
            LibTab::Enemies => app.library.enemies.label(i),
        })
        .collect();
    let x = inner.x + 2 + LibTab::ALL.len() as u16 * (TAB_W + 1);
    super::grid::view_chips(f, x, inner.y, &labels, &mut app.hits);
    let w = 14;
    let back = Rect::new(inner.right().saturating_sub(w + 1), inner.y, w, 3);
    button(f, back, "Back (Esc)".to_string(), false);
    app.hits.push(HitRegion {
        rect: back,
        hit: Hit::LibBack,
    });
}

// ---- cards --------------------------------------------------------------

fn draw_cards(f: &mut Frame, area: Rect, app: &mut App) {
    let step = CARD_W + 1;
    let grid_w = LIB_COLS as u16 * step - 1;
    let x0 = area.x;
    let upgraded = app.library.upgraded;
    let cards = app.library_cards();
    let first = app.library.scroll * LIB_COLS;
    for slot in 0..LIB_COLS * LIB_ROWS {
        let i = first + slot;
        let Some(&card) = cards.get(i) else {
            break;
        };
        let (col, row) = (slot % LIB_COLS, slot / LIB_COLS);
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
    let rows = cards.len().div_ceil(LIB_COLS);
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
    // A long list scrolls to keep the selected row in view.
    let top = (app.library.cursor + 1).saturating_sub(area.height as usize);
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
                r.name().to_string(),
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
        Line::styled(
            theme::relic_rarity_name(rarity),
            bold(theme::relic_rarity_color(rarity)),
        ),
        Line::raw(""),
        Line::styled(relic.description(), fg(theme::TEXT)),
        Line::raw(""),
    ];
    lines.push(Line::styled(
        match rarity {
            Rarity::Starter => "You begin every run with this.".to_string(),
            _ if relic.character().is_some() => format!(
                "{} only. {}",
                relic.character().map_or("", |c| c.name()),
                if rarity == Rarity::Boss {
                    "Dropped by bosses.".to_string()
                } else {
                    format!(
                        "Dropped by elites. Costs {} gold in a shop.",
                        relic_price(relic)
                    )
                }
            ),
            Rarity::Boss => "Dropped by bosses.".to_string(),
            Rarity::Ancient => match gloam_core::ancient::Ancient::of_relic(relic) {
                Some(a) => format!("Only {} offers this, at the start of an act.", a.name()),
                None => "Not obtainable yet.".to_string(),
            },
            _ if RelicId::OFFERABLE.contains(&relic) => format!(
                "Dropped by elites. Costs {} gold in a shop.",
                relic_price(relic)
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

fn action_text(a: MoveAction) -> String {
    match a {
        MoveAction::Attack { damage, hits } if hits > 1 => {
            format!("Deal {damage} damage {hits} times")
        }
        MoveAction::Attack { damage, .. } => format!("Deal {damage} damage"),
        MoveAction::Block(n) => format!("Gain {n} Block"),
        MoveAction::Debuff { status, amount } => {
            format!("Apply {amount} {} to you", status.name())
        }
        MoveAction::Buff { status, amount } => format!("Gain {amount} {}", status.name()),
        MoveAction::BuffAllies { status, amount } => {
            format!("Allies gain {amount} {}", status.name())
        }
        MoveAction::AddCard { card, count } => {
            let name = card.def().name;
            if count == 1 {
                format!("Add a {name} to your discard pile")
            } else {
                format!("Add {count} {name}s to your discard pile")
            }
        }
        MoveAction::Steal => "Steal a card from your draw pile".to_string(),
        MoveAction::Summon(kind) => format!("Summon a {} into an empty slot", kind.name()),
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
    let art_rect = Rect::new(inner.x, inner.y + 1, inner.width, art_h);
    f.render_widget(
        Paragraph::new(enemy_lines(art, kind, Tone::Normal)).alignment(Alignment::Center),
        centered(art_rect, 30.min(inner.width), art_h),
    );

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
            .actions()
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
        Paragraph::new(lines),
        Rect::new(
            inner.x + 2,
            inner.y + art_h + 3,
            inner.width.saturating_sub(4),
            inner.height.saturating_sub(art_h + 3),
        ),
    );
}
