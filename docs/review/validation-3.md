# Validation 3: batch 3 (R8, R15, R16, R17 and the follow-ups to validations 1 and 2)

Validator: agent 43. Scope: the ten committed changes below, each read with `jj diff -r <id>`. Nothing was changed but this file. The working copy (R9, `ovmzwuur`) was not read or tested.

| Change     | What                                                                                   |
| ---------- | -------------------------------------------------------------------------------------- |
| `vupvwspl` | R8: `RULES_VERSION` and `RULES_REV` stamps, SQLite version 5, the replayable judgement  |
| `nnxlrskn` | R15: `keep_session`, one effect runner for both front ends                             |
| `lwsnywwv` | R16: `Rewards: Default`, one shop purchase helper                                      |
| `zvnmrwyu` | R17: named RNG stream offsets, non-overlap test                                        |
| `ouwuvmxq` | validation 1 F1 to F4: browser storage backups, log ids, room, a real size test        |
| `mrxqppym` | validation 1 F5, F6, F8, F9, F10, F16: SQLite backup, one-time check, `move_aside`      |
| `kwlntoro` | validation 1 F11, F12, F13, F15: Debt and Pin rough edges                              |
| `qzonqwpu` | validation 1 F14: library animation tests, reset and clipping                          |
| `wslxplmq` | validation 2 F1 to F4: timed retries, lost runs and the last failure reported at exit  |
| `pmvwkwut` | validation 2 F8, F9, F10, F14: `validate` relaxed, reason kept, `validate` in the bot   |

## How it was checked

- Every diff was read in full. Line numbers below are of commit `214e3cb1` (`ymoxrqwo`, the tip of the batch).
- A frozen copy of that commit (`git archive 214e3cb1 | tar -x` into the scratch directory, with its own `CARGO_TARGET_DIR`) was used for reading and for every test, so no result depends on the moving tree. `jj` was run with `--ignore-working-copy`, so the other agent's files were not snapshotted.
- Three experiments were made in the scratch copy only (two probe tests, one reverted hunk); they are named in the findings they support.

| Command (in the frozen copy)                                                                                        | Result                                       |
| ------------------------------------------------------------------------------------------------------------------- | -------------------------------------------- |
| `cargo test --offline -p gloam-core -p gloam-middle -p gloam-store -p gloam -p gloam-harness --features gloam-harness/tui` | all green                                    |
| of which: `gloam-core` lib / `no_glyphs`                                                                            | 918 / 3 passed                               |
| `gloam-middle` lib / `tests/storage.rs` / `tests/pin.rs`                                                            | 152 / 36 / 7 passed                          |
| `gloam-store`                                                                                                       | 29 passed                                    |
| `gloam` lib / `tests/ui.rs` / `tests/effects.rs` / `tests/library_tabs.rs`                                          | 215 / 395 / 2 / 7 passed                     |
| `gloam-harness` `golden` / `golden_tui` / `play` / `play_tui` / `parity`                                            | 7 / 7 / 32 / 32 / 9 passed                   |
| `cargo check --offline -p gloam-web --target wasm32-unknown-unknown`                                                | compiles (the draw closure borrow is sound)  |

Not run: clippy, fmt, the browser tests, `nix flake check`, `crates/gui`.

## Scores

| Area             | Score | Why                                                                                                                                  |
| ---------------- | ----- | ------------------------------------------------------------------------------------------------------------------------------------ |
| Correctness      | 8/10  | No P0 and no P1. The three earlier P1s are closed. The P2s are edges of the new retry and backup code, one of them shown by a probe.  |
| Tests            | 8/10  | Almost every new test fails without its fix. One does not (shown by reverting the fix); R17's test restates the constants by hand.    |
| Scope discipline | 7.5/10 | R8 does more than the backlog asked (sensibly). A doc hunk landed in the wrong commit. Follow-ups do not say what they leave open.   |
| Docs             | 7/10  | `scoring.md`, `web.md`, `architecture.md` and `playing.md` match the code. A new key and a new table are in no doc. No commit bodies. |

