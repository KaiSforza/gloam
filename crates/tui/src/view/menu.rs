//! Vertical menus: ancients, rewards, rest sites, shops, card pickers and the
//! act-complete / game-over screens.

use crate::anim::mix;
use crate::app::{App, Choice, Entry, Hit, HitRegion, Preview, Screen};
use crate::icons;
use crate::theme::{self, bold, fg};
use crate::view::pick_title;
use crate::widgets::{
    CARD_H, CARD_W, CardLook, TIP_W, TipSide, centered, draw_card, draw_card_tooltip,
    draw_info_tooltip, plain_segments, relic_tooltip_lines,
};
use gloam_core::card::CardRef;
use gloam_core::event_room::{Gain as EventGain, PickKind};
use gloam_core::rewards::RoomKind;
use gloam_core::run::Run;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Paragraph};

const ROWS_PER_ENTRY: u16 = 3;
const MENU_W: u16 = 100;
const REWARDS_W: u16 = 144;

fn header(app: &App) -> (String, Vec<Line<'static>>) {
    let run: &Run = &app.run;
    if let Some(pick) = app.picking {
        return (
            pick_title(pick).to_string(),
            vec![Line::styled("Esc or Back to cancel.", fg(theme::DIM))],
        );
    }
    match app.screen() {
        Screen::Ancient => (
            run.ancient.name().to_string(),
            vec![
                Line::styled(
                    format!("\"{}\"", run.ancient.greeting(run.character)),
                    Style::new().fg(theme::TEXT).add_modifier(Modifier::ITALIC),
                ),
                Line::raw(""),
                Line::styled(run.ancient.prompt(run.character), fg(theme::DIM)),
            ],
        ),
        Screen::Rewards
            if run
                .position
                .is_some_and(|p| run.map.node(p).kind == gloam_core::map::NodeKind::Treasure) =>
        {
            (
                "A chest".to_string(),
                vec![Line::styled(
                    "Left here for whoever came next.",
                    fg(theme::DIM),
                )],
            )
        }
        Screen::Rewards => (
            "Spoils".to_string(),
            vec![Line::styled(
                format!("Gold {}   Deck {} cards", run.gold, run.deck.len()),
                fg(theme::GOLD),
            )],
        ),
        Screen::Rest => (
            "A quiet place".to_string(),
            vec![Line::styled(
                "A fire still burns here. Choose one.",
                fg(theme::DIM),
            )],
        ),
        Screen::Event => match run.event() {
            Some(e) => {
                let mut head: Vec<Line<'static>> = wrap(e.id.story(), 90)
                    .into_iter()
                    .map(|l| {
                        Line::styled(
                            l,
                            Style::new().fg(theme::TEXT).add_modifier(Modifier::ITALIC),
                        )
                    })
                    .collect();
                if let Some(result) = &e.result {
                    head.push(Line::raw(""));
                    head.extend(
                        result
                            .iter()
                            .map(|l| Line::styled(l.clone(), bold(theme::GOLD))),
                    );
                } else {
                    head.push(Line::raw(""));
                    head.push(Line::styled("Choose one.", fg(theme::DIM)));
                }
                (e.id.name().to_string(), head)
            }
            None => (String::new(), Vec::new()),
        },
        Screen::Shop => (
            "The Peddler".to_string(),
            vec![Line::styled(
                format!("You have {} gold.", run.gold),
                fg(theme::GOLD),
            )],
        ),
        Screen::ActComplete => (
            format!("Act {} complete", run.act),
            vec![Line::styled(
                "The guardian falls. The path descends further.",
                fg(theme::GOOD),
            )],
        ),
        Screen::Victory => {
            let mut head = vec![
                Line::styled(
                    format!(
                        "{} bosses have fallen. The Mire loosens its grip for good.",
                        gloam_core::score::BOSSES_TO_WIN
                    ),
                    bold(theme::GOOD),
                ),
                Line::styled(format!("Seed {}", run.seed), bold(theme::SELECT)),
                Line::raw(""),
            ];
            head.extend(score_lines(app));
            ("VICTORY".to_string(), head)
        }
        Screen::GameOver => {
            let mut head = vec![
                Line::styled(
                    format!("Seed {}   Act {}", run.seed, run.act),
                    bold(theme::SELECT),
                ),
                Line::raw(""),
            ];
            head.extend(score_lines(app));
            ("Your run ends".to_string(), head)
        }
        Screen::Combat
        | Screen::Map
        | Screen::Title
        | Screen::NewRun
        | Screen::Library
        | Screen::History => (String::new(), Vec::new()),
    }
}

