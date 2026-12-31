//! The shop: the player on the left, the stock in a grid, and on the right the
//! relics, a crossed-out box for card removal and a wonky cash register.

use crate::app::{App, Hit, HitRegion};
use crate::art::Pose;
use crate::icons;
use crate::theme::{self, bold, fg};
use crate::widgets::{
    CARD_H, CARD_W, CardLook, TIP_W, TipSide, Tone, centered, draw_card, draw_card_tooltip,
    draw_info_tooltip, incense_tooltip_lines, plain_segments, player_lines_posed,
    relic_tooltip_lines, wrap_text,
};
use gloam_core::map::NodeKind;
use gloam_core::run::{Room, Run};
use gloam_core::shop::{Shop, removal_price};
use gloam_middle::command::Command;
use ratatui::Frame;
use ratatui::layout::{Alignment, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Clear, Paragraph};

const W: u16 = 148;
const H: u16 = 36;
/// Where things stand, from the frame's top left.
const CARDS_X: u16 = 25;
/// Five cards, a column apart, end before the relics at RELICS_X.
const CARD_STEP: u16 = CARD_W + 1;
const TOP: u16 = 2;
const TILE_W: u16 = 16;
const TILE_H: u16 = 5;
/// A tile with its name and price under it.
const SLOT_H: u16 = TILE_H + 2;
const RELICS_X: u16 = 110;
const INCENSE_X: u16 = 27;
const INCENSE_Y: u16 = 20;
/// The gray cards stand right of the incense, on the same row.
const GRAY_X: u16 = 62;
const GRAY_Y: u16 = INCENSE_Y;
const REMOVAL_X: u16 = 119;
const REMOVAL_Y: u16 = 11;
const REGISTER_X: u16 = 110;
const REGISTER_Y: u16 = 19;
const REGISTER_W: u16 = 34;
const REGISTER_H: u16 = 13;
const FLOOR_Y: u16 = 32;
const RECEIPT_X: u16 = 74;
const RECEIPT_W: usize = 30;
const RECEIPT_BOTTOM: u16 = 31;

/// The frame's rect, with helpers to put things at positions inside it.
struct Stage {
    fr: Rect,
}

impl Stage {
    fn rect(&self, x: u16, y: u16, w: u16, h: u16) -> Rect {
        Rect::new(self.fr.x + x, self.fr.y + y, w, h)
    }

    fn text(&self, f: &mut Frame, x: u16, y: u16, s: &str, style: Style) {
        let w = s.chars().count() as u16;
        f.render_widget(
            Paragraph::new(Line::styled(s.to_string(), style)),
            self.rect(x, y, w, 1),
        );
    }

    fn centered(&self, f: &mut Frame, x: u16, y: u16, w: u16, s: &str, style: Style) {
        f.render_widget(
            Paragraph::new(Line::styled(s.to_string(), style)).alignment(Alignment::Center),
            self.rect(x, y, w, 1),
        );
    }

    /// A price, centered in `w` columns; red when it can't be paid.
    /// A marked-down price also shows what it was, struck through, after a SALE tag.
    fn price(&self, f: &mut Frame, x: u16, y: u16, w: u16, price: Price, affordable: bool) {
        let style = if affordable {
            bold(theme::GOLD)
        } else {
            bold(theme::BAD)
        };
        let mut spans = vec![Span::styled(
            format!("{} {}", icons::GOLD, price.now),
            style,
        )];
        if let Some(was) = price.was {
            spans.insert(0, Span::styled("SALE ", bold(theme::GOOD)));
            spans.push(Span::styled(" ", fg(theme::DIM)));
            spans.push(Span::styled(
                format!("{was}"),
                fg(theme::DIM).add_modifier(Modifier::CROSSED_OUT),
            ));
        }
        f.render_widget(
            Paragraph::new(Line::from(spans)).alignment(Alignment::Center),
            self.rect(x, y, w, 1),
        );
    }
}

