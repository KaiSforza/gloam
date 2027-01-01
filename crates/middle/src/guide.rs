//! The library's "How to play" tab: a short tutorial and the rules it leans on.
//!
//! Every number comes from the core constants, so the text cannot drift from the game. The
//! words are plain ASCII, wrapped to [`WIDTH`] columns. Entries are static: nothing here
//! reads a run.

use gloam_core::character::Character;
use gloam_core::combat::{HAND_SIZE, MAX_HAND};
use gloam_core::encounter::EASY_FLOORS;
use gloam_core::incense::SLOTS;
use gloam_core::keyword::Keyword;
use gloam_core::map::{
    ELITE_MIN_FLOOR, FLOORS, MAX_ELITES, MIN_ELITES, MIN_EVENTS, MIN_RESTS, MIN_SHOPS, NodeKind,
    PATHS, WIDTH as MAP_WIDTH,
};
use gloam_core::run::{REST_HEAL_PERCENT, STARTING_GOLD, STARTING_HP};
use gloam_core::score::{
    BOSSES_TO_WIN, RunStats, SECONDS_PER_TIME_POINT, TIME_BONUS_MAX, bonus_rules, score_for,
};
use gloam_core::shop;
use gloam_core::status::Status;

/// The widest a line of a guide entry may be.
pub const WIDTH: usize = 70;

/// Which part of the tab an entry belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    /// The tutorial pages, in the order to read them.
    Guide,
    /// Reference facts: what the game's numbers are.
    Rules,
}

impl Section {
    pub fn name(self) -> &'static str {
        match self {
            Section::Guide => "Guide",
            Section::Rules => "Rules",
        }
    }
}

/// One line of an entry's body.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuideLine {
    pub text: String,
    /// A heading inside the entry (blank text is spacing).
    pub heading: bool,
}

/// One page of the tab: a title and its body.
#[derive(Clone, Debug)]
pub struct GuideEntry {
    pub section: Section,
    pub title: String,
    pub lines: Vec<GuideLine>,
}

/// Plain ASCII for the fancy punctuation the core's own words use.
pub fn ascii(text: &str) -> String {
    text.chars()
        .map(|c| match c as u32 {
            0x2018 | 0x2019 => "'".to_string(),
            0x201c | 0x201d => "\"".to_string(),
            0x2013 | 0x2014 => "-".to_string(),
            0x2026 => "...".to_string(),
            _ if c.is_ascii() => c.to_string(),
            _ => "?".to_string(),
        })
        .collect()
}

/// `text` broken at spaces into lines of at most `width` columns.
pub fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    for word in ascii(text).split_whitespace() {
        let needed = if line.is_empty() { 0 } else { line.len() + 1 } + word.len();
        if needed > width && !line.is_empty() {
            lines.push(std::mem::take(&mut line));
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(word);
    }
    if !line.is_empty() {
        lines.push(line);
    }
    lines
}

/// Builds an entry's body: paragraphs that wrap, headings, and lines kept as written.
struct Body(Vec<GuideLine>);

impl Body {
    fn new() -> Body {
        Body(Vec::new())
    }

    /// A paragraph, wrapped, with a blank line before it unless it is first.
    fn p(mut self, text: impl AsRef<str>) -> Body {
        if !self.0.is_empty() {
            self.gap();
        }
        self.push_wrapped(text.as_ref(), "", WIDTH);
        self
    }

    /// A bullet: wrapped with its continuation lines indented, no blank line before it.
    fn bullet(mut self, text: impl AsRef<str>) -> Body {
        self.push_wrapped(text.as_ref(), "  ", WIDTH - 2);
        self
    }

    fn heading(mut self, text: &str) -> Body {
        if !self.0.is_empty() {
            self.gap();
        }
        self.0.push(GuideLine {
            text: ascii(text),
            heading: true,
        });
        self
    }

    fn gap(&mut self) {
        self.0.push(GuideLine {
            text: String::new(),
            heading: false,
        });
    }

    fn push_wrapped(&mut self, text: &str, indent: &str, width: usize) {
        let lines = wrap(text, width);
        for (i, l) in lines.into_iter().enumerate() {
            let lead = if indent.is_empty() {
                ""
            } else if i == 0 {
                "- "
            } else {
                indent
            };
            self.0.push(GuideLine {
                text: format!("{lead}{l}"),
                heading: false,
            });
        }
    }
}

fn entry(section: Section, title: &str, body: Body) -> GuideEntry {
    GuideEntry {
        section,
        title: title.to_string(),
        lines: body.0,
    }
}

