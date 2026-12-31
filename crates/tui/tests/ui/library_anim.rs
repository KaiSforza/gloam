#[allow(unused_imports)]
use crate::{
    animation::*, common::*, events::*, events_more::*, fuzz::*, history::*, incense::*,
    keyboard::*, menu_library::*, mouse::*, piles::*, pin::*, previews::*, quick_play::*,
    render::*, run_end::*, shop::*, tooltips::*, upgrade_popup::*,
};

// ---- library enemy animations -----------------------------------------------

pub(crate) fn library_anim_app() -> App {
    let mut app = menu_app();
    ch(&mut app, '3');
    key(&mut app, KeyCode::Enter);
    ch(&mut app, '3');
    assert_eq!(app.session.ui.library.tab, LibTab::Enemies);
    app.set_anim_speed(gloam_tui::anim::AnimSpeed::Normal);
    app
}

/// The label line under the picture, such as `idle (a: next)`.
pub(crate) fn library_anim_label(text: &str) -> String {
    text.lines()
        .find_map(|l| {
            let at = l.find("(a: next)")?;
            let head = &l[..at];
            Some(head.split_whitespace().last()?.to_string())
        })
        .unwrap_or_default()
}

/// The sprite's animation names in the order the library plays them: `idle` first.
pub(crate) fn library_anim_names(kind: gloam_core::enemy::EnemyKind) -> Vec<&'static str> {
    let mut names: Vec<&str> = gloam_tui::art::enemy_sprite(kind)
        .animations
        .iter()
        .map(|a| a.name)
        .collect();
    names.sort_by_key(|n| *n != "idle");
    names
}

#[test]
pub(crate) fn library_anim_idle_shows_first_and_a_steps_and_wraps() {
    let mut app = library_anim_app();
    let kind = app.library_enemies()[app.session.ui.library.cursor];
    let names = library_anim_names(kind);
    assert!(names.len() > 1, "{names:?}");
    assert_eq!(library_anim_label(&render(&mut app)), "idle");
    for want in names.iter().skip(1) {
        ch(&mut app, 'a');
        assert_eq!(library_anim_label(&render(&mut app)), *want);
    }
    ch(&mut app, 'a');
    assert_eq!(library_anim_label(&render(&mut app)), "idle", "wraps");
}

#[test]
pub(crate) fn library_anim_moving_to_another_enemy_or_tab_resets_to_idle() {
    let mut app = library_anim_app();
    ch(&mut app, 'a');
    assert_ne!(library_anim_label(&render(&mut app)), "idle");
    app.tick(500);
    key(&mut app, KeyCode::Down);
    assert_eq!(library_anim_label(&render(&mut app)), "idle");
    assert_eq!(app.lib_ui.enemy_anim, 0);
    assert_eq!(app.lib_ui.enemy_anim_t0, app.clock);

    ch(&mut app, 'a');
    app.tick(500);
    ch(&mut app, '2');
    ch(&mut app, '3');
    assert_eq!(app.lib_ui.enemy_anim, 0);
    assert_eq!(app.lib_ui.enemy_anim_t0, app.clock, "starts now, not at 0");
    assert_eq!(library_anim_label(&render(&mut app)), "idle");
}

#[test]
pub(crate) fn library_anim_a_filter_change_that_swaps_the_enemy_resets() {
    let mut app = library_anim_app();
    ch(&mut app, 'a');
    app.tick(300);
    let before = app.library_enemies()[0];
    // `f` moves into the filter column; its first group is the sort. Down, space picks the
    // second sort (name), which puts another enemy under the same cursor.
    ch(&mut app, 'f');
    key(&mut app, KeyCode::Down);
    ch(&mut app, ' ');
    assert_eq!(app.session.ui.library.cursor, 0);
    assert_ne!(
        app.library_enemies()[0],
        before,
        "the sort changed the first enemy"
    );
    assert_eq!(app.lib_ui.enemy_anim, 0);
    assert_eq!(app.lib_ui.enemy_anim_t0, app.clock);
}

