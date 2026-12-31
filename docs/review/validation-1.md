# Validation 1: batch 1 of the repo-review backlog

Validator: agent 33. Scope: the committed changes `sxymlvpm` (Pin and Debt), `sqmoytmq` (R3), `nspporzv` (R4 and the SQLite saved-run backup), `pkqsnswn` (R1), `yqzktsks` (R5), `ptoqkvnu` (R7) and `tvtqlyxr` (library enemy animations). Each was read with `jj diff -r <id>` and `jj file show -r <id>`, so the judgement is of the commits, not of the working copy.

## How it was checked

- Every diff was read in full, with the surrounding code at that revision.
- Targeted tests were run on the tip of the shared tree, which by then also held later changes (R2, R6, R8, R14, R15, R16), so a pass says the tip is green, not that each commit is green on its own. I could not check out a single commit without changing the working copy.

| Command                                                                                      | Result      |
| -------------------------------------------------------------------------------------------- | ----------- |
| `cargo test -p gloam-core --lib -- hitting_a_dead_enemy huge_count debt_tests pin_tests codec_tests` | 45 passed   |
| `cargo test -p gloam-middle --lib -- json_storage`                                           | 26 passed   |
| `cargo test -p gloam-middle --test pin`                                                      | 6 passed    |
| `cargo test -p gloam-store`                                                                  | 26 passed   |
| `cargo test -p gloam --test ui -- too_small debt_ pin_`                                      | 11 passed   |
| `cargo test -p gloam --bin gloam` (the startup prompt)                                       | 3 passed    |
| `cargo test -p gloam --test library_tabs`                                                    | 7 passed    |

Not run: the full suite, the goldens, `web-browser`, clippy, fmt.

## Scores

| Area             | Score | Why                                                                                                                                         |
| ---------------- | ----- | ------------------------------------------------------------------------------------------------------------------------------------------- |
| Correctness      | 8/10  | No P0. One P1: a backup that cannot be written is skipped and the data is replaced anyway. The rest are edges.                              |
| Tests            | 7/10  | R1, R3, R4, R5, Pin and Debt tests are real and fail without the fix. R7's test does not test the fix. The library change has no test.      |
| Scope discipline | 6/10  | R3 and R4 each carry a second feature and a cap change in the same commit, written by two agents; descriptions leave part of that out.      |
| Docs             | 7/10  | `web.md` and `scoring.md` match the code where they speak; three gaps and one claim that is ahead of the content.                           |

## Verdict per change

| Change     | What                          | Verdict                 |
| ---------- | ----------------------------- | ----------------------- |
| `pkqsnswn` | R1 dead enemy dies once       | accept                  |
| `yqzktsks` | R5 input while too small      | accept                  |
| `ptoqkvnu` | R7 bounded log decoder        | accept with follow-ups  |
| `sqmoytmq` | R3 unreadable browser data    | accept with follow-ups  |
| `nspporzv` | R4 and the saved-run backup   | accept with follow-ups  |
| `tvtqlyxr` | library enemy animations      | accept with follow-ups  |
| `sxymlvpm` | Pin and Debt                  | accept with follow-ups  |

Nothing needs rework. F1 is the only finding I would fix before a release.

## Findings

Line numbers are of the tree as it stood at the end of the validation.

