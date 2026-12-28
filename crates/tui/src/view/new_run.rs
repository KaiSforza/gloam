//! The start-run dialog: who to play, what they start with, the seed.

use crate::app::{App, Hit, HitRegion};
use crate::icons;
use crate::theme::{self, bold, fg};
use crate::view::grid::button;
use crate::widgets::{Tone, centered, player_lines};
use gloam_core::card::CardId;
use gloam_core::character::Character;
use ratatui::Frame;
use ratatui::layout::{Alignment, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Paragraph, Wrap};

const PANEL_W: u16 = 34;
const PANEL_H: u16 = 17;
const GAP: u16 = 4;
const DETAIL_W: u16 = 104;
const DETAIL_H: u16 = 11;

pub fn draw(f: &mut Frame, area: Rect, app: &mut App) {
    let chosen = app.session.menu.character;
    let all = Character::ALL;
    let mut y = area.y + 2;

    f.render_widget(
        Paragraph::new(Line::styled(
            if app.session.menu.quick {
                "Quick Play: choose who walks the Mire"
            } else {
                "Choose who walks the Mire"
            },
            bold(theme::TEXT),
        ))
        .alignment(Alignment::Center),
        Rect::new(area.x, y, area.width, 1),
    );
    y += 2;

    // The portraits, side by side.
    let total = all.len() as u16 * PANEL_W + (all.len() as u16 - 1) * GAP;
    let x0 = centered(area, total, 1).x;
    for (i, ch) in all.iter().enumerate() {
        let rect = Rect::new(x0 + i as u16 * (PANEL_W + GAP), y, PANEL_W, PANEL_H);
        draw_portrait(f, rect, *ch, *ch == chosen);
        app.hits.push(HitRegion {
            rect,
            hit: Hit::CharPick(i),
        });
    }
    y += PANEL_H + 1;

    draw_details(
        f,
        Rect::new(centered(area, DETAIL_W, 1).x, y, DETAIL_W, DETAIL_H),
        chosen,
    );
    y += DETAIL_H + 1;

    // Seed field and buttons.
    let (seed_text, seed_style) = match &app.session.menu.editing {
        Some(t) => (format!("Seed  {t}█"), bold(theme::SELECT)),
        None => (
            format!("Seed  {}", app.session.menu.seed),
            fg(theme::SELECT),
        ),
    };
    let row_w = 22 + 2 + 20 + 2 + 20;
    let rx = centered(area, row_w, 1).x;
    let seed_rect = Rect::new(rx, y, 22, 3);
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(if app.session.menu.editing.is_some() {
            bold(theme::SELECT)
        } else {
            fg(theme::DIM)
        });
    let inner = block.inner(seed_rect);
    f.render_widget(block, seed_rect);
    f.render_widget(
        Paragraph::new(Line::styled(seed_text, seed_style)).centered(),
        inner,
    );
    app.hits.push(HitRegion {
        rect: seed_rect,
        hit: Hit::CharSeed,
    });
    let begin = Rect::new(rx + 24, y, 20, 3);
    button(f, begin, "Begin", true);
    app.hits.push(HitRegion {
        rect: begin,
        hit: Hit::CharBegin,
    });
    let back = Rect::new(rx + 46, y, 20, 3);
    button(f, back, "Back", false);
    app.hits.push(HitRegion {
        rect: back,
        hit: Hit::CharBack,
    });

    let hint = if app.session.menu.editing.is_some() {
        "Type the seed   Backspace delete   Enter set   Esc cancel"
    } else {
        "←/→ choose   Enter begin   r random seed   e edit seed   Esc back"
    };
    f.render_widget(
        Paragraph::new(Line::styled(hint, fg(theme::DIM))).alignment(Alignment::Center),
        Rect::new(area.x, y + 4, area.width, 1),
    );
}

