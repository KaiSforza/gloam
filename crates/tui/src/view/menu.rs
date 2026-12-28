//! Vertical menus: ancients, rewards, rest sites, shops, card pickers and the
//! act-complete / game-over screens.

use crate::anim::mix;
use crate::app::{App, Hit, HitRegion};
use crate::art::Pose as CharacterPose;
use crate::icons;
use crate::theme::{self, bold, fg};
use crate::view::pick_title;
use crate::widgets::{
    CARD_H, CARD_W, CardLook, TIP_W, TipSide, Tone, centered, draw_card, draw_card_tooltip,
    draw_info_tooltip, plain_segments, player_lines_posed, relic_tooltip_lines,
};
use gloam_core::card::CardRef;
use gloam_core::event_room::{Gain as EventGain, PickKind};
use gloam_core::rewards::RoomKind;
use gloam_core::run::Run;
use gloam_middle::command::Command;
use gloam_middle::entry::{Entry, Preview};
use gloam_middle::session::Screen;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Paragraph};

const ROWS_PER_ENTRY: u16 = 3;
const MENU_W: u16 = 100;
const REWARDS_W: u16 = 144;

fn header(app: &App) -> (String, Vec<Line<'static>>) {
    let run: &Run = &app.session.run;
    if let Some(pick) = app.session.picking {
        return (
            pick_title(pick).to_string(),
            vec![Line::styled("Esc or Back to cancel.", fg(theme::DIM))],
        );
    }
    match app.session.screen() {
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
                if run.mode == gloam_core::run::RunMode::Quick {
                    format!("Deck {} cards", run.deck.len())
                } else {
                    format!("Gold {}   Deck {} cards", run.gold, run.deck.len())
                },
                fg(theme::GOLD),
            )],
        ),
        Screen::QuickShop => {
            let taken = match &run.room {
                Some(gloam_core::run::Room::QuickShop(shop)) => shop.taken,
                _ => 0,
            };
            (
                "The free shop".to_string(),
                vec![Line::styled(
                    format!(
                        "Nothing costs gold. Take {} offers: {taken} taken.",
                        gloam_core::quick::SHOP_PICKS
                    ),
                    fg(theme::GOLD),
                )],
            )
        }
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
                    {
                        let n = run.bosses_to_win();
                        let (bosses, have) = if n == 1 {
                            ("boss", "has")
                        } else {
                            ("bosses", "have")
                        };
                        format!("{n} {bosses} {have} fallen. The Mire loosens its grip for good.")
                    },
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
        | Screen::History
        // The pool is a grid of its own, drawn without this header.
        | Screen::QuickPool => (String::new(), Vec::new()),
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
            gloam_core::score::format_time(app.session.run_ms / 1000),
            app.session.run.stats.rooms,
            app.session.run.deck.len()
        ),
        fg(theme::DIM),
    ));
    lines
}

/// Rewards: a short list (gold, a way to choose a card, the relic) with the way out always
/// at the bottom. Choosing a card opens a picker over it, with the cards as real cards.
fn draw_rewards(
    f: &mut Frame,
    area: Rect,
    app: &mut App,
    title: &str,
    head: Vec<Line<'static>>,
    entries: &[Entry],
    cursor: usize,
) {
    let picking = app.session.cards_open();
    // The spoils themselves, whether or not the picker is open over them.
    let menu: Vec<Entry> = if picking {
        app.session.reward_entries(false)
    } else {
        entries.to_vec()
    };
    // Room for the list and the way out, and for the picker over it.
    let want = (menu.len() as u16 * ROWS_PER_ENTRY + 6).max(CARD_H + 11);
    // Wide enough to leave room beside the cards for the card's tooltip.
    let rect = centered(area, REWARDS_W, want.min(area.height));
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

    // The list from the top; the last entry (the way out) is pinned to the bottom.
    let mut looked_at: Option<(usize, Rect)> = None;
    let last = menu.len().saturating_sub(1);
    for (i, e) in menu.iter().enumerate() {
        let y = if i == last {
            inner.bottom().saturating_sub(ROWS_PER_ENTRY)
        } else {
            inner.y + 3 + i as u16 * ROWS_PER_ENTRY
        };
        if y + ROWS_PER_ENTRY > inner.bottom() {
            break;
        }
        let row = Rect::new(
            inner.x + 1,
            y,
            inner.width.saturating_sub(2),
            ROWS_PER_ENTRY - 1,
        );
        // Under the picker nothing is selected or clickable.
        let selected = !picking && i == cursor;
        draw_entry(f, row, e, selected, app.anim.pulse(i));
        if !picking {
            app.hits.push(HitRegion {
                rect: row,
                hit: Hit::Choice(i),
            });
            if selected {
                looked_at = Some((i, row));
            }
        }
    }
    if let Some((i, row)) = looked_at
        && let Some(p) = entries.get(i).map(|e| e.previews.as_slice())
        && !p.is_empty()
        && app.tip_ready(i)
    {
        draw_previews(f, row, p);
    }
    if picking {
        draw_card_picker(f, inner, app, entries, cursor);
    }
}

