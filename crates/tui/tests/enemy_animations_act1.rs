//! Every common enemy of act 1 has its animations: idle, windup, attack, hit and death, and
//! one for each non-attack move it has.

/// The act-1 common (non-elite, non-boss) enemies, with their non-attack animations.
/// (Rot Hound was the first one drawn.)
const ENEMIES: &[(&str, &[&str])] = &[
    ("mire_leech", &[]),
    ("bog_wisp", &["block"]),
    ("rot_hound", &["debuff"]),
    ("lantern_toad", &["move_croak"]),
    ("cinder_moth", &["other"]),
    ("hollow_pilgrim", &["buff"]),
    ("spore_cluster", &["debuff"]),
    ("sporeling", &[]),
    ("gutter_rat", &["move_steal"]),
    ("marsh_crawler", &["move_spit"]),
    ("candle_wraith", &["move_hex"]),
    ("tallow_brute", &["move_roar"]),
    ("mire_midge", &["debuff"]),
    ("reed_shade", &[]),
];

#[test]
fn act1_common_enemies_have_their_animations() {
    for (name, extra) in ENEMIES {
        let sprite = gloam_art::enemy(name).unwrap_or_else(|| panic!("{name}: no sprite"));
        for anim in ["idle", "windup", "attack", "hit", "death"]
            .iter()
            .chain(extra.iter())
        {
            let a = sprite
                .animation(anim)
                .unwrap_or_else(|| panic!("{name}: no `{anim}` animation"));
            assert!(!a.steps.is_empty(), "{name}: `{anim}` has no steps");
        }
        let idle = sprite.animation("idle").unwrap();
        assert!(idle.looped, "{name}: idle does not loop");
        assert!(idle.steps.len() >= 2, "{name}: idle needs 2 frames or more");
        let attack = sprite.animation("attack").unwrap();
        assert!(
            attack.steps.iter().any(|s| s.dx < 0),
            "{name}: attack never moves toward the player"
        );
        let death = sprite.animation("death").unwrap();
        assert!(death.steps.len() >= 3, "{name}: death is too short");
        assert_ne!(
            death.steps.last().unwrap().frame,
            "idle",
            "{name}: death ends on idle"
        );
    }
}

/// Each enemy's moves with the number of hits they deal (as `sprite_preview --moves` counts
/// them from core's move data; hand-written here so the test needs no game rules).
const MOVE_HITS: &[(&str, &[(&str, usize)])] = &[
    ("mire_leech", &[("bite", 1), ("latch", 1)]),
    ("bog_wisp", &[("flicker", 0), ("zap", 1)]),
    ("rot_hound", &[("lunge", 2), ("howl", 0)]),
    ("lantern_toad", &[("croak", 0), ("slam", 1)]),
    ("cinder_moth", &[("dust", 0), ("swoop", 1)]),
    ("hollow_pilgrim", &[("chant", 0), ("strike", 1)]),
    ("spore_cluster", &[("puff", 0), ("burst", 1)]),
    ("sporeling", &[("nibble", 1)]),
    ("gutter_rat", &[("nibble", 1), ("steal", 1)]),
    ("marsh_crawler", &[("gnaw", 1), ("spit", 1)]),
    ("candle_wraith", &[("hex", 0), ("rake", 2)]),
    ("tallow_brute", &[("cleave", 1), ("roar", 0)]),
    ("mire_midge", &[("sting", 1), ("drone", 0)]),
    ("reed_shade", &[("lash", 1), ("snare", 1)]),
    ("barrow_crow", &[("peck", 2), ("caw", 0)]),
    ("ember_imp", &[("spark", 1), ("cackle", 0)]),
];

#[test]
fn every_hit_of_a_move_has_a_marker() {
    for (name, moves) in MOVE_HITS {
        let sprite = gloam_art::enemy(name).unwrap_or_else(|| panic!("{name}: no sprite"));
        let markers = |anim: &str| {
            sprite
                .animation(anim)
                .map(|a| a.steps.iter().filter(|s| s.hit).count())
        };
        for (mv, hits) in *moves {
            let own = format!("move_{mv}");
            let (anim, count) = match markers(&own) {
                Some(n) => (own, n),
                None if *hits > 0 => ("attack".to_string(), markers("attack").unwrap()),
                None => continue,
            };
            assert_eq!(
                count, *hits,
                "{name}: `{anim}` has {count} hit markers, move `{mv}` deals {hits}"
            );
        }
    }
}
