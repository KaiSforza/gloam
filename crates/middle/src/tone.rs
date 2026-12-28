//! The roles a piece of text can play, named for what they mean and not for a color. A
//! screen chooses the color.

use gloam_core::card::CardKind;
use gloam_core::incense::IncenseId;

/// What a span of text is, for a screen to color.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    /// Ordinary text.
    Text,
    /// Quiet text: labels, hints, flavor.
    Dim,
    /// Better than expected, or a buff.
    Good,
    /// Worse than expected, a debuff, or a price.
    Bad,
    /// A game word (Weak, Exhaust, ...).
    Keyword,
    /// Energy.
    Energy,
    /// Hit points.
    Hp,
    /// Block.
    Block,
    /// Damage.
    Attack,
    /// Powers and the debuffs of a move.
    Power,
    /// Gold, and the rarest cards.
    Gold,
    /// The gem of a common card.
    Common,
    /// The gem of an uncommon card.
    Uncommon,
    /// A Skill card.
    Skill,
    /// A status card (Burn).
    Status,
    /// A curse card.
    Curse,
    /// A relic, or something to buy.
    Accent,
    /// The thing that can be chosen: an event option, a Confirm button.
    Select,
    /// An incense's name on a reward line.
    Incense,
    /// One incense's own color, for its icon.
    IncenseOf(IncenseId),
}

/// The tone of a card of this kind.
pub fn kind_tone(kind: CardKind) -> Tone {
    match kind {
        CardKind::Attack => Tone::Attack,
        CardKind::Skill => Tone::Skill,
        CardKind::Power => Tone::Power,
        CardKind::StatusCard => Tone::Status,
        CardKind::Curse => Tone::Curse,
    }
}
