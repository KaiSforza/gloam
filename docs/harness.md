# The text harness

`gloam-play` plays Gloam with no screen: you give commands, it prints what a player
would see. It drives the real game, the same `Session` the terminal uses, so every rule
and menu behaves exactly as in the game. It is made for scripts and agents, for example
to test balance with many games. It is the crate `crates/harness` (package
`gloam-harness`): the parser and the game file are in `src/game.rs`, the backends in
`src/backend*`, the text it prints in `src/text.rs` and `src/looks.rs`, with the words
shared with a window in `crates/middle/src/play_text.rs` (see
[architecture][architecture]).

```sh
nix run .#gloam-play -- help
```

Or, inside the dev shell, `cargo build -p gloam-harness` puts `target/debug/gloam-play`
in place for repeated calls, and `nix build .#gloam-play` gives `result/bin/gloam-play`.
Neither builds the terminal game.

## Backends

A command is done by a backend; the text is always built from the game's `Session`, so
the two print the same. `--frontend NAME` (anywhere in the arguments) chooses:

| `--frontend` | Does the command by                      | Built                 |
| ------------ | ---------------------------------------- | --------------------- |
| `session`    | `Session::apply`, straight on the game   | always; the default   |
| `tui`        | key presses on the terminal's real `App` | with `--features tui` |
| `gui`        | nothing yet: says it is not built        | with `--features gui` |

The `tui` backend is the oracle: `cargo test -p gloam-harness --features tui` plays the
seven golden games on both and fails on the first command whose text, scores, saves or
`Run` differ. Use `session` for balance work. It is not faster (both take about 3 ms for
a whole game); what it has is a build without `ratatui`, `crossterm` and SQLite.

## A game is a file

A game is its seed, its character and the commands given so far. A run is fully decided
by those (nothing else is random, and nothing depends on time), so a game is saved by
writing the commands down and loaded by playing them again. Every call replays the file,
adds your commands, and prints the game as it is now. Games never touch the real saves.

| Call                               | Does                                             |
| ---------------------------------- | ------------------------------------------------ |
| `gloam-play new FILE [--seed S]`   | Start a game in FILE (`--character` picks who).  |
| `gloam-play new FILE --mode quick` | Start a Quick Play game (the default is normal). |
| `gloam-play show FILE`             | Print the game as it is now.                     |
| `gloam-play do FILE CMD...`        | Do commands, one per argument, then print.       |
| `gloam-play do FILE -`             | The same, with commands from stdin, one a line   |
| `gloam-play result FILE`           | Print the `RESULT` line for the game so far.     |
| `gloam-play help`                  | Print the commands.                              |

Quote each command so it is one argument:

```sh
gloam-play new g1.json --seed K7QM-X2PA --character keeper
gloam-play do g1.json 'choose 1' 'choose leave' 'node 1' 'play 1' 'end'
```

A batch stops, with `! paused: the screen's lines changed`, before a `choose N` that
follows a command that moved the screen's lines (a reward taken, a card bought, a new
screen). The number would be a guess about lines nobody has read, and it once bought the
wrong card. Read the screen and choose again. A word names its line and is never
stopped: `choose gold`, `choose card`, `choose incense`, `choose relic`, `choose leave`,
`buy gray N`. Replaying a saved game is not a batch and is not stopped.

A command that fails stops the rest and says why (the exit code is 1); the ones before
it still count, and a failed command changes nothing. Without `--seed` a random one is
chosen and shown in every header. Use one file per game: two calls on the same file at
once will overwrite each other.

## Commands

Numbers start at 1, as listed on screen.

