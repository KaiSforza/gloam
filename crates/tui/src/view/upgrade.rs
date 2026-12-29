//! The pop-up over the screen while cards are shown upgraded (see `crate::upgrade`).

use crate::app::App;
use crate::art::sparkle;
use crate::theme::{self, bold, fg};
use crate::upgrade::{Phase, changed_words};
use crate::widgets::{CARD_H, CARD_W, CardLook, centered, plain_segments, render_card};
use gloam_middle::text::upgrade_credit;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::Modifier;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Clear, Paragraph};

const PANEL_W: u16 = 44;
const PANEL_H: u16 = CARD_H + 6;

pub fn draw(f: &mut Frame, area: Rect, app: &App) {
    let Some(pop) = app.upgrade_pop.as_ref() else {
        return;
    };
    let Some(up) = pop.current() else {
        return;
    };
    let phase = pop.phase(app.clock, app.anim.speed());
    let r = centered(area, PANEL_W, PANEL_H);
    f.render_widget(Clear, r);
    let block = Block::bordered()
        .border_type(BorderType::Double)
        .border_style(bold(theme::SELECT));
    let inner = block.inner(r);
    f.render_widget(block, r);

    // Who did it, over the card.
    if let Some(relic) = up.by {
        f.render_widget(
            Paragraph::new(Line::from(vec![
                Span::styled(
                    format!("{} ", crate::icons::relic(relic)),
                    fg(theme::ACCENT),
                ),
                Span::styled(upgrade_credit(relic), bold(theme::TEXT)),
            ]))
            .centered(),
            Rect::new(inner.x, inner.y, inner.width, 1),
        );
    }

    // The card: as it was until the flash is over, then as it is.
    let card_area = Rect::new(
        inner.x + inner.width.saturating_sub(CARD_W) / 2,
        inner.y + 2,
        CARD_W,
        CARD_H,
    );
    let look = CardLook {
        selected: false,
        playable: true,
    };
    let after = matches!(phase, Phase::After);
    let shown = if after { up.after } else { up.before };
    let buf = f.buffer_mut();
    render_card(buf, card_area, shown, look, &plain_segments(shown), None);
    if after {
        let flags = changed_words(&plain_segments(up.before), &plain_segments(up.after));
        mark_changed(
            buf,
            card_area,
            crate::widgets::card_rows(up.after).text_top,
            &flags,
        );
    }
    if let Phase::Flash { per_mille } = phase {
        for x in card_area.x..card_area.right() {
            buf[(x, card_area.y)].set_fg(theme::SELECT);
            buf[(x, card_area.bottom() - 1)].set_fg(theme::SELECT);
        }
        for y in card_area.y..card_area.bottom() {
            buf[(card_area.x, y)].set_fg(theme::SELECT);
            buf[(card_area.right() - 1, y)].set_fg(theme::SELECT);
        }
        for (i, (sx, sy)) in sparkle::SPOTS.iter().enumerate() {
            let Some(glint) = sparkle::glint(i, per_mille) else {
                continue;
            };
            let x = inner.x + (inner.width.saturating_sub(1)) * sx / 1000;
            let y = inner.y + (inner.height.saturating_sub(1)) * sy / 1000;
            let color = [theme::SELECT, theme::ACCENT, theme::GOOD][i % 3];
            if let Some(cell) = buf.cell_mut((x, y)) {
                cell.set_char(glint).set_fg(color);
                cell.modifier |= Modifier::BOLD;
            }
        }
    }

    // Where it is in the line, and how to skip.
    let (n, total) = pop.position();
    let count = if total > 1 {
        format!("{n}/{total}  ")
    } else {
        String::new()
    };
    f.render_widget(
        Paragraph::new(Line::styled(
            format!("{count}any key: next  Esc: skip all"),
            fg(theme::DIM),
        ))
        .centered(),
        Rect::new(inner.x, inner.bottom().saturating_sub(1), inner.width, 1),
    );
}

/// Mark the words of the rules text that differ: the card is already drawn, its words are
/// found on the rows of the text area in reading order.
fn mark_changed(buf: &mut ratatui::buffer::Buffer, card: Rect, text_top: u16, flags: &[bool]) {
    let mut runs: Vec<(u16, u16, u16)> = Vec::new();
    let first = card.y + text_top;
    for y in first..card.bottom().saturating_sub(1) {
        let mut start: Option<u16> = None;
        for x in card.x + 1..card.right() - 1 {
            let blank = buf[(x, y)].symbol() == " ";
            match (start, blank) {
                (None, false) => start = Some(x),
                (Some(s), true) => {
                    runs.push((y, s, x));
                    start = None;
                }
                _ => {}
            }
        }
        if let Some(s) = start {
            runs.push((y, s, card.right() - 1));
        }
    }
    if runs.len() != flags.len() {
        return;
    }
    for ((y, x0, x1), changed) in runs.into_iter().zip(flags) {
        if !changed {
            continue;
        }
        for x in x0..x1 {
            buf[(x, y)].set_fg(theme::SELECT);
            buf[(x, y)].modifier |= Modifier::BOLD | Modifier::UNDERLINED;
        }
    }
}