| ID  | Sev | Change     | Where                                                         | Effort |
| --- | --- | ---------- | ------------------------------------------------------------- | ------ |
| F1  | P1  | `sqmoytmq` | `crates/middle/src/json_storage.rs:223-230`, `tests.rs:323`   | S      |
| F2  | P2  | `sqmoytmq` | `crates/middle/src/json_storage.rs:83-94`, `:247`             | S      |
| F3  | P2  | `sqmoytmq` | `crates/middle/src/json_storage.rs` (the trim loop), `docs/web.md` | S |
| F4  | P2  | `sqmoytmq` | `crates/middle/src/json_storage/tests.rs:608`                 | S      |
| F5  | P2  | `nspporzv` | `crates/store/src/lib.rs:432`, `:465`                         | S      |
| F6  | P2  | `nspporzv` | `crates/store/src/lib.rs:478`, `docs/scoring.md`              | S      |
| F7  | P2  | both       | `crates/store/src/lib.rs:465`, `json_storage.rs:223`          | M      |
| F8  | P2  | `nspporzv` | `crates/store/src/lib.rs:267-277`                             | S      |
| F9  | P2  | `nspporzv` | `crates/tui/src/main.rs:160`                                  | S      |
| F10 | P2  | `ptoqkvnu` | `crates/core/src/run/codec_tests.rs:184`, `log_codec.rs:484`  | S      |
| F11 | P2  | `sxymlvpm` | `crates/middle/src/session.rs:397`, `:314`                    | S      |
| F12 | P2  | `sxymlvpm` | `crates/middle/src/combat_session.rs:156`                     | S      |
| F13 | P2  | `sxymlvpm` | `crates/core/src/combat.rs:1086`                              | S      |
| F14 | P2  | `tvtqlyxr` | `crates/tui/src/view/library.rs:597`, `crates/tui/src/app.rs:1042`, `:1127` | M |
| F15 | P2  | `sxymlvpm` | `docs/playing.md:255`                                         | S      |
| F16 | P2  | `pkqsnswn` | `crates/core/src/combat/tests.rs:5305`                        | S      |

### F1 (P1). A failed backup is ignored and the data is replaced anyway

`back_up` drops the result of `kv.set(backup, text)` and treats a failed read of the backup key as "a backup is there". `record` and `save_run` then write over the unreadable text. So the one case R3 exists for (never lose an undecodable history) still loses it when the copy cannot be made. That is likeliest exactly when it matters: the copy needs as much free room as the history, and the cap was raised to 500 runs in the same commit. The test `a_failed_backup_does_not_stop_the_run_being_kept` pins this behaviour, so it was a choice, but it was made before R2 existed.

Fix: when the backup key is empty and the copy fails (or the backup key cannot be read), return the error from `record` and `save_run` and write nothing. R2 now keeps a failed record, retries it and shows a notice, so the new run is not lost. Turn the test round: the old text must still be under its key.

### F2 (P2). Ids restart at 1 after a history that is not valid JSON

`highest_id` parses the old text as JSON. A truncated write (the commonest damage) does not parse, so it returns 0, and the backup is the same text, so the floor is 0. New runs get ids from 1 and overwrite `gloam.log.1`, `gloam.log.2` and so on, which belong to the runs in the backup. The test only covers a version mismatch, where the JSON parses.

Fix: when the parse fails, fall back to scanning the text for `"id":<digits>` and take the highest. Add a test with a history cut in the middle.

### F3 (P2). Logs of a replaced history are never counted or removed

After an unreadable history is replaced, the old runs' `gloam.log.<id>` keys stay (that is intended, for a restore), but the trim loop only walks runs in the new history. Up to 1.5 MB stays for good and is not in the budget. `docs/web.md` adds up history, copy and logs and says 5 MB is not outgrown; the old logs are missing from that sum (1 + 1 + 1.5 + 1.5 MB is the limit, and some browsers count UTF-16 units).

Fix: say so in `web.md`, and when a write fails for room, remove logs at or below the floor oldest first before giving up.

### F4 (P2). The "fits the browser" test measures an invented size

`a_full_history_and_its_logs_fit_the_browser` multiplies a hand-written 460-byte summary by three. A real summary carries a deck of 30 or more card names, score lines and relics. The "about 1 MB" in `web.md` rests on this guess.

