//! Every enemy has the animations the combat screen plays, checked for all of `EnemyKind::ALL`.
//!
//! What an enemy must have is derived from `core`: its tier comes from the encounters it
//! appears in, and its moves, their hit counts and their kind come from its move data. Only
//! the few things core cannot say (size limits, the allow lists) are written out below.

use std::collections::BTreeSet;

use gloam_core::effect::Effect;
use gloam_core::encounter::EncounterId;
use gloam_core::enemy::{EnemyKind, EnemyMove};
use gloam_core::rewards::RoomKind;
use gloam_tui::anim::MoveKind;
use gloam_tui::art::enemy_sprite;
use ratatui::text::Line;

/// How many enemies there are. Adding one means adding its sprite, so this changes with it.
const KINDS: usize = 53;

/// The widest a frame may be, in terminal cells (the enemy panel's width).
const MAX_WIDTH: usize = 28;

/// Animations no move of the enemy plays, as (enemy, animation): art drawn for a name the
/// screen never asks for (`MoveKind` says the move is a debuff, not `other`/`buff`).
const UNUSED_ANIMATIONS: &[(&str, &str)] = &[("cinder_moth", "other"), ("ember_imp", "buff")];

/// Moves that show no animation of their own and no generic one either (the screen falls back
/// to a pulse), as (enemy, move).
const PULSE_MOVES: &[(&str, &str)] = &[("cinder_moth", "Dust"), ("ember_imp", "Cackle")];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Tier {
    Common,
    Elite,
    Boss,
}

/// The tier of an enemy: common when any plain fight has it, else what its encounters are.
/// (A boss's minions are common enemies of their own.)
fn tier(kind: EnemyKind) -> Tier {
    let mut found = None;
    for id in EncounterId::ALL {
        if !id.enemies().contains(&kind) {
            continue;
        }
        match id.tier() {
            RoomKind::Boss => found = found.or(Some(Tier::Boss)),
            RoomKind::Elite => found = found.or(Some(Tier::Elite)),
            _ => return Tier::Common,
        }
    }
    found.unwrap_or(Tier::Common)
}

/// The sprite file name of an enemy: its id in snake case.
fn snake(kind: EnemyKind) -> String {
    let mut out = String::new();
    for (i, c) in format!("{kind:?}").chars().enumerate() {
        if c.is_uppercase() && i > 0 {
            out.push('_');
        }
        out.extend(c.to_lowercase());
    }
    out
}

/// How many hits a move deals, from its effects.
fn hits_of(mv: EnemyMove) -> usize {
    mv.effects()
        .iter()
        .map(|e| match e {
            Effect::Damage { hits, .. } | Effect::MushAttack { hits, .. } => *hits as usize,
            Effect::DamageFromStatus { .. } => 1,
            _ => 0,
        })
        .sum()
}

/// `Grave Chill` is `move_grave_chill`.
fn own_animation(mv: EnemyMove) -> String {
    let name: String = mv
        .name()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '_'
            }
        })
        .collect();
    format!("move_{name}")
}

/// The animation the screen plays for a move that is not a strike, when it has no own one.
fn generic_animation(kind: MoveKind) -> &'static str {
    match kind {
        MoveKind::Block => "block",
        MoveKind::Buff => "buff",
        MoveKind::Debuff => "debuff",
        _ => "other",
    }
}

fn row_limit(tier: Tier) -> usize {
    match tier {
        Tier::Boss => 18,
        Tier::Elite => 15,
        Tier::Common => 11,
    }
}

#[test]
fn every_enemy_is_checked() {
    assert_eq!(EnemyKind::ALL.len(), KINDS);
    let names: BTreeSet<String> = EnemyKind::ALL.into_iter().map(snake).collect();
    assert_eq!(names.len(), KINDS, "two enemies share a sprite name");
    for kind in EnemyKind::ALL {
        assert!(
            gloam_art::enemy(&snake(kind)).is_some(),
            "{kind:?}: no sprite"
        );
    }
}