/// What something costs now, and what it cost before it was marked down.
#[derive(Clone, Copy)]
struct Price {
    now: i32,
    was: Option<i32>,
}

impl Price {
    fn of<T>(item: &gloam_core::shop::ShopItem<T>) -> Price {
        Price {
            now: item.price,
            was: item.was,
        }
    }
    fn plain(now: i32) -> Price {
        Price { now, was: None }
    }
}

/// Whether the entry at `idx` can be taken: the session says (for a shop, that it is not sold and
/// can be paid for).
fn open(entries: &[gloam_middle::entry::Entry], idx: usize) -> bool {
    entries.get(idx).is_some_and(|e| e.enabled)
}

/// The index of the entry for `choice`.
fn index_of(entries: &[gloam_middle::entry::Entry], choice: Command) -> usize {
    entries.iter().position(|e| e.choice == choice).unwrap_or(0)
}

/// A bordered tile: an icon, or a big cross for something that is not there.
fn tile(
    f: &mut Frame,
    rect: Rect,
    icon: Option<char>,
    color: ratatui::style::Color,
    selected: bool,
) {
    let (kind, border) = if selected {
        (BorderType::Double, bold(theme::SELECT))
    } else {
        (BorderType::Rounded, fg(color))
    };
    let block = Block::bordered().border_type(kind).border_style(border);
    let inner = block.inner(rect);
    f.render_widget(block, rect);
    let body = match icon {
        Some(c) => vec![Line::raw(""), Line::styled(c.to_string(), bold(color))],
        None => vec![
            Line::styled("╲     ╱", bold(color)),
            Line::styled("╳", bold(color)),
            Line::styled("╱     ╲", bold(color)),
        ],
    };
    f.render_widget(Paragraph::new(body).alignment(Alignment::Center), inner);
}

/// What stood in a slot, now sold: a dashed outline.
fn sold_slot(f: &mut Frame, rect: Rect, selected: bool) {
    let style = if selected {
        bold(theme::SELECT)
    } else {
        fg(theme::DIM)
    };
    let w = rect.width as usize;
    let mut lines = vec![Line::styled(format!("╭{}╮", "┄".repeat(w - 2)), style)];
    for _ in 2..rect.height {
        lines.push(Line::styled(format!("┆{}┆", " ".repeat(w - 2)), style));
    }
    lines.push(Line::styled(format!("╰{}╯", "┄".repeat(w - 2)), style));
    f.render_widget(Paragraph::new(lines), rect);
    f.render_widget(
        Paragraph::new(Line::styled("SOLD", fg(theme::DIM))).alignment(Alignment::Center),
        Rect::new(rect.x, rect.y + rect.height / 2, rect.width, 1),
    );
}

/// What each region needs: the stage, the session's entries, the cursor, the shop and the hit
/// regions found so far.
struct Ctx<'a> {
    st: &'a Stage,
    entries: &'a [gloam_middle::entry::Entry],
    cursor: usize,
    shop: &'a Shop,
    regions: Vec<(Rect, usize)>,
}

/// The stock: real cards, with the price under each.
fn draw_wares(f: &mut Frame, cx: &mut Ctx) {
    let st = cx.st;
    for (i, item) in cx.shop.cards.iter().enumerate() {
        let x = CARDS_X + i as u16 * CARD_STEP;
        let idx = index_of(cx.entries, Command::BuyCard(i));
        let rect = st.rect(x, TOP, CARD_W, CARD_H);
        let selected = idx == cx.cursor;
        if item.sold {
            sold_slot(f, rect, selected);
        } else {
            let affordable = open(cx.entries, idx);
            draw_card(
                f,
                rect,
                item.item,
                CardLook {
                    selected,
                    playable: affordable,
                },
                &plain_segments(item.item),
            );
            st.price(f, x, TOP + CARD_H, CARD_W, Price::of(item), affordable);
        }
        cx.regions.push((st.rect(x, TOP, CARD_W, CARD_H + 1), idx));
    }
}

