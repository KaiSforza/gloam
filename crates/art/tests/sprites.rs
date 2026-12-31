//! Invariants of every sprite file. The build script already refuses an invalid file; these
//! check what it cannot know of the generated registries, and re-check the files through the
//! public API.

use gloam_art::{Kind, Sprite, all, placeholder};

fn lookup(kind: Kind, name: &str) -> Option<&'static Sprite> {
    match kind {
        Kind::Enemy => gloam_art::enemy(name),
        Kind::Boss => gloam_art::boss(name),
        Kind::Ancient => gloam_art::ancient(name),
        Kind::Icon => gloam_art::icon(name),
        Kind::Card => gloam_art::card(name),
        Kind::Character => gloam_art::character(name),
    }
}

fn or_placeholder(kind: Kind, name: &str) -> &'static Sprite {
    match kind {
        Kind::Enemy => gloam_art::enemy_or_placeholder(name),
        Kind::Boss => gloam_art::boss_or_placeholder(name),
        Kind::Ancient => gloam_art::ancient_or_placeholder(name),
        Kind::Icon => gloam_art::icon_or_placeholder(name),
        Kind::Card => gloam_art::card_or_placeholder(name),
        Kind::Character => gloam_art::character_or_placeholder(name),
    }
}

fn cells(row: &str) -> usize {
    row.chars().count()
}

fn check(sprite: &Sprite) {
    let who = sprite.name;
    let idle = sprite
        .try_frame("idle")
        .unwrap_or_else(|| panic!("{who}: no idle"));
    let tallest = sprite.frames.iter().map(|f| f.art.len()).max().unwrap();
    assert_eq!(sprite.height, tallest, "{who}");
    let widest = sprite
        .frames
        .iter()
        .flat_map(|f| f.art)
        .map(|r| cells(r))
        .max();
    assert_eq!(sprite.width, widest.unwrap(), "{who}");
    assert!(
        idle.art.iter().any(|r| !r.trim().is_empty()),
        "{who} draws nothing"
    );
    let mut names: Vec<&str> = sprite.frames.iter().map(|f| f.name).collect();
    let n = names.len();
    names.dedup();
    assert_eq!(names.len(), n, "{who}: a frame name twice");
    for frame in sprite.frames {
        let at = format!("{who}.{}", frame.name);
        if let Some(color) = frame.color {
            assert_eq!(color.len(), frame.art.len(), "{at}: colour rows");
            for (y, (row, paint)) in frame.art.iter().zip(color).enumerate() {
                assert!(cells(paint) <= cells(row), "{at} row {y}: colour is longer");
                for (x, glyph) in row.chars().enumerate() {
                    let letter = paint.chars().nth(x).unwrap_or(' ');
                    assert_eq!(glyph == ' ', letter == ' ', "{at} row {y} column {x}");
                    if letter != ' ' {
                        assert!(
                            sprite.role(letter).is_some(),
                            "{at} row {y} column {x}: {letter:?} is not in the palette"
                        );
                    }
                }
            }
        }
    }
    for anim in sprite.animations {
        assert!(!anim.steps.is_empty(), "{who}.{}", anim.name);
        for step in anim.steps {
            assert!(
                sprite.try_frame(step.frame).is_some(),
                "{who}.{}: no frame {}",
                anim.name,
                step.frame
            );
            assert!(step.ms > 0, "{who}.{}", anim.name);
        }
    }
}

#[test]
fn every_sprite_is_valid() {
    let mut total = 0;
    for kind in Kind::ALL {
        let sprites = all(kind);
        let sorted = sprites.windows(2).all(|w| w[0].name < w[1].name);
        assert!(sorted, "{kind:?} is not sorted by name");
        for sprite in sprites {
            check(sprite);
            assert!(!sprite.name.starts_with('_'), "{kind:?}: {}", sprite.name);
            assert!(
                std::ptr::eq(lookup(kind, sprite.name).unwrap(), *sprite),
                "{kind:?}: {} is not found by its name",
                sprite.name
            );
            total += 1;
        }
    }
    assert!(total > 250, "only {total} sprites");
}

#[test]
fn the_placeholder_of_every_kind_is_valid_and_kept_out_of_the_registries() {
    for kind in Kind::ALL {
        let p = placeholder(kind);
        check(p);
        assert_eq!(p.name, "_placeholder");
        assert!(lookup(kind, "_placeholder").is_none(), "{kind:?}");
        assert!(all(kind).iter().all(|s| s.name != p.name), "{kind:?}");
        assert!(
            p.frame("idle").color.is_some(),
            "{kind:?} has no colour layer"
        );
    }
}

#[test]
fn an_unknown_name_shows_the_placeholder() {
    for kind in Kind::ALL {
        assert!(lookup(kind, "no_such_sprite").is_none(), "{kind:?}");
        let got = or_placeholder(kind, "no_such_sprite");
        assert!(std::ptr::eq(got, placeholder(kind)), "{kind:?}");
        if let Some(real) = all(kind).first() {
            assert!(
                std::ptr::eq(or_placeholder(kind, real.name), *real),
                "{kind:?}"
            );
        }
    }
}

#[test]
fn a_missing_frame_falls_back_to_idle() {
    let p = placeholder(Kind::Enemy);
    assert!(p.try_frame("no_such_frame").is_none());
    assert!(std::ptr::eq(p.frame("no_such_frame"), p.idle()));
    assert!(p.animation("no_such_animation").is_none());
}

#[test]
fn the_character_placeholder_has_every_pose() {
    let p = placeholder(Kind::Character);
    for pose in [
        "normal",
        "sway",
        "attacking",
        "casting",
        "buffing",
        "blocking",
        "hit",
        "resting",
        "shopping",
        "talking",
        "victory",
        "defeated",
    ] {
        assert!(p.try_frame(pose).is_some(), "{pose}");
    }
    assert_eq!(p.height, 18);
}

#[test]
fn the_kinds_have_their_usual_sizes() {
    assert!(all(Kind::Enemy).len() >= 53);
    assert!(
        all(Kind::Card)
            .iter()
            .all(|s| s.height == 5 && s.width <= 14)
    );
    assert!(
        all(Kind::Boss)
            .iter()
            .all(|s| s.height == 1 && s.width == 7)
    );
    assert!(placeholder(Kind::Card).height == 5 && placeholder(Kind::Card).width <= 14);
    assert!(placeholder(Kind::Enemy).height == 6);
    assert!(placeholder(Kind::Boss).width == 7);
    for s in all(Kind::Ancient)
        .iter()
        .chain([&placeholder(Kind::Ancient)])
    {
        let emblem = s.frame("emblem");
        assert_eq!(emblem.art.len(), 5, "{}", s.name);
        assert!(emblem.art.iter().all(|r| cells(r) == 10), "{}", s.name);
    }
}

#[test]
fn a_pose_with_no_art_of_its_own_shares_the_rows_of_idle() {
    let p = placeholder(Kind::Character);
    let sway = p.try_frame("sway").unwrap();
    assert!(std::ptr::eq(sway.art, p.idle().art), "the rows are idles");
    assert!(std::ptr::eq(sway.color.unwrap(), p.idle().color.unwrap()));
    // The real characters: the normal pose is idle, and a pose drawn is its own.
    for who in all(Kind::Character) {
        assert!(
            std::ptr::eq(who.frame("normal").art, who.idle().art),
            "{}",
            who.name
        );
        assert!(
            !std::ptr::eq(who.frame("attacking").art, who.idle().art),
            "{}",
            who.name
        );
    }
}
