//! Every boss has the animations the combat screen plays for an attack, a hit and a death,
//! a long theatrical death, and an animation of its own for each signature move.

/// The sprite file of each act boss (see `EncounterId::bosses`) and the moves that have an
/// animation of their own.
const BOSSES: [(&str, &[&str]); 6] = [
    ("mother_mire", &["move_summon", "move_frenzy", "move_crush"]),
    (
        "lampwright",
        &["move_oil_slick", "move_flare", "move_blaze"],
    ),
    (
        "sexton",
        &["move_knell", "move_dig", "move_scythe", "move_interment"],
    ),
    (
        "cairn_king",
        &[
            "move_crown_guard",
            "move_decree",
            "move_landslide",
            "move_entomb",
        ],
    ),
    (
        "ashen_tempest",
        &[
            "move_gust",
            "move_hail",
            "move_surge",
            "move_eye_of_the_storm",
        ],
    ),
    (
        "slag_titan",
        &["move_forge_armor", "move_quake", "move_meltdown"],
    ),
];

#[test]
fn bosses_define_attack_hit_and_death() {
    for (name, _) in BOSSES {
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
fn bosses_have_heavy_motion() {
    for (name, _) in BOSSES {
        let sprite = gloam_art::enemy(name).unwrap();
        let idle = sprite.animation("idle").unwrap();
        assert!(idle.looped, "{name} idle does not loop");
        assert!(idle.steps.len() >= 3, "{name} idle has fewer than 3 steps");
        let windup = sprite.animation("windup").unwrap();
        assert!(windup.steps.len() >= 3, "{name} windup is not multi-step");
        let attack = sprite.animation("attack").unwrap();
        assert!(
            attack.steps.iter().any(|s| s.dx <= -6),
            "{name} attack does not lunge hard toward the player"
        );
        let death = sprite.animation("death").unwrap();
        assert!(!death.looped, "{name} death loops");
        assert!(death.steps.len() >= 5, "{name} death is too short");
        let frames: std::collections::HashSet<_> = death.steps.iter().map(|s| s.frame).collect();
        assert!(frames.len() >= 5, "{name} death reuses too few frames");
    }
}

#[test]
fn bosses_animate_their_signature_moves() {
    for (name, moves) in BOSSES {
        let sprite = gloam_art::enemy(name).unwrap();
        for m in moves {
            assert!(
                sprite.animation(m).is_some(),
                "{name} has no `{m}` animation"
            );
        }
    }
}

fn snake(kind: &gloam_core::enemy::EnemyKind) -> String {
    let text = format!("{kind:?}");
    let mut out = String::new();
    for (i, c) in text.chars().enumerate() {
        if c.is_uppercase() && i > 0 {
            out.push('_');
        }
        out.extend(c.to_lowercase());
    }
    out
}

fn markers(anim: &gloam_art::Animation) -> usize {
    anim.steps.iter().filter(|s| s.hit).count()
}

/// Each damaging move of a boss shows one hit marker per hit it deals, in its own `move_<name>`
/// animation, or in `attack` when it has none. The hit counts come from core's move data.
#[test]
fn bosses_mark_one_hit_per_hit_of_every_attack() {
    use gloam_core::effect::Effect;
    for (name, _) in BOSSES {
        let sprite = gloam_art::enemy(name).unwrap();
        let kind = gloam_core::enemy::EnemyKind::ALL
            .into_iter()
            .find(|k| snake(k) == name)
            .unwrap_or_else(|| panic!("no enemy {name}"));
        for mv in kind.moves() {
            let hits: usize = mv
                .effects()
                .iter()
                .map(|e| match e {
                    Effect::Damage { hits, .. } | Effect::MushAttack { hits, .. } => *hits as usize,
                    Effect::DamageFromStatus { .. } => 1,
                    _ => 0,
                })
                .sum();
            let own = format!(
                "move_{}",
                mv.name()
                    .to_lowercase()
                    .replace(|c: char| !c.is_ascii_alphanumeric(), "_")
            );
            if hits == 0 {
                if let Some(a) = sprite.animation(&own) {
                    assert_eq!(markers(a), 0, "{name} {own} marks a hit it does not deal");
                }
                continue;
            }
            let a = sprite
                .animation(&own)
                .or_else(|| sprite.animation("attack"))
                .unwrap_or_else(|| panic!("{name} {} has no animation", mv.name()));
            assert_eq!(
                markers(a),
                hits,
                "{name} {}: {hits} hits but {} markers in `{}`",
                mv.name(),
                markers(a),
                a.name
            );
        }
    }
}

#[test]
fn bosses_frames_stay_in_the_sprite_box() {
    for (name, _) in BOSSES {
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