/// The relics, to the right: an icon, then its name, then its price.
fn draw_relics(f: &mut Frame, cx: &mut Ctx) {
    let st = cx.st;
    for (j, item) in cx.shop.relics.iter().enumerate() {
        let x = RELICS_X + j as u16 * (TILE_W + 1);
        let idx = index_of(cx.entries, Command::BuyRelic(j));
        let rect = st.rect(x, TOP, TILE_W, TILE_H);
        if item.sold {
            sold_slot(f, rect, idx == cx.cursor);
        } else {
            // Like the cards, what can't be paid for is grayed out.
            let affordable = open(cx.entries, idx);
            let (color, name) = if affordable {
                (theme::ACCENT, bold(theme::TEXT))
            } else {
                (theme::DIM, fg(theme::DIM))
            };
            tile(
                f,
                rect,
                Some(icons::relic(item.item)),
                color,
                idx == cx.cursor,
            );
            st.centered(f, x, TOP + TILE_H, TILE_W, item.item.name(), name);
            st.price(f, x, TOP + TILE_H + 1, TILE_W, Price::of(item), affordable);
        }
        cx.regions.push((st.rect(x, TOP, TILE_W, SLOT_H), idx));
    }
}

/// The incense, under the cards: the same sort of tile.
fn draw_incense(f: &mut Frame, cx: &mut Ctx) {
    let st = cx.st;
    for (j, item) in cx.shop.incense.iter().enumerate() {
        let x = INCENSE_X + j as u16 * (TILE_W + 1);
        let idx = index_of(cx.entries, Command::BuyIncense(j));
        let rect = st.rect(x, INCENSE_Y, TILE_W, TILE_H);
        if item.sold {
            sold_slot(f, rect, idx == cx.cursor);
        } else {
            let affordable = open(cx.entries, idx);
            let (color, name) = if affordable {
                (theme::incense_color(item.item), bold(theme::TEXT))
            } else {
                (theme::DIM, fg(theme::DIM))
            };
            tile(
                f,
                rect,
                Some(icons::incense(item.item)),
                color,
                idx == cx.cursor,
            );
            st.centered(f, x, INCENSE_Y + TILE_H, TILE_W, item.item.name(), name);
            st.price(
                f,
                x,
                INCENSE_Y + TILE_H + 1,
                TILE_W,
                Price::of(item),
                affordable,
            );
        }
        cx.regions
            .push((st.rect(x, INCENSE_Y, TILE_W, SLOT_H), idx));
    }
}

/// The gray cards, on the row below the cards, beside the incense: small tiles.
fn draw_gray_shelf(f: &mut Frame, cx: &mut Ctx) {
    let st = cx.st;
    let gray_w = gray_tile_w(cx.shop.gray.len());
    for (j, item) in cx.shop.gray.iter().enumerate() {
        let x = gray_x(j, gray_w);
        let idx = index_of(cx.entries, Command::BuyGray(j));
        let rect = st.rect(x, GRAY_Y, gray_w, TILE_H);
        if item.sold {
            sold_slot(f, rect, idx == cx.cursor);
        } else {
            let affordable = open(cx.entries, idx);
            draw_gray_tile(f, rect, item.item, affordable, idx == cx.cursor);
            st.price(f, x, GRAY_Y + TILE_H, gray_w, Price::of(item), affordable);
        }
        cx.regions
            .push((st.rect(x, GRAY_Y, gray_w, TILE_H + 1), idx));
    }
}

