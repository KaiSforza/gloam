//! The combat screen: enemies on top, you on the left, your hand below.

use crate::anim::{Anchors, Anim, EnemySnap, SlotView, dissolve as dissolve_art};
use crate::app::{Hit, HitRegion};
use crate::combat_ui::CombatUi;
use crate::icons;
use crate::theme::{self, bold, fg};
use crate::widgets::{
    CARD_H, CARD_W, CardLook, EYE, TipSide, Tone, centered, draw_card_tooltip, draw_card_with_cost,
    enemy_art, enemy_lines, orbs, player_lines_blinking, status_lines,
};
use gloam_core::card::CardRef;
use gloam_core::character::Character;
use gloam_core::combat::{Combat, Phase};
use gloam_core::enemy::{EnemyKind, EnemyMove};
use gloam_core::event::Combatant;
use gloam_core::map::NodeKind;
use gloam_core::rewards::RoomKind;
use gloam_core::run::Run;
use gloam_core::status::{Status, Statuses};
use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Clear, Paragraph};

const PANEL_W: u16 = 30;
const PANEL_H: u16 = 16;
const BUTTON_W: u16 = 24;
const BUTTON_H: u16 = 3;

#[allow(clippy::too_many_arguments)]
pub fn draw(
    f: &mut Frame,
    area: Rect,
    run: &Run,
    ui: &CombatUi,
    hits: &mut Vec<HitRegion>,
    anchors: &mut Anchors,
    anim: &Anim,
    tip_ok: bool,
) {
    let [stage, mid, hand, bottom] = Layout::vertical([
        Constraint::Min(PANEL_H),
        Constraint::Length(BUTTON_H),
        Constraint::Length(CARD_H + 1),
        Constraint::Length(BUTTON_H + 1),
    ])
    .areas(area);

    anchors.bounds = f.area();
    anchors.hand_area = hand;
    anchors.center = stage;

    draw_stage(f, stage, run.character, ui, hits, anchors, anim);
    // The combat log is hidden (the Log button, top right, or `c`); this row is for the
    // aiming and discarding bars, to the left of the End Turn button.
    if let Some((text, color)) = mode_bar(ui) {
        let bar = Rect::new(
            mid.x,
            mid.y + mid.height / 2,
            mid.width.saturating_sub(BUTTON_W + 3),
            1,
        );
        let style = Style::new()
            .fg(Color::Rgb(0, 0, 0))
            .bg(color)
            .add_modifier(Modifier::BOLD);
        f.render_widget(
            Paragraph::new(Line::styled(text, style))
                .style(style)
                .alignment(Alignment::Center),
            bar,
        );
    }
    draw_end_turn(f, mid, ui, hits);
    draw_hand(f, hand, ui, hits, anchors, anim, tip_ok);
    draw_bottom(f, bottom, ui, hits, anchors, anim);

    // The result banner waits until the fight has finished playing out.
    if ui.is_over() && !anim.busy() {
        draw_banner(f, stage, run, ui, hits);
    }
}

// ---- stage ---------------------------------------------------------------

/// `rect` moved `dx` columns sideways, kept on the screen.
fn nudged(rect: Rect, dx: i16, bounds: Rect) -> Rect {
    let x = (rect.x as i32 + dx as i32).clamp(
        bounds.x as i32,
        (bounds.right().saturating_sub(rect.width)) as i32,
    );
    Rect::new(x as u16, rect.y, rect.width, rect.height)
}

