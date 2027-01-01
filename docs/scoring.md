# Scoring and the end of a run

A run is **won** by beating **3 bosses** (the boss of each of the first three acts).
Dying ends it too. Both are scored.

**Quick Play** is also won by beating **3 bosses**: it has three acts, each a short
route ending in its boss. It is scored with the same table below, and its Victory line
says "3 bosses beaten". Quick runs are stored with a `mode` of `quick` and shown with a
"Quick" tag in the run history, so they are not mixed up with Normal runs.

After the third boss falls you get a victory screen with the score. That boss drops no
rewards. **Finish the run** to keep the score and return to the main menu. The run
ends there; there is no way to carry on past the third boss (yet).

## The score

| Part           | Points                                 | When          |
| -------------- | -------------------------------------- | ------------- |
| Rooms climbed  | 10 each (fights, elites, rests, ...)   | always        |
| Enemies killed | 3 each, of any kind                    | always        |
| Elites killed  | 30 each                                | always        |
| Bosses killed  | 100 each                               | always        |
| Victory        | 200                                    | won runs only |
| HP left        | 1 per HP                               | won runs only |
| Speed          | 200, minus 1 per 30 seconds, down to 0 | won runs only |

The speed bonus is gone after 100 minutes. Time is **wall-clock time spent in the run**
and stops when the run ends. It is never part of the game engine, which stays
deterministic: the engine only counts rooms, kills, elites and bosses, and the screen
adds the time.

## Bonuses

On top of that, nine bonuses reward how you played. Each counts for any run, won or lost,
and shows as a row of its own only once it has paid something. They are small next to the
table above: a long run earns roughly 100 to 200 points from all of them. In `core`,
`score::bonus_rules()` lists them with a one-line rule each, built from the same
constants the score uses, so a screen can show them without copying a number.

| Bonus           | Rule                                                          | Cap |
| --------------- | ------------------------------------------------------------- | --- |
| Flawless fights | 2 per fight won, 15 per elite, 40 per boss, losing no HP      | -   |
| Swift victories | 2 per fight won by turn 3                                     | -   |
| Close shaves    | 5 per fight won on 20% of max HP or less after taking a hit   | 6   |
| Incense burned  | 4 per incense used, in a fight or out of one                  | 8   |
| Relics found    | 5 per relic picked up (the one you start with does not count) | 10  |
| Cards pruned    | 6 per card removed (shop, event or Quick Play's shop)         | 5   |
| Gold spent      | 1 per 20 gold spent at shops                                  | 40  |
| Heavy turn      | 1 per 4 damage dealt in your biggest turn, past 20            | 30  |
| Combo turn      | 3 per card played in your longest turn, past 4                | 30  |

The caps are in events for Close shaves, Incense burned, Relics found and Cards pruned,
and in points for Gold spent, Heavy turn and Combo turn.

"Losing no HP" means the fight ended with you no lower than it began, so a heal in the
fight can hide a hit. A close shave needs the HP to have dropped and you to still stand.

The engine keeps cheap counters for them in `RunStats` (`clean_fights`, `swift_wins`,
`best_turn_damage`, ...); each bonus is a pure function of those. Saves from before the
bonuses lack the counters and read them as zero, so they load as before.

## Saved runs

Finished runs, and the run in progress, go into one SQLite database, `gloam.db`. Where
it lives, first match wins:

1. `--db PATH`;
2. the `GLOAM_DB` environment variable;
3. `$XDG_DATA_HOME/gloam/gloam.db`;
4. `~/.local/share/gloam/gloam.db`.

`--db` and `GLOAM_DB` may name a file, or a directory to keep `gloam.db` in. Missing
directories are made. The dev shell sets `GLOAM_DB` to the repo's `gloam.db` (ignored by
git), so development games stay apart from real ones.

The main menu lists the best five. A win is kept however you leave the victory screen.
If the database can't be opened, the game says so on starting and again on leaving, and
carries on without saving.

An older database is upgraded in one step (all of it or none). A database from a newer
Gloam, or a file that is not a database, is never changed. At a terminal the game asks
first: `c` plays on without saving (the default, also used when there is no terminal);
`n` renames the file to `gloam.db.bak-<unix seconds>` (an existing backup is never
overwritten) and starts a new database.

