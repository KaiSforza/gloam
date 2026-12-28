//! The roles a piece of text can play, named for what they mean and not for a color. A
//! screen chooses the color.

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
}
