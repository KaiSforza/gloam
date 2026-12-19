use super::*;

fn flashing(line: &Line<'_>) -> usize {
    line.spans
        .iter()
        .filter(|s| s.content == "█" && s.style.fg == Some(theme::ATTACK))
        .count()
}

#[test]
fn the_part_of_the_bar_an_attack_would_remove_flashes() {
    // 30 of 40: the bar is 3/4 full; 10 damage takes a third of that.
    let none = health_bar(30, 40, 0, 0, None);
    assert_eq!(flashing(&none), 0);
    let hit = health_bar(30, 40, 0, 10, None);
    let n = flashing(&hit);
    assert!(n > 0 && n < BAR_W, "{n}");
    // A killing blow flashes everything that is left.
    let kill = health_bar(30, 40, 0, 99, None);
    assert_eq!(flashing(&kill), (30 * BAR_W).div_ceil(40));
}