fn draw_stage(
    f: &mut Frame,
    area: Rect,
    character: Character,
    ui: &CombatUi,
    hits: &mut Vec<HitRegion>,
    anchors: &mut Anchors,
    anim: &Anim,
) {
    let c = &ui.combat;
    let y = area.y + (area.height.saturating_sub(PANEL_H)) / 2;
    let bounds = f.area();

    let player_rect = Rect::new(area.x + 2, y, PANEL_W, PANEL_H);
    anchors.player = player_rect;
    hits.push(HitRegion {
        rect: player_rect,
        hit: Hit::Player,
    });
    let who = Combatant::Player;
    draw_player(
        f,
        nudged(player_rect, anim.nudge(who), bounds),
        character,
        c,
        PlayerShown {
            hp: anim.hp(who, c.player.hp),
            block: anim.block(who, c.player.block),
            energy: anim.energy(c.player.energy),
            statuses: anim.statuses(who, &c.player.statuses),
            lift: anim.lift(who),
            blink: anim.blink(who),
        },
        anim.flash(who),
    );

    let mush_width = if character == Character::Witch { 20 } else { 0 };
    let (mush, glowing) = anim.mush(c.mush());
    if let Some(mush) = mush {
        let rect = Rect::new(player_rect.right(), y, mush_width, PANEL_H);
        draw_mush(f, rect, mush, glowing, anim.mush_nudge());
    }
    let n = c.enemies.len() as u16;
    // Four enemies need slimmer panels to fit beside you.
    let (ew, gap) = if n > 3 {
        (if mush_width > 0 { 23 } else { 28 }, 1)
    } else {
        (PANEL_W, 2)
    };
    let total = n * ew + n.saturating_sub(1) * gap;
    let left = player_rect.right() + mush_width + 2;
    let space = area.right().saturating_sub(left);
    let start = left + space.saturating_sub(total) / 2;
    anchors.enemies.clear();
    let through = c.attacks_getting_through();
    for i in 0..c.enemies.len() {
        let rect = Rect::new(start + i as u16 * (ew + gap), y, ew, PANEL_H);
        let targeted = ui.targeting.is_some_and(|t| t.cursor == i);
        let who = Combatant::Enemy(i);
        let view = anim.slot(i);
        let intent = anim.intent(i, c.enemies[i].intent);
        let shown_kind = match view {
            SlotView::Ghost { kind, .. } => kind,
            _ => c.enemies[i].kind,
        };
        anchors.enemies.push(EnemySnap {
            rect,
            kind: shown_kind,
            intent,
        });
        draw_enemy(
            f,
            nudged(rect, anim.nudge(who), bounds),
            EnemyView {
                combat: c,
                index: i,
                slot: view,
                hp: anim.hp(who, c.enemies[i].hp),
                block: anim.block(who, c.enemies[i].block),
                statuses: anim.statuses(who, &c.enemies[i].statuses),
                intent,
                flash: anim.flash(who),
                targeted,
                preview: ui.target_preview(i),
                pulse_ms: anim.enabled().then(|| anim.now()),
                hurts: through.get(i).copied().unwrap_or(false),
                lift: anim.lift(who),
                blink: anim.blink(who),
            },
        );
        if c.enemies[i].is_alive() && view == SlotView::Normal {
            hits.push(HitRegion {
                rect,
                hit: Hit::Enemy(i),
            });
        }
    }
}

// ---- characters ------------------------------------------------------------
//
// Characters have no frame, only cards do. From the top: a marker row (the
// aiming cursor), the intent, the portrait, the health bar with its number
// beneath, then the status icons. The name and the details are in the popup
// you get by resting the mouse on a character.

/// The tallest portrait (a boss). Shorter ones stand on the same ground line,
/// so the room above them stays empty.
const ART_H: usize = 8;
/// Rows from the top of a panel to the ground line: the marker and intent
/// rows, then the portrait.
const TOP_H: usize = ART_H + 2;
/// Lines of status icons under the health bar.
const STATUS_ROWS: usize = 3;
/// Width of the health bar in cells.
const BAR_W: usize = 16;

/// Put `lines` in the middle of a panel `width` wide, keeping the portrait's
/// own shape (every line shifts by the same amount).
fn center_block(lines: Vec<Line<'static>>, width: u16) -> Vec<Line<'static>> {
    let widest = lines.iter().map(|l| l.width()).max().unwrap_or(0) as u16;
    let pad = width.saturating_sub(widest) / 2;
    lines
        .into_iter()
        .map(|mut l| {
            l.spans.insert(0, Span::raw(" ".repeat(pad as usize)));
            l
        })
        .collect()
}

/// The top of a panel: `head` (marker and intent) sits right above the
/// portrait, and the portrait's feet are on the ground line.
///
/// `lift` raises everything that many rows (a hop) as far as the room above allows;
/// the panel stays the same height.
fn stack(head: Vec<Line<'static>>, art: Vec<Line<'static>>, lift: usize) -> Vec<Line<'static>> {
    let used = head.len() + art.len();
    let room = TOP_H.saturating_sub(used);
    let lift = lift.min(room);
    let mut lines = vec![Line::raw(""); room - lift];
    lines.extend(head);
    lines.extend(art);
    lines.extend(vec![Line::raw(""); lift]);
    lines
}