/// Idle, windup, attack, hit and death exist and have steps; idle loops; the attack moves
/// toward the player; the death plays once. Bosses move harder than elites, elites than the rest.
#[test]
fn every_enemy_has_its_basic_animations() {
    let mut bad = Vec::new();
    for kind in EnemyKind::ALL {
        let sprite = enemy_sprite(kind);
        let tier = tier(kind);
        for name in ["idle", "windup", "attack", "hit", "death"] {
            match sprite.animation(name) {
                None => bad.push(format!("{kind:?}: no `{name}` animation")),
                Some(a) if a.steps.is_empty() => bad.push(format!("{kind:?}: `{name}` is empty")),
                Some(_) => {}
            }
        }
        let (Some(idle), Some(windup), Some(attack), Some(death)) = (
            sprite.animation("idle"),
            sprite.animation("windup"),
            sprite.animation("attack"),
            sprite.animation("death"),
        ) else {
            continue;
        };
        let (idle_steps, windup_steps, lunge, death_steps) = match tier {
            Tier::Boss => (3, 3, -6, 5),
            Tier::Elite => (2, 1, -4, 1),
            Tier::Common => (2, 1, -1, 3),
        };
        if !idle.looped {
            bad.push(format!("{kind:?}: idle does not loop"));
        }
        if idle.steps.len() < idle_steps {
            bad.push(format!("{kind:?}: idle has under {idle_steps} steps"));
        }
        if windup.steps.len() < windup_steps {
            bad.push(format!("{kind:?}: windup has under {windup_steps} steps"));
        }
        if !attack.steps.iter().any(|s| s.dx <= lunge) {
            bad.push(format!("{kind:?}: attack never reaches dx {lunge}"));
        }
        if tier != Tier::Common && death.looped {
            bad.push(format!("{kind:?}: death loops"));
        }
        if death.steps.len() < death_steps {
            bad.push(format!("{kind:?}: death has under {death_steps} steps"));
        }
        if death.steps.last().map(|s| s.frame) == Some("idle") {
            bad.push(format!("{kind:?}: death ends on idle"));
        }
        if tier == Tier::Boss {
            let frames: BTreeSet<_> = death.steps.iter().map(|s| s.frame).collect();
            if frames.len() < 5 {
                bad.push(format!("{kind:?}: death reuses too few frames"));
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// A common enemy's death ends lower than its idle stands.
#[test]
fn common_deaths_end_low() {
    let mut bad = Vec::new();
    for kind in EnemyKind::ALL {
        if tier(kind) != Tier::Common {
            continue;
        }
        let sprite = enemy_sprite(kind);
        let last = sprite.animation("death").and_then(|d| d.steps.last());
        if let Some(last) = last {
            let rows = sprite.frame(last.frame).art.len();
            if rows >= sprite.idle().art.len() {
                bad.push(format!("{kind:?}: death ends on {rows} rows"));
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// Each damaging move shows one hit marker per hit, in its own `move_<name>` animation or
/// else in `attack`; a move that deals nothing never marks a hit.
#[test]
fn hit_markers_match_the_moves() {
    let mut bad = Vec::new();
    for kind in EnemyKind::ALL {
        let sprite = enemy_sprite(kind);
        for mv in kind.moves() {
            let hits = hits_of(mv);
            let own = sprite.animation(&own_animation(mv));
            let anim = if hits == 0 {
                own
            } else {
                own.or_else(|| sprite.animation("attack"))
            };
            let Some(anim) = anim else {
                if hits > 0 {
                    bad.push(format!("{kind:?} {}: no animation", mv.name()));
                }
                continue;
            };
            let marked = anim.steps.iter().filter(|s| s.hit).count();
            if marked != hits {
                bad.push(format!(
                    "{kind:?} {}: {marked} markers in `{}` for {hits} hits",
                    mv.name(),
                    anim.name
                ));
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// A move that is not a strike has an animation of its own or the generic one for what it
/// does; a boss has one of its own for each of its moves. No animation is left unused.
#[test]
fn every_move_is_animated_and_every_animation_is_used() {
    let mut bad = Vec::new();
    for kind in EnemyKind::ALL {
        let name = snake(kind);
        let sprite = enemy_sprite(kind);
        let mut used: BTreeSet<String> = ["idle", "windup", "attack", "hit", "death"]
            .into_iter()
            .map(String::from)
            .collect();
        for mv in kind.moves() {
            let own = own_animation(mv);
            let generic = generic_animation(MoveKind::of(mv));
            if hits_of(mv) == 0 {
                let animated =
                    sprite.animation(&own).is_some() || sprite.animation(generic).is_some();
                if !animated && !PULSE_MOVES.contains(&(name.as_str(), mv.name())) {
                    bad.push(format!("{kind:?} {}: no `{own}` or `{generic}`", mv.name()));
                }
                if animated && PULSE_MOVES.contains(&(name.as_str(), mv.name())) {
                    bad.push(format!("{kind:?} {}: drop it from PULSE_MOVES", mv.name()));
                }
                used.insert(generic.into());
            }
            if tier(kind) == Tier::Boss && sprite.animation(&own).is_none() && mv_is_signature(mv) {
                bad.push(format!("{kind:?} {}: a boss move needs `{own}`", mv.name()));
            }
            used.insert(own);
        }
        for a in sprite.animations {
            let listed = UNUSED_ANIMATIONS.contains(&(name.as_str(), a.name));
            match (used.contains(a.name), listed) {
                (true, true) => bad.push(format!("{kind:?}: `{}` is used: unlist it", a.name)),
                (false, false) => bad.push(format!("{kind:?}: `{}` belongs to no move", a.name)),
                _ => {}
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// Boss moves that are not plain strikes show a picture of their own.
fn mv_is_signature(mv: EnemyMove) -> bool {
    hits_of(mv) == 0
}

/// Every frame of every sprite (not only `idle`) fits the enemy panel, and none is taller
/// than the idle frame. (No frame needs an allow list today; `slag_beetle`'s wide frames reach
/// 26 cells, inside the limit.)
#[test]
fn every_frame_fits_the_panel() {
    let mut bad = Vec::new();
    for kind in EnemyKind::ALL {
        let sprite = enemy_sprite(kind);
        let rows_max = row_limit(tier(kind));
        let idle_rows = sprite.idle().art.len();
        // A boss's portrait fills most of its panel.
        assert!(
            tier(kind) != Tier::Boss || idle_rows >= 8,
            "{kind:?}: a boss idle has {idle_rows} rows"
        );
        for frame in sprite.frames {
            let rows = frame.art.len();
            let width = frame
                .art
                .iter()
                .map(|r| Line::raw(*r).width())
                .max()
                .unwrap_or(0);
            let at = format!("{kind:?}/{}", frame.name);
            if width > MAX_WIDTH {
                bad.push(format!("{at}: {width} cells wide"));
            }
            if rows > rows_max {
                bad.push(format!("{at}: {rows} rows, limit {rows_max}"));
            }
            if rows > idle_rows {
                bad.push(format!("{at}: {rows} rows, idle has {idle_rows}"));
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}