/// Card removal: a box with a cross through it.
fn draw_removal(f: &mut Frame, cx: &mut Ctx) {
    let st = cx.st;
    let idx = index_of(cx.entries, Command::ShopRemoval);
    let can = open(cx.entries, idx);
    let rect = st.rect(REMOVAL_X, REMOVAL_Y, TILE_W, TILE_H);
    if cx.shop.removal_used {
        sold_slot(f, rect, idx == cx.cursor);
    } else {
        let color = if can { theme::TEXT } else { theme::DIM };
        tile(f, rect, None, color, idx == cx.cursor);
        st.centered(
            f,
            REMOVAL_X,
            REMOVAL_Y + TILE_H,
            TILE_W,
            "Remove a card",
            bold(theme::TEXT),
        );
        st.price(
            f,
            REMOVAL_X,
            REMOVAL_Y + TILE_H + 1,
            TILE_W,
            Price::plain(cx.shop.removal_price),
            can,
        );
    }
    cx.regions
        .push((st.rect(REMOVAL_X, REMOVAL_Y, TILE_W, SLOT_H), idx));
}

/// The floor, the player on it and their gold.
fn draw_floor(f: &mut Frame, st: &Stage, app: &App) {
    st.text(f, 1, FLOOR_Y, &"▔".repeat(W as usize - 2), fg(theme::DIM));
    for (i, l) in [
        "╭──────────────╮",
        "│ \"Hm. Shiny.\" │",
        "╰─╮╭───────────╯",
        "  ╰╯",
    ]
    .iter()
    .enumerate()
    {
        st.text(f, 4, 17 + i as u16, l, fg(theme::DIM));
    }
    // Only a bust fits here: the head and the hand holding out a coin.
    let shopper = player_lines_posed(
        app.session.run.character,
        Pose::Shopping,
        Tone::Normal,
        false,
        app.anim.clock(),
    );
    f.render_widget(
        Paragraph::new(shopper.into_iter().skip(2).collect::<Vec<_>>()),
        st.rect(2, FLOOR_Y - 9, 20, 9),
    );
    st.centered(
        f,
        3,
        FLOOR_Y + 1,
        18,
        &format!("{} {} gold", icons::GOLD, app.session.run.gold),
        bold(theme::GOLD),
    );
}

/// Leaving, and the keys.
fn draw_leave(f: &mut Frame, cx: &mut Ctx) {
    let st = cx.st;
    let leave = index_of(cx.entries, Command::Leave);
    let leave_style = if leave == cx.cursor {
        Style::new()
            .fg(ratatui::style::Color::Black)
            .bg(theme::SELECT)
            .add_modifier(Modifier::BOLD)
    } else {
        bold(theme::TEXT)
    };
    let leave_rect = st.rect(W - 16, FLOOR_Y + 1, 12, 1);
    f.render_widget(
        Paragraph::new(Line::styled("  Leave ▸   ", leave_style)),
        leave_rect,
    );
    cx.regions.push((leave_rect, leave));
    st.text(
        f,
        3,
        FLOOR_Y + 2,
        "←/→ choose   Enter buy   d deck",
        fg(theme::DIM),
    );
}