fn centered_line(spans: Vec<Span<'static>>) -> Line<'static> {
    Line::from(spans).alignment(Alignment::Center)
}

/// The health bar. With Block the whole bar turns blue (even the missing
/// part) and the amount sits inside its left end.
///
/// `doomed` is the health an attack being aimed would remove: that part of
/// the bar flashes (steadily lit when there is no animation clock).
fn health_bar(hp: i32, max: i32, block: i32, doomed: i32, pulse_ms: Option<u64>) -> Line<'static> {
    let cells = |hp: i32| {
        if max <= 0 || hp <= 0 {
            0
        } else {
            ((hp as usize * BAR_W).div_ceil(max as usize)).clamp(1, BAR_W)
        }
    };
    let filled = cells(hp);
    let kept = cells(hp - doomed.clamp(0, hp.max(0)));
    let flash = match pulse_ms {
        Some(ms) => {
            let wave = 0.5 + 0.5 * (ms as f32 / 1000.0 * std::f32::consts::TAU * 2.0).sin();
            theme::mix(theme::ATTACK, Color::Rgb(255, 255, 255), wave)
        }
        None => theme::ATTACK,
    };
    let colour = if block > 0 { theme::BLOCK } else { theme::HP };
    let label: Vec<char> = if block > 0 {
        format!(" {block} ").chars().take(BAR_W).collect()
    } else {
        Vec::new()
    };
    let spans: Vec<Span<'static>> = (0..BAR_W)
        .map(|i| match label.get(i) {
            Some(ch) => Span::styled(
                ch.to_string(),
                Style::new()
                    .fg(Color::Black)
                    .bg(theme::BLOCK)
                    .add_modifier(Modifier::BOLD),
            ),
            None if doomed > 0 && (kept..filled).contains(&i) => Span::styled("█", fg(flash)),
            None => Span::styled(if i < filled { "█" } else { "░" }, fg(colour)),
        })
        .collect();
    centered_line(spans)
}

fn hp_number(hp: i32, max: i32) -> Line<'static> {
    centered_line(vec![Span::styled(
        format!("HP {hp}/{max}"),
        bold(theme::HP),
    )])
}

/// The player's numbers as they should be shown right now (they move over time).
struct PlayerShown {
    hp: i32,
    block: i32,
    energy: i32,
    /// Its statuses as the animation has got to them.
    statuses: Statuses,
    /// Rows the picture is raised.
    lift: usize,
    /// Its eyes are shut.
    blink: bool,
}

fn draw_player(
    f: &mut Frame,
    rect: Rect,
    character: Character,
    c: &Combat,
    shown: PlayerShown,
    flash: Option<Color>,
) {
    let PlayerShown {
        hp,
        block,
        energy,
        statuses,
        lift,
        blink,
    } = shown;
    let p = &c.player;
    let max = c.energy_per_turn();
    let tone = flash.map_or(Tone::Normal, Tone::Flash);
    let mut lines = stack(
        Vec::new(),
        center_block(player_lines_blinking(character, tone, blink), rect.width),
        lift,
    );
    lines.push(health_bar(hp, p.max_hp, block, 0, None));
    lines.push(hp_number(hp, p.max_hp));
    let energy_line = vec![
        Span::styled("Energy ", fg(theme::DIM)),
        Span::styled(format!("{energy}/{max} "), fg(theme::ENERGY)),
        Span::styled(orbs(energy, max), bold(theme::ENERGY)),
    ];
    lines.push(centered_line(energy_line));
    for l in status_lines(&statuses, rect.width)
        .into_iter()
        .take(STATUS_ROWS)
    {
        lines.push(l.alignment(Alignment::Center));
    }
    f.render_widget(Paragraph::new(lines), rect);
}

fn draw_mush(
    f: &mut Frame,
    rect: Rect,
    mush: gloam_core::combat::Mush,
    glowing: bool,
    nudge: usize,
) {
    let art: &[&str] = match mush.max_hp {
        1..=7 => &["  ╭─╮", "╱  ·  ╲", "╰──┬──╯", "   │", "  ╱┴╲"],
        8..=11 => &[
            "  ╭─────╮",
            " ╱ ·   · ╲",
            "╱░░░░░░░░░╲",
            "╰────┬────╯",
            "    │││",
            "    │││",
            "   ╱─┴─╲",
        ],
        12..=17 => &[
            "   ╭───────╮",
            "  ╱ ·  ◦  · ╲",
            " ╱░░░░░░░░░░░╲",
            "╱▒▒▒▒▒▒▒▒▒▒▒▒▒╲",
            "╰─┬────┬────┬─╯",
            "  ╵   │││   ╵",
            "      │││",
            "     ╱─┴─╲",
        ],
        _ => &[
            "     ╭───────╮",
            "  ╭─╯ ·  ◦  · ╰─╮",
            " ╱░░░░░░░░░░░░░░░╲",
            "╱▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒╲",
            "╰──┬─────┬─────┬──╯",
            "   ╵    │▓│    ╵",
            "      ╭─┤▓├─╮",
            "      ╰─┤▓├─╯",
            "       ╱─┴─╲",
        ],
    };
    let cap = if mush.hp < mush.max_hp {
        Color::Rgb(147, 88, 75)
    } else {
        Color::Rgb(223, 134, 102)
    };
    let cap = if glowing {
        theme::mix(cap, theme::GOOD, 0.35)
    } else {
        cap
    };
    let mut lines = vec![Line::default(); TOP_H - art.len()];
    let width = art.iter().map(|row| row.chars().count()).max().unwrap_or(0);
    let stalk_rows = if mush.max_hp >= 18 { 4 } else { 2 };
    let slack = (rect.width as usize).saturating_sub(width);
    let offset = (slack / 2 + nudge).min(slack);
    for (i, row) in art.iter().enumerate() {
        let color = if i + stalk_rows >= art.len() {
            Color::Rgb(229, 210, 173)
        } else {
            cap
        };
        lines.push(Line::styled(format!("{:offset$}{row}", ""), fg(color)));
    }
    lines.push(health_bar(mush.hp, mush.max_hp, 0, 0, None));
    lines.push(centered_line(vec![Span::styled(
        format!("Mush {}/{}", mush.hp, mush.max_hp),
        bold(theme::GOOD),
    )]));
    lines.push(centered_line(vec![Span::styled(
        "Takes hits once your Block is gone",
        fg(theme::DIM),
    )]));
    f.render_widget(Paragraph::new(lines), rect);
}

