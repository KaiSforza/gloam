//! What the hover popups say, as lines of toned spans. Nothing here wraps text or knows a
//! width: a line that is a paragraph says so, and the screen breaks it.

use super::{Line, PileKind, Span, intent_sentence, status_text};
use crate::cards::kind_label;
use crate::tone::Tone;
use gloam_core::card::{CardRarity, CardRef};
use gloam_core::combat::{Combat, Mush};
use gloam_core::incense::IncenseId;
use gloam_core::keyword::{Keyword, split_keywords};
use gloam_core::relic::RelicId;
use gloam_core::status::Status;

/// Ordinary text with game words highlighted.
pub fn keyworded(text: &str) -> Vec<Span> {
    split_keywords(text)
        .into_iter()
        .map(|(k, s)| match k {
            Some(_) => Span::bold(s, Tone::Keyword),
            None => Span::new(s, Tone::Text),
        })
        .collect()
}

/// A paragraph of ordinary text with game words highlighted.
fn keyword_para(text: &str) -> Line {
    Line::paragraph(keyworded(text))
}

/// A paragraph in one tone.
fn para(text: &str, tone: Tone) -> Line {
    Line::paragraph(vec![Span::new(text, tone)])
}

/// The tone of a card's rarity gem and name for the popups.
fn rarity_tone(rarity: CardRarity) -> Tone {
    match rarity {
        CardRarity::Common => Tone::Common,
        CardRarity::Uncommon => Tone::Uncommon,
        CardRarity::Rare => Tone::Gold,
        CardRarity::Starter | CardRarity::Special | CardRarity::Status | CardRarity::Curse => {
            Tone::Dim
        }
    }
}

/// What the popup next to a card says: which card it is, what its upgrade
/// would do (or that it has one), and what each of its game words means.
pub fn card_tooltip(card: CardRef) -> Vec<Line> {
    let def = card.def();
    let mut lines: Vec<Line> = Vec::new();
    let kind = kind_label(def.kind);
    let rarity = card.id.rarity();
    lines.push(Line::of(vec![
        Span::bold(rarity.name(), rarity_tone(rarity)),
        Span::new(format!("  {kind}  Cost {}", def.cost_label()), Tone::Dim),
    ]));
    if def.upgraded {
        lines.push(Line::one("Upgraded", Tone::Good, true));
    } else {
        let up = card.id.upgraded_def();
        lines.push(Line::one("Upgrade:", Tone::Dim, false));
        lines.push(keyword_para(&up.description()));
        if up.cost < def.cost {
            lines.push(Line::one(
                format!("Costs {} instead of {}.", up.cost, def.cost),
                Tone::Good,
                false,
            ));
        }
    }
    for k in def.keywords() {
        lines.push(Line::blank());
        lines.push(Line::one(k.name(), Tone::Keyword, true));
        lines.push(keyword_para(k.explain()));
    }
    lines
}

/// What the popup over your energy says.
pub fn energy_tooltip(c: &Combat) -> Vec<Line> {
    vec![
        keyword_para(Keyword::Energy.explain()),
        Line::blank(),
        Line::one(
            format!("You start each turn with {}.", c.energy_per_turn()),
            Tone::Energy,
            true,
        ),
    ]
}

/// What the popup over a pile says: how many cards are in it and what it is for.
pub fn pile_tooltip(kind: PileKind, count: usize) -> Vec<Line> {
    let what = match kind {
        PileKind::Draw => {
            "Where the cards you draw come from. When it runs out, the discard pile is shuffled into it."
        }
        PileKind::Discard => {
            "Cards you have played or discarded wait here until they are shuffled back into the draw pile."
        }
        PileKind::Exhaust => "Exhausted cards are gone for the rest of the fight.",
    };
    vec![
        Line::one(
            format!("{count} {}", if count == 1 { "card" } else { "cards" }),
            Tone::Text,
            true,
        ),
        Line::blank(),
        para(what, Tone::Text),
        Line::blank(),
        Line::one("Click to look inside.", Tone::Dim, false),
    ]
}

/// What the popup over End Turn says.
pub fn end_turn_tooltip(c: &Combat) -> Vec<Line> {
    vec![
        Line::one(format!("Turn {}", c.turn), Tone::Text, true),
        para(
            "Ends your turn. Cards left in your hand are discarded, then the enemies act.",
            Tone::Text,
        ),
    ]
}

/// "HP 10/12   Block 3": the numbers at the top of a creature's popup.
fn hp_line(hp: i32, max_hp: i32, block: i32) -> Line {
    Line::of(vec![
        Span::bold(format!("HP {hp}/{max_hp}"), Tone::Hp),
        Span::bold(
            if block > 0 {
                format!("   Block {block}")
            } else {
                String::new()
            },
            Tone::Block,
        ),
    ])
}

