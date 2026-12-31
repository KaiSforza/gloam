//! The sprite file format, on small files: what the build script accepts, what it refuses
//! and says, and what it writes. (It is the build script's own code, included.)

#![allow(dead_code)]

#[path = "../build/format.rs"]
mod format;

use format::{emit, load_str};

const OK: &str = r"
name = 'demo'
[palette]
a = 'body'
b = 'eye'
[frames.idle]
art = '''
 xx
x◉x
'''
color = '''
 aa
aba
'''
[frames.hit]
[frames.wince]
art = '''
x
'''
[frames.blink]
art = '''
 xx
x-x
'''
color = '''
 aa
aaa
'''
[animations.hurt]
loop = false
steps = [ { frame = 'hit', ms = 90, dx = -2 }, { frame = 'idle', ms = 60 } ]
";

fn error(text: &str) -> String {
    match load_str("demo", text) {
        Ok(_) => panic!("accepted:\n{text}"),
        Err(e) => e,
    }
}

#[test]
fn a_valid_file_loads_with_its_size_rows_and_animations() {
    let s = load_str("demo", OK).unwrap();
    assert_eq!((s.width, s.height), (3, 2));
    let idle = s.frames.iter().find(|f| f.name == "idle").unwrap();
    assert_eq!(idle.art, [" xx", "x◉x"]);
    assert_eq!(idle.color.as_deref().unwrap(), [" aa", "aba"]);
    assert_eq!(s.animations.len(), 1);
    assert_eq!(s.animations[0].2[0].dx, -2);
}

#[test]
fn a_frame_with_no_art_is_idles_art_and_colours() {
    let s = load_str("demo", OK).unwrap();
    let idle = s.frames.iter().find(|f| f.name == "idle").unwrap();
    let hit = s.frames.iter().find(|f| f.name == "hit").unwrap();
    assert!(hit.is_idle_copy && !idle.is_idle_copy);
    assert_eq!(hit.art, idle.art);
    assert_eq!(hit.color, idle.color);
}

#[test]
fn the_generated_frame_shares_idles_rows() {
    let s = load_str("demo", OK).unwrap();
    let mut out = String::new();
    emit(&mut out, "DEMO", &s);
    // `hit` points at the statics of `idle`, and has none of its own.
    assert!(
        out.contains(
            r#"Frame { name: "hit", art: &DEMO_IDLE_ART, color: Some(&DEMO_IDLE_COLOR) }"#
        )
    );
    assert!(!out.contains("DEMO_HIT"));
    // A frame with art of its own and no colour layer has none.
    assert!(out.contains(r#"Frame { name: "wince", art: &DEMO_WINCE_ART, color: None }"#));
    assert!(!out.contains("DEMO_WINCE_COLOR"));
}

#[test]
fn art_without_color_uses_the_default_role() {
    let s = load_str("demo", OK).unwrap();
    let wince = s.frames.iter().find(|f| f.name == "wince").unwrap();
    assert!(!wince.is_idle_copy);
    assert!(wince.color.is_none());
}

#[test]
fn color_without_art_is_refused() {
    let text = OK.replace("[frames.hit]", "[frames.hit]\ncolor = '''\n aa\naba\n'''");
    let e = error(&text);
    assert!(
        e.contains("[frames.hit] has a color layer but no art"),
        "{e}"
    );
}

#[test]
fn mistakes_are_named_with_their_frame_and_cell() {
    let e = error(&OK.replace("x◉x\n'''\ncolor", "x◉xx\n'''\ncolor"));
    assert!(e.contains("[frames.idle]"), "{e}");

    // A letter missing under a glyph.
    let e = error(&OK.replace("aba", "ab "));
    assert!(
        e.contains("[frames.idle] row 2 column 3: 'x' has no colour letter"),
        "{e}"
    );
    // A letter under a blank cell.
    let e = error(&OK.replace(" aa\naba", "aaa\naba"));
    assert!(
        e.contains("[frames.idle] row 1 column 1: colour letter 'a' under a blank"),
        "{e}"
    );
    // A letter not in the palette.
    let e = error(&OK.replace("aba", "aza"));
    assert!(e.contains("'z' is not in [palette]"), "{e}");
    // A step naming a frame that is not there.
    let e = error(&OK.replace("frame = 'hit'", "frame = 'nope'"));
    assert!(
        e.contains("[animations.hurt] step 1 shows frame \"nope\""),
        "{e}"
    );
    // No idle.
    let e = error(&OK.replace("[frames.idle]", "[frames.stand]"));
    assert!(e.contains("no [frames.idle]"), "{e}");
    // The name is the file's.
    assert!(
        load_str("other", OK)
            .unwrap_err()
            .contains("must be the file name")
    );
    // A glyph that is two cells wide.
    let e = error(&OK.replace('◉', "\u{4e2d}"));
    assert!(e.contains("2 cells wide"), "{e}");
}

#[test]
fn a_step_may_mark_the_moment_a_hit_lands() {
    let text = format!(
        "{OK}\n[animations.attack]\nsteps = [ {{ frame = 'idle', ms = 50 }}, {{ frame = 'hit', ms = 80, hit = true }} ]\n\n[animations.move_flurry]\nsteps = [ {{ frame = 'idle', ms = 50, hit = true }} ]\n"
    );
    let s = load_str("demo", &text).unwrap();
    let attack = s.animations.iter().find(|a| a.0 == "attack").unwrap();
    assert_eq!(
        attack.2.iter().map(|st| st.hit).collect::<Vec<_>>(),
        [false, true]
    );
    // A step has no hit unless it says so.
    let hurt = s.animations.iter().find(|a| a.0 == "hurt").unwrap();
    assert!(hurt.2.iter().all(|st| !st.hit));
    let mut out = String::new();
    emit(&mut out, "DEMO", &s);
    assert!(out.contains("ms: 80, dx: 0, dy: 0, hit: true }"));
    assert!(out.contains("ms: 60, dx: 0, dy: 0, hit: false }"));
}

#[test]
fn a_hit_marker_is_refused_outside_attack_and_move_animations() {
    let text = format!(
        "{OK}\n[animations.windup]\nsteps = [ {{ frame = 'idle', ms = 50, hit = true }} ]\n"
    );
    let e = error(&text);
    assert!(e.contains("windup") && e.contains("hit"), "{e}");
}