#[cfg(test)]
mod mush_art_tests {
    use super::*;
    use gloam_core::card::CardId;
    use gloam_core::enemy::EnemyKind;
    use gloam_core::relic::RelicId;
    use ratatui::{Terminal, backend::TestBackend};

    #[test]
    fn growth_keeps_mush_grounded_and_injury_only_dims_his_cap() {
        let combat = Combat::with_relics(
            "K7QM-X2PA".parse().unwrap(),
            0,
            &[CardId::SeedBed],
            64,
            64,
            &[EnemyKind::MireLeech],
            &[RelicId::TinTerrarium],
        );
        let mut mush = combat.mush().unwrap();
        let mut terminal = Terminal::new(TestBackend::new(20, PANEL_H)).unwrap();
        for (hp, height) in [(2, 5), (8, 7), (12, 8), (18, 9)] {
            mush.max_hp = hp;
            mush.hp = hp;
            terminal
                .draw(|f| draw_mush(f, f.area(), mush, false, 0))
                .unwrap();
            let healthy = terminal.backend().buffer().clone();
            mush.hp -= 1;
            terminal
                .draw(|f| draw_mush(f, f.area(), mush, false, 0))
                .unwrap();
            let injured = terminal.backend().buffer();
            let ground = TOP_H as u16 - 1;
            assert_eq!(injured[(9, ground)].symbol(), "┴");
            let cap = TOP_H as u16 - height;
            let x = (0..20)
                .find(|&x| injured[(x, cap)].symbol() != " ")
                .unwrap();
            assert_ne!(healthy[(x, cap)].fg, injured[(x, cap)].fg);
            assert_eq!(healthy[(9, ground)].fg, injured[(9, ground)].fg);
            for y in 0..=ground {
                for x in 0..20 {
                    assert_eq!(healthy[(x, y)].symbol(), injured[(x, y)].symbol());
                }
            }
        }
    }
}

/// The badge of an enemy that is stunned.
const STUNNED_BG: Color = Color::Rgb(150, 150, 165);

/// One intent as a solid badge: the icon (and a number) in dark text on a
/// colored block, like the cost on a card.
fn badge(icon: char, text: Option<String>, bg: Color) -> Vec<Span<'static>> {
    let mut face = format!(" {icon} ");
    if let Some(t) = text {
        face = format!(" {icon} {t} ");
    }
    vec![
        Span::styled("▐", fg(bg)),
        Span::styled(
            face,
            Style::new()
                .fg(Color::Black)
                .bg(bg)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled("▌", fg(bg)),
    ]
}