| Command          | Where          | Does                                                 |
| ---------------- | -------------- | ---------------------------------------------------- |
| `choose N`       | most screens   | Take option N: the ancient, rewards, shops, rests,   |
|                  |                | events, choosing a card to upgrade or remove, the    |
|                  |                | end of an act or a run.                              |
| `choose N`       | Quick Play     | Toggle card N of the pool (up to 3), or take offer   |
|                  | pool, shop     | N of the free shop. See [Quick Play][qp].            |
| `choose done`    | Quick Play     | Confirm the pool (0 to 3 cards) and set out.         |
|                  | pool           |                                                      |
| `choose N`       | fight, when    | Take card N (1 to 3) of the three an incense offers  |
|                  | an incense     | (Talon, Mantle, Sigil). Nothing else works until.    |
|                  | offers 3       |                                                      |
| `buy gray N`     | shop           | Buy gray card N of the shop's gray row (the same as  |
|                  |                | `choose` on its line).                               |
| `pick H`         | fight, Etching | Choose hand card H when Etching Needle asks. Other   |
|                  | Needle         | commands are refused until you do.                   |
| `pick S`         | fight, Second  | Choose incense slot S when Second Breath asks. Other |
|                  | Breath         | commands are refused until you do.                   |
| `pick H`         | fight, Pin     | Mark or unmark hand card H to keep, when Pin asks at |
|                  | asks           | the end of your turn (up to its number of cards).    |
| `end`            | fight, Pin     | Finish keeping: the marked cards stay (maybe none)   |
|                  | asks           | and the turn ends. No unspent-Energy check.          |
| `node N`         | map            | Walk to node N of the ones you can reach.            |
| `play H [T]`     | fight          | Play hand card H, on enemy T when it needs a target  |
|                  |                | (T may be left out when one enemy is alive).         |
| `discard H`      | fight          | Discard card H when asked to (same as play).         |
| `end`            | fight          | End your turn. The enemies then act.                 |
| `continue`       | fight          | Leave a fight that is won (or lost).                 |
| `burn S`         | fight          | Burn the incense in slot S (1 to 3).                 |
| `throw S [T]`    | fight          | Throw slot S at enemy T (T may be left out when one  |
|                  |                | enemy is alive; Seedling needs none).                |
| `drop S`         | any but the    | Discard the incense in slot S, unused.               |
|                  | enemies' turn  |                                                      |
| `deck`, `relics` | any            | Look only: the deck, or the relics with their text.  |
| `incense`        | any            | Look only: the three slots and what they do.         |
| `piles`          | fight          | Look only: draw (sorted, not in order), discard,     |
|                  |                | exhausted.                                           |
| `map`            | any            | Look only: every floor of the map and where you      |
|                  |                | are.                                                 |
| `log [N]`        | fight          | Look only: the last N lines of the fight log.        |

Choosing a card to upgrade shows the card and what it becomes first; choose it again to
confirm, exactly as in the game. Looking commands are not kept in the file.

Some gray cards open a pick screen mid-fight. Borrowed Hand offers 3 cards: take one
with `choose N`, as with an incense offer. Etching Needle asks for a hand card
(`pick H`) and Second Breath for an incense slot (`pick S`; an empty slot is refused,
and so is Seedling Incense). `pick` with nothing to pick says so. With Pin, the end of
your turn asks which cards to keep (the hand then says "marked to keep" next to the cards
you marked): `pick H` marks or unmarks, `end` finishes. A script that does not care just
sends `end` and keeps nothing, which is what the balance bot does. Heirloom Locket's deck
picker ("Make which card Innate?") and the gray choices from relics and events work
with `choose N`.

## What it prints

The first line is the header: the screen, character, seed, act, floor, HP, gold, deck
size and relics (Quick Play has no gold, so it leaves gold out here and in `RESULT`). A
Quick Play game has three acts like a normal one, so the act in the header counts 1 to 3;
only its first Ancient is followed by the card pool. Then the screen itself, ending with
what you can do.

- **Fights** list the enemies (HP, Block, statuses, and the move they will make next
  with its real damage), your hand (cost now, kind, rules text with your statuses
  applied, and whether it needs a target or can't be played), and the pile sizes. After
  each command the log lines it caused are printed. A cost like `[0→2]` is a discount on
  the first card of the turn: it costs 0 now and 2 once any other card has been played.
- **The map** lists the rooms you can go to and what each one leads to.
- **Everything else** lists the options with prices, text, and for cards and relics what
  they are. Titles are the words only: the harness text has no icon glyphs, on any
  backend.

When the run is over a `RESULT` line is printed: one line of JSON with the outcome
(`won`, `lost` or `ongoing`), seed, character, act, HP, gold, deck and relic counts,
rooms, enemies, elites and bosses beaten, the score and the number of commands. It is
the line to collect when running many games. In a fight, `hp` is the fight's HP, and a
fight you have lost already reads `lost`, before you press `continue`. The score leaves
out the speed bonus, since no clock runs here.

## Limits

- It plays one run from the start. There is no way to load the real save.
- Combat is replayed from the start of the file each call, so very long games get slower
  to continue (still fast: a whole run is a few hundred commands).
- If the rules change, old files may stop replaying. The call says which command failed.
- The golden transcripts (`crates/harness/tests/golden`) are this text for seven games;
  rewrite them, after a change that is meant, with `nu scripts/golden.nu`.
- `examples/balance.rs` is a greedy bot on the same `Game`:
  `cargo run --release -p gloam-harness --example balance`.

[architecture]: architecture.md
[qp]: quick-play.md