/// Every character's energy, as "3 for the Haunter, 2 for the Keeper ...".
fn energy_by_character() -> String {
    Character::ALL
        .iter()
        .map(|c| format!("{} for the {}", c.base_energy(), c.name()))
        .collect::<Vec<_>>()
        .join(", ")
}

fn status_line(s: Status) -> String {
    format!("{}: {}", s.name(), s.explain())
}

/// What each kind of room is, in one sentence.
fn room_text(kind: NodeKind) -> String {
    match kind {
        NodeKind::Fight => {
            "A fight against a few enemies. You are paid in gold and a card.".to_string()
        }
        NodeKind::Elite => format!(
            "A harder fight, from floor {} up. It also drops a relic.",
            ELITE_MIN_FLOOR + 1
        ),
        NodeKind::Rest => {
            format!("Heal {REST_HEAL_PERCENT}% of your max HP, or upgrade a card. Once each.")
        }
        NodeKind::Shop => {
            "Buy cards, relics, incense and gray cards, or pay to remove a card.".to_string()
        }
        NodeKind::Event => {
            "A \"?\": a short story with choices. Some cost you, some pay.".to_string()
        }
        NodeKind::Treasure => {
            "A chest with a relic in it. One whole floor of each map is chests.".to_string()
        }
        NodeKind::Boss => "The act's boss, at the top of the map. Beat it to move on.".to_string(),
    }
}

/// Every entry of the tab: the tutorial pages first, then the reference rules.
pub fn entries() -> Vec<GuideEntry> {
    let mut all = pages();
    all.extend(rules());
    all
}