/// A status's title and what it does, for the popup over a creature. `glyphs` is the
/// status's icon, which a screen supplies.
fn status_lines(lines: &mut Vec<Line>, s: Status, n: i32, glyphs: &dyn Fn(Status) -> String) {
    lines.push(Line::blank());
    lines.push(Line::one(
        if s.counted() {
            format!("{} {} {n}", glyphs(s), s.name_at(n))
        } else {
            format!("{} {}", glyphs(s), s.name())
        },
        if s.is_debuff_at(n) {
            Tone::Bad
        } else {
            Tone::Good
        },
        true,
    ));
    lines.push(keyword_para(&status_text(s, n)));
}

/// What the popup over an enemy says: HP and Block, what kind of thing it is,
/// what it intends to do (in words, no move names) and what each of its
/// statuses means.
pub fn enemy_tooltip(c: &Combat, i: usize, glyphs: &dyn Fn(Status) -> String) -> Vec<Line> {
    let e = &c.enemies[i];
    let mut lines: Vec<Line> = vec![hp_line(e.hp, e.max_hp, e.block)];
    lines.push(para(e.kind.blurb(), Tone::Dim));
    if e.is_alive() {
        lines.push(Line::blank());
        let sentence = if e.statuses.get(Status::Stunned) > 0 {
            "Is stunned: it will skip its turn.".to_string()
        } else {
            intent_sentence(c, i, e.intent)
        };
        lines.push(Line::paragraph(intent_colored(&sentence)));
    }
    for (s, n) in e.statuses.iter() {
        status_lines(&mut lines, s, n, glyphs);
    }
    lines
}

/// An intent sentence with its key words toned like the intent icons: damage red, block
/// blue, debuffs purple, buffs green.
fn intent_colored(sentence: &str) -> Vec<Span> {
    sentence
        .split_inclusive(' ')
        .map(|chunk| {
            let word = chunk.trim_end_matches(|c: char| !c.is_alphanumeric());
            let (tone, bold) = match word {
                "deal" | "damage" => (Tone::Attack, true),
                w if !w.is_empty() && w.chars().all(|c| c.is_ascii_digit()) => (Tone::Attack, true),
                "block" => (Tone::Block, true),
                "debuff" | "steal" | "junk" => (Tone::Power, true),
                "buff" | "summon" => (Tone::Good, true),
                "strong" | "weak" => (Tone::Gold, true),
                "stunned" => (
                    if Status::Stunned.is_debuff() {
                        Tone::Bad
                    } else {
                        Tone::Good
                    },
                    true,
                ),
                _ => (Tone::Text, false),
            };
            Span {
                text: chunk.to_string(),
                tone,
                bold,
            }
        })
        .collect()
}

/// What the popup over you says: your numbers and what each status does.
pub fn player_tooltip(c: &Combat, glyphs: &dyn Fn(Status) -> String) -> Vec<Line> {
    let p = &c.player;
    let mut lines = vec![hp_line(p.hp, p.max_hp, p.block)];
    let mut any = false;
    for (s, n) in p.statuses.iter() {
        any = true;
        status_lines(&mut lines, s, n, glyphs);
    }
    if !any {
        lines.push(Line::one("No buffs or debuffs.", Tone::Dim, false));
    }
    lines
}

/// What the popup over Mush says: his HP, and how he fights beside you.
pub fn mush_tooltip(mush: Mush) -> Vec<Line> {
    vec![
        Line::one(format!("HP {}/{}", mush.hp, mush.max_hp), Tone::Hp, true),
        Line::blank(),
        keyword_para(Keyword::Mush.explain()),
    ]
}

/// What the popup over a relic says.
pub fn relic_tooltip(relic: RelicId) -> Vec<Line> {
    vec![
        Line::one(format!("{:?} relic", relic.rarity()), Tone::Dim, false),
        relic_text(relic),
    ]
}

/// What the mouse resting on an incense says: what it does, and what can be done with it.
pub fn incense_tooltip(id: IncenseId) -> Vec<Line> {
    vec![
        Line::one(
            format!("{} incense", id.verb().to_lowercase()),
            Tone::Dim,
            false,
        ),
        keyword_para(id.description()),
        Line::one("Click to use or discard it.", Tone::Dim, false),
    ]
    .into_iter()
    .chain(id.usable_out_of_combat().then(|| {
        Line::one(
            "Can also be burned outside a fight, when hurt.",
            Tone::Good,
            false,
        )
    }))
    .collect()
}

/// A relic's description, with the price it carries (if any) as a bad thing.
pub fn relic_text(relic: RelicId) -> Line {
    let (what, price) = relic.split_description();
    if price.is_none() {
        return keyword_para(relic.description());
    }
    // The relic's good part is the first `keep` visible characters of the description;
    // the rest, spaces after it included, is the price.
    let keep = what.chars().filter(|c| !c.is_whitespace()).count();
    let (mut good, mut bad) = (String::new(), String::new());
    let mut seen = 0usize;
    for c in relic.description().chars() {
        let priced = seen >= keep;
        if !c.is_whitespace() {
            seen += 1;
        }
        if priced { &mut bad } else { &mut good }.push(c);
    }
    let mut spans = keyworded(&good);
    if !bad.is_empty() {
        spans.push(Span::new(bad, Tone::Bad));
    }
    Line::paragraph(spans)
}
