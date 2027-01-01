//! The combat screen: enemies on top, you on the left, your hand below.

use crate::anim::death::{self, Exit, flee_hop, flee_shift};
use crate::anim::{Anchors, Anim, EnemyPose, EnemySnap, SlotView, dissolve as dissolve_art};
use crate::app::{Hit, HitRegion};
use crate::art::Pose;
use crate::icons;
use crate::theme::{self, bold, fg};
use crate::view::controls::{CONTROLS_H, draw_controls};
use crate::view::hand::{blit, layout};
use crate::widgets::{
    CARD_H, CARD_W, CardLook, CardRows, EYE, TipSide, Tone, card_rows, centered, draw_card_tooltip,
    enemy_art, enemy_lines, plain_segments, player_lines_posed, portrait_width, render_card,
    render_card_with_later, status_lines,
};
use gloam_core::card::CardRef;
use gloam_core::character::Character;
use gloam_core::combat::{Combat, Phase};
use gloam_core::enemy::{EnemyKind, EnemyMove};
use gloam_core::event::Combatant;
use gloam_core::run::Run;
use gloam_core::status::{Status, Statuses};
use gloam_middle::combat_session::{CombatSession, PromptKind, damage_through_block};
use gloam_middle::text::fight_banner;
use ratatui::Frame;
use ratatui::buffer::Buffer;
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Clear, Paragraph};

/// The rows the hand takes at rest. A lifted card is taller and covers the rows above.
const HAND_REST_H: u16 = 5;
const PANEL_W: u16 = 30;
const PANEL_H: u16 = TOP_H as u16 + 6;

#[allow(clippy::too_many_arguments)]
pub fn draw(
    f: &mut Frame,
    area: Rect,
    run: &Run,
    ui: &CombatSession,
    hits: &mut Vec<HitRegion>,
    anchors: &mut Anchors,
    anim: &Anim,
    tip_ok: bool,
) {
    let [stage, mid, hand] = Layout::vertical([
        Constraint::Min(PANEL_H),
        Constraint::Length(CONTROLS_H),
        Constraint::Length(HAND_REST_H),
    ])
    .areas(area);

    anchors.bounds = f.area();
    anchors.hand_area = hand;
    anchors.center = stage;

    draw_stage(f, stage, run.character, ui, hits, anchors, anim);
    draw_message(f, stage, ui, hits);
    draw_offers(f, stage, ui, hits);
    // The hand comes after the controls, so a card lifted over them is in front.
    draw_controls(f, mid, ui, hits, anchors, anim);
    draw_hand(f, hand, ui, hits, anchors, anim, tip_ok);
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
    ui: &CombatSession,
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
            statuses: anim.statuses(who, &c.player.statuses),
            lift: anim.lift(who),
            blink: anim.blink(who),
            flame: anim.clock(),
            pose: if ui.is_over() && !anim.busy() {
                // The fight is done and has played out: you stand over it, or lie in it.
                if ui.victorious() {
                    Pose::Victory
                } else {
                    Pose::Defeated
                }
            } else {
                anim.pose(who)
            },
        },
        // A card that waits to be confirmed and does something to you lights you up: you
        // are what is clicked to play it.
        anim.flash(who)
            .or(ui.confirm_hits_player().then_some(theme::GOOD)),
    );

    let mush_width = if character == Character::Witch { 20 } else { 0 };
    let (mush, glowing) = anim.mush(c.mush());
    if let Some(mush) = mush {
        let rect = Rect::new(player_rect.right(), y, mush_width, PANEL_H);
        draw_mush(f, rect, mush, glowing, anim.mush_nudge());
        // Pointing at him says what he is.
        hits.push(HitRegion {
            rect,
            hit: Hit::Mush,
        });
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
        let targeted = ui.targeting.is_some_and(|t| t.cursor == i) || ui.confirm_hits_enemy(i);
        let who = Combatant::Enemy(i);
        let view = anim.slot(i);
        let intent = anim.intent(i, c.enemies[i].intent);
        let shown_kind = match view {
            SlotView::Ghost { kind, .. } | SlotView::Death { kind, .. } => kind,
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
                intent_hidden: anim.intent_hidden(i),
                flash: anim.flash(who),
                targeted,
                preview: ui.target_preview(i),
                pulse_ms: anim.enabled().then(|| anim.now()),
                hurts: through.get(i).copied().unwrap_or(false),
                lift: anim.lift(who),
                pose: anim.enemy_pose(i, shown_kind),
                blink: anim.blink(who),
                stage_right: area.right(),
            },
        );
        if ui.enemy_alive(i) && view == SlotView::Normal {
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

/// The tallest portrait (a player character). Shorter ones stand on the same ground
/// line, so the room above them stays empty.
const ART_H: usize = 18;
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
    indent(lines, width.saturating_sub(widest) / 2)
}

