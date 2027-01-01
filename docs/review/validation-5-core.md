# Validation 5 (core): data safety and determinism at the tip

Validator: agent 77. A fresh read of the code as it is at `nxoompyk` ("bump the version to
0.5.0"), not of the commit messages. Nothing was changed but this file.

## How it was checked

- By reading only: `read`, `rg` and read-only `jj log` / `jj diff`. **No cargo, no nix, no test
  was run** (agent 76 runs the gate). Every claim below is "by reading"; where a claim needs a
  run to be sure, it says "not verified".
- Read in full: `middle/src/{storage,json_storage,save}.rs`, `middle/src/session.rs` and
  `session/{persist,dialogs,menu,choose,incense,quick}.rs`, `store/src/lib.rs`,
  `web/src/storage.rs`, `tui/src/main.rs`, `core/src/{lib,seed,run}.rs`,
  `core/src/run/{record,log_codec}.rs`. Read in part: `core/src/combat.rs` (preview, `apply`,
  `hit_with`), `middle/src/combat_session.rs` (`Watched`), `core/src/map.rs`,
  `core/src/event_room/mod.rs`, `core/src/quick_shop.rs`, `tui/src/app.rs` (input and tick),
  `web/src/main.rs` (hooks and the frame loop), `harness/src/game.rs`.
- Paths below leave out the leading `crates/`.

## Verdict

**Ship it.** No P0 and no P1 was found. Nothing found loses a run in progress or a finished run
while storage works, and nothing found makes a seed roll differently between a first play, a
resume and a replay in real play.

Three P2s are worth doing first; F1 and F2 are a few lines each:

- F1: a game that could not open its storage says so only outside the game.
- F2: the browser does not retry a finished run that is waiting when the page is hidden.
- F3: `Replayer::finish` misses a fight started by an event, so the rule validation 4 wrote
  down for it is false for one event.

The P3s are edges: a store that is down for a while, an edited save, two copies at once.

## Findings

| ID  | Sev | Effort | Where (first place)                 | What                                 |
| --- | --- | ------ | ----------------------------------- | ------------------------------------ |
| F1  | P2  | S      | `tui/src/main.rs:214-225`           | No storage: the game does not say so |
| F2  | P2  | S      | `web/src/storage.rs:83-87`          | Hidden page: waiting run not retried |
| F3  | P2  | S      | `core/src/run/record.rs:231-236`    | Replay misses an event's fight       |
| F4  | P3  | S      | `middle/src/storage.rs:322-326`     | A failed save is dropped at the menu |
| F5  | P3  | S      | `core/src/run.rs:922-926`           | A refused offer still counts a roll  |
| F6  | P3  | M      | `core/src/run.rs:371-404`           | `validate` does not bound numbers    |
| F7  | P3  | S      | `middle/src/json_storage.rs:289`    | An edited history id overflows       |
| F8  | P3  | M      | `store/src/lib.rs:497-508`          | An unreadable row blocks every save  |
| F9  | P3  | S      | `middle/src/session/persist.rs:149` | A failed read hides a good save      |
| F10 | P3  | M      | `middle/src/storage.rs:282-287`     | Two copies share one saved run       |
| F11 | P3  | S      | `tui/src/main.rs:152`               | A half-migrated database is stuck    |
| F12 | P3  | S      | `core/src/run/log_codec.rs:490`     | A crafted log can ask for much room  |

### F1 (P2). A game that cannot save says so only outside the game

- Scenario: the database cannot be opened for a reason that is not "newer" or "broken": the
  directory is read-only, the disk is full, the file is locked by another copy for more than the
  2 s timeout, or `HOME` is unset. `main` prints `warning: can't open ...: Nothing will be saved.`
  to stderr (`main.rs:221-223`) and the next statement enters the alternate screen
  (`main.rs:225`). The player sees the menu, plays a whole run, and reads the warning only after
  quitting. No notice is set and the session does not know there is no store.
- The browser is the same: with `localStorage` blocked, `web/src/storage.rs:58` warns on the
  console only.
- Verified by reading: `rg` for the warning text finds no use outside `main.rs` and
  `web/src/storage.rs`.
- Fix: when the store is `None`, call `session.note_storage_error(..)` (or set `notice`) with
  one sentence from `middle` before the first frame, in both front ends. Test: an `App` started
  with no store shows the line on the title screen.

### F2 (P2). The browser does not retry what is waiting when the page is hidden

- `Saves::leave` (`web/src/storage.rs:83-87`) does `on_exit`, `kept.forget()`, `flush`. The
  terminal's way out also calls `kept.retry_now()` (`tui/src/main.rs:252`); the browser's does
  not. So a finished run in `Kept.pending` is retried on leaving only if 3 s have passed
  (`middle/src/storage.rs:150-152`).
- Scenario: `localStorage` is full. The player dies. `Record` fails and is held in memory;
  `ClearRun` then succeeds (`storage.rs:261-292`), which frees the room the record needs. The
  player switches tabs within 3 s. `leave` runs and does not retry. A hidden tab gets no frames,
  so `saves.tick` and `saves.flush` (`web/src/main.rs:236-237`) stop: no retry ever comes. The
  phone kills the tab: the run is in no history and has no save.
- Fix: `self.kept.retry_now()` before the `flush` in `leave`. Test in `middle`: a store that
  refuses once, a record pending, `retry_now` plus `keep_session` with no time passed keeps it.

### F3 (P2). `Replayer::finish` misses a fight that an event started

- `finish` starts the open fight only when the last log entry is a `Node`
  (`record.rs:231-236`). Validation 4 accepted this because "a fight starts only by entering a
  node". That is not so: the event option `Gain::Fight` sets `room` to a fight room
  (`event_room/mod.rs:483-492`), and Lamp in the Reeds has one
  (`event_room/lamp_in_the_reeds.rs:24`). The log entry for it is `Event(o)`.
- Scenario: a run saved while that elite fight is open. Its log ends on `Event(o)`. `Run::replay`
  returns a run with one fight fewer than the session holds after Continue, which is the rule
  the doc comment of `finish` promises. A golden game that stops in that fight would fail R27's
  comparison for no fault of the rules.
- No player is affected today: nothing outside tests calls `Run::replay` or `Storage::run_log`
  (checked with `rg`). It matters the day a log is verified or shown.
- Fix: drop the `matches!`; call `start_room_combat()` always. It returns `WrongRoom` before it
  writes anything when the run is not in a fight room (`run.rs:1183-1204`). Add a `core` test
  that ends a log on the Lamp's fight option.

### F4 (P3). A save that failed is given up at the main menu

- `keep_session` retries a failed save by calling `queue_save` (`storage.rs:322-326`).
  `queue_save` does nothing when the mode is not `Run` (`session/persist.rs:58-62`), and the
  next line then clears `save_failed`.
- Scenario: the store is down for several commands, the player goes to the menu (that write
  fails too), the store comes back, the player quits from the menu. Nothing is written again:
  the progress made while the store was down is lost though the store works. The exit report
  does say "the last save failed".
- Fix: when the mode is `Menu` and `resume` is `Some`, queue `SaveOp::Write(resume)`.

### F5 (P3). A refused Quick Play offer still counts a roll

- `take_offer_raw` calls `upgrade_random_cards`, which takes `next_roll_key()` (`rolls += 1`,
  `run.rs:698-702`), and only then returns `Unavailable` when no card could be upgraded
  (`run.rs:922-926`). The action is refused, so it is not logged, but `rolls` moved. Every later
  gray offer and random upgrade of the live run is keyed one higher than in a replay of its log.
- Reach: the offer is stocked only when a card can be upgraded (`quick_shop.rs:145-149`), so it
  needs the last such card to be upgraded by another offer first. Very unlikely; it breaks the
  rule "on an error nothing changes" that R43 and validation 4 F9 tidied elsewhere.
- Fix: return `Unavailable` when `!has_upgradable_card()` before rolling. No draw moves for
  valid input.

### F6 (P3). `validate` bounds the indexes, not the numbers

An edited save that passes `Run::validate` (`run.rs:371-404`) can still misbehave. A release
build has no overflow checks (`Cargo.toml` sets none), so most of these wrap silently there and
panic only in a debug build:

- `max_hp`, `gold`, prices: `max_hp * percent + 99` (`run.rs:347`), `max_hp * 35`
  (`run.rs:684`), `price as u32` of a negative price (`run.rs:809`). Validation 2 F12, still open.
- `fights` and `rolls`: `fights * 100` and `rolls += 1` (`run.rs:699-700`).
- `Node::floor` and `Node::col` are not checked; the map view turns them into `u16` screen
  positions (`tui/src/view/map.rs:133-138`). Whether a wrapped position panics in `ratatui` was
  not verified.
- `Seed` derives `Deserialize` on the bare `u64` (`seed.rs:20-21`). Bits above 40 are kept and
  feed every stream (`seed.rs:65`), but `Display` shows only the low 40. Such a run plays a
  seed that the seed shown, and stored in its record, does not reproduce.
- `hp: 0` with `dead: false` passes.
- The log of such a save: `s.turns += t` in `summarize` (`record.rs:558`) overflows on two huge
  turn counts when the run is recorded.

Held: the title screen reads only numbers and the seed from the saved run
(`middle/src/session/entries.rs:348-367`, `tui/src/view/title.rs:137-142`), so a bad save cannot
break the menu. The player can always start a new run, which replaces it. Fix: bound the numbers
in `validate` generously, and mask the seed on read.

### F7 (P3). An edited browser history id overflows, or hangs the page

- `record` takes `max(id) + 1` (`json_storage.rs:289`): with an id of `i64::MAX` in the history
  text this overflows (a panic in debug, a wrap in release). `write_history` loops
  `for id in 1..below` with one `get` each (`:254-262`): with a huge first id and a write that
  fails for room, the loop does not end in any useful time.
- Hand-edited `localStorage` only. Fix: `saturating_add`, and cap the loop (the ids it can free
  are at most `MAX_RUNS` behind, or stop after some thousands).

### F8 (P3). A saved-run row that cannot be read blocks every save, with no way out

- `back_up_unreadable_run` returns the error when the row cannot be read
  (`store/src/lib.rs:497-508`): a damaged page under the `state` text, or a value of the wrong
  type. That is the rule "nothing is written over text that could not be kept", and it is right
  once. But the same error comes back at every save of every later session. `load_run` fails
  too, and `Session::load` drops that error (`session/persist.rs:149`), so the player sees no
  Continue, no reason, and then "Storage error" on every step. The database opened fine, so the
  `[n] start a new database` question of `main.rs:152` is never asked.
- Fix: show the load error once; after a failed copy, offer to set the database aside (as for
  `Broken`), or document the manual step in `docs/scoring.md`.

### F9 (P3). A read that fails at start hides a good save, which is then replaced unasked

- `load` turns an error from `load_run` into "no saved run" (`persist.rs:149-150`). The menu
  then offers "Start run" without the question "it replaces the saved run". At the first save
  the stores look at the row, find it readable, copy nothing aside
  (`store/src/lib.rs:509-513`, `json_storage.rs:351-364`) and replace it.
- It needs a read error that goes away (a lock, an I/O hiccup). With WAL a reader is not
  blocked by a writer, so it is rare. Fix: on `Err`, set a notice and copy aside whatever is
  there before the first write of a session that did not load it.

### F10 (P3). Two copies of the game share one saved run and do not know

- One row, one key, last writer wins, and `Kept.state` makes each copy believe its last write
  is still there. Worst case read from the code: copy A ends its run and sends `ClearRun`
  (`storage.rs:282-287`), which deletes the save copy B wrote for another run. B writes again at
  its next change or on leaving (`kept.forget()`), so the window is one step.
- The reverse gives two records of one run. Finished runs are never lost: SQLite inserts are
  transactions, and the browser reads the history again in every `record`.
- Fix (if wanted): a `saved_at` or a counter checked before `clear_run`, or one sentence in
  `docs/scoring.md` and `docs/web.md`.

### F11 (P3). A database half-migrated by a build from before R4 has no way out

- Such a file has the `mode` column and a lower `user_version`. `MODE_SCHEMA` then fails with
  "duplicate column" inside the transaction (`store/src/lib.rs:342-344`), the error is
  `StoreError::Sql`, and `open_failed` asks nothing for that kind (`main.rs:152`). Every start
  plays without saving (and see F1).
- Fix: ask the same `[c]/[n]` question for a migration that fails.

### F12 (P3). A crafted log can still ask for a lot of memory

- The inflate limit is 8 MiB (`log_codec.rs:34`) and a count is checked against the bytes left
  (`:348-354`), at one byte an entry. Eight million one-byte entries (`E_NEXT_ACT`) deflate to a
  few KB and decode to a `Vec<LogEntry>` of a few hundred MB (the size of `LogEntry` was not
  measured). `MAX_UP_FRONT` only bounds the first reservation.
- Nothing decodes a stored log in production today. Fix when something does: cap the entry
  count (a real run has a couple of thousand).

## Still open from earlier validations (seen again at the tip)

"V2 F11" is finding F11 of validation 2, and so on.

| From   | What                                            | Where                                |
| ------ | ----------------------------------------------- | ------------------------------------ |
| C1     | No production code replays a stored log         | `rg` finds only tests                |
| V2 F11 | `MemoryStorage::load_run` skips `validate`      | `middle/src/storage.rs:380-385`      |
| V2 F13 | The browser's `clear_run` makes no copy aside   | `middle/src/json_storage.rs:379-381` |
| V3 F14 | `Replayer` does not look at `rules_rev`         | `core/src/run/record.rs:212-218`     |
| V4 F15 | A failed larger write can let go of old logs    | `middle/src/json_storage.rs:254-262` |

## Scenarios checked that held

### The change counter (R36)

Question: does any production path change what `snapshot()` returns without `touch()`?
None found.

- Every writer of `run`, `checkpoint`, `combat` or `mode` in `middle` is `apply`, `begin`,
  `back_to_menu`, `finish_fight`, `record_run`, `forget_saved_run` or `load`. Each bumps
  (`session.rs:360,383,470,506`, `persist.rs:28,78,148`).
- `view_only` has no wildcard arm (`session.rs:521-613`); `IncenseRow`, `BurnIncense` and
  `DropIncense` are not view-only.
- `Session::leave_rewards` writes `run` and does not bump, but its only callers are inside
  `apply_rewards` (`session/rewards.rs:69,77`). `incense_row` goes through `apply`.
- The front ends: `rg` finds no write to `session.run`, no `session.run.<method>` but
  `available_nodes`, and no caller of `drop_pending_save` or `take_pending_save`.
- `sync()` called directly (`tui/src/app.rs:842`) can start a fight, which changes `run`, but
  the snapshot is then the checkpoint taken just before (`session.rs:426-428`, `:325-331`).
- Every input path ends in `after_input` (`app.rs:694,1430`); the three early returns before it
  (`:1386,1390,1408`) change no session state. Both browser handlers and the wheel call `flush`.
- The time played alone is not a change, by design; both ways out call `kept.forget()` first
  (`main.rs:250`, `web/src/storage.rs:85`), so it is written then.

### The preview cache (R37)

- The cache and `rev` are private; `apply` and `cut_cost` bump (`combat.rs:701,875`).
  `Watched` has a private field and bumps on every mutable borrow (`combat_session.rs:68-82`),
  so a write from outside `core` cannot skip it.
- No rules code reads a preview: `preview()` is reached only from `intent`, `intent_shown`,
  `enemy_turn_preview` and `attacks_getting_through`, and none of those is called from rules
  code (`rg`; the enemy turn uses `intent_for`, `combat.rs:1319`). A stale preview could be
  shown, never played, so a replay cannot depend on it.
- The simulated enemy turn runs on a clone and never asks for a preview, so the clone's copy of
  the cache is not read. The lock is never held across the computation. `Combat` is not saved.

### RNG keys (R9, R17) and stamps

- All 18 `stream_n` calls were read. Each key is made of the seed, `act`, a node id, `fights`,
  `rolls` or `stats.rooms`. None reads `history` or `deck.len()`: `history` is only pushed to
  and copied into the record (`run.rs:437,454`).
- The spans in `seed.rs:149-198` do not overlap for an act up to 3, a node id below 1000 and
  fewer than 100 fights. More than 100 rolls under one fight number would repeat a key, not
  break determinism.
- `rolls`, `fights` and `last_enc` agree between a first play, a resume (the checkpoint is
  cloned before `start_room_combat`) and a replay, but for F5.
- `core` and `middle` hold no clock, no environment, no float and no bare RNG but
  `Seed::random` for the menu's seed. The two `HashMap`s are an index and a list sorted before
  use.
- **No rules change came after `RULES_REV = 2` without a bump.** The diff of `core/src` from
  `ovmzwuur` (R9) to the tip, tests left out, was read: comments, wording, `saturating_add` in
  `Statuses::add`, the `Misfire` event, `Map::get`, the preview cache and `Replayer::finish`.
- The version bump to 0.5.0 moves only the `rules` label. No golden and no fixture must equal
  the build's version (`rg 'v0\.\d\.\d'` finds none; the fixtures keep `"0.4.0"` as data).
  A 0.4.0 save of version 8 still loads.

### Saves, formats and a damaged or hostile save

- A save of another `SAVE_VERSION` is told apart before it is understood
  (`save.rs:50-56`), reads as none, gives the one-line notice, and is copied aside before the
  first write (`json_storage.rs:351-364`, `store/src/lib.rs:497-545`). If the copy fails, the
  write does not happen.
- Damaged JSON, or JSON that is not a run, is an error from `serde`, never a panic; deep nesting
  stops at `serde_json`'s depth limit.
- `position`, `visited` and every `next` are inside the map after `validate`, and those are the
  indexes `Map::node` is given (`run.rs:501`, `middle/src/session/dialogs.rs:198`,
  `play_text.rs`, `tui/src/view/map.rs`).
- Every index taken from the player or a log goes through `get`: shop shelves, rewards, boons,
  the pool, offers, incense slots, the deck, event options (`run.rs:309-322,794-796,894,972,
  1070,1394`, `event_room/mod.rs:368-394`). In a fight the hand index and the target are checked
  before anything changes (`combat.rs:899,917`).
- The log decoder: every read is bounded (`byte`, `count`, the name table slice at
  `log_codec.rs:481-482`), a varint stops at 64 bits, an unknown tag or name is an error, and
  bytes left over are an error. A renamed id makes a log unreadable, not wrong.
- `EventId::roll` cannot reach its `unreachable!`: every weight is above 0 (10, or 2 for the
  Auction and the Smith), so the total is.
- A dead enemy does not die twice (`combat.rs:1826,1843`).

### Storage under failure

- Power cut, SQLite: a finished run is one transaction (`store/src/lib.rs:367-436`); the saved
  run is one `INSERT OR REPLACE`. The record goes before the clear (`persist.rs:114-123`), so
  the states a cut can leave are: neither, or the record with the save still there. Never a
  clear without the record. WAL with `synchronous = NORMAL` can drop the last commits, in order.
- Power cut, browser: the log key is written before the history that names it
  (`json_storage.rs:297-311`); a cut between leaves one stray key that `record` steps over
  (`:293-295`).
- Full disk or quota: a failed save sets the notice, is retried every 3 s
  (`storage.rs:274-278,322`), and again on the way out. A failed record waits in memory, is
  retried in order up to 60 times, and is counted and reported if given up
  (`storage.rs:188-218,133-148`). A round stops at the first failure.
- A pending clear cannot delete a newer save: a successful save cancels it (`storage.rs:272`),
  and a retried clear runs before the new effects (`storage.rs:249-257`).
- A database from a newer build is refused before any write, and before WAL is turned on
  (`store/src/lib.rs:320-327`). Migrations run in one immediate transaction that reads the
  version again inside it.
- A file that is not a database, or the answer `n`: the old file and its side files are moved
  aside together or not at all (`store/src/lib.rs:236-262`).
- An I/O error from the terminal ends the loop and still runs the way out
  (`main.rs:243-264`): the win is recorded, the time written, the failures reported. A panic
  skips the way out; at most the last step and the time since it are lost, because every
  change is saved after its input.
- Two copies migrating or recording at once: the busy timeout and the transactions cover it.
  See F10 for the saved run.

## Not checked

- Nothing was run, so nothing here says the gate passes.
- What SQLite does with `PRAGMA journal_mode = WAL` on a read-only file or directory. Before R42
  such a database could still be read; whether it now fails to open was not verified.
- The real size of a full browser history against the 5 MB quota (validation 3 F12). If there
  is no room to copy an old-version save aside, every save of the new run fails until a run
  ends; that depends on the margin.
- `tui` drawing beyond the input and tick paths, the GUI crate, the art data, balance.