/// What an enemy means to do, as badges: the damage of an attack, whether it
/// will block, and whether it will buff or debuff. Nothing more is shown.
///
/// An attack that will cost you or Mush HP glows (and pulses while
/// animations are on); one that Block soaks up completely is dimmed.
fn intent_line(
    c: &Combat,
    i: usize,
    mv: EnemyMove,
    pulse_ms: Option<u64>,
    hurts: bool,
) -> Line<'static> {
    // A stunned enemy does nothing this turn, so that is its intent; what it
    // will do after is not shown.
    if c.enemies[i].statuses.get(Status::Stunned) > 0 {
        return centered_line(badge(
            icons::INTENT_STUNNED,
            Some("Stunned".to_string()),
            STUNNED_BG,
        ));
    }
    let intent = c.intent_shown(i, mv);
    let mut parts: Vec<Span<'static>> = Vec::new();
    let mut push = |spans: Vec<Span<'static>>| {
        if !parts.is_empty() {
            parts.push(Span::raw(" "));
        }
        parts.extend(spans);
    };
    if let Some((d, hits)) = intent.attack {
        let n = if hits > 1 {
            format!("{d}x{hits}")
        } else {
            d.to_string()
        };
        let white = Color::Rgb(255, 255, 255);
        let bg = if !hurts {
            theme::mix(theme::ATTACK, Color::Rgb(0, 0, 0), 0.5)
        } else if let Some(ms) = pulse_ms {
            let wave = 0.5 + 0.5 * (ms as f32 / 1000.0 * std::f32::consts::TAU * 1.2).sin();
            theme::mix(theme::ATTACK, white, 0.1 + 0.4 * wave)
        } else {
            theme::mix(theme::ATTACK, white, 0.2)
        };
        push(badge(icons::INTENT_ATTACK, Some(n), bg));
    }
    if intent.block {
        push(badge(icons::INTENT_BLOCK, None, theme::BLOCK));
    }
    // Stealing and summoning are help for it and harm for you, respectively.
    if intent.debuff || intent.steal {
        push(badge(icons::INTENT_DEBUFF, None, theme::POWER));
    }
    if intent.buff || intent.summon {
        push(badge(icons::INTENT_BUFF, None, theme::GOOD));
    }
    centered_line(parts)
}

/// "Takes 9" (or "Takes 4x3"), green if the hit is stronger than printed and
/// red if weaker.
fn preview_line(shown: i32, printed: i32, hits: u32) -> Line<'static> {
    let color = if shown > printed {
        theme::GOOD
    } else if shown < printed {
        theme::BAD
    } else {
        theme::TEXT
    };
    let amount = if hits > 1 {
        format!("{shown}x{hits}")
    } else {
        shown.to_string()
    };
    centered_line(vec![
        Span::styled("Takes ", fg(theme::DIM)),
        Span::styled(amount, bold(color)),
    ])
}

/// Everything drawing an enemy needs.
struct EnemyView<'a> {
    combat: &'a Combat,
    index: usize,
    /// What the animator says this slot looks like right now.
    slot: SlotView,
    /// HP as it should be shown (it drains smoothly).
    hp: i32,
    /// Block as it should be shown (it builds up and wears off over time).
    block: i32,
    /// Its statuses as the animation has got to them.
    statuses: Statuses,
    intent: EnemyMove,
    flash: Option<Color>,
    targeted: bool,
    preview: Option<(i32, i32, u32)>,
    /// The animation clock, when animations are on (for the attack badge's
    /// pulse).
    pulse_ms: Option<u64>,
    /// Its attack gets past your Block (counting what the enemies before it
    /// use up).
    hurts: bool,
    /// Rows the picture is raised (a hop).
    lift: usize,
    /// Its eyes are shut.
    blink: bool,
}

/// Art with part of it crumbled away (or none, when the dissolve is 0), in its colours.
fn crumbled_art(kind: EnemyKind, dissolve: f32, tone: Tone, blink: bool) -> Vec<Line<'static>> {
    let art = enemy_art(kind);
    let shut: Vec<String>;
    let art = if blink {
        shut = art.iter().map(|l| l.replace(EYE, "─")).collect();
        shut.iter().map(String::as_str).collect()
    } else {
        art.to_vec()
    };
    if dissolve <= 0.0 {
        return enemy_lines(&art, kind, tone);
    }
    let lines = dissolve_art(&art, dissolve);
    let refs: Vec<&str> = lines.iter().map(String::as_str).collect();
    enemy_lines(&refs, kind, tone)
}

