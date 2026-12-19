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

fn text(lines: &[Line<'_>]) -> Vec<String> {
    lines.iter().map(|l| l.to_string()).collect()
}

#[test]
fn a_lift_raises_the_picture_a_row_without_changing_the_panel_height() {
    let art = || vec![Line::raw("a"), Line::raw("b")];
    let still = stack(vec![Line::raw("head")], art(), 0);
    let up = stack(vec![Line::raw("head")], art(), 1);
    assert_eq!(still.len(), TOP_H);
    assert_eq!(up.len(), TOP_H);
    let row = |lines: &[Line<'_>], s: &str| text(lines).iter().position(|l| l == s).unwrap();
    assert_eq!(row(&up, "head") + 1, row(&still, "head"));
    assert_eq!(row(&up, "b") + 1, row(&still, "b"));
    // The feet leave the ground line and a blank row takes their place.
    assert_eq!(text(&up).last().unwrap(), "");
}

#[test]
fn a_tall_picture_with_no_room_above_does_not_hop() {
    let tall: Vec<Line<'static>> = (0..TOP_H - 1).map(|_| Line::raw("x")).collect();
    let flat = stack(vec![Line::raw("h")], tall.clone(), 0);
    let hopped = stack(vec![Line::raw("h")], tall, 3);
    assert_eq!(text(&flat), text(&hopped));
}
