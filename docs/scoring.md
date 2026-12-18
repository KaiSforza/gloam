# Scoring and the end of a run

A run is **won** by beating **3 bosses** (the boss of each of the first three acts).
Dying ends it too. Both are scored.

After the third boss falls you get a victory screen with the score. Take your boss
rewards first if you like, then choose:

- **Finish the run:** keep the score and return to the main menu.
- **Keep going:** carry on into endless acts for a higher score. The run then ends when
  you die.

## The score

| Part           | Points                                 | When          |
| -------------- | -------------------------------------- | ------------- |
| Rooms climbed  | 100 each (fights, elites, rests, ...)  | always        |
| Enemies killed | 25 each, of any kind                   | always        |
| Elites killed  | 300 each                               | always        |
| Bosses killed  | 1000 each                              | always        |
| Victory        | 2000                                   | won runs only |
| HP left        | 10 per HP                              | won runs only |
| Speed          | 2000, minus 1 per 3 seconds, down to 0 | won runs only |

The speed bonus is gone after 100 minutes. Time is **wall-clock time spent in the run**
and stops when the run ends. It is never part of the game engine, which stays
deterministic: the engine only counts rooms, kills, elites and bosses, and the screen
adds the time.

## Saved runs

Finished runs go into a SQLite database, `gloam.db`, in the directory the game is run
from (ignored by git). The main menu lists the best five. A win is kept however you
leave the victory screen, but quitting in the middle of a run saves nothing. If the
database can't be opened or written, the game carries on without saving.

Look at it with any SQLite tool, for example `sqlite3 gloam.db`:

| Table         | One row per            | Holds                               |
| ------------- | ---------------------- | ----------------------------------- |
| `runs`        | finished run           | seed, outcome, score, time, totals  |
| `score_lines` | score breakdown line   | label, detail, points               |
| `deck`        | card in the final deck | card id, name, upgraded             |
| `relics`      | relic held at the end  | name                                |
| `history`     | thing that happened    | act, floor, kind, name, n1-n4, note |

Everything but `runs` points back to it with `run_id`, and `ord` or `seq` keeps order.

## History

`history` is the room-by-room log, in order. What the numbers mean depends on `kind`:

| kind            | name      | n1        | n2       | n3    | n4    | note         |
| --------------- | --------- | --------- | -------- | ----- | ----- | ------------ |
| `room`          | room kind |           |          |       |       |              |
| `fight`         | enemies   | HP in     | HP out   | turns | kills | won or lost  |
| `boon`          | boon      |           |          |       |       | the ancient  |
| `gold`          | Gold      | amount    |          |       |       |              |
| `card_taken`    | card      | upgraded  |          |       |       |              |
| `card_skipped`  |           |           |          |       |       |              |
| `relic_taken`   | relic     |           |          |       |       |              |
| `card_bought`   | card      | price     | upgraded |       |       |              |
| `relic_bought`  | relic     | price     |          |       |       |              |
| `card_removed`  | card      | price     |          |       |       | rest or shop |
| `card_upgraded` | card      |           |          |       |       |              |
| `rest`          | Rest      | HP healed |          |       |       |              |

For example, the fights where you lost the most HP:

```sql
SELECT seed, name, n1 - n2 AS hp_lost FROM history
JOIN runs ON runs.id = history.run_id
WHERE kind = 'fight' ORDER BY hp_lost DESC LIMIT 10;
```

## Where it lives

- `crates/core/src/score.rs`: the numbers, the breakdown, `RunRecord`.
- `crates/core/src/history.rs`: the log entries and what each kind means.
- `crates/core/src/run.rs`: `RunStats`, `won`, `endless`, `keep_going`, the logging.
- `crates/tui/src/store.rs`: the database (schema, saving, the best list).
- `crates/tui/src/app.rs`: the run clock, recording, the victory screen.
- `crates/tui/src/main.rs`: opening the database and saving finished runs.