/// `text` broken into lines of at most `width` columns.
fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        if !line.is_empty() && line.chars().count() + 1 + word.chars().count() > width {
            lines.push(std::mem::take(&mut line));
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(word);
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

/// The score breakdown: a row per thing earned, the time, and the total.
fn score_lines(app: &App) -> Vec<Line<'static>> {
    let s = app.score();
    let mut lines: Vec<Line<'static>> = s
        .lines
        .iter()
        .map(|l| {
            Line::from(vec![
                Span::styled(format!("{:<18}", l.label), fg(theme::TEXT)),
                Span::styled(format!("{:>16}", l.detail), fg(theme::DIM)),
                Span::styled(format!("{:>10}", l.points), bold(theme::GOLD)),
            ])
        })
        .collect();
    lines.push(Line::styled("─".repeat(44), fg(theme::DIM)));
    lines.push(Line::from(vec![
        Span::styled(format!("{:<18}", "Score"), bold(theme::SELECT)),
        Span::styled(format!("{:>16}", ""), fg(theme::DIM)),
        Span::styled(format!("{:>10}", s.total), bold(theme::SELECT)),
    ]));
    lines.push(Line::styled(
        format!(
            "Time {}   {} floors   {} cards in deck",
            gloam_core::score::format_time(app.run_ms / 1000),
            app.run.stats.rooms,
            app.run.deck.len()
        ),
        fg(theme::DIM),
    ));
    lines
}

/// Rewards: the card choices are shown as real cards, everything else as a list.
fn draw_rewards(
    f: &mut Frame,
    area: Rect,
    app: &mut App,
    title: &str,
    head: Vec<Line<'static>>,
    entries: &[Entry],
    cursor: usize,
) {
    // Wide enough to leave room beside the cards for the card's tooltip.
    let rect = centered(area, REWARDS_W, 37);
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(fg(theme::ACCENT))
        .title(Line::styled(format!(" {title} "), bold(theme::TEXT)));
    let inner = block.inner(rect);
    f.render_widget(block, rect);
    f.render_widget(
        Paragraph::new(head),
        Rect::new(inner.x + 2, inner.y + 1, inner.width.saturating_sub(4), 2),
    );

    // Cards, side by side.
    let cards: Vec<(usize, CardRef)> = entries
        .iter()
        .enumerate()
        .filter_map(|(i, e)| match e.choice {
            Choice::RewardCard(n) => app
                .run
                .rewards
                .as_ref()
                .and_then(|r| r.cards.as_ref())
                .and_then(|c| c.get(n))
                .map(|&card| (i, card)),
            _ => None,
        })
        .collect();
    let step = CARD_W + 2;
    let total = (cards.len() as u16 * step).saturating_sub(2);
    let x0 = inner.x + inner.width.saturating_sub(total) / 2;
    let card_y = inner.y + 3;
    let mut tip: Option<CardRef> = None;
    for (slot, (i, card)) in cards.iter().enumerate() {
        let selected = *i == cursor;
        let r = Rect::new(
            x0 + slot as u16 * step,
            if selected { card_y } else { card_y + 1 },
            CARD_W,
            CARD_H,
        );
        let card = *card;
        draw_card(
            f,
            r,
            card,
            CardLook {
                selected,
                playable: true,
            },
            &plain_segments(card),
        );
        if selected && app.tip_ready(*i) {
            tip = Some(card);
        }
        app.hits.push(HitRegion {
            rect: Rect::new(r.x, card_y, CARD_W, CARD_H + 1),
            hit: Hit::Choice(*i),
        });
    }

    // Explain the highlighted card in a popup to the right of the whole row,
    // so it never hides the other choices.
    if let Some(card) = tip {
        let last = Rect::new(x0 + total.saturating_sub(CARD_W), card_y, CARD_W, CARD_H);
        draw_card_tooltip(f, inner, last, TipSide::Beside, card);
    }

    // Everything else as rows below the cards.
    let list_y = if cards.is_empty() {
        card_y
    } else {
        card_y + CARD_H + 2
    };
    let mut row_y = list_y;
    let mut looked_at: Option<Rect> = None;
    for (i, e) in entries.iter().enumerate() {
        if matches!(e.choice, Choice::RewardCard(_)) {
            continue;
        }
        if row_y + ROWS_PER_ENTRY > inner.bottom() {
            break;
        }
        let row = Rect::new(
            inner.x + 1,
            row_y,
            inner.width.saturating_sub(2),
            ROWS_PER_ENTRY - 1,
        );
        draw_entry(f, row, e, i == cursor, app.anim.pulse(i));
        app.hits.push(HitRegion {
            rect: row,
            hit: Hit::Choice(i),
        });
        if i == cursor {
            looked_at = Some(row);
        }
        row_y += ROWS_PER_ENTRY;
    }
    if let (Some(row), Some(p)) = (
        looked_at,
        entries.get(cursor).map(|e| e.previews.as_slice()),
    ) && !p.is_empty()
        && app.tip_ready(cursor)
    {
        draw_previews(f, row, p);
    }
}

