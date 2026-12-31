# Architecture

Five crates, each knowing only the ones below it:

```
harness      gloam-play, Game, command parser, text for AI players
  |  (features: tui, gui; both off by default)
  +-- tui    key-driven backend: drives App with key presses
  +-- gui    placeholder
middle       Session, Command, Entry, wording
core         rules
```

`tui` is also a front end of its own (the game you play), above `middle` like the
harness. The harness reaches it only through its optional feature `tui`.

| Crate     | Package         | Holds                                                    |
| --------- | --------------- | -------------------------------------------------------- |
| `core`    | `gloam-core`    | The rules and the state of a run. Deterministic.         |
| `middle`  | `gloam-middle`  | The game as a player drives it, and the words it says.   |
| `store`   | `gloam-store`   | The SQLite database: `Storage` over `rusqlite`.          |
| `tui`     | `gloam`         | What you see and touch: drawing, keys, mouse, animation. |
| `harness` | `gloam-harness` | The game as text: `gloam-play`, for scripts and agents.  |

`core` has no I/O and no presentation of its own: no art, icon or glyph. `middle` has
no `ratatui`, `crossterm` or `rusqlite`, ever: a front end that is not a terminal (a
window, a test, a script) uses it as it is. `store` has the SQLite database. `tui` has the terminal and the
animation clock. `harness` depends on `core`, `middle`, `serde` and `serde_json` only, so a
build of it has no terminal library in it.

**The rule: `tui` and a future `gui` hold no game logic.** They read input, draw,
animate, lay out and keep their own settings; what a command means, what is refused and
why, and every word the game says is in `middle` (or `core`). A front end turns a key or a
click into a `Command` and draws the state that comes back. Anything that looks like a
rule found in `tui` moves to `middle` first.

## Session

`Session` (`crates/middle/src/session.rs`) is the game without a screen: the `Run`, the
fight in progress (`CombatSession`), what is being picked, the main menu's settings,
the score list and the run clock. It has no clock of its own and reads no input.

- `Session::apply(Command) -> Vec<GameEvent>` does what the player chose.
- `Session::screen()` says which screen the state is on (`Screen`), and `entries()`
  lists what can be chosen there (`Entry`: title, detail, price, whether it is enabled
  and the `Command` it gives).

`App` in `tui` holds a `Session` as `app.session` and the state of the screen around
it: the cursor, overlays, hover, animation, the hit regions of the last frame. The
harness's default backend holds a bare `Session` and nothing around it.

## Command

One enum, `Command` (`middle/src/command.rs`): everything a player can ask for outside
a fight (take a reward, buy, pick a card, enter a node, start a run, open the library)
and `Command::Combat(CombatCommand)` for a fight (select, play, aim, end the turn, use
incense). A key press or a click becomes a `Command`; so does a line of the text
harness. The settings menu is the one thing `apply` leaves to its caller, because it is
a screen's own state.

## GameEvent

`apply` returns `GameEvent`s (`middle/src/event.rs`): what happened, so a screen can
react. The state has already changed when they come back. The tui animates from them
(`App::on_game_event`: a claimed card flies, the library resets); a script ignores them.
Combat events are core's `Event` wrapped as `GameEvent::Combat`, and stay queued in the
`CombatSession` for the animator.

