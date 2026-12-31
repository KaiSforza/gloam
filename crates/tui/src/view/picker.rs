//! Choosing a card from your deck (to upgrade or remove): a grid of cards, and
//! for an upgrade, the chosen card beside what it becomes.

use crate::app::{App, Hit, HitRegion};
use crate::theme::{self, bold, fg};
use crate::view::grid::{self, Item, button};
use crate::view::pick_title;
use crate::widgets::{
    CARD_H, CARD_W, CardLook, TIP_W, draw_card, draw_tooltip_box, plain_segments, tooltip_lines,
};
use gloam_core::card::CardRef;
use gloam_core::event_room::PickKind;
use gloam_middle::session::Pick;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Paragraph};

const BUTTON_W: u16 = 16;

pub fn draw(f: &mut Frame, area: Rect, app: &mut App) {
    let Some(pick) = app.session.picking else {
        return;
    };
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(fg(theme::ACCENT))
        .title(Line::styled(
            format!(" {} ", pick_title(pick)),
            bold(theme::TEXT),
        ));
    let inner = block.inner(area);
    f.render_widget(block, area);

    let deck: Vec<CardRef> = app.session.run.deck.clone();
    // The entry after the cards is "Back" (after Confirm, once a card is marked for removal).
    let back = if pick == Pick::Innate {
        deck.len()
    } else {
        app.session.entries().len().saturating_sub(1)
    };
    if let Some(i) = app.session.upgrade_preview()
        && let Some(&card) = deck.get(i)
    {
        draw_preview(f, inner, app, i, back, card);
        return;
    }

    let kind = app.session.pick_kind();
    let hint = match (pick, kind) {
        (_, Some(PickKind::Upgrade)) => {
            "Choose a card to improve. You will see what it becomes first."
        }
        (Pick::ShopRemoval, _) => "Choose a card to pay to remove from your deck.",
        (Pick::Innate, _) => "Choose a card. It is in your opening hand every fight.",
        (_, Some(PickKind::Transform)) => "Choose a card to turn into a random one.",
        _ => "Choose a card to remove from your deck for good.",
    };
    let marked = app.session.removal_selected();
    let second = if let Some(prompt) = app.session.removal_prompt() {
        Line::styled(prompt, bold(theme::BAD))
    } else {
        Line::styled(
            if pick == Pick::Innate {
                "Arrows or the mouse move, Enter picks."
            } else if kind == Some(PickKind::Remove) {
                "Click or Enter marks a card, then Confirm removes it. Esc goes back."
            } else {
                "Arrows or the mouse move, Enter picks, Esc goes back."
            },
            fg(theme::DIM),
        )
    };
    f.render_widget(
        Paragraph::new(vec![Line::styled(hint, fg(theme::TEXT)), second]),
        Rect::new(inner.x + 2, inner.y + 1, inner.width.saturating_sub(40), 2),
    );
    // Confirm sits left of Back, once a card is marked.
    if marked.is_some() {
        let confirm = Rect::new(
            inner.right().saturating_sub(BUTTON_W * 2 + 3),
            inner.y,
            BUTTON_W,
            3,
        );
        button(f, confirm, "Confirm", app.cursor == deck.len());
        app.hits.push(HitRegion {
            rect: confirm,
            hit: Hit::Choice(deck.len()),
        });
    }
    let back_rect = Rect::new(
        inner.right().saturating_sub(BUTTON_W + 1),
        inner.y,
        BUTTON_W,
        3,
    );
    // The Locket's pick can't be put off: no way back.
    if pick != Pick::Innate {
        button(f, back_rect, "Back (Esc)", app.cursor == back);
        app.hits.push(HitRegion {
            rect: back_rect,
            hit: Hit::Choice(back),
        });
    }

    // A card the pick can't take (already upgraded, eternal, already Innate) is greyed:
    // the session's entry for it says so.
    let entries = app.session.entries();
    let items: Vec<Item> = deck
        .iter()
        .enumerate()
        .map(|(i, &card)| Item {
            card,
            cost: None,
            dim: !entries.get(i).is_some_and(|e| e.enabled),
        })
        .collect();
    let cursor = app.cursor.min(if pick == Pick::Innate {
        back.saturating_sub(1)
    } else {
        back
    });
    let content = Rect::new(
        inner.x + 1,
        inner.y + 4,
        inner.width.saturating_sub(2),
        inner.height.saturating_sub(5),
    );
    let smooth = app.session.options.scroll_smooth();
    grid::draw_grid(
        f,
        content,
        &items,
        cursor,
        &mut app.hits,
        Hit::Choice,
        smooth.then_some(&mut app.session.pick_grid),
    );
    grid::draw_status(
        f,
        content,
        cursor,
        deck.len(),
        Line::from(Span::styled(
            format!("{} cards in your deck", deck.len()),
            fg(theme::DIM),
        )),
        smooth.then_some(&app.session.pick_grid),
    );
    if let Some(&card) = deck.get(cursor) {
        grid::draw_panel(f, content, card);
    }
    // The card marked for removal wears a red frame wherever the cursor is.
    if let Some(i) = marked
        && let Some(r) = app.hits.iter().rev().find(|h| h.hit == Hit::Choice(i))
    {
        f.render_widget(
            Block::bordered()
                .border_type(BorderType::Thick)
                .border_style(bold(theme::BAD)),
            r.rect,
        );
    }
}

