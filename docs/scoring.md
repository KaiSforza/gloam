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

## Best runs

Finished runs are appended to `gloam-scores.tsv` in the directory the game is run from
(one tab-separated line each: seed, won or lost, score, seconds, bosses, rooms). The
main menu lists the best five. The file is ignored by git. A win is kept however you
leave the victory screen, but quitting in the middle of a run records nothing.

## Where it lives

- `crates/core/src/score.rs`: the numbers, the breakdown, the file line format.
- `crates/core/src/run.rs`: `RunStats`, `won`, `endless`, `keep_going`.
- `crates/tui/src/app.rs`: the run clock, recording, the victory screen.
- `crates/tui/src/main.rs`: reading and writing the file.