/// `lines`, every one moved `pad` columns right.
fn indent(lines: Vec<Line<'static>>, pad: u16) -> Vec<Line<'static>> {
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
    /// Its statuses as the animation has got to them.
    statuses: Statuses,
    /// Rows the picture is raised.
    lift: usize,
    /// Its eyes are shut.
    blink: bool,
    /// What it is doing.
    pose: Pose,
    /// The animation clock, for a flickering lamp.
    flame: Option<u64>,
}

/// How far a pose may reach past the panel on the right, as when it strikes.
const POSE_OVERHANG: u16 = 8;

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
        statuses,
        lift,
        blink,
        pose,
        flame,
    } = shown;
    let p = &c.player;
    let tone = flash.map_or(Tone::Normal, Tone::Flash);
    // Every pose stands where the character stands when it is standing there; a pose
    // that reaches out (a strike) carries on past the panel's edge.
    let pad = rect.width.saturating_sub(portrait_width(character) as u16) / 2;
    let art = indent(player_lines_posed(character, pose, tone, blink, flame), pad);
    let wide = Rect::new(
        rect.x,
        rect.y,
        (rect.width + POSE_OVERHANG).min(f.area().right().saturating_sub(rect.x)),
        TOP_H as u16,
    );
    f.render_widget(Paragraph::new(stack(Vec::new(), art, lift)), wide);
    let below = Rect::new(
        rect.x,
        rect.y + TOP_H as u16,
        rect.width,
        rect.height.saturating_sub(TOP_H as u16),
    );
    let mut lines: Vec<Line<'static>> = Vec::new();
    lines.push(health_bar(hp, p.max_hp, block, 0, None));
    lines.push(hp_number(hp, p.max_hp));
    // Energy has its own box in the controls row; this row keeps the panel lined up with
    // an enemy's.
    lines.push(Line::raw(""));
    for l in status_lines(&statuses, rect.width)
        .into_iter()
        .take(STATUS_ROWS)
    {
        lines.push(l.alignment(Alignment::Center));
    }
    f.render_widget(Paragraph::new(lines), below);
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
    /// It has acted this turn: show no intent until yours begins.
    intent_hidden: bool,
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
    /// Which frame of its sprite it shows, and how far that is moved.
    pose: EnemyPose,
    /// Its eyes are shut.
    blink: bool,
    /// The right edge of the stage: where an enemy that runs away runs to.
    stage_right: u16,
}

/// The art of a dying enemy `p` of the way through the death of its act, in its colours.
fn dying_art(kind: EnemyKind, p: f32, tone: Tone) -> Vec<Line<'static>> {
    let art = enemy_art(kind);
    let lines = death::frame(art, death::style(kind), death::is_boss(kind), p);
    let refs: Vec<&str> = lines.iter().map(String::as_str).collect();
    enemy_lines(&refs, kind, tone)
}

/// A frame of its sprite with part of it crumbled away (or none, when the dissolve is 0),
/// in its colours.
fn crumbled_art(
    kind: EnemyKind,
    frame: &str,
    dissolve: f32,
    tone: Tone,
    blink: bool,
) -> Vec<Line<'static>> {
    let art = crate::art::enemy_sprite(kind).frame(frame).art;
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

