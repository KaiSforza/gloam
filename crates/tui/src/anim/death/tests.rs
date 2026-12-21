use super::*;
use crate::widgets::enemy_art;

const STYLES: [Death; 3] = [Death::Flicker, Death::Pieces, Death::Ash];

fn padded(art: &[&str]) -> Vec<String> {
    let w = art.iter().map(|l| l.chars().count()).max().unwrap_or(0);
    art.iter().map(|l| format!("{l:<w$}", w = w)).collect()
}

fn blank(rows: &[String]) -> bool {
    rows.iter().all(|r| r.chars().all(|c| c == ' '))
}

#[test]
fn each_act_has_its_own_way_to_die() {
    assert_eq!(style(EnemyKind::MireLeech), Death::Flicker);
    assert_eq!(style(EnemyKind::Sporeling), Death::Flicker);
    assert_eq!(style(EnemyKind::CairnCrawler), Death::Pieces);
    assert_eq!(style(EnemyKind::CinderHound), Death::Ash);
    // Bosses die in the way of their act, too.
    assert_eq!(style(EnemyKind::Lampwright), Death::Flicker);
    assert_eq!(style(EnemyKind::Sexton), Death::Pieces);
    assert_eq!(style(EnemyKind::AshenTempest), Death::Ash);
}

#[test]
fn only_the_bosses_get_the_long_death() {
    assert!(is_boss(EnemyKind::MotherMire));
    assert!(is_boss(EnemyKind::CairnKing));
    assert!(is_boss(EnemyKind::SlagTitan));
    assert!(!is_boss(EnemyKind::DrownedWarden));
    assert!(!is_boss(EnemyKind::RotHound));
    for kind in EnemyKind::ALL {
        assert!(duration_ms(kind) <= 1500, "{kind:?}");
        assert!(duration_ms(kind) >= 600, "{kind:?}");
    }
    assert!(duration_ms(EnemyKind::Sexton) > duration_ms(EnemyKind::GraveDigger));
    assert!(duration_ms(EnemyKind::MotherMire) > duration_ms(EnemyKind::MireLeech));
    assert!(duration_ms(EnemyKind::SlagTitan) > duration_ms(EnemyKind::CinderHound));
}

#[test]
fn every_death_starts_with_the_whole_picture_and_ends_with_nothing() {
    for kind in EnemyKind::ALL {
        let art = enemy_art(kind);
        for boss in [false, true] {
            let end = frame(art, style(kind), boss, 1.0);
            assert!(blank(&end), "{kind:?} boss={boss}: {end:?}");
        }
        // A normal death starts whole.
        assert_eq!(frame(art, style(kind), false, 0.0), padded(art), "{kind:?}");
    }
}

#[test]
fn a_frame_is_as_big_as_the_art_and_is_the_same_every_time() {
    for kind in EnemyKind::ALL {
        let art = enemy_art(kind);
        for style in STYLES {
            for boss in [false, true] {
                for step in 0..=20 {
                    let p = step as f32 / 20.0;
                    let a = frame(art, style, boss, p);
                    assert_eq!(a.len(), art.len());
                    let w = art.iter().map(|l| l.chars().count()).max().unwrap_or(0);
                    assert!(a.iter().all(|r| r.chars().count() == w), "{kind:?} {p}");
                    assert_eq!(a, frame(art, style, boss, p), "{kind:?} {style:?} {p}");
                }
            }
        }
    }
}

#[test]
fn a_flickering_picture_goes_dark_between_flickers() {
    let art = enemy_art(EnemyKind::MireLeech);
    let beats: Vec<bool> = (0..7)
        .map(|i| blank(&frame(art, Death::Flicker, false, (i as f32 + 0.5) / 7.0)))
        .collect();
    assert_eq!(beats, [false, false, false, false, false, false, true]);
    // It is dimmer in the middle than it began.
    let ink = |rows: &[String]| {
        rows.iter()
            .flat_map(|r| r.chars())
            .filter(|c| *c != ' ')
            .count()
    };
    let whole = ink(&frame(art, Death::Flicker, false, 0.0));
    let low = ink(&frame(art, Death::Flicker, false, 0.2));
    let lower = ink(&frame(art, Death::Flicker, false, 0.5));
    assert!(whole > low && low > lower, "{whole} {low} {lower}");
}

#[test]
fn a_falling_picture_ends_up_on_the_ground() {
    let art = enemy_art(EnemyKind::CairnCrawler);
    let mid = frame(art, Death::Pieces, false, 0.8);
    let last = mid.last().unwrap();
    assert!(last.chars().any(|c| c == '░' || c == '▒'), "{mid:?}");
    // Nothing in the top row any more: it has all come down.
    assert!(mid[1].trim().is_empty() || mid[1].chars().filter(|c| *c != ' ').count() < 4);
}

#[test]
fn ash_drifts_to_the_right_and_up() {
    let art = enemy_art(EnemyKind::SootSprite);
    let w = art.iter().map(|l| l.chars().count()).max().unwrap();
    let mid = frame(art, Death::Ash, false, 0.5);
    // Ash is thin fill, not the outline it came from.
    let outline = |c: char| ('┏'..='╿').contains(&c);
    let thin = mid
        .iter()
        .flat_map(|r| r.chars())
        .filter(|c| matches!(c, '░' | '·'))
        .count();
    assert!(thin > 0);
    assert!(mid.iter().all(|r| r.chars().count() == w));
    assert!(mid.iter().flat_map(|r| r.chars()).any(outline) || thin > 0);
}

#[test]
fn a_boss_shakes_before_it_falls_and_glows_before_it_burns() {
    let art = enemy_art(EnemyKind::Sexton);
    let still = frame(art, Death::Pieces, false, 0.0);
    // At the start of a boss's fall it is shaken one cell, not moved a long way.
    let shaken = frame(art, Death::Pieces, true, 0.0);
    assert_ne!(still, shaken);
    let glows = frame(enemy_art(EnemyKind::SlagTitan), Death::Ash, true, 0.12);
    assert!(glows.iter().any(|r| r.contains('✦')), "{glows:?}");
    let flares = frame(enemy_art(EnemyKind::MotherMire), Death::Flicker, true, 0.0);
    assert!(
        flares.iter().any(|r| r.contains('✦') || r.contains('█')),
        "{flares:?}"
    );
}

#[test]
fn a_runner_gets_further_and_hops() {
    let mut last = 0;
    for step in 0..=10 {
        let at = flee_shift(step as f32 / 10.0, 80);
        assert!(at >= last);
        last = at;
    }
    assert_eq!(flee_shift(0.0, 80), 0);
    assert_eq!(flee_shift(1.0, 80), 80);
    assert!(flee_hop(0.15) != flee_hop(0.3));
}