const RELIC_W: u16 = 24;
const RELIC_H: u16 = 15;

/// The boss relics, laid out like a card choice: a tall tile each, the
/// highlighted one raised and explained in a popup beside the row.
fn draw_relic_choice(
    f: &mut Frame,
    area: Rect,
    app: &mut App,
    title: &str,
    entries: &[Entry],
    cursor: usize,
) {
    let rect = centered(area, REWARDS_W, 37);
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(fg(theme::ACCENT))
        .title(Line::styled(format!(" {title} "), bold(theme::TEXT)));
    let inner = block.inner(rect);
    f.render_widget(block, rect);
    f.render_widget(
        Paragraph::new(vec![
            Line::styled("Choose a boss relic", bold(theme::GOLD)),
            Line::styled("You keep one. The others are lost.", fg(theme::DIM)),
        ]),
        Rect::new(inner.x + 2, inner.y + 1, inner.width.saturating_sub(4), 2),
    );

    let relics: Vec<(usize, gloam_core::relic::RelicId)> = entries
        .iter()
        .enumerate()
        .filter_map(|(i, e)| match e.previews.first().copied() {
            Some(Preview::Relic(r)) if matches!(e.choice, Choice::BossRelic(_)) => Some((i, r)),
            _ => None,
        })
        .collect();
    let step = RELIC_W + 3;
    let total = (relics.len() as u16 * step).saturating_sub(3);
    let x0 = inner.x + inner.width.saturating_sub(total) / 2;
    let top = inner.y + 4;
    let mut tip: Option<(Rect, gloam_core::relic::RelicId)> = None;
    for (slot, (i, relic)) in relics.iter().enumerate() {
        let selected = *i == cursor;
        let x = x0 + slot as u16 * step;
        let r = Rect::new(x, if selected { top } else { top + 1 }, RELIC_W, RELIC_H);
        let border = if selected {
            Style::new().fg(theme::SELECT).add_modifier(Modifier::BOLD)
        } else {
            fg(theme::GOLD)
        };
        let block = Block::bordered()
            .border_type(BorderType::Rounded)
            .border_style(border)
            .title_bottom(Line::styled(" Boss relic ", fg(theme::GOLD)).right_aligned());
        let inside = block.inner(r);
        f.render_widget(ratatui::widgets::Clear, r);
        f.render_widget(block, r);
        let mut lines = vec![
            Line::raw(""),
            Line::styled(icons::relic(*relic).to_string(), bold(theme::ACCENT)),
            Line::raw(""),
            Line::styled(relic.name().to_string(), bold(theme::TEXT)),
            Line::styled("─".repeat(inside.width as usize), fg(theme::DIM)),
        ];
        for l in crate::widgets::wrap_text(relic.description(), inside.width as usize - 2) {
            lines.push(Line::styled(l, fg(theme::TEXT)));
        }
        f.render_widget(
            Paragraph::new(lines).alignment(ratatui::layout::Alignment::Center),
            inside,
        );
        app.hits.push(HitRegion {
            rect: Rect::new(x, top, RELIC_W, RELIC_H + 1),
            hit: Hit::Choice(*i),
        });
        if selected && app.tip_ready(*i) {
            tip = Some((Rect::new(x, top, RELIC_W, RELIC_H), *relic));
        }
    }
    if let Some((anchor, relic)) = tip {
        draw_info_tooltip(
            f,
            inner,
            anchor,
            TipSide::Below,
            &format!("{} {}", icons::relic(relic), relic.name()),
            theme::ACCENT,
            relic_tooltip_lines(relic, (TIP_W - 4) as usize),
        );
    }

    // Back, as a row under the relics.
    let mut row_y = inner.bottom().saturating_sub(ROWS_PER_ENTRY + 1);
    for (i, e) in entries.iter().enumerate() {
        if matches!(e.choice, Choice::BossRelic(_)) {
            continue;
        }
        let row = Rect::new(
            inner.x + 1,
            row_y,
            inner.width.saturating_sub(2),
            ROWS_PER_ENTRY - 1,
        );
        draw_entry(f, row, e, i == cursor, app.anim.pulse(i));
        app.hits.push(HitRegion {
            rect: row,
            hit: Hit::Choice(i),
        });
        row_y += ROWS_PER_ENTRY;
    }
}

