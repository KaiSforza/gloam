use super::*;

fn pose(clock: u64) -> Pose {
    Pose {
        clock,
        live: true,
        ..Pose::default()
    }
}

fn text(grid: &[Vec<Cell>]) -> Vec<String> {
    grid.iter()
        .map(|r| r.iter().map(|c| c.map_or(' ', |c| c.0)).collect())
        .collect()
}

#[test]
fn a_still_picture_is_the_art() {
    for who in Ancient::ALL {
        let grid = picture(who, &Pose::default());
        for (got, want) in text(&grid).iter().zip(crate::art::ancient(who)) {
            assert_eq!(got.trim_end(), want.trim_end(), "{who:?}");
        }
    }
}

#[test]
fn ashweather_stove_smoke_rises_from_the_chimney() {
    let who = Ancient::Ashweather;
    let first = picture(who, &pose(0));
    let rising = picture(who, &pose(180));
    assert!(matches!(first[15][11], Some(('░', _, _))));
    assert!(matches!(rising[14][11], Some(('░', _, _))));
    assert_eq!(rising[15][11], None, "the puff has left the chimney");
    assert_eq!(picture(who, &Pose::default())[15][11], None);
}

#[test]
fn every_box_lies_on_the_picture() {
    for who in Ancient::ALL {
        let look = look(who);
        let art: Vec<Vec<char>> = crate::art::ancient(who)
            .iter()
            .map(|l| l.chars().collect())
            .collect();
        let at = |x: u16, y: u16| art[y as usize].get(x as usize).copied().unwrap_or(' ');
        for p in look.parts {
            assert!(p.area.1 < 116 && p.area.3 < 30, "{who:?}");
            assert!(p.area.0 <= p.area.1 && p.area.2 <= p.area.3, "{who:?}");
        }
        for e in look.eyes {
            let glows = (e.2..=e.3)
                .flat_map(|y| (e.0..=e.1).map(move |x| (x, y)))
                .filter(|&(x, y)| at(x, y) == '◉')
                .count();
            assert!(glows >= 4, "{who:?}: an eye box holds {glows} glows");
        }
        let s = look.staff;
        let filled = (s.2..=s.3)
            .flat_map(|y| (s.0..=s.1).map(move |x| (x, y)))
            .filter(|&(x, y)| at(x, y) != ' ')
            .count();
        assert!(filled >= 10, "{who:?}: the staff box holds {filled} cells");
    }
}

#[test]
fn eyes_blink_now_and_then_and_are_open_the_rest_of_the_time() {
    for who in Ancient::ALL {
        let look = look(who);
        let glows = |clock: u64| {
            picture(who, &pose(clock))
                .iter()
                .flatten()
                .filter(|c| matches!(c, Some(('◉', _, _))))
                .count()
        };
        // Mid-blink, in the middle of the cycle's shut stretch.
        let shut = glows(look.blink_every * 2 - look.blink_at + 150);
        let open = glows(look.blink_every * 2 - look.blink_at + 1000);
        assert!(shut + 6 <= open, "{who:?}: {shut} glows shut, {open} open");
    }
}

#[test]
fn the_staff_comes_down_and_goes_back() {
    for who in Ancient::ALL {
        let at = |ms: Option<u64>| {
            text(&picture(
                who,
                &Pose {
                    clock: 1,
                    live: true,
                    plant_ms: ms,
                    ..Pose::default()
                },
            ))
        };
        let before = at(None);
        let down = at(Some(200));
        let after = at(Some(PLANT_MS));
        assert_ne!(before, down, "{who:?} did not move");
        assert_eq!(before.len(), down.len());
        assert_eq!(plant_rows(PLANT_MS), 0);
        // Compare only the staff's own rows: the wisps differ with the burst.
        let s = look(who).staff;
        for y in s.2 as usize..=s.3 as usize {
            assert_eq!(
                before[y].chars().take(s.1 as usize + 1).collect::<String>(),
                after[y].chars().take(s.1 as usize + 1).collect::<String>(),
                "{who:?} row {y} did not come back"
            );
        }
    }
}

#[test]
fn the_parts_wear_different_colours() {
    for who in Ancient::ALL {
        let mut colours = std::collections::HashSet::new();
        for c in picture(who, &Pose::default()).iter().flatten().flatten() {
            colours.insert(format!("{:?}", c.1));
        }
        assert!(
            colours.len() >= 15,
            "{who:?}: only {} colours",
            colours.len()
        );
    }
}

#[test]
fn the_glow_breathes() {
    let who = Ancient::Gravewarden;
    let colour = |clock: u64| {
        picture(who, &pose(clock))
            .iter()
            .flatten()
            .flatten()
            .find(|c| c.0 == '◉')
            .map(|c| c.1)
    };
    let seen: std::collections::HashSet<String> =
        (0..26).map(|i| format!("{:?}", colour(i * 100))).collect();
    assert!(seen.len() > 5, "{seen:?}");
}