Look at it with any SQLite tool, for example `sqlite3 gloam.db`:

| Table                  | One row per            | Holds                                         |
| ---------------------- | ---------------------- | --------------------------------------------- |
| `runs`                 | finished run           | seed, outcome, score, time, totals            |
| `score_lines`          | score breakdown line   | label, detail, points                         |
| `run_log`              | finished run's log     | character, log JSON, its numbers              |
| `deck`                 | card in the final deck | card id, name, upgraded                       |
| `relics`               | relic held at the end  | name                                          |
| `history`              | (old rows only)        | act, floor, kind, name, n1-n4, note           |
| `saved_run_backup`     | (one row at most)      | the first run this version could not read     |
| `saved_run_backup_why` | (one row at most)      | why that run was set aside (`SELECT why ...`) |

Everything but `runs` points back to it with `run_id`, and `ord` or `seq` keeps order.
`saved_run_backup` is made when first needed, not by a migration. If the saved run in progress
is damaged, or from another save version, its text is copied there before the run is replaced
or cleared (`SELECT state FROM saved_run_backup`; it is the JSON of a `SavedRun`). Only the
first such text is kept, and never replaced. `saved_run_backup_why` (made the same way) holds the
reason for the text that was kept, and is written only when the copy is: a copy left by an
earlier build has none. If the copy cannot be made, the save fails and
the old text stays where it was.
`run_log` (database version 4) has at most one row per run: runs from before it have none,
and opening an old file adds the table without touching its rows.

Database version 5 adds `runs.rules` (text, the crate version that recorded the run) and
`runs.rules_rev` (integer, `gloam_core::RULES_REV`). The same two fields are on `RunRecord`,
`RunSummary` and `RunLog`, and in the browser's JSON history (the log's own text carries no
stamps; `run_log` takes them from the history entry). Old rows and old JSON read as `''` and
`0`, which means unknown and counts as rev 1. `RULES_REV` is bumped by hand whenever a
change alters what any seed rolls or what any recorded action does; a log whose rev is not
this build's (`gloam_core::replayable_under_this_build`) shows as not replayable instead of
failing midway.

`RULES_REV` 2 is the reseed of R9: the gray card offer and the random upgrade (Hearth Tongs,
Smith's Anvil, Mason's Chisel) used to be keyed on the history length and the deck size, so
adding a history line changed what a seed rolled. They are now keyed on the fight count and
`Run.rolls`, a counter of such rolls. Logs recorded under rev 1 (and unstamped ones) are kept
but show as not replayable, and a saved run of `SAVE_VERSION` 7 is not continued: the menu
says "An unfinished run from an older version could not be continued." once at startup (a
damaged save stays silent), and the text is still copied to the backup. Seeds are promised
only within one `RULES_REV`; from now on a new history line must not change what a seed rolls.

## The run log

Every run keeps a log of its decisions in `Run.log` (in `core`, so every front end, the
harness and the browser get it): the boon, each map node, shop buys and removals, rest
choices, event options, reward picks and skips, incense used outside a fight, and for each
fight its group, its turns and every action done in it (cards played with their hand
index, card and target, discards, incense burned or thrown, picks, end turns). An entry is
added where the rules accept the decision, never where a screen asks for it, and carries
the card it names, so a replay can tell when it has drifted.

`Run::replay(seed, character, mode, &log)` (or `Replayer`, one entry at a time) plays a
log back through the same entry points and gives the same run, state for state; the first
entry that is not legal stops it with its index. A fight in progress is not saved (a saved
run counts it as not begun), so the log holds finished fights only. `log_complete` says the
log covers the whole run; saves from before the log (and a fight started outside a room)
read as false, and such runs show "Replayable: no".

A whole Normal run is about 150 to 190 entries and 20 to 30 KB of JSON (up to about 1,200
cards played); a Quick run about 10 to 15 KB. The run in progress keeps its log as JSON in
the save. A finished run's log is stored packed (`core/src/run/log_codec.rs`), in two steps:

| Step                                    | A long Normal run | A Quick run   |
| --------------------------------------- | ----------------- | ------------- |
| JSON                                    | 20 to 32 KB       | 9 to 15 KB    |
| Bytes (tags, varints, a table of names) | 3.3 to 5.2 KB     | 1.5 to 2.6 KB |
| Deflated (`miniz_oxide`, pure Rust)     | 1.6 to 2.0 KB     | 0.8 to 1.2 KB |
| Base64 text, for the browser            | 2.1 to 2.7 KB     | 1.1 to 1.7 KB |

The bytes start with a codec version. Card, incense and group ids are written once each, as
names, in a table at the start, and the entries refer to them by number, so adding or
renaming a variant can not change what an old log means (a name the game does not know is
refused). Packing takes about 0.1 to 0.2 ms and happens once, when a run is recorded.
`unpack` never panics on bad bytes: it gives an error. SQLite keeps the packed bytes in
`run_log.log` (a BLOB; rows that hold JSON text from before are still read), the browser
keeps `2:<character>:<base64>` under `gloam.log.<id>` (old JSON entries are still read).
`Storage::run_log(id)` loads one finished run's whole log, and
`gloam_middle::history::log_lines` turns it into text, for a viewer to come.

## Files beside the database

The database runs in WAL mode (`journal_mode = WAL`, `synchronous = NORMAL`), with a busy
timeout of 2 seconds, so a second copy of the game on the same file waits instead of
failing. While it is open, `gloam.db-wal` and `gloam.db-shm` sit next to `gloam.db`; they
are emptied and removed when the last copy closes. Keep or move all three together (the
game does so when it puts an old file aside). A file from a newer Gloam is refused before
the mode is changed.

`synchronous = NORMAL` can lose the last few writes on a power cut (the file is never
corrupted). WAL does not work on a network file system; SQLite then keeps its old mode and
the game goes on without saying so.

## History

The `history` table is no longer written: new runs leave it empty, and the run log holds the
same story. The table stays so that old databases open, and their rows can still be queried.
`history` is the room-by-room log, in order. What the numbers mean depends on `kind`:

| kind            | name      | n1        | n2       | n3    | n4    | note        |
| --------------- | --------- | --------- | -------- | ----- | ----- | ----------- |
| `room`          | room kind |           |          |       |       |             |
| `fight`         | enemies   | HP in     | HP out   | turns | kills | won or lost |
| `boon`          | boon      |           |          |       |       | the ancient |
| `gold`          | Gold      | amount    |          |       |       |             |
| `card_taken`    | card      | upgraded  |          |       |       |             |
| `card_skipped`  |           |           |          |       |       |             |
| `relic_taken`   | relic     |           |          |       |       |             |
| `card_bought`   | card      | price     | upgraded |       |       |             |
| `relic_bought`  | relic     | price     |          |       |       |             |
| `card_removed`  | card      | price     |          |       |       | shop        |
| `card_upgraded` | card      |           |          |       |       |             |
| `rest`          | Rest      | HP healed |          |       |       |             |

For example, the fights where you lost the most HP:

```sql
SELECT seed, name, n1 - n2 AS hp_lost FROM history
JOIN runs ON runs.id = history.run_id
WHERE kind = 'fight' ORDER BY hp_lost DESC LIMIT 10;
```

## Where it lives

- `crates/core/src/score.rs`: the numbers, the breakdown, `RunRecord`.
- `crates/core/src/history.rs`: the log entries and what each kind means.
- `crates/core/src/run.rs`: `RunStats`, `won`, the logging.
- `crates/middle/src/session/persist.rs`: the run clock, recording a finished run, what
  is queued to be saved.
- `crates/middle/src/save.rs`, `storage.rs`: `RunSummary`, `SavedRun`, the `Storage`
  trait and the `Effect`s a session queues.
- `crates/store/src/lib.rs`: the database (schema, saving, the best list).
- `crates/tui/src/view/menu.rs`: the screens, victory among them (`draw`).
- `crates/tui/src/main.rs`: opening the database and carrying out the effects.