fn draw_portrait(f: &mut Frame, rect: Rect, ch: Character, selected: bool) {
    let color = theme::character_color(ch);
    let block = Block::bordered()
        .border_type(if selected {
            BorderType::Thick
        } else {
            BorderType::Rounded
        })
        .border_style(if selected {
            bold(color)
        } else {
            fg(theme::DIM)
        });
    let inner = block.inner(rect);
    f.render_widget(block, rect);
    let art = player_lines(ch, if selected { Tone::Normal } else { Tone::Dim });
    f.render_widget(
        Paragraph::new(art).alignment(Alignment::Center),
        Rect::new(inner.x, inner.y + 1, inner.width, 9),
    );
    f.render_widget(
        Paragraph::new(vec![
            Line::styled(
                ch.name(),
                if selected {
                    bold(color)
                } else {
                    fg(theme::DIM)
                },
            ),
            Line::styled(ch.tagline(), fg(theme::DIM)),
        ])
        .alignment(Alignment::Center)
        .wrap(Wrap { trim: true }),
        Rect::new(inner.x + 1, inner.y + 11, inner.width.saturating_sub(2), 4),
    );
}

/// What the character starts with: health, energy, relic and deck.
fn draw_details(f: &mut Frame, rect: Rect, ch: Character) {
    let color = theme::character_color(ch);
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(fg(color))
        .title(Line::styled(format!(" {} ", ch.name()), bold(color)));
    let inner = block.inner(rect);
    f.render_widget(block, rect);

    let left_w = 34;
    let relic = ch.starter_relic();
    let left = vec![
        Line::from(vec![
            Span::styled("Health  ", fg(theme::DIM)),
            Span::styled(ch.spec().starting_hp().to_string(), bold(theme::GOOD)),
        ]),
        Line::from(vec![
            Span::styled("Energy  ", fg(theme::DIM)),
            Span::styled(format!("{} a turn", ch.base_energy()), bold(theme::SELECT)),
        ]),
        Line::raw(""),
        Line::styled("Starting relic", fg(theme::DIM)),
        Line::from(vec![
            Span::styled(format!("{} ", icons::relic(relic)), bold(theme::GOLD)),
            Span::styled(relic.name(), bold(theme::TEXT)),
        ]),
        Line::styled(relic.description(), fg(theme::TEXT)),
    ];
    f.render_widget(
        Paragraph::new(left).wrap(Wrap { trim: true }),
        Rect::new(
            inner.x + 2,
            inner.y + 1,
            left_w,
            inner.height.saturating_sub(1),
        ),
    );

    let lines = starting_deck_lines(ch);
    let dx = inner.x + 2 + left_w + 3;
    f.render_widget(
        Paragraph::new(lines).wrap(Wrap { trim: false }),
        Rect::new(
            dx,
            inner.y + 1,
            inner.right().saturating_sub(dx + 1),
            inner.height.saturating_sub(1),
        ),
    );
}

/// The starting deck, one line per card, with how many.
pub(crate) fn starting_deck_lines(ch: Character) -> Vec<Line<'static>> {
    let mut deck: Vec<(CardId, usize)> = Vec::new();
    for id in ch.starter_deck() {
        match deck.iter_mut().find(|(c, _)| *c == id) {
            Some((_, n)) => *n += 1,
            None => deck.push((id, 1)),
        }
    }
    let total: usize = deck.iter().map(|(_, n)| n).sum();
    let mut lines = vec![Line::styled(
        format!("Starting deck ({total} cards)"),
        fg(theme::DIM),
    )];
    for (id, n) in deck {
        let def = id.def();
        lines.push(Line::from(vec![
            Span::styled(format!("{n}× "), fg(theme::DIM)),
            Span::styled(
                format!("{:<9}", def.name),
                bold(theme::kind_color(def.kind)),
            ),
            Span::styled(format!("[{}] ", def.cost_label()), fg(theme::GOLD)),
            Span::styled(def.description(), fg(theme::TEXT)),
        ]));
    }
    lines
}
