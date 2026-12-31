# Character poses

Each playable character has a full-length picture in twelve poses. They live in one
sprite file each, `crates/art/data/characters/witch.toml`, `haunter.toml` and `keeper.toml`
(the format is in [art.md][art]). The poses are read by `crates/tui/src/art/pose.rs`; the
`core` crate knows nothing of them.

## The file

A pose is a frame, `[frames.<pose>]`, of 18 rows of `art` and 18 rows of `color` letters. A
letter says which part of the picture a cell is, so the screen can colour it. A space in the
art is a space in the letters, trailing spaces may be left off, and an empty row is an empty
line. A pose with no art of its own (an empty `[frames.sway]` table) is `idle`, which is the
`normal` pose. Every pose is 18 rows tall and at most 32 columns wide (the combat panel is 30
wide and a pose may reach 8 past it). The character stands where `normal` puts it, so keep
the body where it is and move only what the pose changes.

The letters are each character's own (see the comment on `file` in
`crates/tui/src/art/characters.rs` and the `[palette]` of the file). `E` is always an eye:
`◉`, or `×` and `─` when it is shut.

## The poses

| Pose        | When it shows                                                         |
| ----------- | --------------------------------------------------------------------- |
| `normal`    | Standing there. Also the character select, the library and the deck.  |
| `sway`      | Standing there, a moment later. Normal and sway take turns about 1s.  |
| `attacking` | You play an Attack that you swing yourself.                           |
| `casting`   | You play a Skill, or an Attack that Mush makes for you.               |
| `buffing`   | You play a Power.                                                     |
| `blocking`  | You gain Block.                                                       |
| `hit`       | A hit takes away your HP. A hit that Block soaks up does not.         |
| `shopping`  | The shop. Only a bust fits there, so the rows from the third on show. |
| `victory`   | A fight won and played out; the act-complete and victory screens.     |
| `defeated`  | A fight lost and played out; the game-over screen.                    |
| `resting`   | The rest site, beside the menu.                                       |
| `talking`   | Events, beside the menu.                                              |

On the menu screens (rest, events, act complete, victory, game over) the figure stands
left of the menu with its feet on the menu's bottom edge, and the two are centred together
when the terminal is wide enough; if it isn't, the figure is left out.

With animations off the poses stay out of the way in a fight: you are always `normal`,
except after it, when `victory` and `defeated` show.

## Adding to them

Edit the sprite file, then run `cargo test -p gloam art`: it checks every
pose for the right size and for letters that line up with the art cell for cell. The build
itself refuses a colour layer that does not line up with its art.

[art]: art.md
