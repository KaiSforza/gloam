//! Every common enemy of act 3 (Ashweather's) has the animations the combat screen plays for
//! its moves.

use gloam_core::effect::Effect;
use gloam_core::enemy::EnemyKind;
use gloam_tui::art::enemy_sprite;

/// The common (not elite, not boss) enemies whose first act is the third, with the animation
/// each of their non-attack moves plays (Ember Imp is done by the pilot and checked elsewhere).
const ACT3_COMMON: &[(EnemyKind, &[&str])] = &[
    (EnemyKind::SootSprite, &["debuff"]),
    (EnemyKind::HailWisp, &["debuff"]),
    (EnemyKind::CinderHound, &["move_howl"]),
    (EnemyKind::AshWretch, &["debuff", "move_smother"]),
    (EnemyKind::StaticWisp, &["block"]),
    (EnemyKind::SlagBeetle, &["block"]),
    (EnemyKind::GaleHarrier, &["debuff"]),
    (EnemyKind::SootHag, &["debuff"]),
    (EnemyKind::CharredZealot, &["buff"]),
    (EnemyKind::SmokeDrake, &["debuff", "move_breath"]),
    (EnemyKind::GlassGolem, &["block"]),
];

#[test]
fn act3_common_enemies_define_attack_hit_and_death() {
    for (kind, moves) in ACT3_COMMON {
        let sprite = enemy_sprite(*kind);
        for name in ["idle", "windup", "attack", "hit", "death"]
            .into_iter()
            .chain(moves.iter().copied())
        {
            let anim = sprite
                .animation(name)
                .unwrap_or_else(|| panic!("{kind:?} has no `{name}` animation"));
            assert!(!anim.steps.is_empty(), "{kind:?} `{name}` has no steps");
        }
    }
}

#[test]
fn act3_idle_loops_and_attack_lunges_toward_the_player() {
    for (kind, _) in ACT3_COMMON {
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
fn act3_death_ends_on_a_frame_shorter_than_idle() {
    for (kind, _) in ACT3_COMMON {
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

/// How many separate hits a move deals, from core's move data.
fn hits_of(mv: gloam_core::enemy::EnemyMove) -> usize {
    mv.effects()
        .iter()
        .map(|e| match e {
            Effect::Damage { hits, .. } | Effect::MushAttack { hits, .. } => *hits as usize,
            Effect::DamageFromStatus { .. } => 1,
            _ => 0,
        })
        .sum()
}

#[test]
fn act3_attacks_carry_one_hit_marker_per_hit() {
    for (kind, _) in ACT3_COMMON {
        let sprite = enemy_sprite(*kind);
        for mv in kind.moves() {
            let hits = hits_of(mv);
            if hits == 0 {
                continue;
            }
            let own = format!(
                "move_{}",
                mv.name()
                    .chars()
                    .map(|c| if c.is_ascii_alphanumeric() {
                        c.to_ascii_lowercase()
                    } else {
                        '_'
                    })
                    .collect::<String>()
            );
            let anim = sprite
                .animation(&own)
                .or_else(|| sprite.animation("attack"))
                .unwrap();
            let marked = anim.steps.iter().filter(|s| s.hit).count();
            assert_eq!(
                marked,
                hits,
                "{kind:?} {}: {marked} hit markers for {hits} hits",
                mv.name()
            );
        }
    }
}
