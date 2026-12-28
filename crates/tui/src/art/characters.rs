//! The playable characters' pictures: the portrait and, in `pose`, every pose of the
//! full-length picture. Each character keeps its poses in a `.poses` text file next to
//! this one, in the format described in [`pose`](super::pose).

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

/// Every pose of the full-length picture, as the text of the character's `.poses` file.
pub(super) fn poses_text(who: Character) -> &'static str {
    match who {
        // Seen from the side, facing right (towards the enemies). The letters in the poses:
        // N horns, F face, V shadow, E eye, C cloak, A reaching hand, T tatters, S sparks.
        Character::Haunter => include_str!("haunter.poses"),
        // H hood, F face, E eye, C cloak, A arm, L the lamp's frame, G its flame and sparks,
        // B hem.
        Character::Keeper => include_str!("keeper.poses"),
        // H hat, F face, E eye, C cloak, S staff, M its Mush cap, P sparks and coins.
        Character::Witch => include_str!("witch.poses"),
    }
}