pub fn draw(f: &mut Frame, area: Rect, app: &mut App) {
    app.anim.observe_cursor(app.screen() as u8, app.cursor);
    if app.picking.is_some() {
        super::picker::draw(f, area, app);
        return;
    }
    if app.screen() == Screen::Shop {
        super::shop::draw(f, area, app);
        return;
    }
    if app.screen() == Screen::Ancient {
        super::ancient::draw(f, area, app);
        return;
    }
    let (title, head) = header(app);
    let entries = app.entries();
    let cursor = app.cursor.min(entries.len().saturating_sub(1));
    if app.screen() == Screen::Rewards && app.picking.is_none() {
        if app.choosing_relic {
            draw_relic_choice(f, area, app, &title, &entries, cursor);
        } else {
            draw_rewards(f, area, app, &title, head, &entries, cursor);
        }
        return;
    }

    let height =
        (head.len() as u16 + 3 + entries.len() as u16 * ROWS_PER_ENTRY + 2).min(area.height);
    let rect = centered(area, MENU_W, height.max(10));
    // Rest sites and shops wear their room's icon, as on the map.
    let mut heading = vec![Span::styled(format!(" {title} "), bold(theme::TEXT))];
    let room = match app.screen() {
        Screen::Rest if app.picking.is_none() => Some(gloam_core::map::NodeKind::Rest),
        Screen::Event if app.picking.is_none() => Some(gloam_core::map::NodeKind::Event),
        _ => None,
    };
    if let Some(kind) = room {
        heading.insert(
            0,
            Span::styled(
                format!(" {}", icons::room(kind)),
                bold(super::map::kind_color(kind)),
            ),
        );
    }
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(fg(theme::ACCENT))
        .title(Line::from(heading));
    let inner = block.inner(rect);
    f.render_widget(block, rect);

    let head_h = head.len() as u16 + 1;
    f.render_widget(
        Paragraph::new(head),
        Rect::new(
            inner.x + 2,
            inner.y + 1,
            inner.width.saturating_sub(4),
            head_h,
        ),
    );

    let list = Rect::new(
        inner.x + 1,
        inner.y + 1 + head_h,
        inner.width.saturating_sub(2),
        inner.height.saturating_sub(head_h + 1),
    );
    let visible = (list.height / ROWS_PER_ENTRY).max(1) as usize;
    let first = if cursor >= visible {
        cursor + 1 - visible
    } else {
        0
    };

    let mut looked_at: Option<Rect> = None;
    for (slot, (i, e)) in entries
        .iter()
        .enumerate()
        .skip(first)
        .take(visible)
        .enumerate()
    {
        let y = list.y + slot as u16 * ROWS_PER_ENTRY;
        let row = Rect::new(list.x, y, list.width, ROWS_PER_ENTRY - 1);
        draw_entry(f, row, e, i == cursor, app.anim.pulse(i));
        app.hits.push(HitRegion {
            rect: row,
            hit: Hit::Choice(i),
        });
        if i == cursor {
            looked_at = Some(row);
        }
    }
    if let (Some(row), Some(p)) = (
        looked_at,
        entries.get(cursor).map(|e| e.previews.as_slice()),
    ) && !p.is_empty()
        && app.tip_ready(cursor)
    {
        draw_previews(f, row, p);
    }
    if entries.len() > visible {
        let more = format!(" {}/{} ", cursor + 1, entries.len());
        f.render_widget(
            Paragraph::new(Line::styled(more, fg(theme::DIM))),
            Rect::new(
                rect.right().saturating_sub(10),
                rect.bottom().saturating_sub(1),
                9,
                1,
            ),
        );
    }
}

