//! The row between the fight and your hand: the draw pile and your energy at the left,
//! the exhaust and discard piles and End Turn at the right. The piles say nothing but an
//! icon and a count; pointing at one says what it is.

use crate::anim::{Anchors, Anim};
use crate::app::{Hit, HitRegion, PileKind};
use crate::combat_ui::CombatUi;
use crate::icons;
use crate::theme;
use crate::widgets::{button_width, draw_solid_button};
use gloam_core::combat::Phase;
use ratatui::Frame;
use ratatui::layout::Rect;

/// The height of the row: every box in it is three rows tall.
pub const CONTROLS_H: u16 = 3;
/// End Turn is a little wider than its words.
const END_TURN_W: u16 = 12;

/// The boxes the rest of the screen needs to know about. (The piles are in the anchors.)
#[derive(Clone, Copy, Debug)]
pub struct ControlRects {
    pub energy: Rect,
    pub end_turn: Rect,
}

fn pile_text(icon: char, count: usize) -> String {
    format!("{icon} {count}")
}

pub fn draw_controls(
    f: &mut Frame,
    area: Rect,
    ui: &CombatUi,
    hits: &mut Vec<HitRegion>,
    anchors: &mut Anchors,
    anim: &Anim,
) -> ControlRects {
    let c = &ui.combat;
    let h = CONTROLS_H.min(area.height);

    // The left: the draw pile, then your energy.
    let draw_text = pile_text(icons::DRAW, c.draw.len());
    let draw = Rect::new(area.x + 1, area.y, button_width(&draw_text), h);
    let energy_now = anim.energy(c.player.energy);
    let energy_text = format!("{energy_now}/{}", c.energy_per_turn());
    let energy = Rect::new(draw.right() + 1, area.y, button_width(&energy_text), h);

    // The right: End Turn at the edge, the piles to its left.
    let end_turn = Rect::new(
        area.right().saturating_sub(END_TURN_W + 2),
        area.y,
        END_TURN_W,
        h,
    );
    let discard_text = pile_text(icons::DISCARD, c.discard.len());
    let discard_w = button_width(&discard_text);
    let discard = Rect::new(
        end_turn.x.saturating_sub(discard_w + 1),
        area.y,
        discard_w,
        h,
    );
    let (exhaust_count, exhaust_pulse) = anim.exhaust_pile(c.exhaust.len());
    let exhaust_text = pile_text(icons::EXHAUST, exhaust_count);
    let exhaust_w = button_width(&pile_text(icons::EXHAUST, c.exhaust.len()));
    let exhaust = Rect::new(
        discard.x.saturating_sub(exhaust_w + 1),
        area.y,
        exhaust_w,
        h,
    );

    draw_solid_button(f, draw, &draw_text, theme::TEXT, true);
    draw_solid_button(f, energy, &energy_text, theme::ENERGY, energy_now > 0);
    draw_solid_button(f, discard, &discard_text, theme::TEXT, true);
    hits.push(HitRegion {
        rect: draw,
        hit: Hit::Pile(PileKind::Draw),
    });
    hits.push(HitRegion {
        rect: energy,
        hit: Hit::Energy,
    });
    hits.push(HitRegion {
        rect: discard,
        hit: Hit::Pile(PileKind::Discard),
    });
    if !c.exhaust.is_empty() {
        let color = theme::mix(theme::TEXT, theme::STATUS, exhaust_pulse);
        draw_solid_button(f, exhaust, &exhaust_text, color, true);
        hits.push(HitRegion {
            rect: exhaust,
            hit: Hit::Pile(PileKind::Exhaust),
        });
    }

    // End Turn: lit on your turn, dim otherwise. It can be pointed at either way, so it can
    // say what it does; pressing it when it is dim does nothing the game won't refuse.
    let can_end = c.phase == Phase::PlayerTurn;
    draw_solid_button(f, end_turn, "End Turn", theme::ACCENT, can_end);
    hits.push(HitRegion {
        rect: end_turn,
        hit: Hit::EndTurn,
    });

    anchors.draw_pile = draw;
    anchors.discard_pile = discard;
    // The exhaust pile always has a place, so a first exhausted card has somewhere to fly to.
    anchors.exhaust_pile = exhaust;
    ControlRects { energy, end_turn }
}