fn draw_enemy(f: &mut Frame, rect: Rect, v: EnemyView) {
    let c = v.combat;
    let i = v.index;
    let e = &c.enemies[i];
    let w = rect.width;

    // The game has already worked the whole turn out, so an enemy that dies to Thorns is
    // dead in the state while it is still on its way to the hit that kills it. Until it
    // starts to crumble it is drawn whole, with its bar draining as the hits land.
    let mut standing = None;
    match v.slot {
        SlotView::Ghost { kind, dissolve } if dissolve > 0.0 => {
            // The enemy that is leaving, crumbling away.
            let tone = v.flash.map_or(Tone::Normal, Tone::Flash);
            let art = center_block(crumbled_art(kind, dissolve, tone, false), w);
            f.render_widget(Paragraph::new(stack(Vec::new(), art, 0)), rect);
            return;
        }
        SlotView::Ghost { kind, .. } => standing = Some(kind),
        SlotView::Vacant => return,
        SlotView::Normal | SlotView::Appearing { .. } => {}
    }

    // Nothing is left of a dead enemy.
    if !e.is_alive() && standing.is_none() {
        return;
    }

    let veil = match v.slot {
        SlotView::Appearing { dissolve } => dissolve,
        _ => 0.0,
    };
    let tone = if let Some(color) = v.flash {
        Tone::Flash(color)
    } else if v.targeted {
        Tone::Bright
    } else {
        Tone::Normal
    };
    let marker = if v.targeted {
        centered_line(vec![Span::styled("▼", bold(theme::SELECT))])
    } else {
        Line::raw("")
    };
    let head = vec![marker, intent_line(c, i, v.intent, v.pulse_ms, v.hurts)];
    let art = center_block(
        crumbled_art(standing.unwrap_or(e.kind), veil, tone, v.blink),
        w,
    );
    let mut lines = stack(head, art, v.lift);
    // What the aimed attack would take off after Block soaks some of it.
    let doomed = v
        .preview
        .map_or(0, |(shown, _, hits)| (shown * hits as i32 - v.block).max(0));
    lines.push(health_bar(v.hp, e.max_hp, v.block, doomed, v.pulse_ms));
    lines.push(hp_number(v.hp, e.max_hp));
    lines.push(match v.preview {
        Some((shown, printed, hits)) => preview_line(shown, printed, hits),
        None => Line::raw(""),
    });
    for l in status_lines(&v.statuses, w).into_iter().take(STATUS_ROWS) {
        lines.push(l.alignment(Alignment::Center));
    }
    f.render_widget(Paragraph::new(lines), rect);
}

// ---- log, hand, bottom bar ----------------------------------------------

fn prompt(ui: &CombatUi) -> Line<'static> {
    let c = &ui.combat;
    if c.phase == Phase::Won {
        return Line::styled(
            "Victory! Press Enter or click to continue.",
            bold(theme::GOOD),
        );
    }
    if c.phase == Phase::Lost {
        return Line::styled(
            "You have fallen. Press Enter or click to continue.",
            bold(theme::BAD),
        );
    }
    Line::styled(
        "←/→ 1-9 select  Enter play  e end turn  F1-F3 incense  c log  d deck  m map  p piles  o options  q quit",
        fg(theme::DIM),
    )
}

/// A bar across the screen for the states where a click does something other
/// than play a card, so a stray one can't be mistaken for a play.
fn mode_bar(ui: &CombatUi) -> Option<(String, Color)> {
    if let Some(t) = ui.targeting {
        let what = if t.incense.is_some() {
            "THROWING"
        } else {
            "AIMING"
        };
        return Some((
            format!(
                "  {what}   Choose a target: click an enemy, or ←/→ and Enter.   Esc cancels  "
            ),
            theme::SELECT,
        ));
    }
    if let Phase::Discarding { count } = ui.combat.phase {
        let what = if count == 1 {
            "a card".to_string()
        } else {
            format!("{count} cards")
        };
        return Some((
            format!(
                "  DISCARD   Choose {what} to throw away: this is not a play.   ←/→ select, Enter discards  "
            ),
            theme::BAD,
        ));
    }
    None
}

/// Give a card's frame a color, leaving its text and cost alone.
fn tint_border(f: &mut Frame, rect: Rect, color: Color) {
    let buf = f.buffer_mut();
    let edge = |s: &str| matches!(s, "─" | "│" | "╭" | "╮" | "╰" | "╯");
    for x in rect.x..rect.right() {
        for y in [rect.y, rect.bottom() - 1] {
            if edge(buf[(x, y)].symbol()) {
                buf[(x, y)].set_style(Style::new().fg(color).add_modifier(Modifier::BOLD));
            }
        }
    }
    for y in rect.y..rect.bottom() {
        for x in [rect.x, rect.right() - 1] {
            if edge(buf[(x, y)].symbol()) {
                buf[(x, y)].set_style(Style::new().fg(color).add_modifier(Modifier::BOLD));
            }
        }
    }
}

