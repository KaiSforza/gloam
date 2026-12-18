//! Playable characters. Cards and relics are bound to one with
//! [`crate::card::CardSpec::character`] and [`crate::relic::Relic::character`], or to
//! none, meaning every character can have them.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Character {
    Haunter,
}

impl Character {
    pub const ALL: [Character; 1] = [Character::Haunter];

    pub fn name(self) -> &'static str {
        match self {
            Character::Haunter => "The Haunter",
        }
    }
}
