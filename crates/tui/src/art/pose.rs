//! A character's full-length picture, in every pose it can strike.
//!
//! Each character keeps its poses in one text file next to this one (for example
//! `witch.poses`). Every pose is a header line, 18 rows of art, a line with `--`, and 18
//! rows of letters saying which part of the picture each cell is, so the screen can
//! colour the parts:
//!
//! ```text
//! [normal]
//! ...18 rows of art...
//! --
//! ...18 rows of letters...
//! ```
//!
//! Spaces in the art and in the letters line up (a space is nothing), trailing spaces
//! may be left off, and an empty row is an empty line. `normal` is the picture the
//! character select, the library and the shop show.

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

    /// The name in the `.poses` file.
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

    fn parse(text: &'static str, who: &str) -> PoseSet {
        fn take(
            lines: &mut std::str::Lines<'static>,
            who: &str,
            key: &str,
            what: &str,
        ) -> Vec<&'static str> {
            (0..POSE_ROWS)
                .map(|y| {
                    lines
                        .next()
                        .unwrap_or_else(|| panic!("{who} {key}: {what} ends at row {y}"))
                })
                .collect()
        }
        let mut lines = text.lines();
        let mut found: Vec<(Pose, Frame)> = Vec::new();
        while let Some(line) = lines.next() {
            if line.trim().is_empty() || line.starts_with('#') {
                continue;
            }
            let key = line
                .strip_prefix('[')
                .and_then(|l| l.strip_suffix(']'))
                .unwrap_or_else(|| panic!("{who}: expected a [pose] header, got {line:?}"));
            let pose = Pose::ALL
                .into_iter()
                .find(|p| p.key() == key)
                .unwrap_or_else(|| panic!("{who}: no pose called {key:?}"));
            let art = take(&mut lines, who, key, "the art");
            let sep = lines.next();
            assert_eq!(sep, Some("--"), "{who} {key}: expected -- after the art");
            let parts = take(&mut lines, who, key, "the letters");
            found.push((pose, Frame { art, parts }));
        }
        let frames: Vec<Frame> = Pose::ALL
            .into_iter()
            .map(|p| {
                let at = found
                    .iter()
                    .position(|(q, _)| *q == p)
                    .unwrap_or_else(|| panic!("{who}: no {} pose", p.key()));
                found.swap_remove(at).1
            })
            .collect();
        let width = frames
            .iter()
            .flat_map(|f| f.art.iter())
            .map(|row| row.chars().count())
            .max()
            .unwrap_or(0);
        PoseSet { frames, width }
    }
}

/// The poses of a character, read from its file the first time they're wanted.
pub fn poses(who: Character) -> &'static PoseSet {
    static SETS: [OnceLock<PoseSet>; Character::ALL.len()] =
        [const { OnceLock::new() }; Character::ALL.len()];
    SETS[who as usize]
        .get_or_init(|| PoseSet::parse(super::characters::poses_text(who), who.name()))
}
