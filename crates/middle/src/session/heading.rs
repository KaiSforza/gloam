//! What a screen of a run is headed with: its name, and the lines under it.

use super::{Pick, Screen, Session};
use crate::tone::Tone;
use gloam_core::map::NodeKind;
use gloam_core::run::{Room, RunMode};

/// A line under a heading.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeadLine {
    pub text: String,
    pub tone: Tone,
    pub bold: bool,
    /// Said in the voice of the place (a greeting, a story).
    pub italic: bool,
}

impl HeadLine {
    fn new(text: impl Into<String>, tone: Tone) -> HeadLine {
        HeadLine {
            text: text.into(),
            tone,
            bold: false,
            italic: false,
        }
    }

    fn bold(mut self) -> HeadLine {
        self.bold = true;
        self
    }

    fn italic(mut self) -> HeadLine {
        self.italic = true;
        self
    }

    fn blank() -> HeadLine {
        HeadLine::new("", Tone::Text)
    }
}

/// The score of a finished run, a row for each thing earned.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScoreTable {
    /// What was earned: what for, how many (or a note), and the points.
    pub rows: Vec<[String; 3]>,
    pub total: i64,
    /// The time, the floors and the deck, in a line.
    pub note: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Heading {
    pub title: String,
    pub lines: Vec<HeadLine>,
    /// Under the lines, on the screens that end a run.
    pub score: Option<ScoreTable>,
}

/// What is asked while a card of the deck is being picked.
pub fn pick_title(pick: Pick) -> &'static str {
    match pick {
        Pick::RestUpgrade => "Upgrade which card?",
        Pick::ShopRemoval => "Pay to remove which card?",
        Pick::Event(_) => "Choose a card",
        Pick::QuickOffer(_) => "Choose a card for the offer",
        Pick::Innate => "Make which card Innate?",
    }
}

impl Session {
    /// The heading of the screen showing, empty for the screens that have their own.
    pub fn heading(&self) -> Heading {
        let run = &self.run;
        let dim = |t: &str| HeadLine::new(t, Tone::Dim);
        if let Some(pick) = self.picking {
            return Heading {
                title: pick_title(pick).to_string(),
                lines: vec![dim("Esc or Back to cancel.")],
                score: None,
            };
        }
        let (title, lines, score) = match self.screen() {
            Screen::Ancient => (
                run.ancient.name().to_string(),
                vec![
                    HeadLine::new(
                        format!("\"{}\"", run.ancient.greeting(run.character)),
                        Tone::Text,
                    )
                    .italic(),
                    HeadLine::blank(),
                    dim(run.ancient.prompt(run.character)),
                ],
                None,
            ),
            Screen::Rewards
                if run
                    .position
                    .is_some_and(|p| run.map.node(p).kind == NodeKind::Treasure) =>
            {
                (
                    "A chest".to_string(),
                    vec![dim("Left here for whoever came next.")],
                    None,
                )
            }
            Screen::Rewards => {
                let mut lines = vec![HeadLine::new(
                    if run.mode == RunMode::Quick {
                        format!("Deck {} cards", run.deck.len())
                    } else {
                        format!("Gold {}   Deck {} cards", run.gold, run.deck.len())
                    },
                    Tone::Gold,
                )];
                if let Some(paid) = &self.debt_paid {
                    lines.push(HeadLine::new(crate::text::debt_paid_line(paid), Tone::Dim));
                }
                ("Spoils".to_string(), lines, None)
            }
            Screen::QuickShop => {
                let taken = match &run.room {
                    Some(Room::QuickShop(shop)) => shop.taken,
                    _ => 0,
                };
                (
                    "The free shop".to_string(),
                    vec![HeadLine::new(
                        format!(
                            "Nothing costs gold. Take {} offers: {taken} taken.",
                            gloam_core::quick::SHOP_PICKS
                        ),
                        Tone::Gold,
                    )],
                    None,
                )
            }
            Screen::Rest => (
                "A quiet place".to_string(),
                vec![dim("A fire still burns here. Choose one.")],
                None,
            ),
            Screen::Event => match run.event() {
                Some(e) => {
                    let mut head = vec![HeadLine::new(e.id.story(), Tone::Text).italic()];
                    head.push(HeadLine::blank());
                    match &e.result {
                        Some(result) => head.extend(
                            result
                                .iter()
                                .map(|l| HeadLine::new(l.clone(), Tone::Gold).bold()),
                        ),
                        None => head.push(dim("Choose one.")),
                    }
                    (e.id.name().to_string(), head, None)
                }
                None => (String::new(), Vec::new(), None),
            },
            Screen::Shop => (
                "The Peddler".to_string(),
                vec![HeadLine::new(
                    format!("You have {} gold.", run.gold),
                    Tone::Gold,
                )],
                None,
            ),
            Screen::ActComplete => (
                format!("Act {} complete", run.act),
                vec![HeadLine::new(
                    "The guardian falls. The path descends further.",
                    Tone::Good,
                )],
                None,
            ),
            Screen::Victory => {
                let n = run.bosses_to_win();
                let (bosses, have) = if n == 1 {
                    ("boss", "has")
                } else {
                    ("bosses", "have")
                };
                (
                    "VICTORY".to_string(),
                    vec![
                        HeadLine::new(
                            format!(
                                "{n} {bosses} {have} fallen. The Mire loosens its grip for good."
                            ),
                            Tone::Good,
                        )
                        .bold(),
                        HeadLine::new(format!("Seed {}", run.seed), Tone::Select).bold(),
                        HeadLine::blank(),
                    ],
                    Some(self.score_table()),
                )
            }
            Screen::GameOver => (
                "Your run ends".to_string(),
                vec![
                    HeadLine::new(format!("Seed {}   Act {}", run.seed, run.act), Tone::Select)
                        .bold(),
                    HeadLine::blank(),
                ],
                Some(self.score_table()),
            ),
            Screen::Combat
            | Screen::Map
            | Screen::Title
            | Screen::NewRun
            | Screen::Library
            | Screen::History => (String::new(), Vec::new(), None),
            Screen::QuickPool => (
                "Choose your cards".to_string(),
                vec![HeadLine::new(
                    format!(
                        "Take up to {} ({} selected)",
                        gloam_core::quick::POOL_PICKS,
                        self.quick_selected.len()
                    ),
                    Tone::Dim,
                )],
                None,
            ),
        };
        Heading {
            title,
            lines,
            score,
        }
    }

    fn score_table(&self) -> ScoreTable {
        let s = self.score();
        ScoreTable {
            rows: s
                .lines
                .iter()
                .map(|l| [l.label.to_string(), l.detail.clone(), l.points.to_string()])
                .collect(),
            total: s.total,
            note: format!(
                "Time {}   {} floors   {} cards in deck",
                gloam_core::score::format_time(self.run_ms / 1000),
                self.run.stats.rooms,
                self.run.deck.len()
            ),
        }
    }
}
