//! The idle budget: an enemy's `idle` animation must be calm. The same rules are reported by
//! `nu scripts/idle-audit.nu [<sprite>...]`, which prints the numbers.
//!
//! Between two consecutive idle steps (the wrap-around too, when it loops):
//!
//! * at most 6 cells change, and at most 3 in any one row;
//! * no changed cell is a structural line glyph (`╱ ╲ │ ┃ ─ ━ ┏ ┓ ┗ ┛ ╭ ╮ ╰ ╯ ┬ ┴ ├ ┤`),
//!   unless the other glyph is a single-cell eye or spark (`◉ × · ◦ ✦ ◌`: eyes shutting);
//! * every step lasts at least 500 ms.
//!
//! Frames are compared cell by cell from the top left; a frame with no art is idle's.
//!
//! `NOT_YET_CHECKED` lists the sprites whose idle has not been brought under the budget yet
//! (each group's author is working on them). When you finish a group, DELETE its names from
//! the list: the test then checks them. Do not add names.

use gloam_art::{Kind, Sprite};

const NOT_YET_CHECKED: &[&str] = &[];

const MAX_CELLS: usize = 6;
const MAX_ROW: usize = 3;
const MIN_MS: u32 = 500;
const STRUCTURAL: &str = "╱╲│┃─━┏┓┗┛╭╮╰╯┬┴├┤";
const LIGHT: &str = "◉×·◦✦◌";

fn grid(sprite: &Sprite, frame: &str) -> Vec<Vec<char>> {
    let art = match sprite.try_frame(frame) {
        Some(f) => f.art,
        None => sprite.idle().art,
    };
    art.iter().map(|r| r.chars().collect()).collect()
}

/// What is wrong with the change from frame `a` to frame `b`, if anything.
fn transition_issues(sprite: &Sprite, a: &str, b: &str) -> Vec<String> {
    let (ga, gb) = (grid(sprite, a), grid(sprite, b));
    let mut total = 0;
    let mut worst_row = 0;
    let mut structural = Vec::new();
    for y in 0..ga.len().max(gb.len()) {
        let (ra, rb) = (
            ga.get(y).map_or(&[][..], |r| &r[..]),
            gb.get(y).map_or(&[][..], |r| &r[..]),
        );
        let mut in_row = 0;
        for x in 0..ra.len().max(rb.len()) {
            let (ca, cb) = (*ra.get(x).unwrap_or(&' '), *rb.get(x).unwrap_or(&' '));
            if ca == cb {
                continue;
            }
            in_row += 1;
            let line = STRUCTURAL.contains(ca) || STRUCTURAL.contains(cb);
            let light = LIGHT.contains(ca) || LIGHT.contains(cb);
            if line && !light {
                structural.push(format!("r{y}c{x} {ca}>{cb}"));
            }
        }
        total += in_row;
        worst_row = worst_row.max(in_row);
    }
    let mut issues = Vec::new();
    if total > MAX_CELLS {
        issues.push(format!("{total} cells change (max {MAX_CELLS})"));
    }
    if worst_row > MAX_ROW {
        issues.push(format!(
            "{worst_row} cells change in one row (max {MAX_ROW})"
        ));
    }
    if !structural.is_empty() {
        issues.push(format!("structural glyphs flip: {}", structural.join(" ")));
    }
    issues
}

fn idle_issues(sprite: &Sprite) -> Vec<String> {
    let Some(idle) = sprite.animation("idle") else {
        return Vec::new();
    };
    let steps = idle.steps;
    let mut issues = Vec::new();
    for s in steps {
        if s.ms < MIN_MS {
            issues.push(format!(
                "step `{}` lasts {} ms (min {MIN_MS})",
                s.frame, s.ms
            ));
        }
    }
    let n = steps.len();
    let transitions = if idle.looped { n } else { n.saturating_sub(1) };
    for i in 0..transitions {
        let (a, b) = (steps[i].frame, steps[(i + 1) % n].frame);
        for issue in transition_issues(sprite, a, b) {
            issues.push(format!("{a} > {b}: {issue}"));
        }
    }
    issues
}

#[test]
fn every_idle_animation_is_within_the_budget() {
    let mut report = Vec::new();
    let mut checked = 0;
    for sprite in gloam_art::all(Kind::Enemy) {
        if NOT_YET_CHECKED.contains(&sprite.name) {
            continue;
        }
        checked += 1;
        for issue in idle_issues(sprite) {
            report.push(format!("{}: {issue}", sprite.name));
        }
    }
    assert!(checked >= 16, "only {checked} sprites were checked");
    assert!(
        report.is_empty(),
        "idle budget broken:\n{}",
        report.join("\n")
    );
}

#[test]
fn the_unchecked_list_names_real_sprites() {
    for name in NOT_YET_CHECKED {
        assert!(
            gloam_art::enemy(name).is_some(),
            "NOT_YET_CHECKED: no sprite `{name}`"
        );
    }
}