/// The tutorial, one page after another.
pub fn pages() -> Vec<GuideEntry> {
    use Section::Guide;
    let character_list = Character::ALL
        .iter()
        .map(|c| c.name())
        .collect::<Vec<_>>()
        .join(", ");
    vec![
        entry(
            Guide,
            "The goal",
            Body::new()
                .p(format!(
                    "Gloam is a deck-building roguelike. You pick a character ({character_list}) \
                     and climb through acts. Beat {BOSSES_TO_WIN} bosses, one at the end of each \
                     act, and the run is won. Lose all your HP and it is over."
                ))
                .p(format!(
                    "Each act starts with an ancient who offers a gift and two bargains: take \
                     one relic. Then you climb a map of {FLOORS} floors, choosing a path. Rooms \
                     on the way are fights, elites, rests, shops, events and chests. The boss \
                     waits at the top."
                ))
                .p(format!(
                    "You start with {STARTING_HP} HP, {STARTING_GOLD} gold and a small deck. \
                     The run is saved after every move."
                )),
        ),
        entry(
            Guide,
            "A turn",
            Body::new()
                .p(format!(
                    "Each turn you draw {HAND_SIZE} cards (a hand holds at most {MAX_HAND}) and \
                     get your Energy back: {}. Cards cost Energy to play.",
                    energy_by_character()
                ))
                .p(
                    "Play as many cards as you can pay for, then end the turn. Cards left in \
                     your hand are discarded, except those that Retain. Then every enemy acts \
                     in order.",
                )
                .p(
                    "Above each enemy is its intent: what it will do next turn. A badge shows \
                     the damage of an attack (3x2 is two hits of 3), a shield if it will \
                     block, an up arrow for a buff and a down arrow for a debuff. Read the \
                     intents before you choose your cards.",
                ),
        ),
        entry(
            Guide,
            "Playing cards",
            Body::new()
                .p(
                    "Attacks always ask for a target, even with one enemy. While you aim, the \
                     enemy you point at shows what the hit will really do (\"Takes 9\"), \
                     counting Strength, Weak and Vulnerable. A number higher than the printed \
                     one is green, a lower one is red.",
                )
                .p(
                    "Skills and Powers need no target. Some cards hit ALL enemies. A Power is \
                     played once and its effect lasts the rest of the fight.",
                )
                .p(
                    "Block absorbs damage before your HP does, and is lost at the start of \
                     your next turn. Spend your Energy on a mix of attack and defense.",
                )
                .p(
                    "A fight is won when every enemy is dead. Winning pays gold, and offers a \
                     card to add to your deck. Taking none is fine: a small deck draws its \
                     best cards more often.",
                ),
        ),
        entry(
            Guide,
            "Statuses",
            Body::new()
                .p(
                    "Statuses are effects with a count that sit on you or on an enemy. Hover \
                     over their icon to read one. The main ones:",
                )
                .bullet(status_line(Status::Strength))
                .bullet(status_line(Status::Dexterity))
                .bullet(status_line(Status::Weak))
                .bullet(status_line(Status::Vulnerable))
                .bullet(status_line(Status::Frail))
                .bullet(status_line(Status::Poison))
                .p("The Effects tab of the library lists every status and card word."),
        ),
        entry(
            Guide,
            "Your deck",
            Body::new()
                .p(
                    "Your cards are kept in piles. You draw from the draw pile; played and \
                     discarded cards go to the discard pile; when the draw pile runs out the \
                     discard pile is shuffled back into it. An Exhausted card leaves the fight \
                     altogether (it is back in your deck for the next fight).",
                )
                .p(
                    "Look at the piles in a fight with p. The deck button shows your whole \
                     deck, which you can sort and filter.",
                )
                .p(
                    "Rest sites and some rewards upgrade a card, once per card: it gets \
                     better for the rest of the run. Shops and some events remove a card, \
                     which thins your deck. Removal costs more each time you buy it.",
                ),
        ),
        entry(
            Guide,
            "Relics and incense",
            Body::new()
                .p(
                    "Relics are permanent. Each gives a small advantage and some have a price. \
                     You get them from ancients, elites, chests and shops. The top bar shows \
                     one icon each; rest the mouse on it to read it.",
                )
                .p(format!(
                    "Incense is carried between fights and used up once. You hold up to \
                     {SLOTS}. In a fight, on your turn, burn it to work on everything it \
                     reaches, or throw it at one target. Life Incense can also be burned \
                     outside a fight, to heal. Incense costs no Energy and no card."
                )),
        ),
        entry(
            Guide,
            "Shops, rests and events",
            Body::new()
                .p(format!(
                    "A shop sells {} cards, {} relics, {} incense and some gray cards, plus \
                     card removal. Prices vary by up to {}% either way, and one card is \
                     marked down {}%. Gold has no other use, so spend it.",
                    shop::CARD_SLOTS,
                    shop::RELIC_SLOTS,
                    shop::INCENSE_SLOTS,
                    shop::PRICE_SWING,
                    shop::DISCOUNT
                ))
                .p(format!(
                    "A rest site heals {REST_HEAL_PERCENT}% of your max HP, or upgrades a \
                     card. Every path crosses a rest site halfway up and another before the \
                     boss."
                ))
                .p(
                    "An event (\"?\") is a short story with a choice. Read the options: \
                     some trade HP or gold for a reward.",
                )
                .p(
                    "Leaving a shop or rest site unused is not final: the map offers \
                     \"go back in\" (r) until you enter the next room. Rewards you skipped \
                     can be claimed the same way.",
                ),
        ),
        entry(
            Guide,
            "The score",
            score_body(Body::new().p(
                "Your score is a plain sum, shown line by line when the run ends. The \
                 per-unit values are:",
            )),
        ),
        entry(
            Guide,
            "Keys",
            Body::new()
                .p("Keyboard and mouse both work everywhere.")
                .bullet("Menus: arrows or hjkl move, 1-9 jump, Enter or Space choose, Esc go back.")
                .bullet(
                    "Map: Left and Right pick a path, Enter goes. d shows your deck, m the map.",
                )
                .bullet("Combat: Left and Right or 1-9 select a card, Enter, Space or Up play it.")
                .bullet("Aiming: Left and Right pick an enemy, Enter confirms, Esc cancels.")
                .bullet("e ends the turn. p shows the piles. c opens the combat log.")
                .bullet(
                    "i inspects in a fight: Tab or Right and Left step through you, the enemies, \
                     your relics and incense, each explained as if the mouse rested on it. \
                     Esc leaves; no card is played meanwhile.",
                )
                .bullet("F1 to F3 open your incense. o or ? opens the options. q asks to quit."),
        ),
        entry(
            Guide,
            "Mouse and touch",
            Body::new()
                .p(
                    "Hover over a card to lift it, click to play it. Click an enemy to aim at \
                     it. Click the End Turn button to end the turn. Right-click goes back. \
                     Resting on a card, enemy, relic or status for a moment shows what it is.",
                )
                .p(
                    "The Cancel button, top right, backs out of whatever is open: an aim, a \
                     waiting card, a viewer, the options. It does what Esc and a right click \
                     do, for screens that have neither.",
                )
                .p(
                    "The Confirm choices option (in the options menu, off by default) makes \
                     every card wait: the first click lifts it, a second click, Enter or \
                     Space plays it, Esc or Cancel puts it back. A card that works on you \
                     lights you up: click yourself to play it. An attack on every enemy \
                     lights each enemy with its damage: click any of them. On the map, \
                     the first click or tap on a room chooses it and a second goes in.",
                ),
        ),
    ]
}

