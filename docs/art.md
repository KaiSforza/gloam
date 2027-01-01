# Art: sprites as TOML

Every picture in the game (enemies, bosses' map icons, ancients, card faces, relic, incense and
status glyphs, the playable characters) is a sprite file in [`crates/art/data`][data]. The files
are not read while the game runs: [`crates/art/build.rs`][build] reads and checks all of them
when the crate is built and writes the Rust source of a `static` for each sprite, so at run time
a sprite is plain data (`&'static str`, slices and numbers): no parsing, no allocation.

The art crate (`gloam-art`) depends on nothing from the game. It does not know what an
`EnemyKind` or a `CardId` is: the front end ([`crates/tui/src/art`][tui-art]) maps an id to the
name of a file.

## Directories

| Directory     | Kind      | What a file is                                                    |
| ------------- | --------- | ----------------------------------------------------------------- |
| `enemies/`    | enemy     | The portrait of an enemy, bosses included. Colour layer.          |
| `bosses/`     | boss      | The one-row, 7-cell icon of a boss on the map. Colour layer.      |
| `ancients/`   | ancient   | `idle`: the big picture; `emblem`: the 5 rows on the map.         |
| `icons/`      | icon      | One Nerd Font glyph: `relic_<id>`, `incense_<id>`, `status_<id>`. |
| `cards/`      | card      | The 5-row face of a card, at most 14 cells wide.                  |
| `characters/` | character | A playable character: 18 rows, a frame for every pose.            |

A file is named after the thing in `snake_case` (`BankTheCoals` is `bank_the_coals.toml`). Files
whose names start with `_` are not things: `_placeholder.toml` (see below) is the only one.

## The format

```toml
name = "ash_wretch"            # the file name without .toml (checked)

[palette]                      # a letter -> the name of a colour role
b = "body"
e = "eye"

[frames.idle]                  # `idle` is required, other frames are optional
art = '''
 ┏━━┓
 ┃◉░┃
'''
color = '''
 bbb
 beb
'''

[frames.hit]                   # no art: it is idle (art and colours)

[frames.strike]
art = '''
...
'''                            # art without a colour layer: the sprite's default colour

[animations.attack]            # optional, named sequences of frames
loop = false
steps = [ { frame = "strike", ms = 120 }, { frame = "idle", ms = 90, dx = -6, dy = 0 } ]
```