/// The card choices as real cards in a popup over the spoils, with a way back below them.
fn draw_card_picker(f: &mut Frame, inner: Rect, app: &mut App, entries: &[Entry], cursor: usize) {
    let cards: Vec<(usize, CardRef)> = entries
        .iter()
        .enumerate()
        .filter_map(|(i, e)| match e.choice {
            Command::RewardCard(n) => app
                .session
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
    let w = (total + 8).max(40);
    let h = CARD_H + 7;
    let pop = centered(inner, w.min(inner.width), h.min(inner.height));
    f.render_widget(ratatui::widgets::Clear, pop);
    let block = Block::bordered()
        .border_type(BorderType::Thick)
        .border_style(bold(theme::SELECT))
        .title(Line::styled(" Choose a card ", bold(theme::TEXT)));
    let inside = block.inner(pop);
    f.render_widget(block, pop);

    let x0 = inside.x + inside.width.saturating_sub(total) / 2;
    let card_y = inside.y + 1;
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

    // The way back, under the cards.
    if let Some((i, e)) = entries
        .iter()
        .enumerate()
        .find(|(_, e)| e.choice == Command::CloseCards)
    {
        let row = Rect::new(
            inside.x + 1,
            inside.bottom().saturating_sub(ROWS_PER_ENTRY),
            inside.width.saturating_sub(2),
            ROWS_PER_ENTRY - 1,
        );
        draw_entry(f, row, e, i == cursor, app.anim.pulse(i));
        app.hits.push(HitRegion {
            rect: row,
            hit: Hit::Choice(i),
        });
    }

    // Explain the highlighted card in a popup to the right of the whole row.
    if let Some(card) = tip {
        let last = Rect::new(x0 + total.saturating_sub(CARD_W), card_y, CARD_W, CARD_H);
        draw_card_tooltip(f, inner, last, TipSide::Beside, card);
    }
}

pub fn draw(f: &mut Frame, area: Rect, app: &mut App) {
    app.anim
        .observe_cursor(app.session.screen() as u8, app.cursor);
    if app.session.picking.is_some() {
        super::picker::draw(f, area, app);
        return;
    }
    if app.session.screen() == Screen::Shop {
        super::shop::draw(f, area, app);
        return;
    }
    if app.session.screen() == Screen::Ancient {
        super::ancient::draw(f, area, app);
        return;
    }
    if app.session.screen() == Screen::QuickPool {
        super::quick_pool::draw(f, area, app);
        return;
    }
    let (title, head) = header(app);
    let entries = app.session.entries();
    let cursor = app.cursor.min(entries.len().saturating_sub(1));
    if app.session.screen() == Screen::Rewards && app.session.picking.is_none() {
        draw_rewards(f, area, app, &title, head, &entries, cursor);
        return;
    }

    let height =
        (head.len() as u16 + 3 + entries.len() as u16 * ROWS_PER_ENTRY + 2).min(area.height);
    let mut rect = centered(area, MENU_W, height.max(10));
    // You are there too, off to the left of the menu, in the pose the place calls for.
    let pose = match app.session.screen() {
        Screen::Rest => Some(CharacterPose::Resting),
        Screen::Event => Some(CharacterPose::Talking),
        Screen::ActComplete | Screen::Victory => Some(CharacterPose::Victory),
        Screen::GameOver => Some(CharacterPose::Defeated),
        _ => None,
    };
    if let Some(pose) = pose {
        rect = draw_figure(
            f,
            area,
            rect,
            app.session.run.character,
            pose,
            app.anim.clock(),
        );
    }
    // Rest sites and shops wear their room's icon, as on the map.
    let mut heading = vec![Span::styled(format!(" {title} "), bold(theme::TEXT))];
    let room = match app.session.screen() {
        Screen::Rest if app.session.picking.is_none() => Some(gloam_core::map::NodeKind::Rest),
        Screen::Event if app.session.picking.is_none() => Some(gloam_core::map::NodeKind::Event),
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

/// Draw the character in `pose` to the left of the menu `rect`, with its feet on the
/// menu's bottom edge, and slide the menu right to make room so the two are centred
/// together. Returns where the menu is now. With no room it leaves everything alone.
fn draw_figure(
    f: &mut Frame,
    area: Rect,
    rect: Rect,
    character: gloam_core::character::Character,
    pose: CharacterPose,
    flame: Option<u64>,
) -> Rect {
    const GAP: u16 = 3;
    let frame = crate::art::frame(character, pose);
    let width = frame
        .art
        .iter()
        .map(|row| row.chars().count())
        .max()
        .unwrap_or(0) as u16;
    let pair = width + GAP + rect.width;
    if width == 0 || area.width < pair {
        return rect;
    }
    let left = area.x + (area.width - pair) / 2;
    let rows = frame.art.len() as u16;
    let top = rect.bottom().saturating_sub(rows).max(area.y);
    let shown = (rect.bottom() - top) as usize;
    let lines: Vec<Line<'static>> = player_lines_posed(character, pose, Tone::Normal, false, flame)
        .into_iter()
        .skip(frame.art.len().saturating_sub(shown))
        .collect();
    f.render_widget(
        Paragraph::new(lines),
        Rect::new(left, top, width, shown as u16),
    );
    Rect::new(left + width + GAP, rect.y, rect.width, rect.height)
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
        EventGain::GrayChoice => (
            "Choose 1 of 3 gray cards".to_string(),
            theme::CARD_GRAY,
            text(
                "Three different gray cards are shown, as after a fight. Pick one for your \
                 deck, or none. Gray cards belong to no character.",
            ),
        ),
        EventGain::GrayRandom { count, rare_only } => {
            let kind = if rare_only { "rare gray" } else { "gray" };
            let (title, body) = if count == 1 {
                (
                    format!("1 random {kind} card"),
                    format!("One {kind} card, chosen at random, joins your deck at once."),
                )
            } else {
                (
                    format!("{count} random {kind} cards"),
                    format!(
                        "{count} different {kind} cards, chosen at random, join your deck at \
                         once."
                    ),
                )
            };
            (title, theme::CARD_GRAY, text(&body))
        }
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
            let lines = relic_tooltip_lines(relic, width);
            // Under the row, or above it when there is no room: never over its text.
            let side = if row.bottom() + lines.len() as u16 + 2 <= bounds.bottom() {
                TipSide::Below
            } else {
                TipSide::Above
            };
            draw_info_tooltip(
                f,
                bounds,
                row,
                side,
                &format!("{} {}", icons::relic(relic), relic.name()),
                theme::ACCENT,
                lines,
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
        (bold(theme::tone_color(e.color)), fg(theme::DIM))
    };
    let width = row.width as usize;
    let price = e.price.map(|p| format!("{p} gold")).unwrap_or_default();
    let full_title = e.full_title(&icons::entry_icon);
    let title_len = marker.len() + full_title.chars().count();
    let pad = width.saturating_sub(title_len + price.chars().count() + 1);
    // An icon with a color of its own keeps it, unless the row is highlighted or dimmed.
    let lead = match e.icon_color {
        Some(color) if e.enabled && !selected => full_title.chars().next().map(|c| (c, color)),
        _ => None,
    };
    let mut title_spans = match lead {
        Some((icon, color)) => vec![
            Span::styled(marker, title_style),
            Span::styled(icon.to_string(), bold(theme::tone_color(color))),
            Span::styled(full_title[icon.len_utf8()..].to_string(), title_style),
        ],
        None => vec![Span::styled(format!("{marker}{full_title}"), title_style)],
    };
    title_spans.push(Span::styled(" ".repeat(pad), title_style));
    title_spans.push(Span::styled(
        price,
        if e.enabled {
            bold(theme::GOLD)
        } else {
            fg(theme::DIM)
        },
    ));
    let title = Line::from(title_spans);
    let detail = Line::styled(format!("    {}", e.detail), detail_style);
    f.render_widget(Paragraph::new(vec![title, detail]), row);
}