## Verdict per change

| Change     | What                    | Verdict                | Follow-ups     |
| ---------- | ----------------------- | ---------------------- | -------------- |
| `vupvwspl` | R8                      | accept with follow-ups | F1 (with R9), F14 |
| `nnxlrskn` | R15                     | accept                 | F13 (optional) |
| `lwsnywwv` | R16                     | accept                 | F11 (optional) |
| `zvnmrwyu` | R17                     | accept                 | F10 (optional) |
| `ouwuvmxq` | browser backups, ids    | accept with follow-ups | F2, F3, F12    |
| `mrxqppym` | SQLite backup and tests | accept                 | none           |
| `kwlntoro` | Debt and Pin            | accept                 | none           |
| `qzonqwpu` | library animations      | accept with follow-ups | F9             |
| `wslxplmq` | timed retries, exit     | accept with follow-ups | F4, F5, F6     |
| `pmvwkwut` | `validate`, the reason  | accept with follow-ups | F7, F8         |

Nothing needs rework. F1 should be settled inside R9, because R9 is the first change that makes it matter.

## The earlier P1 findings

| Finding           | State  | Evidence                                                                                                                                                                                                                                              |
| ----------------- | ------ | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| validation 1, F1  | closed | `JsonStorage::back_up` returns a `Result` (`json_storage.rs:234`); `record` and `save_run` use `?` before any write (`:272`, `:347`), and `run_checked` is set only after it succeeds. The test was turned round (`a_failed_backup_stops_the_write_and_the_old_text_stays`). SQLite got the same rule (`store/src/lib.rs:507-518`). |
| validation 2, F1  | closed | A try is counted only when the timer retries (`storage.rs:223`, `tries + 1`); a batch from an input does not touch pending records. `input_events_do_not_spend_the_tries` runs 50 save batches and sees one `record` call. 60 retries, 3 s apart.        |
| validation 2, F2  | closed | `Kept` counts `lost` on give-up and on overflow (`storage.rs:189`, `:197`) and keeps the last `failure`; `main` prints `Kept::report()` after the screen is restored (`tui/src/main.rs:244`). One false alarm remains: F4.                               |

Still open from validation 1: F7 (only the first unreadable text is kept) is now written down as a choice in both stores. Still open from validation 2 and not mentioned by any commit: F5, F11, F12, F13 (see F6 and F8).

## Findings

| ID  | Sev | Change     | Where                                                                       | Effort |
| --- | --- | ---------- | --------------------------------------------------------------------------- | ------ |
| F1  | P2  | `vupvwspl` | `crates/core/src/run.rs:427-428`, `crates/core/src/lib.rs:7-11`             | S      |
| F2  | P2  | `ouwuvmxq` | `crates/middle/src/json_storage.rs:243-257`, `:285-291`, `:303`, `:334`     | S      |
| F3  | P2  | `ouwuvmxq` | `crates/middle/src/json_storage.rs:284-291`                                 | S      |
| F4  | P2  | `wslxplmq` | `crates/middle/src/storage.rs:263-275`, `:304-309`; `tests/storage.rs:731`  | S      |
| F5  | P2  | `wslxplmq` | `crates/middle/src/storage.rs:220-234`                                      | S      |
| F6  | P2  | `wslxplmq` | `storage.rs:258-261`, `crates/web/src/storage.rs:12`, `:83-87`              | S      |
| F7  | P2  | `pmvwkwut` | `json_storage.rs:346-352`, `crates/store/src/lib.rs:20-23`, `:514-530`, docs | S      |
| F8  | P2  | `pmvwkwut` | `storage.rs:342-347`, `json_storage.rs:363-365`, `crates/core/src/run.rs:66` | S      |
| F9  | P2  | `qzonqwpu` | `crates/tui/tests/ui.rs:9680`, `crates/tui/src/view/library.rs:600-604`     | S      |
| F10 | P2  | `zvnmrwyu` | `crates/core/src/seed/tests.rs:133-224`, `crates/core/src/seed.rs:149`      | S to M |
| F11 | P2  | `lwsnywwv` | `crates/core/src/run.rs:761-786`, `crates/core/src/run/incense_tests.rs:220` | S      |
| F12 | P2  | `ouwuvmxq` | `docs/web.md:27-33`, `crates/middle/src/json_storage/tests.rs:692`          | S      |
| F13 | P2  | `nnxlrskn` | `crates/middle/src/storage.rs:4-6`, `:366`                                  | S      |
| F14 | P2  | `vupvwspl` | `crates/middle/src/save.rs:177-186`, `json_storage.rs:399-409`, `docs/scoring.md:111-114` | S |