fn draw_hand(
    f: &mut Frame,
    area: Rect,
    ui: &CombatUi,
    hits: &mut Vec<HitRegion>,
    anchors: &mut Anchors,
    anim: &Anim,
    tip_ok: bool,
) {
    let c = &ui.combat;
    let n = c.hand.len() as u16;
    anchors.hand.clear();
    if n == 0 {
        return;
    }
    let step = CARD_W + 1;
    let total = n * step - 1;
    let x0 = area.x + area.width.saturating_sub(total) / 2;
    let discarding = matches!(c.phase, Phase::Discarding { .. });
    let mut tip: Option<(Rect, CardRef)> = None;
    for (i, card) in c.hand.iter().enumerate() {
        let selected = i == ui.selected && !ui.is_over();
        let home = x0 + i as u16 * step;
        anchors
            .hand
            .push((card.uid, Rect::new(home, area.y + 1, CARD_W, CARD_H)));
        // Cards slide sideways to close a gap.
        let x = anim.hand_x(card.uid, home);
        // The selected card is raised one row.
        let y = if selected { area.y } else { area.y + 1 };
        let rect = Rect::new(x, y, CARD_W, CARD_H);
        // While aiming, only the card being aimed stays lit.
        let aiming_elsewhere = ui
            .targeting
            .is_some_and(|t| t.incense.is_some() || t.hand_index != i);
        let playable = (discarding || c.can_play(i)) && !aiming_elsewhere;
        // A card still flying in from the draw pile isn't there yet.
        let arrived = !anim.hidden(card.uid);
        if arrived {
            draw_card_with_cost(
                f,
                rect,
                card.card_ref(),
                CardLook { selected, playable },
                &ui.card_segments(i),
                Some(c.cost_of(card)),
            );
            // A discard is a different thing to do with a card: red frames.
            if discarding {
                tint_border(f, rect, theme::BAD);
            }
        }
        hits.push(HitRegion {
            rect: Rect::new(home, area.y, CARD_W, CARD_H + 1),
            hit: Hit::Card(i),
        });
        if selected && arrived && tip_ok {
            tip = Some((rect, card.card_ref()));
        }
    }
    // Explain the card being looked at (after a short pause), unless the
    // player is busy aiming it (the enemies must stay in view then).
    if let (Some((anchor, card)), None) = (tip, ui.targeting) {
        let bounds = Rect::new(0, 1, f.area().width, f.area().height.saturating_sub(1));
        draw_card_tooltip(f, bounds, anchor, TipSide::Above, card);
    }
}

/// The End Turn button, between the fight and your hand. The log keeps the room to its
/// left.
fn draw_end_turn(f: &mut Frame, area: Rect, ui: &CombatUi, hits: &mut Vec<HitRegion>) {
    let c = &ui.combat;
    let x = area.right().saturating_sub(BUTTON_W + 2);
    let button = Rect::new(x, area.y, BUTTON_W, BUTTON_H.min(area.height));
    let can_end = c.phase == Phase::PlayerTurn;
    let (block_style, text_style) = if can_end {
        (
            Style::new().fg(Color::Black).bg(theme::ACCENT),
            Style::new()
                .fg(Color::Black)
                .bg(theme::ACCENT)
                .add_modifier(Modifier::BOLD),
        )
    } else {
        (fg(theme::DIM), fg(theme::DIM))
    };
    // The turn number rides on the button's top edge, with the icon of the room.
    let room = match ui.kind {
        RoomKind::Normal => NodeKind::Fight,
        RoomKind::Elite => NodeKind::Elite,
        RoomKind::Boss => NodeKind::Boss,
    };
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .style(block_style)
        .title(
            Line::styled(
                format!(" {} Turn {} ", icons::room(room), c.turn),
                text_style,
            )
            .centered(),
        );
    let inner = block.inner(button);
    f.render_widget(block, button);
    f.render_widget(
        Paragraph::new(Line::styled("End Turn  (e)", text_style)).alignment(Alignment::Center),
        inner,
    );
    if can_end {
        hits.push(HitRegion {
            rect: button,
            hit: Hit::EndTurn,
        });
    }
}

fn pile_width(label: &str) -> u16 {
    label.chars().count() as u16 + 4
}

/// A smaller button for a pile: a thick frame around "icon Name n".
fn draw_pile_button(
    f: &mut Frame,
    rect: Rect,
    label: String,
    hits: &mut Vec<HitRegion>,
    color: Color,
) {
    let block = Block::bordered()
        .border_type(BorderType::Thick)
        .style(fg(color));
    let inner = block.inner(rect);
    f.render_widget(block, rect);
    f.render_widget(
        Paragraph::new(Line::styled(label, fg(color))).alignment(Alignment::Center),
        inner,
    );
    hits.push(HitRegion {
        rect,
        hit: Hit::Piles,
    });
}

