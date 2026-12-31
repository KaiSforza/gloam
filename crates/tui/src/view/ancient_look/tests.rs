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

/// The colour the picture gives the cell at (x, y), before shading.
fn part_color(who: Ancient, x: u16, y: u16) -> Option<Color> {
    let art: Vec<Vec<char>> = crate::art::ancient(who)
        .iter()
        .map(|l| l.chars().collect())
        .collect();
    let c = art[y as usize].get(x as usize).copied().unwrap_or(' ');
    assert_ne!(c, ' ', "{who:?} ({x}, {y}) is empty");
    let sprite = crate::art::ancient_sprite(who);
    let letter = sprite.idle().color.unwrap()[y as usize]
        .chars()
        .nth(x as usize)
        .unwrap_or(' ');
    let role = sprite.role(letter)?;
    assert!(
        is_line(c) || c == '◉' || !role.ends_with("_line"),
        "{role} on {c}"
    );
    look(who).role(role)
}

/// Every cell of every picture is coloured by a role the look knows, and the picture's eyes
/// are the `eye` role and its other lamps and fires the `glow`.
#[test]
fn every_cell_has_a_colour_the_look_knows() {
    for who in Ancient::ALL {
        let sprite = crate::art::ancient_sprite(who);
        let look = look(who);
        let frame = sprite.idle();
        let layer = frame.color.expect("the big picture has a colour layer");
        for (y, row) in frame.art.iter().enumerate() {
            for (x, c) in row.chars().enumerate().filter(|&(_, c)| c != ' ') {
                let letter = layer[y].chars().nth(x).unwrap_or(' ');
                let role = sprite.role(letter);
                assert!(role.is_some(), "{who:?} ({x}, {y}) {c:?} has no role");
                let known = look.role(role.unwrap()).is_some();
                assert!(known, "{who:?}: no colour for {role:?}");
                if c == '◉' {
                    assert!(matches!(role, Some("eye" | "glow")), "{who:?} ({x}, {y})");
                }
            }
        }
        // The eye boxes are the cells that are the eyes' colour.
        for b in look.eyes {
            for y in b.2..=b.3 {
                for x in b.0..=b.1 {
                    let c = frame.art[y as usize].chars().nth(x as usize).unwrap_or(' ');
                    if c == '◉' {
                        assert_eq!(part_color(who, x, y), Some(look.eye), "{who:?} ({x}, {y})");
                    }
                }
            }
        }
    }
}

/// Each object stands on its own colour even where it touches another: the boxes are
/// rectangles, the pictures are not, and the redraw once left the cane and the cauldron
/// painting the shawl and the stones painting the fence.
#[test]
fn objects_that_touch_keep_their_own_colours() {
    let rgb = Color::Rgb;
    let (bone, plum, iron) = (rgb(238, 224, 192), rgb(140, 98, 152), rgb(96, 102, 118));
    let a = Ancient::Ashweather;
    // The cane is the one column of it down the shawl; the slanting edge beside it is shawl.
    assert_eq!(part_color(a, 30, 26), Some(bone));
    assert_eq!(part_color(a, 30, 29), Some(bone));
    assert_eq!(part_color(a, 27, 26), Some(plum));
    assert_eq!(part_color(a, 24, 29), Some(plum));
    // The shawl's right edge runs under the cauldron; the cauldron's legs are iron.
    assert_eq!(part_color(a, 66, 22), Some(plum));
    assert_eq!(part_color(a, 67, 23), Some(plum));
    assert_eq!(part_color(a, 68, 24), Some(plum));
    assert_eq!(part_color(a, 72, 29), Some(plum));
    assert_eq!(part_color(a, 66, 19), Some(iron));
    assert_eq!(part_color(a, 68, 20), Some(iron));
    assert_eq!(part_color(a, 70, 24), Some(iron));

    let (rust, stone) = (rgb(150, 100, 80), rgb(128, 148, 140));
    let g = Ancient::Gravewarden;
    // The bottom row of each fence is fence, apart from the top of the stone between its posts.
    for x in [3, 5, 7, 9, 15] {
        assert_eq!(part_color(g, x, 25), Some(rust), "left fence, column {x}");
    }
    for x in [100, 106, 108, 110, 112] {
        assert_eq!(part_color(g, x, 25), Some(rust), "right fence, column {x}");
    }
    assert_eq!(part_color(g, 10, 25), Some(stone));
    assert_eq!(part_color(g, 102, 25), Some(stone));
    assert_eq!(part_color(g, 9, 27), Some(stone));

    // The sleeve is one colour from the robe to the end of the arm, with the pole in front.
    let l = Ancient::Lamplighter;
    let sleeve = part_color(l, 70, 15);
    assert_eq!(sleeve, part_color(l, 88, 15));
    assert_eq!(sleeve, part_color(l, 74, 14));
    assert_ne!(
        part_color(l, 78, 15),
        sleeve,
        "the pole is in front of the sleeve"
    );
}