#[test]
pub(crate) fn library_anim_off_shows_the_idle_picture() {
    let mut app = library_anim_app();
    let idle = render(&mut app);
    app.set_anim_speed(gloam_tui::anim::AnimSpeed::Off);
    let names = library_anim_names(app.library_enemies()[app.session.ui.library.cursor]);
    for _ in 1..names.len() {
        ch(&mut app, 'a');
        app.tick(137);
        let text = render(&mut app);
        let label = library_anim_label(&text);
        assert_ne!(label, "idle");
        let picture = |t: &str| {
            t.lines()
                .filter(|l| !l.contains("(a: next)"))
                .collect::<Vec<_>>()
                .join("\n")
        };
        assert_eq!(picture(&text), picture(&idle), "{label} moved with Off");
    }
}

#[test]
pub(crate) fn library_anim_a_one_shot_holds_its_last_step_then_restarts() {
    let mut app = library_anim_app();
    // Find an enemy with an animation that does not loop.
    let found = app
        .library_enemies()
        .iter()
        .enumerate()
        .find_map(|(at, k)| {
            let sprite = gloam_tui::art::enemy_sprite(*k);
            library_anim_names(*k)
                .iter()
                .enumerate()
                .find_map(|(i, n)| {
                    let anim = sprite.animation(n)?;
                    (!anim.looped).then(|| {
                        let total: u64 = anim.steps.iter().map(|s| u64::from(s.ms)).sum();
                        (at, i, total)
                    })
                })
        });
    let (at, anim, total) = found.expect("some enemy has a one-shot animation");
    app.session.ui.library.cursor = at;
    app.lib_ui.enemy_anim = anim;
    app.lib_ui.enemy_anim_t0 = app.clock;
    let start = render(&mut app);
    app.tick(total + 100);
    let held = render(&mut app);
    app.tick(600);
    assert_eq!(render(&mut app), held, "the last step holds");
    app.tick(200);
    assert_eq!(render(&mut app), start, "then it starts over");
}

#[test]
pub(crate) fn library_anim_frames_never_draw_over_the_details_column() {
    let mut app = library_anim_app();
    for at in 0..app.library_enemies().len() {
        app.session.ui.library.cursor = at;
        app.lib_ui.enemy_anim = 0;
        let idle = render(&mut app);
        // `Moves` starts the details column; from its column on there is only text.
        let col = idle
            .lines()
            .find_map(|l| l.find("Moves").map(|b| l[..b].chars().count()))
            .expect("a Moves heading");
        let right = |t: &str| {
            t.lines()
                .map(|l| l.chars().skip(col).collect::<String>())
                .collect::<Vec<_>>()
                .join("\n")
        };
        let names = library_anim_names(app.library_enemies()[at]);
        for (i, name) in names.iter().enumerate() {
            for t in [0, 60, 120, 200, 300, 450, 700] {
                app.lib_ui.enemy_anim = i;
                app.lib_ui.enemy_anim_t0 = app.clock;
                app.tick(t);
                let text = render(&mut app);
                assert_eq!(right(&text), right(&idle), "enemy {at} {name} at {t}");
            }
        }
    }
}

#[test]
pub(crate) fn library_anim_art_rect_stays_in_the_picture_box_for_any_frame() {
    use gloam_tui::view::library_art_rect;
    use ratatui::layout::Rect;
    let inner = Rect::new(10, 5, 80, 24);
    let stage = Rect::new(inner.x + 1, inner.y + 1, 30, 12);
    let label_row = stage.y + stage.height;
    // (idle width, frame size, step): normal, wide, tall, a lunge, a drop, all at once.
    let cases = [
        (20, (20, 12), (0, 0)),
        (20, (60, 12), (0, 0)),
        (20, (20, 30), (0, 0)),
        (20, (20, 12), (40, 0)),
        (20, (20, 12), (-40, 0)),
        (20, (20, 6), (0, 9)),
        (20, (60, 30), (50, 20)),
    ];
    for (idle_w, art, step) in cases {
        let r = library_art_rect(stage, inner, idle_w, art, step);
        if r.area() == 0 {
            // Nothing of it is in the box: nothing is drawn.
            continue;
        }
        assert_eq!(
            stage.intersection(r),
            r,
            "{art:?} {step:?} left the box: {r:?}"
        );
        assert!(
            r.bottom() <= label_row,
            "{art:?} {step:?} reached the label row"
        );
        assert!(
            r.right() <= stage.right(),
            "{art:?} {step:?} reached the text"
        );
    }
    // A box taller than the pane is cut to the pane.
    let short = Rect::new(inner.x, inner.y, 40, 4);
    let r = library_art_rect(stage, short, 20, (20, 12), (0, 0));
    assert!(r.bottom() <= short.bottom());
}
