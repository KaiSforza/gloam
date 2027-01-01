//! The hints of a fight's key list and mode bar. The arrow glyphs are put between the
//! halves by the front end, since `middle` may not hold them.

/// The key list's line for Enter.
pub const PLAY_OR_AIM: &str = "play it, or aim it";

/// Aiming or throwing: the words before the arrow keys.
pub const AIM_BEFORE: &str = ": click an enemy, or ";
/// Aiming or throwing: the words after the arrow keys.
pub const AIM_AFTER: &str = " and Enter.   Esc cancels";

/// Confirming a card.
pub const CONFIRM: &str = ": click the card or here, or Enter plays.   Esc cancels";

/// Picking an incense.
pub const INCENSE: &str = "   F1-F3 or click an incense";

/// Keeping cards: the words after the arrow keys.
pub const KEEP_AFTER: &str = " select, Enter marks or unmarks, e or Done finishes";
