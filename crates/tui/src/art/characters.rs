//! The playable characters' pictures: the portrait and, in `pose`, every pose of the
//! full-length picture. Each character is a sprite file (`crates/art/data/characters`).

use super::pose::{Frame, Pose, poses};
use gloam_core::character::Character;

/// The portrait in box-drawing and block characters: the character standing there.
pub fn character(who: Character) -> &'static [&'static str] {
    &poses(who).frame(Pose::Normal).art
}

/// What each cell of the portrait is part of, one letter a cell (a space is nothing), so
/// the screen can colour the parts. The letters are the character's own, and the
/// screen has a colour for each. E is always an eye (the ◉, or × or ─ when it is
/// shut).
pub fn character_parts(who: Character) -> &'static [&'static str] {
    &poses(who).frame(Pose::Normal).parts
}

/// The character's picture in one pose.
pub fn frame(who: Character, pose: Pose) -> &'static Frame {
    poses(who).frame(pose)
}

/// The file name of a character's sprite, without `.toml`; `"placeholder"` for one not yet
/// drawn. The letters of the colour layer are the character's own: Haunter N horns, F face,
/// V shadow, E eye, C cloak, A reaching hand, T tatters, S sparks; Keeper H hood, F face, E
/// eye, C cloak, A arm, L the lamp's frame, G its flame and sparks, B hem; Witch H hat, F
/// face, E eye, C cloak, S staff, M its Mush cap, P sparks and coins.
fn file(who: Character) -> &'static str {
    match who {
        Character::Haunter => "haunter",
        Character::Keeper => "keeper",
        Character::Witch => "witch",
    }
}

/// The sprite of a character: the placeholder when it has none yet.
pub fn character_sprite(who: Character) -> &'static gloam_art::Sprite {
    gloam_art::character_or_placeholder(file(who))
}