* `art` is written in `'''` literal strings, so backslashes, quotes and leading spaces are
  verbatim. TOML drops the newline right after the opening quotes; the one before the closing
  quotes ends the last row. Rows may be of different lengths, and a blank row is an empty line.
  Trailing spaces are kept as written (an editor that trims them is fine, unless a picture
  must keep its width: the ancients' `emblem` rows must all be 10 cells wide).
* A cell is one terminal cell: every glyph must be one cell wide (as `unicode-width` counts
  it). Nerd Font glyphs in the private use area are one cell wide.
* `color` is optional. It has one row for each row of `art`, a palette letter under every cell
  that holds a glyph and a space (or nothing: rows may end short) under every blank cell.
* A frame with no `art` (an empty `[frames.hit]` table) is the `idle` frame: its art and its
  colour layer, as the same data (the generated frame shares `idle`'s rows). `sprite.frame
  ("hit")` still finds it and an animation can name it. A frame with `color` but no `art` is an
  error. A frame with `art` and no `color` has no colour layer.
* The size of a sprite is the box that holds all its frames (`width`, `height`).
* `[animations.<name>]` names a sequence: `loop`, and `steps` of `frame`, `ms` (above 0) and an
  offset `dx`, `dy` in cells (both default to 0). Animation names are free-form. The animator
  plays an enemy's animations (`windup`, `attack`, `hit`, `idle`...) and reads their hit
  markers (`crates/tui/src/anim.rs:446-455`).

## The API

```rust
let sprite = gloam_art::enemy_or_placeholder("ash_wretch");   // &'static Sprite
let idle = sprite.idle();                                      // &'static Frame
let hit = sprite.frame("hit");                                 // idle when there is none
let rows: &[&str] = hit.art;
let letter_rows: Option<&[&str]> = hit.color;
let role = sprite.role('b');                                   // Some("body")
let attack = sprite.animation("attack");                       // Option<&Animation>
```

For each kind (`enemy`, `boss`, `ancient`, `icon`, `card`, `character`) there are
`<kind>(name) -> Option<&Sprite>`, `<kind>_or_placeholder(name) -> &Sprite`,
`<kind>_placeholder()`, and a registry of the real sprites sorted by name (`ENEMIES`, `BOSSES`,
`ANCIENTS`, `ICONS`, `CARDS`, `CHARACTERS`). Placeholders are never in the registries. In
general, `gloam_art::placeholder(Kind)` and `gloam_art::all(Kind)`.

## Colour roles

A role is a name; the front end decides its colour from its theme (and the act's tint).

| Kind      | Roles                                                                        |
| --------- | ---------------------------------------------------------------------------- |
| enemy     | `outline`, `body` (shaded darker lower down), `accent`, `eye` (bold); the    |
|           | colours are the enemy's `EnemyPalette`                                       |
| boss      | `fold` (thin outline), `body`, `glow` (lamps, fire, eyes), `mote` (smoke)    |
| ancient   | idle: `body`, `fold`, `glow`, `eye` and one role for each object (`robe`,    |
|           | and `robe_line` for its thin lines), coloured by `ancient_look`; emblem: as  |
|           | boss, in capital letters (`F`, `B`, `G`, `M`)                                |
| icon      | none (the placeholder's is `glyph`)                                          |
| card      | none yet (the placeholder's are `edge`, `fill`, `mark`)                      |
| character | the character's own parts: Haunter `horns`, `face`, `shadow`, `eye`,         |
|           | `cloak`, `hand`, `tatters`, `sparks`; Keeper `hood`, `face`, `eye`, `cloak`, |
|           | `arm`, `lamp`, `flame`, `hem`; Witch `hat`, `face`, `eye`, `cloak`, `staff`, |
|           | `cap`, `sparks`. The letters are the roles' initials and the screen colours  |
|           | a letter by `player_part_color`.                                             |

An enemy's colour layer is for the picture as drawn. When the animator changes the glyphs
(crumbling, dying, shut eyes) there is no layer for the altered art and `enemy_lines` colours
it by glyph, with the same rule the layer was made from.

## Placeholders

Each directory has a `_placeholder.toml`: a dashed, hatched box with a `?` and the kind in the
middle, sized like a typical sprite of the kind. A thing with no file shows it, so something new
can be built with no artwork at all.

* The front end asks for `<kind>_or_placeholder(name)`: a name with no file gives the
  placeholder, never a failure.
* In the tui an enemy's, an ancient's and a character's name comes from an exhaustive `match`,
  so a new variant does not compile until it is named. Write `"placeholder"` to opt in:
  ```rust
  EnemyKind::BrandNew => "placeholder",
  ```
  Cards, relics, incense and statuses are named after their id (`BankTheCoals` is
  `bank_the_coals`) and show the placeholder until a file of that name exists.

### Starting a new sprite from the placeholder

1. Copy `crates/art/data/<kind>/_placeholder.toml` to `<name>.toml` (`<name>` in `snake_case`).
2. Set `name = "<name>"` and delete the `# PLACEHOLDER` comment.
3. Redraw `[frames.idle]`; keep `color` in step with `art`, or delete it for the default colour.
4. For a character, copy the pose frames too: `normal`, `sway`, `attacking`, `casting`,
   `buffing`, `blocking`, `hit`, `resting`, `shopping`, `talking`, `victory`, `defeated`. A pose
   with an empty table is `idle`; give it `art` (and `color`) once it is drawn.
5. In the tui, map the id to the name if it is an exhaustive `match`
   (`crates/tui/src/art/enemies.rs`, `ancients.rs`, `characters.rs`).
6. `cargo build` checks the file; `cargo test -p gloam-art` checks them all.

### Adding a frame to a sprite

Add `[frames.<name>]`. With no `art` it is `idle`; with `art` (and `color`, if idle has one) it
is drawn. Frames of one sprite may differ in size; none may be empty of glyphs unless it is
`idle`'s copy. To play it, add an `[animations.<name>]` that lists it in `steps`.

## Enemy animations

An enemy sprite may define animations (see `[animations.<name>]` above) that the combat screen
plays in place of its generic effects. Every one is optional: a sprite with only `idle` looks
and moves as before. Names:

| Animation     | Plays                                               | Replaces               |
| ------------- | --------------------------------------------------- | ---------------------- |
| `idle`        | looped while it stands (2-3 frames), each enemy     | the still `idle` frame |
|               | out of step with the others                         |                        |
| `windup`      | before an attack                                    | the step back          |
| `attack`      | the strike; the hit lands up to 120 ms into it      | the lunge              |
| `hit`         | when it loses HP                                    | the recoil             |
| `block`       | a move that gains block                             | the pulse              |
| `buff`        | a move that strengthens it                          | the pulse              |
| `debuff`      | a move that weakens you                             | the pulse              |
| `other`       | any other move                                      | the pulse              |
| `move_<name>` | one move only: `move_` and its name in snake case   | the kind's animation   |
|               | (`Howl` is `move_howl`); wins over all of the above |                        |
| `death`       | when it dies                                        | the crumble            |
| `spawn`       | when it is summoned mid-fight                       | the fade-in            |

A step's `dx` moves the picture sideways by that many columns (negative is left, toward you;
positive is right) and `dy` raises it (only negative values count: the ground does not move).
Only the picture moves; the HP bar, the intent and the click area stay where they are. Steps
are scaled by the Animation setting: *Fast* plays them quicker and *Off* shows only the `idle`
frame. The flash of a hit, the floating move name and the debuff glow on you stay as they were.

Every frame should be the same size as `idle` and carry its own `color` layer: copy idle's rows
and adjust, or draw the art and run `nu scripts/enemy-frame-color.nu <file>`, which gives every
frame that has art and no layer one made from idle's layer and the glyph rule. A frame with
art and no layer is coloured by glyph.

### Hit markers

A step of `attack` or of a `move_<name>` animation may say `hit = true` (it is false when
left out; no other animation may have it). That is the moment a hit lands: when the step
begins, the combat screen shows the next hit of the move (the number, the shake and flash,
the HP going down, the Block used up). Put one marker for each hit the move deals, on the step
where the strike reaches you:

    [animations.move_flurry]
    steps = [
      { frame = "wind",  ms = 120, dx = 2 },
      { frame = "slash", ms = 70,  dx = -5, hit = true },
      { frame = "slash", ms = 70,  dx = -6, hit = true },
      { frame = "slash", ms = 90,  dx = -7, hit = true },
      { frame = "idle",  ms = 100 },
    ]

Fewer markers than hits: the hits after the last marker follow it 130 ms apart. More markers
than hits: the extra ones are ignored. No markers at all: the first hit lands 120 ms into
the animation, as it did before, and the rest 130 ms apart. A double bite wants
two markers on two steps (not two on one step). `ms` scales with the
Animation setting, so markers do too. To find how many hits a move deals, run
`cargo run -q -p gloam --example sprite_preview -- <enemy> --moves`; it lists each move with
the name of its own animation and its hit count.

### Previewing

    cargo run -q -p gloam --example sprite_preview -- rot_hound

prints every frame in the enemy's colours, then each animation's steps with their `ms`, `dx`
and `dy`. `--only <frame>` shows one frame and `--no-color` prints no escape codes (for a file).

## What the build refuses

The build stops and says which file, frame, row and column is wrong:

```text
data/enemies/ash_wretch.toml: [frames.idle] row 3 column 7: '◉' has no colour letter
data/enemies/ash_wretch.toml: [frames.hit] has a color layer but no art: ...
data/enemies/ash_wretch.toml: [animations.attack] step 2 shows frame "windup", which does not
exist
```

* the TOML does not parse, or has a key it does not know
* `name` is not the file name, or is not lowercase ASCII letters, digits and `_`
* there is no `[frames.idle]`, or it has no `art`
* a glyph is not one cell wide
* a `color` layer has another number of rows than its `art`, a row longer than its art row, no
  letter under a glyph, a letter under a blank cell, or a letter that is not in `[palette]`
* a frame has `color` and no `art`
* an animation has no steps, a step of 0 ms, or a step whose frame does not exist
* a kind's directory has no `_placeholder.toml`

`cargo test -p gloam-art` checks the same through the public API, that every registry is
sorted and free of placeholders, that every placeholder is valid, and that an unknown name gives
the placeholder.

[data]:    ../crates/art/data
[build]:   ../crates/art/build.rs
[tui-art]: ../crates/tui/src/art
