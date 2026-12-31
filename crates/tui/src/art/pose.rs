//! A character's full-length picture, in every pose it can strike.
//!
//! Each character is one sprite file (`crates/art/data/characters/witch.toml`): a frame
//! for each pose, named by [`Pose::key`], and the colour layer that says which part of the
//! picture each cell is, so the screen can colour the parts. A pose with no art of its own
//! shows the `idle` frame, which is the `normal` pose, the picture the character select, the
//! library and the shop show. See docs/art.md.

use gloam_core::character::Character;
use std::sync::OnceLock;

/// What a character is doing in its picture.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Pose {
    /// Standing there.
    #[default]
    Normal,
    /// Standing there, a moment later: the hem and the hat settle.
    Sway,
    /// Striking an enemy.
    Attacking,
    /// Casting a spell or playing a skill.
    Casting,
    /// Gathering strength.
    Buffing,
    /// Guarding against a hit.
    Blocking,
    /// Getting hit.
    Hit,
    /// Resting by the fire.
    Resting,
    /// Looking over the wares.
    Shopping,
    /// Speaking with someone.
    Talking,
    /// After winning a fight.
    Victory,
    /// After losing one.
    Defeated,
}

impl Pose {
    pub const ALL: [Pose; 12] = [
        Pose::Normal,
        Pose::Sway,
        Pose::Attacking,
        Pose::Casting,
        Pose::Buffing,
        Pose::Blocking,
        Pose::Hit,
        Pose::Resting,
        Pose::Shopping,
        Pose::Talking,
        Pose::Victory,
        Pose::Defeated,
    ];

    /// The name of the pose's frame in the character's sprite file.
    pub fn key(self) -> &'static str {
        match self {
            Pose::Normal => "normal",
            Pose::Sway => "sway",
            Pose::Attacking => "attacking",
            Pose::Casting => "casting",
            Pose::Buffing => "buffing",
            Pose::Blocking => "blocking",
            Pose::Hit => "hit",
            Pose::Resting => "resting",
            Pose::Shopping => "shopping",
            Pose::Talking => "talking",
            Pose::Victory => "victory",
            Pose::Defeated => "defeated",
        }
    }

    fn index(self) -> usize {
        Pose::ALL.iter().position(|p| *p == self).unwrap_or(0)
    }
}

/// Every pose is this many rows tall.
pub const POSE_ROWS: usize = 18;

/// One pose: the art and, cell for cell, the letters that say what each cell is.
#[derive(Debug)]
pub struct Frame {
    pub art: Vec<&'static str>,
    pub parts: Vec<&'static str>,
}

/// All of a character's poses.
#[derive(Debug)]
pub struct PoseSet {
    frames: Vec<Frame>,
    width: usize,
}

impl PoseSet {
    pub fn frame(&self, pose: Pose) -> &Frame {
        &self.frames[pose.index()]
    }

    /// The width of the widest pose, in cells. Pictures drawn at this width don't move
    /// about when the character changes pose.
    pub fn width(&self) -> usize {
        self.width
    }

    /// The poses of a sprite: the frame of each pose's name (idle when it has none).
    fn of(sprite: &gloam_art::Sprite) -> PoseSet {
        let frames = Pose::ALL
            .into_iter()
            .map(|pose| {
                let frame = sprite.frame(pose.key());
                Frame {
                    art: frame.art.to_vec(),
                    parts: frame
                        .color
                        .map_or_else(|| vec![""; frame.art.len()], <[&str]>::to_vec),
                }
            })
            .collect();
        PoseSet {
            frames,
            width: sprite.width,
        }
    }
}

/// The poses of a character, read from its sprite the first time they're wanted.
pub fn poses(who: Character) -> &'static PoseSet {
    static SETS: [OnceLock<PoseSet>; Character::ALL.len()] =
        [const { OnceLock::new() }; Character::ALL.len()];
    SETS[who as usize].get_or_init(|| PoseSet::of(super::characters::character_sprite(who)))
}
