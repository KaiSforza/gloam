//! Sprites: the game's pictures as static data.
//!
//! Every picture lives in a TOML file under `data/<kind>/` (see `docs/art.md`). Nothing is
//! parsed while the game runs: `build.rs` reads and checks the files and writes a `static`
//! for each sprite and a registry for each kind, which are included below. A sprite is
//! therefore plain data (`&'static str`, slices and numbers) that costs no parsing and no
//! allocation to look up.
//!
//! This crate knows nothing of the game's ids: the front end maps an enemy, a card or an
//! ancient to the name of its file. A name with no file, or a thing not yet drawn, shows the
//! kind's placeholder through the `*_or_placeholder` functions.

/// A picture: named frames of art, the colours of their cells, and named animations.
#[derive(Debug, PartialEq, Eq)]
pub struct Sprite {
    /// The file name without `.toml`.
    pub name: &'static str,
    /// Terminal cells across: the widest row of any frame.
    pub width: usize,
    /// Rows: the most rows of any frame.
    pub height: usize,
    /// A letter of a `color` layer and the name of the colour role it stands for.
    pub palette: &'static [(char, &'static str)],
    /// Sorted by name; there is always an `idle`.
    pub frames: &'static [Frame],
    /// Sorted by name.
    pub animations: &'static [Animation],
}

/// One picture of a sprite.
#[derive(Debug, PartialEq, Eq)]
pub struct Frame {
    pub name: &'static str,
    /// The rows, as written (they may end short of the sprite's width).
    pub art: &'static [&'static str],
    /// A palette letter under every cell of `art` that holds a glyph (rows may end short).
    pub color: Option<&'static [&'static str]>,
}

/// A named sequence of frames, played by the front end.
#[derive(Debug, PartialEq, Eq)]
pub struct Animation {
    pub name: &'static str,
    pub looped: bool,
    pub steps: &'static [Step],
}

/// One step of an animation: show `frame` for `ms` milliseconds, moved by (`dx`, `dy`)
/// terminal cells. A `hit` step is one where a hit lands, as the step begins.
#[derive(Debug, PartialEq, Eq)]
pub struct Step {
    pub frame: &'static str,
    pub ms: u32,
    pub dx: i32,
    pub dy: i32,
    pub hit: bool,
}

/// The name of the frame every sprite has and the one asked for when a frame is missing.
pub const IDLE: &str = "idle";

impl Sprite {
    /// The frame called `name`, if the sprite has it.
    pub fn try_frame(&self, name: &str) -> Option<&'static Frame> {
        self.frames.iter().find(|f| f.name == name)
    }

    /// The frame called `name`, or the `idle` one when there is none.
    pub fn frame(&self, name: &str) -> &'static Frame {
        self.try_frame(name).unwrap_or_else(|| self.idle())
    }

    /// The `idle` frame.
    pub fn idle(&self) -> &'static Frame {
        self.try_frame(IDLE).expect("a sprite has an idle frame")
    }

    /// The animation called `name`, if the sprite has it.
    pub fn animation(&self, name: &str) -> Option<&'static Animation> {
        self.animations.iter().find(|a| a.name == name)
    }

    /// The colour role a palette letter stands for.
    pub fn role(&self, letter: char) -> Option<&'static str> {
        self.palette
            .iter()
            .find(|(c, _)| *c == letter)
            .map(|(_, role)| *role)
    }
}

impl Frame {
    /// The colour role of the cell at `row`, `col` (counted in cells), if it has one.
    pub fn role_at(&self, sprite: &Sprite, row: usize, col: usize) -> Option<&'static str> {
        let letter = self.color?.get(row)?.chars().nth(col)?;
        sprite.role(letter)
    }
}

/// The kinds of sprite, one directory of `data/` each.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Enemy,
    Boss,
    Ancient,
    Icon,
    Card,
    Character,
}

impl Kind {
    pub const ALL: [Kind; 6] = [
        Kind::Enemy,
        Kind::Boss,
        Kind::Ancient,
        Kind::Icon,
        Kind::Card,
        Kind::Character,
    ];
}

/// The placeholder of a kind: what shows for a thing that has no sprite yet.
pub fn placeholder(kind: Kind) -> &'static Sprite {
    match kind {
        Kind::Enemy => enemy_placeholder(),
        Kind::Boss => boss_placeholder(),
        Kind::Ancient => ancient_placeholder(),
        Kind::Icon => icon_placeholder(),
        Kind::Card => card_placeholder(),
        Kind::Character => character_placeholder(),
    }
}

/// The real sprites of a kind (never the placeholder), sorted by name.
pub fn all(kind: Kind) -> &'static [&'static Sprite] {
    match kind {
        Kind::Enemy => ENEMIES,
        Kind::Boss => BOSSES,
        Kind::Ancient => ANCIENTS,
        Kind::Icon => ICONS,
        Kind::Card => CARDS,
        Kind::Character => CHARACTERS,
    }
}

include!(concat!(env!("OUT_DIR"), "/sprites.rs"));
