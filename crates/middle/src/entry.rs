//! A line of a menu screen: what can be chosen, and how to word it.

use crate::command::Command;
use crate::tone::Tone;
use gloam_core::ancient::Gain;
use gloam_core::card::CardRef;
use gloam_core::event_room::Gain as EventGain;
use gloam_core::incense::IncenseId;
use gloam_core::relic::RelicId;

/// Whose icon leads an entry's title. The front end owns the glyphs and draws it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IconKind {
    Relic(RelicId),
    Incense(IncenseId),
    /// A card of the deck: a card to add, or to pick out of the deck.
    Deck,
    Gold,
    /// Rest to heal.
    Heal,
    Upgrade,
    /// Pay to remove a card.
    Remove,
    /// A relic for sale, which has no icon of its own to show yet.
    Star,
}

/// What a menu entry gives or takes, shown beside it when it is looked at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Preview {
    Card(CardRef),
    Relic(RelicId),
    /// Anything else an event option gives: gold, healing, a card to work on, a fight,
    /// a relic that isn't picked yet.
    Note(EventGain),
}

impl Preview {
    /// What a boon gives (or, for removals, takes), if it is a card or relic.
    pub fn of_gain(gain: Gain) -> Option<Preview> {
        match gain {
            Gain::GainCard(id) | Gain::RemoveCards { card: id, .. } => {
                Some(Preview::Card(CardRef::new(id)))
            }
            Gain::Relic(r) => Some(Preview::Relic(r)),
            _ => None,
        }
    }

    /// What an event option gives: the card itself for a card, a note for the rest.
    pub fn of_event_gain(gain: EventGain) -> Preview {
        match gain {
            EventGain::Card(id) => Preview::Card(CardRef::new(id)),
            other => Preview::Note(other),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Entry {
    pub choice: Command,
    /// What it gives or takes, shown beside it when it is looked at.
    pub previews: Vec<Preview>,
    /// The words of the title. When `icon` is set the icon comes first, then a space
    /// (see [`Entry::full_title`]).
    pub title: String,
    pub detail: String,
    pub price: Option<i32>,
    pub enabled: bool,
    /// Why it can't be chosen right now, when it is not the price.
    pub why_not: Option<&'static str>,
    pub color: Tone,
    /// A tone for the title's first character (an icon), when it has its own.
    pub icon_color: Option<Tone>,
    /// The icon that leads the title (the front end draws it).
    pub icon: Option<IconKind>,
}

impl Entry {
    /// A reward card, an incense for sale, or anything with a card or relic to show beside it.
    pub fn explains_itself(&self) -> bool {
        matches!(
            self.choice,
            Command::RewardCard(_)
                | Command::ShopRemoval
                | Command::Register
                | Command::BuyIncense(_)
        ) || !self.previews.is_empty()
    }

    pub fn new(choice: Command, title: impl Into<String>, detail: impl Into<String>) -> Entry {
        Entry {
            choice,
            previews: Vec::new(),
            title: title.into(),
            detail: detail.into(),
            price: None,
            enabled: true,
            why_not: None,
            color: Tone::Text,
            icon_color: None,
            icon: None,
        }
    }

    /// This icon leads the title.
    pub fn icon(mut self, icon: IconKind) -> Entry {
        self.icon = Some(icon);
        self
    }

    /// The title as it reads: the icon (drawn by `glyph`) and a space, then the words.
    pub fn full_title(&self, glyph: &dyn Fn(IconKind) -> char) -> String {
        match self.icon {
            Some(icon) => format!("{} {}", glyph(icon), self.title),
            None => self.title.clone(),
        }
    }

    /// The title with no icon: the words only (text front ends draw none).
    pub fn plain_title(&self) -> &str {
        &self.title
    }

    pub fn icon_color(mut self, color: Tone) -> Entry {
        self.icon_color = Some(color);
        self
    }

    pub fn preview(mut self, preview: Option<Preview>) -> Entry {
        self.previews = preview.into_iter().collect();
        self
    }

    pub fn previews(mut self, previews: Vec<Preview>) -> Entry {
        self.previews = previews;
        self
    }

    pub fn color(mut self, color: Tone) -> Entry {
        self.color = color;
        self
    }

    pub fn price(mut self, price: i32) -> Entry {
        self.price = Some(price);
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Entry {
        self.enabled = enabled;
        self
    }

    /// Turn it off, saying why.
    pub fn disabled_because(mut self, why: &'static str) -> Entry {
        self.enabled = false;
        self.why_not = Some(why);
        self
    }
}