/// What the thing looked at is.
fn draw_tooltip(f: &mut Frame, cx: &Ctx, run: &Run) {
    let st = cx.st;
    let shop = cx.shop;
    let gold = run.gold;
    let Some(e) = cx.entries.get(cx.cursor) else {
        return;
    };
    let bounds = Rect::new(0, 1, f.area().width, f.area().height.saturating_sub(1));
    match e.choice {
        Command::BuyCard(i) => {
            if let Some(item) = shop.cards.get(i).filter(|it| !it.sold) {
                let x = CARDS_X + i as u16 * CARD_STEP;
                let anchor = st.rect(x, TOP, CARD_W, CARD_H + 1);
                draw_card_tooltip(f, bounds, anchor, TipSide::Beside, item.item);
            }
        }
        Command::BuyRelic(j) => {
            if let Some(item) = shop.relics.get(j).filter(|it| !it.sold) {
                let x = RELICS_X + j as u16 * (TILE_W + 1);
                let mut lines = relic_tooltip_lines(item.item, (TIP_W - 4) as usize);
                lines.push(Line::raw(""));
                lines.extend(price_lines(Price::of(item), gold));
                draw_info_tooltip(
                    f,
                    bounds,
                    st.rect(x, TOP, TILE_W, SLOT_H),
                    TipSide::Beside,
                    &format!("{} {}", icons::relic(item.item), item.item.name()),
                    theme::ACCENT,
                    lines,
                );
            }
        }
        Command::BuyIncense(j) => {
            if let Some(item) = shop.incense.get(j).filter(|it| !it.sold) {
                let x = INCENSE_X + j as u16 * (TILE_W + 1);
                let mut lines = incense_tooltip_lines(item.item, (TIP_W - 4) as usize);
                lines.pop();
                lines.push(Line::raw(""));
                lines.extend(price_lines(Price::of(item), gold));
                draw_info_tooltip(
                    f,
                    bounds,
                    st.rect(x, INCENSE_Y, TILE_W, SLOT_H),
                    TipSide::Beside,
                    &format!("{} {}", icons::incense(item.item), item.item.name()),
                    theme::incense_color(item.item),
                    lines,
                );
            }
        }
        Command::BuyGray(j) => {
            if let Some(item) = shop.gray.get(j).filter(|it| !it.sold) {
                let w = gray_tile_w(shop.gray.len());
                let anchor = st.rect(gray_x(j, w), GRAY_Y, w, TILE_H + 1);
                draw_card_tooltip(f, bounds, anchor, TipSide::Beside, item.item);
            }
        }
        Command::ShopRemoval => {
            draw_info_tooltip(
                f,
                bounds,
                st.rect(REMOVAL_X, REMOVAL_Y, TILE_W, SLOT_H),
                TipSide::Beside,
                "Remove a card",
                theme::TEXT,
                removal_lines(run, shop),
            );
        }
        Command::Register => draw_receipt(f, st, run, shop),
        _ => {}
    }
}

pub fn draw(f: &mut Frame, area: Rect, app: &mut App) {
    let Some(Room::Shop(shop)) = app.session.run.room.clone() else {
        return;
    };
    let entries = app.session.entries();
    let cursor = app.cursor.min(entries.len().saturating_sub(1));
    let st = Stage {
        fr: centered(area, W, H.min(area.height)),
    };

    f.render_widget(Clear, st.fr);
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(fg(theme::ACCENT))
        .title(Line::from(vec![
            Span::styled(
                format!(" {}", icons::room(NodeKind::Shop)),
                bold(super::map::kind_color(NodeKind::Shop)),
            ),
            Span::styled(" The Peddler ", bold(theme::TEXT)),
        ]));
    f.render_widget(block, st.fr);

    let mut cx = Ctx {
        st: &st,
        entries: &entries,
        cursor,
        shop: &shop,
        regions: Vec::new(),
    };
    draw_wares(f, &mut cx);
    draw_relics(f, &mut cx);
    draw_incense(f, &mut cx);
    draw_gray_shelf(f, &mut cx);
    draw_removal(f, &mut cx);

    // The register.
    let reg = index_of(&entries, Command::Register);
    draw_register(f, &st, app.session.run.stats.spent, reg == cursor);
    cx.regions
        .push((st.rect(REGISTER_X, REGISTER_Y, REGISTER_W, REGISTER_H), reg));

    draw_floor(f, &st, app);
    draw_leave(f, &mut cx);

    for (rect, i) in std::mem::take(&mut cx.regions) {
        app.hits.push(HitRegion {
            rect,
            hit: Hit::Choice(i),
        });
    }

    if app.tip_ready(cursor) {
        draw_tooltip(f, &cx, &app.session.run);
    }
}

/// A gray card's tile: wide enough for two, narrower to fit four before the register.
fn gray_tile_w(count: usize) -> u16 {
    if count > 2 { 11 } else { TILE_W }
}

fn gray_x(j: usize, w: u16) -> u16 {
    GRAY_X + j as u16 * (w + 1)
}