### F1 (P2, R8). The stamp is taken when the run ends, not when it starts

- Problem: `Run::record` writes `crate::RULES_REV` of the build that finishes the run. `Run` (and so `SavedRun`) carries no rev. A run saved under rev N and finished under rev N+1 is stamped N+1 and shows as replayable, though the first part of its log was recorded under the old rules. Nothing in the code or in `scoring.md` says that `SAVE_VERSION` must be bumped with `RULES_REV`.
- It is harmless today only because R9's own step 4 bumps `SAVE_VERSION`. The next rules change may not.
- Fix: either a `rules_rev: u32` on `Run` (`#[serde(default)]`, set in `with_mode`, copied into the record), or one sentence beside `RULES_REV` plus a test that pins the pair (`(RULES_REV, SAVE_VERSION)` in one assert, so a bump of one makes the author look at the other). Do it in R9.

### F2 (P2). A failed history write after a replaced history leaks a log and deletes the old logs

- Problem: `record` writes `gloam.log.<id>` first and the history last. When the history was unreadable, the next try skips every id whose log key exists (`:288`), so it skips the key its own failed try wrote and takes the next id. Each failed try leaves one log key behind. Before this change the retry got the same id and wrote over it.
- `write_history` then removes logs below the new id on any error, not only "no room" (`StorageError` cannot tell them apart), and keeps removing until the write works. If it never works, every log of the copied-aside history is gone and the write still failed. Those are the logs `web.md` promises a restored history gets back.
- Shown by a probe in the scratch copy: a store that refuses the history key, five `record` calls on `{trunc"id":3`: the log keys left were `gloam.log.4` and `gloam.log.6` (each try wrote one and the next try's purge removed some).
- Fix: when `write_history` fails, remove the log key this call wrote. Purge only ids below the floor read from the old text, never the id just written. Add the probe as a test.

### F3 (P2). The "never take an id whose log is there" rule holds for one record only

- Problem: the `while` at `:288` runs only in the call that finds the history unreadable. After it, the history reads, ids are `max + 1`, and they walk into old logs wherever the old text named no id (cut inside the first run, or not JSON at all) and the old logs do not start at 1 (the budget trim removes the oldest first, so that is the usual shape).
- Shown by a probe: history `{trunc`, an old `gloam.log.2`; two records get ids 1 and 2, and the old log 2 is overwritten.
- Fix: do the check on every `record` (one `get`), or keep the floor in the history text (`"next_id"` with a serde default).

### F4 (P2). A failed history read is reported as a failed save, for the rest of the session

- Problem: `kept.failure` is set from any error of the batch, including `LoadHistory` (`:263-266`). It is cleared only by a later call that has effects and no error. On the title, library and history screens there are no effects, so it stays. Two results: `keep_session` puts "Storage error: ..." back in the notice line every 30 s though nothing is unsaved and nothing is being retried, and quitting from the menu prints `warning: the last save failed: ...` when no save failed.
- The test `a_failure_that_goes_on_is_shown_again_once_the_notice_is_gone` uses exactly this case (a failing read, then calls with no effects), so it pins the false alarm.
- Fix: keep `failure` only for what is really not kept (a pending record, a pending clear, a failed `SaveRun`); a read error goes to `Done.error` alone. Change the test to a failing `record`.

### F5 (P2). A retry round does not stop at the first failure, and a locked database blocks the screen

- Problem: when the timer is due, every pending record is tried, then the clear (`:222-233`). `rusqlite` opens with a 5 s busy timeout (`rusqlite-0.32.1/src/inner_connection.rs:119`; the store sets none). With a database locked by another process each try waits 5 s: up to 21 x 5 s per round on the UI thread. The loop then reports the blocked time to `Kept::tick`, so the next round is due at once. Before this change that cost was paid per key press; now it is paid with no input at all.
- Fix: end the round at the first failure (the rest keep their order and count). Set a short busy timeout in the store (R42 already plans it).

### F6 (P2). Small edges of the retry code

- A failed `ClearRun` does not reset `since_retry` (only `keep_record` does), so its first retry is on the next frame, not 3 s later. Clear retries are not capped.
- `Saves::leave` in the browser does not call `retry_now`; the terminal's exit does.
- Validation 2 F5 is still open: a failed clear leaves `kept.state`, so an identical save is skipped and the pending clear then deletes it. The pending clear is now retried by the timer, with no input needed. Still no screen does a clear followed by an identical save.
- The player still sees the debug form of a `JsValue` (`localStorage: JsValue(QuotaExceededError...`); only the comment was changed. `run_effects_kept` is still exported and unused.
- `'"'"'` is still in `crates/web/src/storage.rs:53`.

### F7 (P2). The reason is stored where nobody looks, and is in no doc

- Validation 2 F9 asked that the player or a bug report can tell a refused save from a missing one. The reason now goes to `gloam.run.bak.why` and to a new table `saved_run_backup_why`. The game still shows only a missing Continue; nothing is printed or put in the notice line.
- Neither the key nor the table is in `docs/web.md`, `docs/scoring.md` (its table lists `saved_run_backup` only) or the comment beside `VERSION` that lists the tables made outside the migrations.
- SQLite: the reason row is inserted whenever there is none, also when the backup row is already there from an earlier build. It then describes a text that was not kept. The JSON store gets this right with `fresh`. Fix: insert the reason only when the backup insert changed a row.
- The text holds a Rust debug form (`save version Some(6), this reads 7`).
- Fix: show it once through `note_storage_error` (or stderr at start), write plain words, add the key and the table to the two docs.

### F8 (P2). Validation 2 F11, F12 and F13 are still open; a third constant for the number of acts

- `MemoryStorage::load_run` still checks the version only, `gloam-play` loads unchecked, `max_hp` and `gold` have no upper bound, and `JsonStorage::clear_run` removes without a copy. None was in this change's list, and nothing says they were left.
- `MAX_ACT = 3` joins `BOSSES_TO_WIN` and `Ancient::ALL.len()` (which the new R17 test still uses) as a third number for the same fact. Fix: one test that the three agree, or derive them.

### F9 (P2). The clipping test passes without the clipping

- `library_anim_frames_never_draw_over_the_details_column` was run in the scratch copy with the clip hunk of `library.rs` reverted to the old code: all six `library_anim` tests still pass. No shipped frame is wide or tall enough to reach the text column at the test's size. The clip itself is right by reading (`stage.intersection(inner)`, then the picture rectangle cut to it; `x` and `y` are already clamped, so nothing underflows).
- The other five tests and the four `anim_step_at` unit tests are real.
- Fix: move the rectangle maths into a small function and test it with an invented wide frame, a tall frame and a positive `dy`, including the label row. The tests went into `tests/ui.rs` (9,700 lines), not `tests/library_tabs.rs`.

### F10 (P2). R17's test checks the constants against a hand-written copy of the spans

- The values are right: all 13 expressions were compared old against new (`20_000 + act * 100 + rooms`, `90_000 + act`, `1000 + act * 1000 + id`, `50_000`, `20_000 + act * 1000 + id`, `act * 1000 + id`, `10_000 + act * 1000 + id`, `70_000 + fights * 100 + deck`, `100 + act`, `60_000 + history + fights`, `10_000 + fights`, `40_000 + fight`, and the two tests), and the goldens and `seed::tests::golden_values` pass unchanged.
- The test is not vacuous: moving a constant into another span fails it, and it covers every `stream_n` call of `core` (16 spans for the 18 non-test call sites; the other two, `Combat` and `EnemyAi`, have a stream to themselves). But it is not tied to the call sites. A call that uses the wrong constant, a new `stream_n` call, or a collision inside one span (a deck of 100 cards, 100 fights, `history + fights`) is not seen.
- Fix (optional, R9 rewrites two of the keys): small functions in `keys` (`treasure(act, id)`) used by the call sites and the test, or a test that counts `stream_n(` in `core/src` against the list. Use `MAX_ACT`.

### F11 (P2). R16 has no test of the order of the checks

- The helper keeps the order of the old code for all four shelves: not in a shop, bad index, sold, price, then the incense slot (the old code read `room` first and checked it last; `veto` does the same). Error variants are unchanged, `effects.txt` and the goldens did not move, no serde attribute changed, and `Rewards::default()` is all `None`.
- Existing tests check each error alone. Add one where two apply (no gold and no slot gives `NotEnoughGold`; sold and no gold gives `AlreadySold`).

### F12 (P2). The 5 MB sum has no margin left

- `web.md` adds up 4.8 MB and the test asserts below 5,000,000. Neither counts `gloam.run.bak` (a copy of a run in progress, up to 0.2 MB) and `gloam.run.bak.why`. The worst case is the limit itself. Fix: add the term to both, or lower `LOG_BUDGET`.

### F13 (P2). `storage.rs` now depends on the session and on the JSON store

- `keep_session` takes `&mut Session`, and `MemoryStorage::runs` calls `json_storage::summarize`. It works (one crate), but the store trait's file now imports the two modules above it. Move `summarize` to `save.rs` as `RunSummary::of`; `keep_session` could live in `session/persist.rs`. Low priority.
- Checked: `summarize(id, 0, r)` is field for field the literal it replaced, and `App::set_history` only forwarded to `Session::set_history`.

### F14 (P2). The stamp on `RunLog` has no reader yet

- `scoring.md` says a log of another rev "shows as not replayable instead of failing midway" and `lib.rs` says "a replayer decides by `RULES_REV`". Today the only reader of `replayable` is the "yes/no" in `history/log_text.rs:126`; `Run::replay` and `Replayer` do not look at a rev. Fine until R27, which should check it.
- `JsonStorage::run_log` decodes the whole history (up to 0.8 MB) to fetch two fields.
- Checked and right: the two `ALTER TABLE` run inside the existing immediate transaction (`store/src/lib.rs:338-340`) before the version write; old rows read `''` and `0`; old JSON reads through `#[serde(default)]`; `replayable_under_this_build(0)` is true only while `RULES_REV` is 1; the flag is judged when read (`for_this_build` in all three stores), never when written, so nothing is lost if the rev comes back; every `RunRecord`, `RunSummary` and `RunLog` literal in the workspace has the fields (the compiler forces it; `RunRecord` has no serde). The migration test and both "other rules" tests fail without the change.

## Per change

### `vupvwspl` R8: accept with follow-ups

Does more than the backlog asked: besides the crate version (a label) there is a hand-bumped `RULES_REV` and the judgement `replayable_under_this_build`. That is the better answer to owner question 1, since the crate version changes without the rules changing. The pinned history fixture was changed on purpose and the old layout kept as a second fixture: right. Follow-ups: F1, F14.

### `nnxlrskn` R15: accept

All three steps done; both copies deleted; behaviour identical. One new test at the seam. Follow-up: F13.

### `lwsnywwv` R16: accept

The five literals are replaced and the four functions share `take_shop_item`. Behaviour preserved, see F11.

### `zvnmrwyu` R17: accept

Values identical, every call site named, test meaningful but hand-written (F10). Two comments point at "R9": backlog ids in code comments go stale.

### `ouwuvmxq`: accept with follow-ups

Closes validation 1 F1 (P1), F2, F3, F4. The size test now measures a real `summarize` of a 40-card, 12-relic run. F2 and F3 are edges of the new id and room code; F12 is the sum.

### `mrxqppym`: accept

`run_checked`, errors instead of ignored failures, `move_aside` with a rollback and an injected rename, the warning returned so it prints again at exit, `up_front` tested, Tally in R1's test. The three new store tests fail without their fix (the view named `saved_run_backup` is a neat way to make the insert fail); the `up_front` test and the Tally assert are small but real. `VERSION` has a comment naming the unversioned table.

### `kwlntoro`: accept

Pin no longer asks when nothing would be discarded (Still Water, or only retained and Ethereal cards); `finish_turn` confirms that such cards stay or go whatever is picked. Nothing gives Pin yet, so no stored log changes. The Quick Play debt line and the stale "Debt paid" line are fixed and tested. `pays_debt` is a public field that defaults to the value that is wrong for Quick Play; the one constructor call in `session.rs` sets it.

### `qzonqwpu`: accept with follow-ups

Reset on a change of enemy kind, start time from the clock, clip to the picture box, hint in the key line. F9.

### `wslxplmq`: accept with follow-ups

`tick` semantics: time only, 3 s between rounds, a fresh failure restarts the wait, `retry_now` for the way out. No double recording: a record that succeeds is not pushed back, the session's `recorded` flag stops a second `Record` at exit, SQLite's `save` is one transaction. The web draw closure now holds both borrows to the end of the frame; handlers cannot run inside it and the leave hook uses `try_borrow_mut`, and the crate compiles for wasm. F4, F5, F6.

### `pmvwkwut`: accept with follow-ups

`position == visited.last()` is gone (every reader of `visited` uses `contains`, so that is safe); the act bound is `MAX_ACT`; `validate` runs at every step of the 18 bot runs; four new refused cases. `SavedRun::read` is now the one decoder for both stores. F7, F8. The commit also carries the `witch.md` fix of R14.

## Process notes

- **A frozen copy works.** `git archive <commit> | tar -x` into a scratch directory with its own target directory took one command, let the whole suite and the goldens run while R9 rewrote the tree, and allowed mutation checks. Make it the rule for validators; it answers the first process note of both earlier validations.
- **Mutation is cheap and found one more test that cannot fail** (F9), the same class as validation 1 F10. Ask each implementer to say in the description how the new test failed before the change.
- **A doc hunk in the wrong commit.** The library paragraph of `docs/playing.md` is in `kwlntoro` (Debt and Pin); `qzonqwpu` says "documented" and changes no doc. Squashing by path again.
- **Follow-up commits do not say what they close or leave.** `pmvwkwut` leaves validation 2 F11, F12, F13 and `wslxplmq` leaves F5 without a word. A one-line "closes F1, F2; leaves F5" in the body would do. Nine of the ten commits have no body.
- **`wip: R9` is on the shared line again** (`ovmzwuur`, empty when read).
- **R9 checklist**, from what this batch built: bump `RULES_REV` to 2 and `SAVE_VERSION` together (F1), update the two `// R9:` comments and the two spans in the R17 test, and state the reseed in the description.
- Seen while reading, not from this batch: `crates/gui/src/main.rs:152` builds a `RunSummary` without `log`, `rules` and `rules_rev`, so the excluded GUI workspace very likely no longer compiles (not built here).