`GameEvent::CardsUpgraded(Vec<UpgradedCard>)` says which deck cards a command upgraded
outside a fight (a rest, an event, a quick-shop offer, a relic such as Smith's Anvil),
each with the card before and after and the relic that did it, if one did. `core`'s `Run`
notes them as they happen (`Run::upgraded`, not saved); `Session::apply` takes them and
emits one event per command, after the command's own event. No fight command emits it.
The text harness prints nothing for it.

A rule: code that reads UI state (`hits`, `anim`, `clock`) does not belong in a command.
It goes in the event handler.

## Effect and Storage

A session does not write to a disk. It queues what should be written, and the caller
takes it:

- `Session::take_effects() -> Vec<Effect>`: `Record` (a finished run for the score
  list), then `SaveRun` or `ClearRun`, then `LoadHistory`.
- `trait Storage` (`middle/src/storage.rs`) is what a store offers: `record`,
  `save_run`, `load_run`, `clear_run`, `best`, `runs`, `count`.
- `keep_session(session, storage, &mut Kept)` carries them out (`keep_effects` for a bare
  list): a failed finished run is held (at most 20, 60 timed retries) and tried again every
  3 s of the time the front end reports with `Kept::tick`; a failure shows once in the red
  notice line and again after 30 s if it goes on; `Kept::report` says at exit what was not
  kept. `MemoryStorage` is the store for tests and scripts; `gloam_store::Store` (SQLite) is
  the real one.
- `SavedRun`, `RunSummary` and `SAVE_VERSION` (`middle/src/save.rs`) are the save
  format. Old saves must keep loading: change them with care. A save of another
  `SAVE_VERSION` is left behind, and `Session::load` tells the player once
  (`Storage::run_from_other_version`); damage stays silent. RNG keys must never read
  presentation data such as the history (see `docs/scoring.md`, `RULES_REV`).

## Where things live

| Kind of thing                                  | Where                                   |
| ---------------------------------------------- | --------------------------------------- |
| Rules: cards, enemies, relics, run, map, score | `core`                                  |
| Seeds and random streams                       | `core/src/seed`                         |
| `Session`, `Command`, `GameEvent`, `Entry`     | `middle/src/session*`, `command.rs`     |
| Fight input (selection, aiming, the log)       | `middle/src/combat_session.rs`          |
| Wording: errors, tooltips, descriptions        | `middle/src/text*`                      |
| Plain text of the harness                      | `middle/src/play_text.rs`               |
| Library, card and history views (the data)     | `middle/src/{library,cards,history}.rs` |
| Save format, `Storage`, `Effect`               | `middle/src/{save,storage}.rs`          |
| Drawing, layout, widgets, hit regions          | `tui/src/{view,widgets}*`               |
| Keys, mouse, cursor, overlays                  | `tui/src/app.rs`                        |
| Animation                                      | `tui/src/anim*`                         |
| Colours (a `Tone` to a colour)                 | `tui/src/theme.rs`                      |
| Art: cards, enemies, characters, ancients      | `tui/src/art`                           |
| Map, relic, incense, status and menu icons     | `tui/src/{art,icons*}`                  |
| SQLite                                         | `store/src/lib.rs`                      |
| `gloam-play`: parser, `Game`, text, `Backend`  | `harness/src`                           |
| The terminal's backend of the harness (keys)   | `harness/src/backend/tui.rs`            |

Words that a player reads are built in `middle` as lines of `Span`s with a `Tone` (a
role such as `Good` or `Gold`), not a colour. The tui maps each `Tone` to a colour in
`theme.rs`; the harness drops them.

All glyphs and art live in `tui`, none in `core`, `middle` or `harness`. An `Entry` that
leads with an icon names it as an `IconKind` (a relic, an incense, the deck, gold,
resting, upgrading, removing); `Entry::full_title` takes the front end's lookup
(`tui::icons::entry_icon`) and puts the character before the words. The harness text has
the words only: an AI player gets nothing from a private-use glyph. A test
(`middle/tests/no_glyphs.rs`) fails if a private-use character or a symbol other than a
few wording marks (`·`, `—`, `→`) turns up in `middle/src`.

## Tests

Each crate tests its own layer: `core` the rules, `middle` the commands, events and
wording on a bare `Session`, `tui` the screens (`tests/ui.rs`), `harness` the commands
(27 play tests, each on both backends). Four more guard the whole:

- the golden transcripts of seven scripted games (`crates/harness/tests/golden`, rewrite
  them with `nu scripts/golden.nu`), played on both backends;
- the parity test (`crates/harness/tests/parity.rs`, feature `tui`): the same seven
  games, and a list of refused commands, and a won run, on the headless backend and on
  the terminal's `App` in lockstep. The text after every command, what `after_input`
  leaves (scores, saves, flags) and the final `Run` must be equal;
- the playthrough test (the same game by `Command` and by key press ends in the same
  state);
- the effects test (the save and record calls of two games, in order).

Run the harness with the terminal's backend, and so the parity test, with
`cargo test -p gloam-harness --features tui` (the `tests` check of the flake does).

The headless backend is not faster than the key-driven one: a whole game is about 3 ms on
either, since the time is the game and the text built after every command, not the key
mapping. What it gives is a build with no `ratatui`, `crossterm` or SQLite, and no hidden
`App` state.