/// The score's per-unit values, from the score code itself.
fn score_body(body: Body) -> Body {
    let stats = RunStats {
        rooms: 1,
        enemies: 1,
        elites: 1,
        bosses: 1,
        ..Default::default()
    };
    let score = score_for(&stats, true, 1, 0, BOSSES_TO_WIN);
    let mut body = body;
    for l in &score.lines {
        let what = if l.label == "Speed" {
            format!(
                "Speed: up to {TIME_BONUS_MAX}, losing 1 every {SECONDS_PER_TIME_POINT} seconds (a won run only)"
            )
        } else {
            format!("{}: {} each", l.label, l.points)
        };
        body = body.bullet(what);
    }
    let mut body = body.p("Victory, HP left and Speed count only for a won run. Bonuses:");
    for rule in bonus_rules() {
        body = body.bullet(format!("{}: {}", rule.label, rule.rule));
    }
    body
}

/// The reference entries: facts that are true because the game is built from them.
pub fn rules() -> Vec<GuideEntry> {
    use Section::Rules;
    let rooms = [
        NodeKind::Fight,
        NodeKind::Elite,
        NodeKind::Rest,
        NodeKind::Shop,
        NodeKind::Event,
        NodeKind::Treasure,
        NodeKind::Boss,
    ];
    let mut room_body = Body::new();
    for kind in rooms {
        room_body = room_body.bullet(format!("{}: {}", kind.name(), room_text(kind)));
    }
    let mut characters = Body::new();
    for c in Character::ALL {
        characters = characters
            .heading(c.name())
            .bullet(c.tagline())
            .bullet(format!(
                "{} HP, {} Energy a turn, a deck of {} cards.",
                c.spec().starting_hp(),
                c.base_energy(),
                c.starter_deck().len()
            ))
            .bullet(format!("Starting relic: {}.", c.starter_relic().name()));
    }
    let mut words = Body::new();
    for k in [
        Keyword::Exhaust,
        Keyword::Retain,
        Keyword::Ethereal,
        Keyword::Innate,
        Keyword::Unplayable,
        Keyword::Eternal,
        Keyword::Discard,
        Keyword::X,
        Keyword::Power,
    ] {
        words = words.bullet(format!("{}: {}", k.name(), k.explain()));
    }
    let mut statuses = Body::new();
    for s in [
        Status::Strength,
        Status::Dexterity,
        Status::Weak,
        Status::Vulnerable,
        Status::Frail,
        Status::Poison,
        Status::Thorns,
    ] {
        statuses = statuses.bullet(status_line(s));
    }
    vec![
        entry(Rules, "Room kinds", room_body),
        entry(
            Rules,
            "The map",
            Body::new()
                .bullet(format!(
                    "{FLOORS} floors, up to {MAP_WIDTH} rooms across, built from {PATHS} paths."
                ))
                .bullet(format!(
                    "{MIN_ELITES} to {MAX_ELITES} elites, none below floor {}.",
                    ELITE_MIN_FLOOR + 1
                ))
                .bullet(format!(
                    "At least {MIN_SHOPS} shops, {MIN_RESTS} rest sites and {MIN_EVENTS} events."
                ))
                .bullet(format!(
                    "The first {EASY_FLOORS} floors hold only the act's easy fights."
                ))
                .bullet("One whole floor is treasure chests. A boss waits above the top floor."),
        ),
        entry(
            Rules,
            "Turn numbers",
            Body::new()
                .bullet(format!("Cards drawn each turn: {HAND_SIZE}."))
                .bullet(format!("Most cards a hand holds: {MAX_HAND}."))
                .bullet(format!("Energy each turn: {}.", energy_by_character()))
                .bullet(format!("Incense you can carry: {SLOTS}."))
                .bullet(format!("Starting gold: {STARTING_GOLD}.")),
        ),
        entry(Rules, "Characters", characters),
        entry(
            Rules,
            "Shops and rests",
            Body::new()
                .bullet(format!(
                    "A shop stocks {} cards, {} relics, {} incense and {} gray cards.",
                    shop::CARD_SLOTS,
                    shop::RELIC_SLOTS,
                    shop::INCENSE_SLOTS,
                    shop::GRAY_SLOTS
                ))
                .bullet(format!(
                    "Prices swing {}% either way; one card is {}% off.",
                    shop::PRICE_SWING,
                    shop::DISCOUNT
                ))
                .bullet(format!(
                    "Removing a card costs {} gold, then {} more each time.",
                    shop::removal_price(0),
                    shop::removal_price(1) - shop::removal_price(0)
                ))
                .bullet(format!("A rest site heals {REST_HEAL_PERCENT}% of max HP.")),
        ),
        entry(Rules, "Card words", words),
        entry(Rules, "Main statuses", statuses),
        entry(
            Rules,
            "Score",
            score_body(Body::new().p("What a run is worth, per unit:")),
        ),
    ]
}

#[cfg(test)]
mod tests;
