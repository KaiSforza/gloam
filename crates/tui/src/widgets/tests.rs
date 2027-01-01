use super::*;
use gloam_core::character::Character;

#[test]
fn bars() {
    assert_eq!(bar(10, 10, 4), "████");
    assert_eq!(bar(0, 10, 4), "░░░░");
    assert_eq!(bar(5, 10, 4), "██░░");
    assert_eq!(bar(1, 100, 4), "█░░░", "alive always shows a cell");
    assert_eq!(bar(-3, 10, 4), "░░░░");
    assert_eq!(bar(5, 0, 4), "░░░░");
}

// ---- hover text for energy, the piles and End Turn --------------------------------

fn lines_text(lines: Vec<Line<'static>>) -> String {
    lines
        .iter()
        .map(|l| {
            l.spans
                .iter()
                .map(|s| s.content.as_ref())
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn some_fight() -> gloam_core::combat::Combat {
    gloam_core::combat::Combat::new(
        gloam_core::seed::Seed::from_bits(1),
        0,
        &gloam_core::card::haunter_starter_deck(),
        70,
        70,
        &[gloam_core::enemy::EnemyKind::MireLeech],
    )
}

#[test]
fn energy_tooltip_says_what_energy_is_and_the_turn_amount() {
    let c = some_fight();
    let text = lines_text(energy_tooltip_lines(&c, 36)).replace('\n', " ");
    assert!(text.contains("at the start of each turn"), "{text}");
    assert!(text.contains("You start each turn with 3."), "{text}");
}

#[test]
fn pile_tooltips_name_what_they_hold() {
    use gloam_middle::text::PileKind;
    let draw = lines_text(pile_tooltip_lines(PileKind::Draw, 12, 36)).replace('\n', " ");
    assert!(draw.contains("12") && draw.contains("shuffled"), "{draw}");
    let discard = lines_text(pile_tooltip_lines(PileKind::Discard, 4, 36)).replace('\n', " ");
    assert!(
        discard.contains('4') && discard.contains("played"),
        "{discard}"
    );
    let exhaust = lines_text(pile_tooltip_lines(PileKind::Exhaust, 2, 36)).replace('\n', " ");
    assert!(
        exhaust.contains('2') && exhaust.contains("rest of the fight"),
        "{exhaust}"
    );
}

#[test]
fn the_end_turn_tooltip_names_the_turn() {
    let c = some_fight();
    let text = lines_text(end_turn_tooltip_lines(&c, 36));
    assert!(text.contains("Turn 1"), "{text}");
    assert!(text.contains("Ends your turn"), "{text}");
}

// ---- the edged button -------------------------------------------------------

fn button_buffer(text: &str, lit: bool) -> ratatui::buffer::Buffer {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    let w = button_width(text);
    let mut t = Terminal::new(TestBackend::new(w, 3)).unwrap();
    t.draw(|f| draw_solid_button(f, Rect::new(0, 0, w, 3), text, theme::ENERGY, lit))
        .unwrap();
    t.backend().buffer().clone()
}

fn button_row(buf: &ratatui::buffer::Buffer, y: u16) -> String {
    (0..buf.area.width).map(|x| buf[(x, y)].symbol()).collect()
}

#[test]
fn button_edges_use_the_legacy_glyphs() {
    let buf = button_buffer("2/3", true);
    assert_eq!(button_row(&buf, 0), "🯮▂▂▂🯭");
    assert_eq!(button_row(&buf, 2), "🯬🮂🮂🮂🯯");
    let mid = button_row(&buf, 1);
    assert!(mid.starts_with('▐') && mid.ends_with('▌'), "{mid}");
}

#[test]
fn button_edge_cells_have_no_background() {
    let buf = button_buffer("2/3", true);
    for (x, y) in [
        (0, 0),
        (2, 0),
        (4, 0),
        (0, 1),
        (4, 1),
        (0, 2),
        (2, 2),
        (4, 2),
    ] {
        assert_eq!(buf[(x, y)].bg, Color::Reset, "({x}, {y})");
        assert_eq!(buf[(x, y)].fg, theme::ENERGY, "({x}, {y})");
    }
}

#[test]
fn button_text_is_dark_on_the_color() {
    let buf = button_buffer("2/3", true);
    assert_eq!(button_row(&buf, 1), "▐2/3▌");
    for x in 1..4 {
        assert_eq!(buf[(x, 1)].bg, theme::ENERGY);
        assert_eq!(buf[(x, 1)].fg, Color::Black);
    }
}

#[test]
fn a_spent_button_is_dim() {
    let buf = button_buffer("0/3", false);
    assert_eq!(buf[(0, 0)].fg, theme::DIM);
    assert_eq!(buf[(2, 1)].bg, theme::DIM);
}

#[test]
fn wider_text_widens_the_button() {
    assert_eq!(button_width("2/3"), 5);
    assert_eq!(button_width("10/10"), 7);
    assert_eq!(button_row(&button_buffer("10/10", true), 1), "▐10/10▌");
}

// ---- the card face ----------------------------------------------------------

fn card_buffer(card: CardRef) -> ratatui::buffer::Buffer {
    let area = Rect::new(0, 0, CARD_W, CARD_H);
    let mut buf = ratatui::buffer::Buffer::empty(area);
    render_card(
        &mut buf,
        area,
        card,
        CardLook {
            selected: false,
            playable: true,
        },
        &plain_segments(card),
        None,
    );
    buf
}

fn row_text(buf: &ratatui::buffer::Buffer, y: u16) -> String {
    (0..buf.area.width).map(|x| buf[(x, y)].symbol()).collect()
}

#[test]
fn card_face_has_the_name_under_the_top_border_and_the_art_below_it() {
    let buf = card_buffer(CardRef::new(CardId::Cut));
    assert!(row_text(&buf, 0).starts_with('╭'));
    assert!(row_text(&buf, 1).contains("Cut"), "{}", row_text(&buf, 1));
    let art = card_art(CardId::Cut);
    for (i, line) in art.iter().enumerate() {
        let glyph = line.chars().find(|c| !c.is_whitespace());
        if let Some(g) = glyph {
            assert!(
                row_text(&buf, 2 + i as u16).contains(g),
                "art row {i} should be on row {}",
                2 + i
            );
        }
    }
    for y in 7..CARD_H - 1 {
        let inner: String = row_text(&buf, y).chars().filter(|c| *c != '│').collect();
        assert!(!inner.trim().chars().all(|c| c == '─') || inner.trim().is_empty());
    }
}

#[test]
fn card_rows_for_one_and_two_line_names() {
    let one = card_rows(CardRef::new(CardId::Cut));
    assert_eq!((one.name_rows, one.art_top, one.text_top), (1, 2, 7));
    // Cards are wide enough now for every name on one row (a longer one would take two).
    let longest = card_rows(CardRef::new(CardId::HedgeOfGills));
    assert_eq!(
        (longest.name_rows, longest.art_top, longest.text_top),
        (1, 2, 7)
    );
}

#[test]
fn render_card_draws_the_same_as_draw_card() {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    let card = CardRef::new(CardId::Cut);
    let mut terminal = Terminal::new(TestBackend::new(CARD_W, CARD_H)).unwrap();
    terminal
        .draw(|f| {
            draw_card_with_cost(
                f,
                Rect::new(0, 0, CARD_W, CARD_H),
                card,
                CardLook {
                    selected: false,
                    playable: true,
                },
                &plain_segments(card),
                None,
            )
        })
        .unwrap();
    assert_eq!(terminal.backend().buffer(), &card_buffer(card));
}

#[test]
fn energy_orbs() {
    assert_eq!(orbs(2, 3), "●●○");
    assert_eq!(orbs(5, 3), "●●●●●", "extra energy adds full dots");
    assert_eq!(orbs(3, 4), "●●●○", "a relic adds an empty dot");
    assert_eq!(orbs(-1, 3), "○○○");
}

#[test]
fn centering_never_overflows() {
    let r = centered(Rect::new(0, 0, 20, 10), 50, 50);
    assert_eq!((r.x, r.y, r.width, r.height), (0, 0, 20, 10));
    let r = centered(Rect::new(10, 5, 100, 40), 20, 10);
    assert_eq!((r.x, r.y), (50, 20));
}

#[test]
fn hit_testing() {
    let r = Rect::new(5, 5, 3, 2);
    assert!(contains(r, 5, 5) && contains(r, 7, 6));
    assert!(!contains(r, 8, 5) && !contains(r, 5, 7) && !contains(r, 4, 5));
}

fn all_art() -> Vec<(String, &'static str)> {
    let mut v = Vec::new();
    for id in CardId::ALL {
        for line in card_art(id) {
            v.push((format!("{id:?}"), line));
        }
    }
    for kind in [
        EnemyKind::MireLeech,
        EnemyKind::BogWisp,
        EnemyKind::RotHound,
    ] {
        for line in enemy_art(kind) {
            v.push((format!("{kind:?}"), line));
        }
    }
    for line in player_art(Character::Haunter) {
        v.push(("Haunter".to_string(), line));
    }
    v
}

#[test]
fn art_fits() {
    for id in CardId::ALL {
        for line in card_art(id) {
            assert!(
                line.chars().count() <= (CARD_W - 2) as usize,
                "{id:?}: {line}"
            );
        }
    }
    for (who, line) in all_art() {
        assert!(line.chars().count() <= 28, "{who}: {line}");
    }
}

#[test]
fn the_rarity_gem_carries_a_letter_and_only_common_uncommon_and_rare_have_one() {
    use gloam_core::card::CardRarity;
    let mut seen = Vec::new();
    for id in CardId::ALL {
        let text = rarity_gem(id).map(|s| s.content.to_string());
        let want = match id.rarity() {
            CardRarity::Common => Some(" ◆ C "),
            CardRarity::Uncommon => Some(" ◆ U "),
            CardRarity::Rare => Some(" ◆ R "),
            _ => None,
        };
        assert_eq!(text.as_deref(), want, "{id:?}");
        seen.push(text);
    }
    for letter in ["C", "U", "R"] {
        assert!(
            seen.iter().flatten().any(|t| t.contains(letter)),
            "{letter}"
        );
    }
    assert!(seen.iter().any(Option::is_none));
}

#[test]
fn the_rarity_gem_fits_beside_the_kind_label_on_a_card() {
    use ratatui::{Terminal, backend::TestBackend};
    let mut terminal = Terminal::new(TestBackend::new(CARD_W, CARD_H)).unwrap();
    for id in CardId::ALL {
        if rarity_gem(id).is_none() {
            continue;
        }
        let card = CardRef {
            id,
            upgraded: false,
            innate: false,
        };
        terminal
            .draw(|f| {
                draw_card(
                    f,
                    f.area(),
                    card,
                    CardLook {
                        selected: false,
                        playable: true,
                    },
                    &plain_segments(card),
                );
            })
            .unwrap();
        let buffer = terminal.backend().buffer();
        let bottom: String = (0..CARD_W)
            .map(|x| buffer[(x, CARD_H - 1)].symbol())
            .collect();
        let kind = kind_label(card.def().kind);
        assert!(
            bottom.contains(" ◆ ") && bottom.contains(&format!(" {kind} ")),
            "{id:?}: {bottom}"
        );
    }
}

#[test]
fn modified_numbers_are_bold_when_up_italic_when_down_and_the_text_is_the_same() {
    let base = Style::new();
    let segs = [
        Segment::Number { shown: 9, base: 6 },
        Segment::Number { shown: 4, base: 6 },
        Segment::Number { shown: 6, base: 6 },
    ];
    let spans = segment_spans(&segs, base, true);
    let text: Vec<&str> = spans.iter().map(|s| s.content.as_ref()).collect();
    assert_eq!(text, ["9", "4", "6"]);
    assert_eq!(spans[0].style.fg, Some(theme::GOOD));
    assert!(spans[0].style.add_modifier.contains(Modifier::BOLD));
    assert!(!spans[0].style.add_modifier.contains(Modifier::ITALIC));
    assert_eq!(spans[1].style.fg, Some(theme::BAD));
    assert!(spans[1].style.add_modifier.contains(Modifier::ITALIC));
    assert!(!spans[1].style.add_modifier.contains(Modifier::BOLD));
    assert_eq!(spans[2].style, base);
}

#[test]
fn card_names_fit_the_title() {
    for id in CardId::ALL {
        let def = id.def();
        let width = (CARD_W - 2) as usize;
        let lines = card_title(&def, width);
        assert_eq!(lines.join(" "), def.name);
        assert!(
            (1..=2).contains(&lines.len())
                && lines.iter().all(|line| line.chars().count() <= width),
            "{id:?}"
        );
    }
}

#[test]
fn card_text_fits_in_the_card() {
    let rows = (CARD_H - 2 - 2 - 5) as usize;
    let width = (CARD_W - 2) as usize;
    for id in CardId::ALL {
        for upgraded in [false, true] {
            let card = CardRef {
                id,
                upgraded,
                innate: false,
            };
            let text: String = plain_segments(card)
                .iter()
                .map(|s| match s {
                    Segment::Text(t) | Segment::Keyword(_, t) => t.clone(),
                    Segment::Number { shown, .. } => shown.to_string(),
                })
                .collect();
            let lines = wrap_text(&text, width).len();
            assert!(lines <= rows, "{card:?} needs {lines} rows: {text}");
        }
    }
}

#[test]
fn the_widget_renders_every_witch_card_without_losing_rules_or_title() {
    use gloam_core::character::Character;
    use ratatui::{Terminal, backend::TestBackend};

    let mut terminal = Terminal::new(TestBackend::new(CARD_W, CARD_H)).unwrap();
    for id in CardId::ALL
        .into_iter()
        .filter(|id| id.character() == Some(Character::Witch))
    {
        for upgraded in [false, true] {
            let card = CardRef {
                id,
                upgraded,
                innate: false,
            };
            terminal
                .draw(|f| {
                    draw_card(
                        f,
                        f.area(),
                        card,
                        CardLook {
                            selected: false,
                            playable: true,
                        },
                        &plain_segments(card),
                    );
                })
                .unwrap();
            let buffer = terminal.backend().buffer();
            let row = |y| {
                (1..CARD_W - 1)
                    .map(|x| buffer[(x, y)].symbol())
                    .collect::<String>()
            };
            let title = card_title(&card.def(), (CARD_W - 2) as usize).join(" ");
            assert_eq!(
                (1..1 + card_title(&card.def(), (CARD_W - 2) as usize).len() as u16)
                    .map(row)
                    .map(|line| line.trim().to_owned())
                    .collect::<Vec<_>>()
                    .join(" "),
                title,
                "{card:?}",
            );
            let rules = (card_rows(card).text_top..CARD_H - 1)
                .map(row)
                .collect::<Vec<_>>()
                .join(" ");
            assert_eq!(
                rules.split_whitespace().collect::<Vec<_>>().join(" "),
                card.def().description(),
                "{card:?}",
            );
        }
    }
}

#[test]
fn keywords_in_card_text_are_highlighted() {
    let segs = plain_segments(CardRef::new(CardId::Sting));
    let spans = segment_spans(&segs, fg(theme::TEXT), true);
    let weak = spans.iter().find(|s| s.content == "Weak").expect("Weak");
    assert_eq!(weak.style.fg, Some(theme::KEYWORD));
    let plain = spans.iter().find(|s| s.content.contains("Deal")).unwrap();
    assert_eq!(plain.style.fg, Some(theme::TEXT));
    // Unplayable cards stay uniformly dim.
    let dim = segment_spans(&segs, fg(theme::DIM), false);
    assert!(dim.iter().all(|s| s.style.fg == Some(theme::DIM)));
}

fn tip_text(card: CardRef) -> String {
    tooltip_lines(card, (TIP_W - 4) as usize)
        .iter()
        .map(|l| {
            l.spans
                .iter()
                .map(|s| s.content.as_ref())
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn tooltips_explain_each_keyword_on_the_card() {
    let t = tip_text(CardRef::new(CardId::Sting));
    assert!(
        t.contains("Weak") && t.contains("25% less attack damage"),
        "{t}"
    );
    let t = tip_text(CardRef::new(CardId::Slink));
    assert!(t.contains("Block") && t.contains("Retain"), "{t}");
    assert!(t.contains("Stays in your hand"), "{t}");
    let t = tip_text(CardRef::new(CardId::Miasma));
    assert!(
        t.contains("Power") && t.contains("rest of the fight"),
        "{t}"
    );
    assert!(t.contains("Poison"), "{t}");
    let text = tip_text(CardRef::new(CardId::SeedBed)).replace('\n', " ");
    assert!(
        text.contains("Grow") && text.contains("current and max HP"),
        "{text}"
    );
    let text = tip_text(CardRef::new(CardId::CompostDart)).replace('\n', " ");
    assert!(
        text.contains("Grow") && text.contains("halves Spore"),
        "{text}"
    );
}

#[test]
fn tooltips_say_what_the_upgrade_does_or_that_it_happened() {
    let t = tip_text(CardRef::new(CardId::Sting));
    assert!(
        t.contains("Upgrade:") && t.contains("Deal 4 damage. Apply 2 Weak."),
        "{t}"
    );
    let t = tip_text(CardRef::upgraded(CardId::Sting));
    assert!(t.contains("Upgraded") && !t.contains("Upgrade:"), "{t}");
    let t = tip_text(CardRef::new(CardId::Curdle));
    assert!(t.contains("Costs 1 instead of 2"), "{t}");
}

#[test]
fn every_tooltip_fits_the_screen_and_its_lines_fit_the_box() {
    for id in CardId::ALL {
        for upgraded in [false, true] {
            let card = CardRef {
                id,
                upgraded,
                innate: false,
            };
            let lines = tooltip_lines(card, (TIP_W - 4) as usize);
            assert!(lines.len() + 2 <= 30, "{card:?}: {} lines", lines.len());
            for l in &lines {
                let w: usize = l.spans.iter().map(|s| s.content.chars().count()).sum();
                assert!(w <= (TIP_W - 4) as usize, "{card:?}: {l:?}");
            }
        }
    }
}

#[test]
fn tooltip_placement_stays_inside_the_screen() {
    let bounds = Rect::new(0, 1, 150, 39);
    // Above a hand card near the right edge: shifted left to fit.
    let hand_card = Rect::new(136, 22, CARD_W, CARD_H);
    let r = tooltip_rect(bounds, hand_card, TipSide::Above, 40, 14);
    assert!(r.right() <= 150 && r.bottom() <= hand_card.y, "{r:?}");
    // Beside: right when there is room, left when there isn't.
    let a = Rect::new(20, 5, CARD_W, CARD_H);
    let r = tooltip_rect(bounds, a, TipSide::Beside, 40, 14);
    assert_eq!(r.x, a.right() + 1);
    let a = Rect::new(120, 5, CARD_W, CARD_H);
    let r = tooltip_rect(bounds, a, TipSide::Beside, 40, 14);
    assert!(r.right() < a.x, "{r:?}");
    // Too tall: pulled back on screen.
    let r = tooltip_rect(
        bounds,
        Rect::new(20, 30, CARD_W, CARD_H),
        TipSide::Beside,
        40,
        25,
    );
    assert!(r.bottom() <= bounds.bottom(), "{r:?}");
    // Above a card at the very top is pushed down, not off screen.
    let r = tooltip_rect(
        bounds,
        Rect::new(20, 2, CARD_W, CARD_H),
        TipSide::Above,
        40,
        14,
    );
    assert!(r.y >= bounds.y);
}

#[test]
fn wrapping_never_exceeds_the_width() {
    for line in wrap_text("one two three four five six seven eight nine ten", 12) {
        assert!(line.chars().count() <= 12, "{line}");
    }
    assert!(wrap_text("", 10).is_empty());
    assert_eq!(
        wrap_text("supercalifragilistic", 5),
        vec!["supercalifragilistic"]
    );
}

fn badge(cost: Option<i32>) -> (String, ratatui::style::Color) {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    let mut t = Terminal::new(TestBackend::new(CARD_W, CARD_H)).unwrap();
    let card = CardRef::new(CardId::Cut);
    t.draw(|f| {
        draw_card_with_cost(
            f,
            Rect::new(0, 0, CARD_W, CARD_H),
            card,
            CardLook {
                selected: false,
                playable: true,
            },
            &plain_segments(card),
            cost,
        )
    })
    .unwrap();
    let buf = t.backend().buffer().clone();
    let row: String = (0..CARD_W).map(|x| buf[(x, 0)].symbol()).collect();
    let at = (0..CARD_W).find(|&x| buf[(x, 0)].symbol() == "▐").unwrap();
    (row, buf[(at + 1, 0)].bg)
}

#[test]
fn the_badge_uses_the_cost_label() {
    let mut x = CardId::Cut.def();
    x.x_cost = true;
    assert_eq!(badge_text(&x, None), "X");
    assert_eq!(badge_text(&x, Some(0)), "X", "cuts don't touch X");
    assert_eq!(badge_text(&CardId::Burn.def(), None), "-");
    assert_eq!(badge_text(&CardId::Cut.def(), None), "1");
    assert_eq!(badge_text(&CardId::Cut.def(), Some(0)), "0");
}

#[test]
fn a_cost_that_will_rise_says_both_on_the_badge() {
    use ratatui::buffer::Buffer;
    let card = CardRef::new(CardId::Cut);
    let row = |now, later| {
        let area = Rect::new(0, 0, CARD_W, CARD_H);
        let mut buf = Buffer::empty(area);
        let look = CardLook {
            selected: false,
            playable: true,
        };
        render_card_with_later(
            &mut buf,
            area,
            card,
            look,
            &plain_segments(card),
            now,
            later,
        );
        (0..CARD_W)
            .map(|x| buf[(x, 0)].symbol())
            .collect::<String>()
    };
    assert!(row(Some(0), Some(1)).contains("▐ 0\u{2192}1 ▌"));
    assert!(
        row(Some(1), Some(1)).contains("▐ 1 ▌"),
        "same cost: no arrow"
    );
    assert!(row(Some(0), None).contains("▐ 0 ▌"));
}

#[test]
fn a_cut_cost_shows_on_a_green_badge() {
    let (row, bg) = badge(Some(0));
    assert!(row.contains("▐ 0 ▌"), "{row}");
    assert_eq!(bg, theme::GOOD);
}

#[test]
fn an_uncut_cost_keeps_the_energy_badge() {
    let (row, bg) = badge(None);
    assert!(row.contains("▐ 1 ▌"), "{row}");
    assert_eq!(bg, theme::ENERGY);
    let (_, same) = badge(Some(1));
    assert_eq!(same, theme::ENERGY, "not cheaper than printed");
}

#[test]
fn upgraded_cards_look_upgraded() {
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    let mut t = Terminal::new(TestBackend::new(CARD_W, CARD_H)).unwrap();
    let card = CardRef::upgraded(CardId::Cut);
    t.draw(|f| {
        draw_card(
            f,
            Rect::new(0, 0, CARD_W, CARD_H),
            card,
            CardLook {
                selected: false,
                playable: true,
            },
            &plain_segments(card),
        )
    })
    .unwrap();
    let buf = t.backend().buffer().clone();
    let row = |y: u16| -> String { (0..CARD_W).map(|x| buf[(x, y)].symbol()).collect() };
    // The cost is a block on the top border, with a + beside the corner.
    assert!(
        row(0).contains("▐ 1 ▌") && row(0).contains('+'),
        "{}",
        row(0)
    );
    // The name is above the art, and nothing divides the art from the rules.
    assert!(row(1).contains("Cut+"), "{}", row(1));
    assert!(!row(7).contains("──────"), "{}", row(7));
    assert!(row(7).contains("Deal 8"), "{}", row(7));
    // It is green, and not underlined.
    let name_cell = (0..CARD_W).find(|&x| buf[(x, 1)].symbol() == "C").unwrap();
    assert_eq!(buf[(name_cell, 1)].fg, theme::GOOD);
    assert!(
        !buf[(name_cell, 1)]
            .modifier
            .contains(ratatui::style::Modifier::UNDERLINED)
    );
    // Centered: as much room on each side, give or take one.
    let first = (0..CARD_W)
        .find(|&x| buf[(x, 1)].symbol() != " " && x > 0)
        .unwrap();
    let last = (0..CARD_W - 1)
        .rev()
        .find(|&x| buf[(x, 1)].symbol() != " ")
        .unwrap();
    let (left, right) = (first as i32 - 1, CARD_W as i32 - 2 - last as i32);
    assert!((left - right).abs() <= 1, "{left} {right}: {}", row(1));
}

#[test]
fn every_card_text_fits_under_the_name() {
    // Inside a card: 12 wide, and 6 lines under the name and its rule.
    for id in CardId::ALL {
        for card in [CardRef::new(id), CardRef::upgraded(id)] {
            let text = card.def().description();
            let lines = wrap_text(&text, (CARD_W - 2) as usize).len();
            assert!(lines <= 6, "{id:?} needs {lines} lines: {text}");
        }
    }
}

#[test]
fn art_uses_box_drawing_not_ascii_lines() {
    for (who, line) in all_art() {
        for c in line.chars() {
            assert!(
                !matches!(
                    c,
                    '/' | '\\' | '|' | '_' | '-' | '+' | '=' | '<' | '>' | '(' | ')'
                ),
                "{who}: ASCII {c:?} in {line:?}"
            );
        }
    }
}

#[test]
fn eyes_get_their_own_color() {
    for who in Character::ALL {
        let lines = player_lines(who, Tone::Normal);
        let eyes: Vec<&Span> = lines
            .iter()
            .flat_map(|l| l.spans.iter())
            .filter(|s| s.content.contains(EYE))
            .collect();
        assert!(!eyes.is_empty(), "{who:?}");
        for e in eyes {
            assert_eq!(e.style.fg, Some(player_part_color(who, 'E')), "{who:?}");
            assert!(e.style.add_modifier.contains(Modifier::BOLD));
        }
    }
}

#[test]
fn modified_numbers_are_colored() {
    let base = fg(theme::TEXT);
    let segs = vec![
        Segment::Text("Deal ".into()),
        Segment::Number { shown: 9, base: 6 },
        Segment::Text(" / ".into()),
        Segment::Number { shown: 4, base: 6 },
        Segment::Text(" / ".into()),
        Segment::Number { shown: 6, base: 6 },
    ];
    let spans = segment_spans(&segs, base, true);
    assert_eq!(spans[1].style.fg, Some(theme::GOOD));
    assert_eq!(spans[3].style.fg, Some(theme::BAD));
    assert_eq!(spans[5].style.fg, Some(theme::TEXT));
    // Unplayable cards stay uniformly dim.
    let dim = segment_spans(&segs, fg(theme::DIM), false);
    assert!(dim.iter().all(|s| s.style.fg == Some(theme::DIM)));
}

#[test]
fn a_blink_shuts_the_eyes_and_nothing_else() {
    use gloam_core::character::Character;
    for who in [Character::Haunter, Character::Keeper] {
        let text = |blink| -> Vec<String> {
            player_lines_blinking(who, Tone::Normal, blink)
                .iter()
                .map(|l| l.spans.iter().map(|s| s.content.as_ref()).collect())
                .collect()
        };
        let (open, shut) = (text(false), text(true));
        assert_ne!(open, shut, "{who:?}");
        for (o, s) in open.iter().zip(&shut) {
            assert_eq!(o.chars().count(), s.chars().count());
        }
    }
}
