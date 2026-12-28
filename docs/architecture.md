# Architecture

Three crates, each knowing only the one before it:

```
core  <-  middle  <-  tui        (later: gui, a harness crate)
```

| Crate    | Package        | Holds                                                    |
| -------- | -------------- | -------------------------------------------------------- |
| `core`   | `gloam-core`   | The rules and the state of a run. Deterministic.         |
| `middle` | `gloam-middle` | The game as a player drives it, and the words it says.   |
| `tui`    | `gloam`        | What you see and touch: drawing, keys, mouse, animation. |

`core` has no I/O and no presentation of its own (see [Pending][pending] for the art
that has not left yet). `middle` has no `ratatui`, `crossterm` or `rusqlite`, ever: a
front end that is not a terminal (a window, a test, a script) uses it as it is. `tui`
has the terminal, the animation clock and the SQLite database.

## Session

`Session` (`crates/middle/src/session.rs`) is the game without a screen: the `Run`, the
fight in progress (`CombatSession`), what is being picked, the main menu's settings,
the score list and the run clock. It has no clock of its own and reads no input.

- `Session::apply(Command) -> Vec<GameEvent>` does what the player chose.
- `Session::screen()` says which screen the state is on (`Screen`), and `entries()`
  lists what can be chosen there (`Entry`: title, detail, price, whether it is enabled
  and the `Command` it gives).

`App` in `tui` holds a `Session` as `app.session` and the state of the screen around
it: the cursor, overlays, hover, animation, the hit regions of the last frame.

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

A rule: code that reads UI state (`hits`, `anim`, `clock`) does not belong in a command.
It goes in the event handler.

## Effect and Storage

A session does not write to a disk. It queues what should be written, and the caller
takes it:

- `Session::take_effects() -> Vec<Effect>`: `Record` (a finished run for the score
  list), then `SaveRun` or `ClearRun`, then `LoadHistory`.
- `trait Storage` (`middle/src/storage.rs`) is what a store offers: `record`,
  `save_run`, `load_run`, `clear_run`, `best`, `runs`, `count`.
- `run_effects(&mut dyn Storage, effects)` carries them out. `MemoryStorage` is the
  store for tests and scripts; `tui::store::Store` (SQLite) is the real one.
- `SavedRun`, `RunSummary` and `SAVE_VERSION` (`middle/src/save.rs`) are the save
  format. Old saves must keep loading: change them with care.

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
| Menu glyphs inside entry titles                | `middle/src/glyph.rs`                   |
| Drawing, layout, widgets, hit regions          | `tui/src/{view,widgets}*`               |
| Keys, mouse, cursor, overlays                  | `tui/src/app.rs`                        |
| Animation                                      | `tui/src/anim*`                         |
| Colours (a `Tone` to a colour)                 | `tui/src/theme.rs`                      |
| Card and enemy art, boss map icons, relic,     | `tui/src/art`                           |
| incense and status icons                       |                                         |
| Other icons and art (see Pending)              | `core` for now; `tui/src/icons*`        |
| SQLite                                         | `tui/src/store.rs`                      |
| `gloam-play`, the text harness                 | `tui/src/{play,play_main}.rs`           |

Words that a player reads are built in `middle` as lines of `Span`s with a `Tone` (a
role such as `Good` or `Gold`), not a colour. The tui maps each `Tone` to a colour in
`theme.rs`; the harness drops them.

## Tests

Each crate tests its own layer: `core` the rules, `middle` the commands, events and
wording on a bare `Session`, `tui` the screens (`tests/ui.rs`). Three more guard the
whole: the golden transcripts of seven scripted games (`crates/tui/tests/golden`, rewrite
them with `nu scripts/golden.nu`), the playthrough test (the same game by `Command`
and by key press ends in the same state), and the effects test (the save and record
calls of two games, in order).

## Pending

Art still lives in `core` for the ancient and character art and the `.poses` files.
(Card art, enemy art, the boss map icons and the relic, incense and status icons
already live in `tui/src/art`; `scripts/move-art.nu` lifts the rest.) They move to `tui`
in the last step of the middle-crate work; until then `core` still has some
presentation in it. An `Entry` whose title leads with a relic's or incense's icon
carries an `IconKind` instead of the glyph, and `tui` draws it (`icons::entry_icon`);
the harness is handed the same function.

[Pending]: #pending