/// The top of an enemy's panel: `head` above its picture, which stands on the ground line,
/// raised `-pose.dy` rows (a hop; a negative `dy` only) and moved `pose.dx` columns. A picture
/// that moves sideways is drawn over whatever is beside it, so it comes back as a rect and
/// its lines to draw after the panel (the panel has blank rows where it was).
fn place(
    head: Vec<Line<'static>>,
    art: Vec<Line<'static>>,
    w: u16,
    pose: EnemyPose,
    rect: Rect,
    bounds: Rect,
) -> (Vec<Line<'static>>, Option<(Rect, Vec<Line<'static>>)>) {
    let lift = (-pose.dy).max(0) as usize;
    if pose.dx == 0 {
        return (stack(head, center_block(art, w), lift), None);
    }
    let widest = art.iter().map(|l| l.width()).max().unwrap_or(0) as u16;
    let rows = art.len() as u16;
    let used = head.len() + art.len();
    let room = TOP_H.saturating_sub(used);
    let top = room - lift.min(room) + head.len();
    let blank = vec![Line::raw(""); art.len()];
    let lines = stack(head, blank, lift);
    let x = (rect.x as i32 + (w.saturating_sub(widest) / 2) as i32 + pose.dx as i32).clamp(
        bounds.x as i32,
        bounds.right().saturating_sub(widest) as i32,
    );
    let at = Rect::new(x as u16, rect.y + top as u16, widest, rows).intersection(bounds);
    (lines, Some((at, art)))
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
        SlotView::Ghost {
            kind,
            dissolve,
            exit,
        } if dissolve > 0.0 => {
            let tone = v.flash.map_or(Tone::Normal, Tone::Flash);
            match exit {
                // An enemy that dies, in the way of its act.
                Exit::Dies => {
                    let art = center_block(dying_art(kind, dissolve, tone), w);
                    f.render_widget(Paragraph::new(stack(Vec::new(), art, 0)), rect);
                }
                // An enemy that runs away hops off to the right, over whatever is beside it.
                Exit::Flees => {
                    let wide = Rect::new(
                        rect.x,
                        rect.y,
                        v.stage_right.saturating_sub(rect.x).max(rect.width),
                        rect.height,
                    );
                    let run = flee_shift(dissolve, wide.width);
                    let art = indent(
                        center_block(crumbled_art(kind, gloam_art::IDLE, 0.0, tone, false), w),
                        run,
                    );
                    let hop = usize::from(flee_hop(dissolve));
                    f.render_widget(Paragraph::new(stack(Vec::new(), art, hop)), wide);
                }
            }
            return;
        }
        // An enemy that dies in its sprite's own `death` animation.
        SlotView::Death { kind, pose } => {
            let tone = v.flash.map_or(Tone::Normal, Tone::Flash);
            let art = crumbled_art(kind, pose.frame, 0.0, tone, false);
            let (lines, overlay) = place(Vec::new(), art, w, pose, rect, f.area());
            f.render_widget(Paragraph::new(lines), rect);
            if let Some((at, lines)) = overlay {
                f.render_widget(Paragraph::new(lines), at);
            }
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
    let intent = if v.intent_hidden {
        Line::raw("")
    } else {
        intent_line(c, i, v.intent, v.pulse_ms, v.hurts)
    };
    let head = vec![marker, intent];
    let art = crumbled_art(
        standing.unwrap_or(e.kind),
        v.pose.frame,
        veil,
        tone,
        v.blink,
    );
    let pose = EnemyPose {
        dy: v.pose.dy - v.lift as i16,
        ..v.pose
    };
    let (mut lines, overlay) = place(head, art, w, pose, rect, f.area());
    // What the aimed attack would take off after Block soaks some of it.
    let doomed = v.preview.map_or(0, |(shown, _, hits)| {
        damage_through_block(shown, hits, v.block)
    });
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
    if let Some((at, lines)) = overlay {
        f.render_widget(Paragraph::new(lines), at);
    }
}

// ---- log, hand, bottom bar ----------------------------------------------

/// The aiming and discarding message: a small window above the enemies, so that it covers
/// neither the hand (a lifted card reaches high) nor the controls. Nothing under it can be
/// clicked through it.
fn draw_message(f: &mut Frame, stage: Rect, ui: &CombatSession, hits: &mut Vec<HitRegion>) {
    let Some((text, color)) = mode_bar(ui) else {
        return;
    };
    let text = text.trim().to_string();
    let w = (text.chars().count() as u16 + 4).min(stage.width.saturating_sub(4));
    let r = Rect::new(
        stage.x + stage.width.saturating_sub(w) / 2,
        stage.y + 1,
        w,
        3,
    );
    f.render_widget(Clear, r);
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(bold(color));
    let inner = block.inner(r);
    f.render_widget(block, r);
    f.render_widget(
        Paragraph::new(Line::styled(text, bold(color))).alignment(Alignment::Center),
        inner,
    );
    hits.push(HitRegion {
        rect: r,
        hit: Hit::Message,
    });
}

/// The three cards an incense offers, side by side under the message, over the stage.
fn draw_offers(f: &mut Frame, stage: Rect, ui: &CombatSession, hits: &mut Vec<HitRegion>) {
    let Some(choices) = ui.offered() else {
        return;
    };
    let gap = 2;
    let total = CARD_W * 3 + gap * 2;
    let x0 = stage.x + stage.width.saturating_sub(total) / 2;
    // Below the message when the stage is tall enough, else centered.
    let free = stage.height.saturating_sub(CARD_H);
    let y = stage.y + free.min(4).max(free / 2);
    let bounds = f.area();
    for (i, id) in choices.into_iter().enumerate() {
        let x = x0 + i as u16 * (CARD_W + gap);
        let r = Rect::new(x, y, CARD_W, CARD_H).intersection(bounds);
        if r.width < CARD_W || r.height < CARD_H {
            continue;
        }
        let card = CardRef::new(id);
        render_card(
            f.buffer_mut(),
            r,
            card,
            CardLook {
                selected: i == ui.offer_cursor,
                playable: true,
            },
            &plain_segments(card),
            None,
        );
        hits.push(HitRegion {
            rect: r,
            hit: Hit::Offer(i),
        });
    }
}

/// The keys of a fight, one line each, for the settings menu.
pub(super) fn key_lines(can_quit: bool) -> Vec<(&'static str, &'static str)> {
    vec![
        ("←/→  1-9", "select a card"),
        ("Enter", "play it, or aim it"),
        ("e", "end your turn"),
        ("F1-F3", "use an incense"),
        ("c", "the combat log"),
        ("i", "inspect"),
        ("d", "your deck"),
        ("m", "the map"),
        ("p", "the piles"),
        ("o  ?", "this menu"),
        ("q", if can_quit { "quit" } else { "the main menu" }),
    ]
}

/// A bar across the screen for the states where a click does something other
/// than play a card, so a stray one can't be mistaken for a play.
fn mode_bar(ui: &CombatSession) -> Option<(String, Color)> {
    let p = ui.prompt()?;
    // What is asked is the session's; the keys that answer it are this screen's.
    let (hint, color) = match p.kind {
        PromptKind::Aiming | PromptKind::Throwing => (
            ": click an enemy, or ←/→ and Enter.   Esc cancels",
            theme::SELECT,
        ),
        PromptKind::Confirming => (
            ": click the card or here, or Enter plays.   Esc cancels",
            theme::SELECT,
        ),
        PromptKind::Discarding => ("   ←/→ select, Enter discards", theme::BAD),
        PromptKind::PickingIncense => ("   F1-F3 or click an incense", theme::SELECT),
        PromptKind::PickingCard => ("   ←/→ select, Enter picks", theme::SELECT),
        PromptKind::Choosing => ("   ←/→ select, Enter takes", theme::SELECT),
        PromptKind::Keeping => (
            "   ←/→ select, Enter marks or unmarks, e or Done finishes",
            theme::SELECT,
        ),
    };
    Some((format!("  {}   {}{hint}  ", p.tag, p.text), color))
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
    ui: &CombatSession,
    hits: &mut Vec<HitRegion>,
    anchors: &mut Anchors,
    anim: &Anim,
    tip_ok: bool,
) {
    let c = &ui.combat;
    anchors.hand.clear();
    anchors.hand_drawn.clear();
    if c.hand.is_empty() {
        return;
    }
    // The hand hangs from the bottom edge: a card shows its top rows, and the rest is
    // below the window. The card being pointed at (or aimed) is the focus.
    let bottom = area.bottom();
    let rows: Vec<CardRows> = c
        .hand
        .iter()
        .map(|card| card_rows(card.card_ref()))
        .collect();
    let aimed = ui
        .targeting
        .filter(|t| t.incense.is_none())
        .map(|t| t.hand_index);
    // A card is lifted when it is pointed at (or aimed); with none pointed at, they rest.
    let focus = aimed
        .or(ui.confirming)
        .or(ui.focused.then_some(ui.selected));
    let laid = layout(&rows, focus, ui.targeting.is_some(), area.width);
    let discarding = matches!(c.phase, Phase::Discarding { .. });
    let picking = matches!(c.phase, Phase::PickingCard { .. });
    let keeping = matches!(c.phase, Phase::Keeping { .. });
    let mut tip: Option<(Rect, CardRef)> = None;
    let preview = c.preview();
    // Back to front, so the card in front wins where two meet (and the last mouse area
    // pushed is the first found).
    for &i in &laid.back_to_front {
        let (card, slot) = (&c.hand[i], laid.slots[i]);
        let selected = Some(i) == focus && !ui.is_over();
        // Cards slide sideways to close a gap.
        let home = area.x + slot.x;
        let x = anim.hand_x(card.uid, home);
        let top = bottom.saturating_sub(slot.shown);
        let visible = Rect::new(x, top, CARD_W, slot.shown);
        // Flights to and from the hand use the card's whole rect, which runs off the bottom.
        anchors
            .hand_drawn
            .push((card.uid, Rect::new(x, top, CARD_W, CARD_H)));
        // The slide toward home: where it will rest, not where it is drawn now.
        anchors
            .hand
            .push((card.uid, Rect::new(home, top, CARD_W, CARD_H)));
        // While aiming, only the card being aimed stays lit.
        let aiming_elsewhere = ui
            .targeting
            .is_some_and(|t| t.incense.is_some() || t.hand_index != i)
            || ui.confirming.is_some_and(|c| c != i);
        let playable = ui.card_usable(i) && !aiming_elsewhere;
        // A card still flying in from the draw pile isn't there yet.
        let arrived = !anim.hidden(card.uid);
        if arrived {
            let now = c.cost_of(card);
            let whole = Rect::new(0, 0, CARD_W, CARD_H);
            let mut scratch = Buffer::empty(whole);
            render_card_with_later(
                &mut scratch,
                whole,
                card.card_ref(),
                CardLook { selected, playable },
                &ui.card_segments(i),
                Some(now),
                Some(preview.cost_later.get(i).copied().unwrap_or(now)),
            );
            blit(f.buffer_mut(), &scratch, x, top, slot.shown);
            // A discard is a different thing to do with a card: red frames.
            if discarding {
                tint_border(f, visible, theme::BAD);
            }
            if picking || keeping {
                tint_border(f, visible, theme::SELECT);
            }
            // A card Pin keeps (marked now, or kept through the turn that ended) wears a pin.
            if ui.is_kept(i) {
                tint_border(f, visible, theme::GOOD);
                let pin = icons::status_glyphs(Status::Pin);
                f.render_widget(
                    Paragraph::new(Span::styled(format!(" {pin} "), bold(theme::GOOD))),
                    Rect::new(x + 4, top, 3, 1).intersection(f.area()),
                );
            }
            // Only a card that is there can be pointed at.
            // One column wider than the card, so the column between two cards is on the
            // card to its left and the pointer never falls into a gap and lets the hand go.
            let reach = (visible.width + 1).min(area.right().saturating_sub(visible.x));
            hits.push(HitRegion {
                rect: Rect::new(visible.x, visible.y, reach, visible.height),
                hit: Hit::Card(i),
            });
        }
        if selected && arrived && tip_ok {
            tip = Some((Rect::new(x, top, CARD_W, slot.shown), card.card_ref()));
        }
    }
    // Explain the card being looked at (after a short pause), unless the
    // player is busy aiming it (the enemies must stay in view then).
    if let (Some((anchor, card)), None, None) = (tip, ui.targeting, ui.confirming) {
        let bounds = Rect::new(0, 1, f.area().width, f.area().height.saturating_sub(1));
        // Beside the card: cards are taller than they are wide, so the room is at the side.
        draw_card_tooltip(f, bounds, anchor, TipSide::Beside, card);
    }
}

fn draw_banner(
    f: &mut Frame,
    stage: Rect,
    run: &Run,
    ui: &CombatSession,
    hits: &mut Vec<HitRegion>,
) {
    let won = ui.combat.phase == Phase::Won;
    let (title, sub) = fight_banner(won, ui.kind);
    let color = if won { theme::GOOD } else { theme::BAD };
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