Fix: take the size from `summarize` of a long played run (a golden game's record), and assert on that.

### F5 (P2). The SQLite store re-reads and decodes the saved run on every save

`back_up_unreadable_run` runs in every `save_run`: a `SELECT state`, then the whole saved run is parsed twice (to a `Value`, then to `SavedRun`). That is on every input that changes the run. `JsonStorage` does the same check once per session (`run_checked`); the two stores were written by different agents and differ.

Fix: a `run_checked` flag on `Store`, as in `JsonStorage`.

### F6 (P2). `saved_run_backup` is outside the schema versions and undocumented

The table is created on first need with `CREATE TABLE IF NOT EXISTS`, not by a migration. That is defensible, but a later migration that creates the same table without `IF NOT EXISTS` will fail on some databases only. `docs/scoring.md` does not mention the table or that an unreadable saved run is kept, although the commit says so.

Fix: a line in the `scoring.md` table and a sentence on how to read it back; a comment next to `VERSION` naming the table.

### F7 (P2, design). Only the first unreadable text is ever kept

Both stores keep one backup and never replace it. Every bump of `SAVE_VERSION` with a run in progress fills that slot for good (another version reads as unreadable). After that, real damage is not backed up at all, in either store. The same holds for `gloam.history.bak`, and a restored-then-downgraded browser history is then overwritten with no copy.

Fix: tell "another version" from "damaged" and only back up the second, or keep the newest two by time. This needs the lead's decision.

### F8 (P2). `open_replacing` can fail half-way

The main file is renamed first, then `-journal`, `-wal`, `-shm`. If a side-file rename fails, the function returns an error with the database gone from its path and no new one made; the next start quietly creates an empty database. SQLite itself is safe here (it discards a stale journal or WAL next to an empty file), so this is about the message and the surprise, not corruption.

Fix: on a side-file failure rename the main file back before returning, and test it.

### F9 (P2). The backup's name is printed where it is not seen

After `n`, "The old database is kept as ..." goes to stderr just before the alternate screen opens, and no warning is returned, so it is not shown again on exit the way other store warnings are.

Fix: return it as the warning (it is printed at start and again at exit).

### F10 (P2). R7's test passes without the fix

`Reader::count(1)` already refuses a count larger than the bytes left, before `decode` reserves anything. So `a_huge_count_with_a_short_body_is_refused_quickly` passed before the change. What the change really bounds is `count x size_of::<LogEntry>()` (up to 8 MiB of one-byte entries times the entry size), and that is untested. `.min(rest.len() - r.at)` is redundant after `count(1)`.

Fix: move the capacity into a small function (`up_front(n) -> usize`) and unit-test it; drop the redundant `min`. Not a behaviour bug.

### F11 (P2). A stale "Debt paid" line on later spoils screens

`Session::debt_paid` is cleared only when the next fight starts. A treasure or event that opens `Screen::Rewards` after a fight with Debt shows the old line again, and `start_run` does not clear it either. It is also not restored on resume (documented as "Not saved").

Fix: clear it where the rewards screen closes and in `start_run`; add a test (fight with Debt, then a treasure).

### F12 (P2). "The debt comes due" is logged in Quick Play

`CombatSession::log_events` logs the line whenever the fight is won with Debt, but `settle_debt` pays nothing in Quick Play.

Fix: let `Session` add the line from the returned `DebtPaid`, or pass the mode.

### F13 (P2). Pin asks when there is nothing to choose

The Keeping phase is entered whenever Pin is above 0 and the hand is not empty, also when Still Water keeps the whole hand or every card retains. `!self.is_over()` in that condition can never be false: `check_end` ran a few lines above and nothing after it sets the phase, so if a relic's `on_turn_end` kills the last enemy the prompt is still shown.

The test `still_water_keeps_all_and_pin_still_marks_what_was_chosen` pins the Still Water case, so it was a choice; it is the lead's to confirm.

Fix: skip the phase when no card would leave the hand. Do it before any card or relic gives Pin: after that, it changes how stored logs replay. Leave the order of the turn-end hooks alone.

### F14 (P2). Library animations: no test, no docs, loose drawing bounds

- No test covers `a`, the reset on a new entry, or `anim_step_at`.
- `docs/playing.md` (Library) does not mention `a`.
- The frame's width is limited by the panel, no longer by the 30-column picture box, so a wide frame is drawn under the text column. A frame taller than `idle`, or a positive `dy`, is drawn over the `(a: next)` label.
- The reset compares `(tab, cursor)`. A filter change that puts another enemy under the same cursor keeps the old animation index and start time. `lib_set_tab` resets the start time to 0, not to the clock.
- `inner.x + inner.width - x as u16` underflows if the panel were narrower than 2 columns. The too-small guard makes that unreachable today; use `saturating_sub`.

Fix: clip to the stage rectangle, reset on a change of the selected enemy kind, add a test in `tests/library_tabs.rs` and a doc line.

### F15 (P2). `playing.md` says cards and relics give Debt

Nothing in the game gives Debt or Pin at this commit (only tests do). The Pin paragraph says so ("Nothing gives Pin yet"); the Debt paragraph says "Cards and relics give it with Borrow ... and Owe".

Fix: the same closing sentence as Pin's.

### F16 (P2). R1's test checks the count, not the triggers

The test asserts `kills` and the `EnemyDied` count. The reason for R1 was that `on_enemy_died` ran twice (Tally, relics). The fix covers it, the test does not show it.

Fix: give the player Tally in the test and assert Strength rose once.

## Per change

### `pkqsnswn` R1: accept

Does what the section says: alive is read before the damage, the death branch runs only for the killing hit, the `Damage` event and the player branch are untouched. The other writer of `hp = 0` (`minions_flee`) does not go through `hit_with`. The test fails without the fix (a second hit on 0 HP used to push `EnemyDied` and count a kill). No golden or other file was touched. Deviation: the test calls the crate-private `hit` instead of a public path; fine. See F16.

### `yqzktsks` R5: accept

Does what the section says, and a little better: the quit dialog stays usable while it is drawn over the notice. The flag is set in the one place the view branches on the size. I followed Ctrl-C and the dialog's keys and mouse through `on_key` and `on_mouse`: nothing reaches the game behind the notice. All callers of `handle_event` (terminal, web, harness, wheel) go through the guard. The test fails without the fix (Enter on the menu would start a run). No web check was run.

### `ptoqkvnu` R7: accept with follow-ups

Steps 1, 2 and 4 are done; no byte the encoder writes changed (the `debug_assert` only adds a check, and `e < 31` is the right bound for a 5-bit code with 0 as none). Step 3's test does not test the change (F10).

### `sqmoytmq` R3: accept with follow-ups

Done as asked: `decode_history` returns a `Result`, the old text is copied to `gloam.history.bak` only when that key is empty, `RunSummary` fields have defaults, and there is a pinned fixture plus forward and backward decode tests. Claims checked:

- `KeyValue::get -> Result` ripple: `history()`, `load_run`, `run_log`, `best`, `runs`, `count`, `record` and `save_run` all pass the error on. Three places still treat an error as something else: `back_up` (F1), the log-size lookup in the trim loop (size 0, harmless), and `Session::load` (`.ok().flatten()`, harmless: the later save then fails on the same read and writes nothing).
- A `ClearRun` cannot remove an unreadable run before it is backed up: `saved_on_disk` is false when the load returned nothing, so no clear is queued before the first save.
- Log ids after an unreadable history: right for a version mismatch, wrong for text that is not JSON (F2).
- Old data still loads: yes, the fixture and the "before logs" test cover it.

Scope: the commit also adds a backup of the run in progress (`gloam.run.bak`), raises `MAX_RUNS` from 200 to 500 and lowers a test's budget assertion from 7000 to 3000 bytes per run. The description mentions none of the last two. The fixture is hand-written, not copied from a real stored value as the section asked. Docs: `web.md` matches the code; see F3 and F4 for the room it claims.

### `nspporzv` R4 and the saved-run backup: accept with follow-ups

All five steps are done, and the schema texts are untouched. Claims checked:

- `user_version` is rolled back with the transaction: yes. It is in the database header and goes through the pager; `user_version_is_rolled_back_with_the_transaction` and `a_failed_migration_rolls_back_all_of_it` prove it against the real library.
- `foreign_keys` is set before the transaction, which is the only place it works.
- The version is read again inside an immediate transaction, so a second process that upgraded in between is seen; a newer version found there returns the error and the transaction is dropped unwritten.
- A current database is no longer written to on open.
- A locked or read-only file is `Sql`, not `Broken`, so it is not offered for replacing: the game says it cannot save and carries on. Renaming a file another process holds open works on Linux (that process keeps writing to the backup) and fails cleanly on Windows.
- The prompt: asked only for `Newer` and `Broken`, only when stdin and stderr are terminals, before the TUI starts. Anything but `n`, end of input, a read error or a pipe means continue without saving. Nothing in the tests reads the real stdin.

Follow-ups: F5 to F9. Scope: the saved-run backup is a second feature in this commit (two agents). `Store::open` now returns `StoreError` while every other method still returns `rusqlite::Result`; fine for now.

### `tvtqlyxr` library enemy animations: accept with follow-ups

Works as described and cannot panic at a legal terminal size. It has no test and no documentation, and the drawing bounds are looser than before (F14). While the enemies tab is open the app redraws at animation rate, as it already does for an ancient's picture.

### `sxymlvpm` Pin and Debt: accept with follow-ups

The merge of two agents' work is clean; I found no mixed or duplicated logic.

Pin:

- The split is sound. Everything that must run once (cards that bite, relic turn-end hooks, Fairy Ring, First Light, cost cuts) is before the question; `keep_done` calls `finish_turn`, never `end_turn`, so nothing runs twice. Playing a card, burning or dropping incense and ending the turn are all refused while keeping.
- The copy that foresees the enemy turn skips the question, and the preview returns nothing while keeping; the fallback in `attacks_getting_through` covers that.
- Logs: `EndTurn` is still the byte 7, so old logs decode unchanged, and the decoder is now stricter about the upper bits (the old encoder never set them). `Keep` carries the card, so a replay notices drift. `Combat` is not serialised and `Run` gained no field, so saves are unaffected.
- Tests are thorough (20 in core, 6 in middle, 5 in the TUI), including replay and the foreseeing copy.

Debt:

- Paid once: `finish_fight` takes the fight out of the session before calling `finish_combat`, and a resumed save holds the run after payment.
- Lost, unfinished and Quick Play fights pay nothing; replay calls the same `finish_combat` and is deterministic; the log and stats are untouched.
- There is no way for the player to flee a fight, and `is_debuff` is only used for display, so nothing can cleanse Debt.
- Paying happens after gold earned in the fight joins the reward and before the reward is stored, so later relic hooks cannot be charged twice.

Follow-ups: F11, F12, F13, F15.

## Process notes

- **The tree moved under the validation.** At the start `@` held three agents' edits and two `wip:` commits; by the end those had been rewritten and four more changes (R8, R15, R16 and a `wip:` R17) were on top. Tests can only be run on the tip, so no test result can be tied to one commit, and a failure cannot be blamed on its author. Give each agent its own jj workspace (`jj workspace add`) and its own change, and give the validator a workspace pinned to the commit under review.
- **One commit, two agents, two features.** `nspporzv` (agents 24 and 27) is R4 plus the saved-run backup; `sqmoytmq` is R3 plus the run backup plus a cap change. Neither can be reverted or reviewed alone, and the two stores ended up with different designs for the same check (F5). One backlog item per change; a second idea is a second change.
- **Descriptions leave out behaviour changes.** `MAX_RUNS` 200 to 500, the `KeyValue::get` signature and the lowered test bound are not in `sqmoytmq`'s description. Require each description to list every change a player or a caller can see.
- **Squashing by path hides mixed hunks.** With several agents in one working copy, a squash by file takes whatever is in that file, including another agent's half-done hunk. I saw `crates/harness/tests/golden/witch.txt` modified in `@` with no owner; it later landed (34 lines) in the R14 commit titled "test: core text stays ASCII". A golden change should never ride in on a `test:` commit: make a golden diff need the lead's word and its own line in the description.
- **`wip:` commits were in the line of history** while other work was stacked on them. Keep unfinished work off the shared line.
- **Ask for the red test.** R7 shows a test written after the fix that never could fail. Have each agent state, in the description, how the new test failed before the change (the backlog says "watch it fail" for R1 and R5, and those two tests are good).
- **Decisions hidden in tests.** F1's behaviour is pinned by a test, so it looks intended, but nobody chose it. When an agent settles a question the backlog left open (what to do when the copy fails, how many backups to keep), it should say so in the description so the lead can overrule it.