/// The card, an arrow and what it becomes, in the middle, each with its
/// explanation outside it.
fn draw_preview(f: &mut Frame, inner: Rect, app: &mut App, i: usize, back: usize, card: CardRef) {
    let up = CardRef::upgraded(card.id);
    let gap: u16 = 10;
    let total = CARD_W * 2 + gap;
    let top = inner.y + inner.height.saturating_sub(CARD_H + 6) / 2 + 1;
    let x0 = inner.x + inner.width.saturating_sub(total) / 2;
    let left = Rect::new(x0, top, CARD_W, CARD_H);
    let right = Rect::new(x0 + CARD_W + gap, top, CARD_W, CARD_H);

    for (rect, c) in [(left, card), (right, up)] {
        draw_card(
            f,
            rect,
            c,
            CardLook {
                selected: false,
                playable: true,
            },
            &plain_segments(c),
        );
    }
    f.render_widget(
        Paragraph::new(Line::styled("━━━━━━━━▶", bold(theme::GOOD))).centered(),
        Rect::new(left.right(), top + CARD_H / 2, gap, 1),
    );

    // Each card's explanation on its outer side.
    let w = TIP_W;
    let lines = tooltip_lines(card, (w - 4) as usize);
    let h = lines.len() as u16 + 2;
    let at = Rect::new(left.x.saturating_sub(w + 1).max(inner.x), top, w, h);
    draw_tooltip_box(f, at, card, lines);
    let lines = tooltip_lines(up, (w - 4) as usize);
    let h = lines.len() as u16 + 2;
    let at = Rect::new(right.right() + 1, top, w, h);
    draw_tooltip_box(f, at, up, lines);

    // Upgrade or go back.
    let by = top + CARD_H + 2;
    let both = BUTTON_W * 2 + 2;
    let bx = inner.x + inner.width.saturating_sub(both) / 2;
    let yes = Rect::new(bx, by, BUTTON_W, 3);
    let no = Rect::new(bx + BUTTON_W + 2, by, BUTTON_W, 3);
    button(f, yes, "Upgrade", app.cursor == i);
    button(f, no, "Back (Esc)", app.cursor == back);
    app.hits.push(HitRegion {
        rect: yes,
        hit: Hit::Choice(i),
    });
    app.hits.push(HitRegion {
        rect: no,
        hit: Hit::Choice(back),
    });
}
