//! Every elite enemy has the animations the combat screen plays for an attack, a hit and a
//! death, and its idle loops.

use gloam_core::effect::Effect;
use gloam_core::enemy::EnemyKind;

/// The sprite file of each enemy that is only met as an elite (see `EncounterId::elites`).
const ELITES: [&str; 10] = [
    "drowned_warden",
    "twin_bell",
    "hexed_stag",
    "ossuary_knight",
    "pallbearer",
    "reliquary",
    "mortsafe",
    "thunderhead",
    "cinder_colossus",
    "obsidian_sentinel",
];

#[test]
fn elites_define_attack_hit_and_death() {
    for name in ELITES {
        let sprite = gloam_art::enemy(name).unwrap_or_else(|| panic!("no sprite {name}"));
        for anim in ["windup", "attack", "hit", "death"] {
            let a = sprite
                .animation(anim)
                .unwrap_or_else(|| panic!("{name} has no `{anim}` animation"));
            assert!(!a.steps.is_empty(), "{name} `{anim}` has no steps");
        }
    }
}

#[test]
fn elites_idle_loops_and_attack_lunges() {
    for name in ELITES {
        let sprite = gloam_art::enemy(name).unwrap();
        let idle = sprite
            .animation("idle")
            .unwrap_or_else(|| panic!("{name} has no `idle` animation"));
        assert!(idle.looped, "{name} idle does not loop");
        assert!(idle.steps.len() >= 2, "{name} idle is a single step");
        let attack = sprite.animation("attack").unwrap();
        assert!(
            attack.steps.iter().any(|s| s.dx <= -4),
            "{name} attack does not lunge toward the player"
        );
        let death = sprite.animation("death").unwrap();
        assert!(!death.looped, "{name} death loops");
    }
}

#[test]
fn elites_frames_stay_in_the_sprite_box() {
    for name in ELITES {
        let sprite = gloam_art::enemy(name).unwrap();
        let idle_rows = sprite.idle().art.len();
        for anim in sprite.animations {
            for step in anim.steps {
                let frame = sprite.frame(step.frame);
                assert!(
                    frame.art.len() <= idle_rows,
                    "{name} frame {} is taller than idle",
                    step.frame
                );
            }
        }
    }
}

fn snake(kind: &EnemyKind) -> String {
    let mut out = String::new();
    for (i, c) in format!("{kind:?}").chars().enumerate() {
        if c.is_uppercase() && i > 0 {
            out.push('_');
        }
        out.extend(c.to_lowercase());
    }
    out
}

/// Each damaging move shows one hit marker for each hit it deals, in its own `move_<name>`
/// animation or else in `attack`.
#[test]
fn elites_hit_markers_match_their_moves() {
    for name in ELITES {
        let kind = EnemyKind::ALL
            .into_iter()
            .find(|k| snake(k) == name)
            .unwrap_or_else(|| panic!("no enemy {name}"));
        let sprite = gloam_art::enemy(name).unwrap();
        for mv in kind.moves() {
            let hits: u32 = mv
                .effects()
                .iter()
                .map(|e| match e {
                    Effect::Damage { hits, .. } | Effect::MushAttack { hits, .. } => *hits,
                    Effect::DamageFromStatus { .. } => 1,
                    _ => 0,
                })
                .sum();
            if hits == 0 {
                continue;
            }
            let own = format!("move_{}", mv.name().to_lowercase().replace(' ', "_"));
            let anim = sprite
                .animation(&own)
                .or_else(|| sprite.animation("attack"))
                .unwrap();
            let markers = anim.steps.iter().filter(|s| s.hit).count() as u32;
            assert_eq!(
                markers,
                hits,
                "{name} {}: {markers} hit markers in `{}` for {hits} hits",
                mv.name(),
                anim.name
            );
        }
    }
}