/// A card as a small tile: its name, and what it costs to play, in its kind's color.
fn draw_gray_tile(f: &mut Frame, rect: Rect, card: gloam_core::card::CardRef, ok: bool, sel: bool) {
    let def = card.def();
    let color = if ok {
        theme::kind_color(def.kind)
    } else {
        theme::DIM
    };
    let (kind, border) = if sel {
        (BorderType::Double, bold(theme::SELECT))
    } else {
        (BorderType::Rounded, fg(color))
    };
    let block = Block::bordered().border_type(kind).border_style(border);
    let inner = block.inner(rect);
    f.render_widget(block, rect);
    let name_style = if ok {
        bold(theme::TEXT)
    } else {
        fg(theme::DIM)
    };
    let mut lines: Vec<Line> = wrap_text(&def.display_name(), inner.width as usize)
        .into_iter()
        .take(2)
        .map(|l| Line::styled(l, name_style))
        .collect();
    while lines.len() < 2 {
        lines.push(Line::raw(""));
    }
    lines.push(Line::styled(format!("[{}]", def.cost_label()), bold(color)));
    f.render_widget(Paragraph::new(lines).alignment(Alignment::Center), inner);
}

/// "Price 250", and how short you are when you can't pay it.
fn price_lines(price: Price, gold: i32) -> Vec<Line<'static>> {
    let mut spans = vec![
        Span::styled("Price  ", fg(theme::DIM)),
        Span::styled(format!("{} {}", icons::GOLD, price.now), bold(theme::GOLD)),
    ];
    if let Some(was) = price.was {
        spans.push(Span::styled(
            format!("  {was}"),
            fg(theme::DIM).add_modifier(Modifier::CROSSED_OUT),
        ));
    }
    let mut lines = vec![Line::from(spans)];
    if gold < price.now {
        lines.push(Line::styled(
            format!("Short by {} gold.", price.now - gold),
            bold(theme::BAD),
        ));
    }
    lines
}

fn removal_lines(run: &Run, shop: &Shop) -> Vec<Line<'static>> {
    let width = (TIP_W - 4) as usize;
    let mut lines: Vec<Line<'static>> = wrap_text("Pay to remove a card from your deck.", width)
        .into_iter()
        .map(|l| Line::styled(l, fg(theme::TEXT)))
        .collect();
    lines.push(Line::raw(""));
    if shop.removal_used {
        lines.push(Line::styled(
            "Done here: one removal per shop.",
            fg(theme::DIM),
        ));
    } else {
        lines.extend(price_lines(Price::plain(shop.removal_price), run.gold));
    }
    lines.push(Line::raw(""));
    let step = removal_price(1) - removal_price(0);
    let next = removal_price(run.removals + 1 - shop.removal_used as u32);
    for l in wrap_text(
        &format!("Each removal costs {step} more than the last. The next one is {next}."),
        width,
    ) {
        lines.push(Line::styled(l, fg(theme::TEXT)));
    }
    lines.push(Line::styled(
        format!("Removed so far this run: {}", run.removals),
        fg(theme::DIM),
    ));
    lines
}