/// What the highlighted entry gives or takes, shown beside its row. One card or relic is
/// drawn on its own; an option with several things (an event's prizes) lays them out in
/// a row under it, each explained.
pub(super) fn draw_previews(f: &mut Frame, row: Rect, previews: &[Preview]) {
    if let [one] = previews
        && !matches!(one, Preview::Note(_))
    {
        draw_preview(f, row, *one);
        return;
    }
    let bounds = Rect::new(0, 1, f.area().width, f.area().height.saturating_sub(1));
    let width = (TIP_W - 4) as usize;
    // The same thing twice is one popup (or two cards).
    let mut groups: Vec<(Preview, usize)> = Vec::new();
    for p in previews {
        match groups.iter_mut().find(|(q, _)| q == p) {
            Some(g) => g.1 += 1,
            None => groups.push((*p, 1)),
        }
    }
    let tiles: Vec<(Preview, Vec<Line<'static>>, String, Color)> = groups
        .iter()
        .flat_map(|&(p, n)| match p {
            Preview::Card(_) => vec![(p, Vec::new(), String::new(), theme::TEXT); n],
            Preview::Relic(r) => vec![(
                p,
                relic_tooltip_lines(r, width),
                format!("{} {}", icons::relic(r), r.name()),
                theme::ACCENT,
            )],
            Preview::Note(g) => {
                let (title, color, lines) = note(g, n, width);
                vec![(p, lines, title, color)]
            }
        })
        .collect();
    let tile_w = |p: &Preview| {
        if matches!(p, Preview::Card(_)) {
            CARD_W
        } else {
            TIP_W
        }
    };
    let tile_h = |(p, lines, ..): &(Preview, Vec<Line<'static>>, String, Color)| {
        if matches!(p, Preview::Card(_)) {
            CARD_H
        } else {
            lines.len() as u16 + 2
        }
    };
    let total: u16 = tiles
        .iter()
        .map(|t| tile_w(&t.0) + 1)
        .sum::<u16>()
        .saturating_sub(1);
    let tallest = tiles.iter().map(tile_h).max().unwrap_or(0);
    let mut x = (row.x + 4)
        .min(bounds.right().saturating_sub(total))
        .max(bounds.x);
    let y = if row.bottom() + tallest <= bounds.bottom() {
        row.bottom()
    } else {
        row.y.saturating_sub(tallest).max(bounds.y)
    };
    let mut last_card: Option<(Rect, CardRef)> = None;
    for t in &tiles {
        let (p, lines, title, color) = t;
        match p {
            Preview::Card(card) => {
                let r = Rect::new(x, y, CARD_W, CARD_H);
                draw_card(
                    f,
                    r,
                    *card,
                    CardLook {
                        selected: false,
                        playable: true,
                    },
                    &plain_segments(*card),
                );
                last_card = Some((r, *card));
            }
            _ => {
                let anchor = Rect::new(x, y.saturating_sub(1), 1, 1);
                draw_info_tooltip(
                    f,
                    bounds,
                    anchor,
                    TipSide::Below,
                    title,
                    *color,
                    lines.clone(),
                );
            }
        }
        x += tile_w(p) + 1;
    }
    if let Some((r, card)) = last_card {
        draw_card_tooltip(f, bounds, r, TipSide::Beside, card);
    }
}

/// What an event's prize is, for the popup over it: a title, its colour and its lines.
fn note(gain: EventGain, count: usize, width: usize) -> (String, Color, Vec<Line<'static>>) {
    let text = |s: &str| -> Vec<Line<'static>> {
        crate::widgets::wrap_text(s, width)
            .into_iter()
            .map(|l| Line::styled(l, fg(theme::TEXT)))
            .collect()
    };
    match gain {
        EventGain::Gold(n) => (format!("{n} gold"), theme::GOLD, text("Spend it in shops.")),
        EventGain::Relic => (
            if count > 1 {
                format!("{count} random relics")
            } else {
                "A random relic".to_string()
            },
            theme::ACCENT,
            text(if count > 1 {
                "Ones you don't own yet, chosen the way an elite's drop is. You see which \
                 when you take them."
            } else {
                "One you don't own yet, chosen the way an elite's drop is. You see which \
                 when you take it."
            }),
        ),
        EventGain::Card(_) => (String::new(), theme::TEXT, Vec::new()),
        EventGain::Heal(p) => (
            format!("Heal {p}%"),
            theme::GOOD,
            text(&format!("Restores {p}% of your max HP, up to full.")),
        ),
        EventGain::Pick(PickKind::Upgrade) => (
            "Upgrade a card".to_string(),
            theme::SELECT,
            text("You choose a card in your deck. It becomes its upgraded version."),
        ),
        EventGain::Pick(PickKind::Remove) => (
            "Remove a card".to_string(),
            theme::SELECT,
            text(
                "You choose a card in your deck to remove for good. Eternal cards can't \
                 be chosen.",
            ),
        ),
        EventGain::Pick(PickKind::Transform) => (
            "Transform a card".to_string(),
            theme::SELECT,
            text(
                "You choose a card in your deck. It is replaced by a random card, never the same one.",
            ),
        ),
        EventGain::Fight(RoomKind::Elite) => (
            "An elite fight".to_string(),
            theme::ATTACK,
            text("The room becomes a fight against an elite, with an elite's rewards."),
        ),
        EventGain::Fight(_) => (
            "A fight".to_string(),
            theme::ATTACK,
            text("The room becomes a fight, with the usual rewards."),
        ),
    }
}