/// The draw pile, drawn as the top corner of a deck: a card on top and the edge of the
/// one behind it peeking out above and to the right. Returns the top card's rect.
fn draw_deck_corner(f: &mut Frame, x: u16, y: u16, label: &str, hits: &mut Vec<HitRegion>) -> Rect {
    let inner = label.chars().count() + 2;
    let bar = "─".repeat(inner);
    let text = fg(theme::TEXT);
    let behind = fg(theme::DIM);
    let lines = vec![
        Line::from(vec![
            Span::raw(" "),
            Span::styled(format!("╭{bar}╮"), behind),
        ]),
        Line::from(vec![
            Span::styled(format!("╭{bar}╮"), text),
            Span::styled("│", behind),
        ]),
        Line::from(vec![
            Span::styled(format!("│ {label} │"), text),
            Span::styled("╯", behind),
        ]),
        Line::styled(format!("╰{bar}╯"), text),
    ];
    let sprite = Rect::new(x, y, inner as u16 + 3, 4);
    f.render_widget(Paragraph::new(lines), sprite);
    hits.push(HitRegion {
        rect: sprite,
        hit: Hit::Piles,
    });
    Rect::new(x, y + 1, inner as u16 + 2, 3)
}

fn draw_bottom(
    f: &mut Frame,
    area: Rect,
    ui: &CombatUi,
    hits: &mut Vec<HitRegion>,
    anchors: &mut Anchors,
    anim: &Anim,
) {
    let c = &ui.combat;

    // The draw pile sits bottom left and the discard pile bottom right, with the exhaust
    // pile beside it once something has been exhausted, so cards cross the screen
    // differently going out and coming back. The deck count lives in the top bar.
    let draw_label = format!("{} Draw {}", icons::DRAW, c.draw.len());
    let (exhaust_count, exhaust_pulse) = anim.exhaust_pile(c.exhaust.len());
    let exhaust_label = format!("{} Exhaust {exhaust_count}", icons::EXHAUST);
    let discard_label = format!("{} Discard {}", icons::DISCARD, c.discard.len());
    let low = area.bottom().saturating_sub(3);

    let draw_x = area.x + 1;
    anchors.draw_pile = draw_deck_corner(
        f,
        draw_x,
        area.bottom().saturating_sub(4),
        &draw_label,
        hits,
    );

    let discard_w = pile_width(&discard_label);
    let discard_rect = Rect::new(
        area.right().saturating_sub(discard_w + 2),
        low,
        discard_w,
        3,
    );
    anchors.discard_pile = discard_rect;
    draw_pile_button(f, discard_rect, discard_label, hits, theme::TEXT);

    // Its spot is always known, so a first exhausted card has somewhere to fly to.
    let exhaust_w = pile_width(&format!("{} Exhaust {}", icons::EXHAUST, c.exhaust.len()));
    let exhaust_rect = Rect::new(
        discard_rect.x.saturating_sub(exhaust_w + 1),
        low,
        exhaust_w,
        3,
    );
    anchors.exhaust_pile = exhaust_rect;
    if !c.exhaust.is_empty() {
        let color = theme::mix(theme::TEXT, theme::STATUS, exhaust_pulse);
        draw_pile_button(f, exhaust_rect, exhaust_label, hits, color);
    }

    // The keys, along the very bottom between the piles.
    let from = anchors.draw_pile.right() + 2;
    let to = if c.exhaust.is_empty() {
        discard_rect.x
    } else {
        exhaust_rect.x
    }
    .saturating_sub(1);
    if to > from {
        f.render_widget(
            Paragraph::new(prompt(ui)),
            Rect::new(from, area.bottom().saturating_sub(1), to - from, 1),
        );
    }
}

fn draw_banner(f: &mut Frame, stage: Rect, run: &Run, ui: &CombatUi, hits: &mut Vec<HitRegion>) {
    let won = ui.combat.phase == Phase::Won;
    let (title, color) = if won {
        ("VICTORY", theme::GOOD)
    } else {
        ("DEFEATED", theme::BAD)
    };
    let sub = if won {
        match ui.kind {
            RoomKind::Normal => "The way is clear.",
            RoomKind::Elite => "A great foe falls.",
            RoomKind::Boss => "The Mire loosens its grip.",
        }
    } else {
        "The Mire claims another."
    };
    let r = centered(stage, 44, 7);
    f.render_widget(Clear, r);
    let block = Block::bordered()
        .border_type(BorderType::Double)
        .border_style(bold(color));
    let inner = block.inner(r);
    f.render_widget(block, r);
    f.render_widget(
        Paragraph::new(vec![
            Line::raw(""),
            Line::styled(title.to_string(), bold(color)),
            Line::styled(sub.to_string(), fg(theme::TEXT)),
            Line::raw(""),
            Line::styled(
                format!("HP {}/{}", ui.combat.player.hp, run.max_hp),
                fg(theme::HP),
            ),
        ])
        .alignment(Alignment::Center),
        inner,
    );
    hits.push(HitRegion {
        rect: stage,
        hit: Hit::Anywhere,
    });
}

#[cfg(test)]
mod tests;