/// The wonky cash register. Its display counts the gold spent at shops.
fn draw_register(f: &mut Frame, st: &Stage, spent: u32, selected: bool) {
    let (top, side_l, side_r, bottom) = if selected {
        ("╔═════════════╗", '║', '║', "╚══╤═══════╤══╝")
    } else {
        ("╭─────────────╮", '│', '│', "╰──┬───────┬──╯")
    };
    let body = fg(theme::TEXT);
    let shown = format!(" ▐ {} {:>5} ▌ ", icons::GOLD, spent.min(99_999));
    let lines: Vec<Line<'static>> = vec![
        Line::styled("        spent at shops", fg(theme::DIM)),
        Line::styled(format!("        {top}"), body),
        Line::from(vec![
            Span::styled(format!("        {side_l}"), body),
            Span::styled(shown, bold(theme::GOLD)),
            Span::styled(side_r.to_string(), body),
        ]),
        Line::styled(format!("        {bottom}"), body),
        Line::styled("  ╭────────┴───────┴─────────╮", body),
        Line::styled(" ╱ ▄▄ ▄▄ ▄▄ ▄▄ ▄▄    ▄▄▄▄▄   ╲", body),
        Line::styled("│  ▀▀ ▀▀ ▀▀ ▀▀ ▀▀    ▀▀▀▀▀    │", body),
        Line::from(vec![
            Span::styled("│  ▄▄ ▄▄ ▄▄ ▄▄ ▄▄     ", body),
            Span::styled("◉  ◉", bold(theme::BLOCK)),
            Span::styled("    │", body),
        ]),
        Line::styled("╰╮ ▀▀ ▀▀ ▀▀ ▀▀ ▀▀              ╭╯", body),
        Line::styled(" │▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔▔│", body),
        Line::styled(" ╰──╮ ╭──────────────────╮ ╭──╯", body),
        Line::styled(
            format!("    ╰─╯  ░ {c} {c} {c} {c} {c} ░   ╰─╯", c = icons::GOLD),
            fg(theme::GOLD),
        ),
        Line::styled("         ╰──────────────╯", body),
    ];
    f.render_widget(
        Paragraph::new(lines),
        st.rect(REGISTER_X, REGISTER_Y, REGISTER_W, REGISTER_H),
    );
}

/// The slip the register prints: what was bought here, and the totals.
fn draw_receipt(f: &mut Frame, st: &Stage, run: &Run, shop: &Shop) {
    let inner = RECEIPT_W - 2;
    let row = |left: &str, right: String| -> String {
        let left: String = left.chars().take(19).collect();
        format!("│ {left:<19}{right:>7} │")
    };
    let mid = |s: &str| -> String {
        let pad = inner.saturating_sub(s.chars().count());
        format!("│{}{s}{}│", " ".repeat(pad / 2), " ".repeat(pad - pad / 2))
    };

    let mut bought: Vec<(String, i32)> = Vec::new();
    for it in shop.cards.iter().filter(|it| it.sold) {
        bought.push((it.item.def().display_name(), it.price));
    }
    for it in shop.gray.iter().filter(|it| it.sold) {
        bought.push((it.item.def().display_name(), it.price));
    }
    for it in shop.relics.iter().filter(|it| it.sold) {
        bought.push((it.item.name().to_string(), it.price));
    }
    if shop.removal_used {
        bought.push(("Card removal".to_string(), shop.removal_price));
    }
    let here: i32 = bought.iter().map(|(_, p)| p).sum();

    let dashes = format!("│ {}  │", "- ".repeat(13).trim_end());
    let mut rows = vec![
        "╱╲".repeat(RECEIPT_W / 2),
        mid("THE  PEDDLER"),
        dashes.clone(),
        row("Bought here", String::new()),
    ];
    if bought.is_empty() {
        rows.push(row("  nothing yet", String::new()));
    }
    let shown = 6;
    for (name, price) in bought.iter().take(shown) {
        rows.push(row(&format!("  {name}"), price.to_string()));
    }
    if bought.len() > shown {
        rows.push(row(
            &format!("  +{} more", bought.len() - shown),
            String::new(),
        ));
    }
    rows.push(mid(""));
    rows.push(row("This shop", here.to_string()));
    rows.push(row("All shops", run.stats.spent.to_string()));
    rows.push(dashes);
    rows.push(row("Gold left", run.gold.to_string()));
    rows.push(mid(""));
    rows.push(mid("come again, ghost"));
    rows.push("╲╱".repeat(RECEIPT_W / 2));

    let h = rows.len() as u16;
    let rect = st.rect(RECEIPT_X, RECEIPT_BOTTOM + 1 - h, RECEIPT_W as u16, h);
    f.render_widget(Clear, rect);
    f.render_widget(
        Paragraph::new(
            rows.into_iter()
                .map(|r| Line::styled(r, fg(theme::TEXT)))
                .collect::<Vec<_>>(),
        ),
        rect,
    );
}
