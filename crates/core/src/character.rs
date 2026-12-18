//! Playable characters. Cards and relics are bound to one with
//! [`crate::card::CardSpec::character`] and [`crate::relic::Relic::character`], or to
//! none, meaning every character can have them.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Character {
    Haunter,
    Keeper,
}

impl Character {
    pub const ALL: [Character; 2] = [Character::Haunter, Character::Keeper];

    /// Energy at the start of every turn, before relics.
    pub fn base_energy(self) -> i32 {
        match self {
            Character::Haunter => 3,
            Character::Keeper => 2,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Character::Haunter => "The Haunter",
            Character::Keeper => "The Keeper",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn characters_have_their_own_energy() {
        assert_eq!(Character::Haunter.base_energy(), 3);
        assert_eq!(Character::Keeper.base_energy(), 2);
    }
}
