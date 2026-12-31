//! Every common enemy of act 2 (the Gravewarden's) has the animations the combat screen plays
//! for its basic moves.

use gloam_core::effect::Effect;
use gloam_core::enemy::{EnemyKind, EnemyMove};
use gloam_tui::art::enemy_sprite;

/// The common (not elite, not boss) enemies of the second act.
const ACT2_COMMON: &[EnemyKind] = &[
    EnemyKind::ShroudWidow,
    EnemyKind::GraveDigger,
    EnemyKind::CairnCrawler,
    EnemyKind::WakeMourner,
    EnemyKind::CoffinMimic,
    EnemyKind::BonePiper,
    EnemyKind::GravelGhoul,
    EnemyKind::HollowPenitent,
    EnemyKind::TombWight,
    EnemyKind::WindingSheet,
    EnemyKind::BarrowCrow,
];

#[test]
fn act2_common_enemies_define_attack_hit_and_death() {
    for kind in ACT2_COMMON {
        let sprite = enemy_sprite(*kind);
        for name in ["idle", "windup", "attack", "hit", "death"] {
            let anim = sprite
                .animation(name)
                .unwrap_or_else(|| panic!("{kind:?} has no `{name}` animation"));
            assert!(!anim.steps.is_empty(), "{kind:?} `{name}` has no steps");
        }
    }
}

#[test]
fn act2_idle_loops_and_attack_lunges_toward_the_player() {
    for kind in ACT2_COMMON {
        let sprite = enemy_sprite(*kind);
        let idle = sprite.animation("idle").unwrap();
        assert!(idle.looped, "{kind:?} idle must loop");
        assert!(idle.steps.len() >= 2, "{kind:?} idle should breathe");
        let attack = sprite.animation("attack").unwrap();
        assert!(
            attack.steps.iter().any(|s| s.dx < 0),
            "{kind:?} attack never moves toward the player"
        );
    }
}

#[test]
fn act2_death_ends_on_a_frame_shorter_than_idle() {
    for kind in ACT2_COMMON {
        let sprite = enemy_sprite(*kind);
        let death = sprite.animation("death").unwrap();
        let last = death.steps.last().unwrap();
        let rows = sprite.frame(last.frame).art.len();
        assert!(
            rows < sprite.idle().art.len(),
            "{kind:?} death should end low"
        );
    }
}

/// How many hits a move deals, as its effects list them.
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

#[test]
fn act2_attacks_carry_one_hit_marker_per_hit() {
    for kind in ACT2_COMMON {
        let sprite = enemy_sprite(*kind);
        for mv in kind.moves() {
            let hits = hits_of(mv);
            if hits == 0 {
                continue;
            }
            // The move's own animation wins; otherwise the generic `attack` plays.
            let anim = sprite
                .animation(&own_animation(mv))
                .or_else(|| sprite.animation("attack"))
                .unwrap();
            let markers = anim.steps.iter().filter(|s| s.hit).count();
            assert_eq!(
                markers,
                hits,
                "{kind:?} {} ({}): {markers} hit markers for {hits} hits",
                mv.name(),
                anim.name
            );
        }
    }
}