/// What the highlighted entry gives or takes, shown beside its row: a card
/// with its explanation, or a relic's.
fn draw_preview(f: &mut Frame, row: Rect, preview: Preview) {
    let bounds = Rect::new(0, 1, f.area().width, f.area().height.saturating_sub(1));
    match preview {
        Preview::Card(card) => {
            // The card sits just under the row (above it when there is no
            // room), with its explanation beside it.
            let x = (row.x + 4).min(bounds.right().saturating_sub(CARD_W));
            let y = if row.bottom() + CARD_H <= bounds.bottom() {
                row.bottom()
            } else {
                row.y.saturating_sub(CARD_H).max(bounds.y)
            };
            let r = Rect::new(x, y, CARD_W, CARD_H);
            draw_card(
                f,
                r,
                card,
                CardLook {
                    selected: false,
                    playable: true,
                },
                &plain_segments(card),
            );
            draw_card_tooltip(f, bounds, r, TipSide::Beside, card);
        }
        Preview::Note(_) => {}
        Preview::Relic(relic) => {
            let width = (TIP_W - 4) as usize;
            draw_info_tooltip(
                f,
                bounds,
                row,
                TipSide::Below,
                &format!("{} {}", icons::relic(relic), relic.name()),
                theme::ACCENT,
                relic_tooltip_lines(relic, width),
            );
        }
    }
}

/// `pulse` (0..1) brightens the highlight just after the cursor lands.
pub(super) fn draw_entry(f: &mut Frame, row: Rect, e: &Entry, selected: bool, pulse: f32) {
    let marker = if selected { "> " } else { "  " };
    let (title_style, detail_style) = if !e.enabled {
        (fg(theme::DIM), fg(theme::DIM))
    } else if selected {
        (
            Style::new()
                .fg(Color::Black)
                .bg(mix(theme::SELECT, Color::Rgb(255, 255, 255), pulse * 0.9))
                .add_modifier(Modifier::BOLD),
            fg(theme::TEXT),
        )
    } else {
        (bold(e.color), fg(theme::DIM))
    };
    let width = row.width as usize;
    let price = e.price.map(|p| format!("{p} gold")).unwrap_or_default();
    let title_len = marker.len() + e.title.chars().count();
    let pad = width.saturating_sub(title_len + price.chars().count() + 1);
    let title = Line::from(vec![
        Span::styled(format!("{marker}{}", e.title), title_style),
        Span::styled(" ".repeat(pad), title_style),
        Span::styled(
            price,
            if e.enabled {
                bold(theme::GOLD)
            } else {
                fg(theme::DIM)
            },
        ),
    ]);
    let detail = Line::styled(format!("    {}", e.detail), detail_style);
    f.render_widget(Paragraph::new(vec![title, detail]), row);
}
