# Validation 2: batch 2 (R2, R6, R14)

Validator: agent 35. Scope: the three committed changes below, read at their own revisions with
`jj diff -r <id>`. Nothing was changed but this file.

| Change     | Backlog | Title                                                               |
| ---------- | ------- | ------------------------------------------------------------------- |
| `xktxuxmp` | R2      | fix: failed saves are kept, retried and shown                       |
| `pozwrsnq` | R6      | fix: a damaged or edited save reads as no save instead of panicking |
| `svnpryum` | R14     | test: core text stays ASCII                                         |

The tree moved while this was written (R8 finished, R15 `nnxlrskn` landed on top and moved the
front-end wiring of R2 into `crates/middle/src/storage.rs`, R17 is in flight). Line numbers are
those of the working copy at the time of writing; function names are given so they can be found
again.

## Scores

| Area             | Score | Why                                                                          |
| ---------------- | ----- | ---------------------------------------------------------------------------- |
| Correctness      | 7.5   | No P0. R2's retry budget is spent by input events, and the exit path has gaps |
| Tests            | 7.5   | Good unit tests; R6's "every step" sweep only ever sees act 1                |
| Scope discipline | 8     | R2 and R6 both do more than asked; the extras are defensible                 |
| Docs             | 6     | Two docs and three comments are now wrong or silent; commits have no body    |

## Verdicts

| Change     | Backlog | Verdict                | Must follow                    |
| ---------- | ------- | ---------------------- | ------------------------------ |
| `xktxuxmp` | R2      | accept with follow-ups | F1 and F2 before a release     |
| `pozwrsnq` | R6      | accept with follow-ups | F8, F9, F10 (all small)        |
| `svnpryum` | R14     | accept                 | F14 (docs), F15 (optional)     |

## What was run

All on the moving tree, all green: `gloam-middle --test storage` (29), `gloam-middle --lib
json_storage` (26), `gloam-store` (26), `gloam-core --test no_glyphs` (3), `gloam-core --lib
does_not_hold_together` (1), `gloam-harness --test golden` (7), `gloam-harness --features tui
--test golden_tui` (7), `gloam --test effects` (2), `gloam --lib` (211), `gloam --test ui fit` (5).

Checked without code: the golden diff of R14 (old `witch.txt` with `½` -> `half` and `×` -> `x`
is byte for byte the new one: 17 lines, 1692 lines before and after); the saved run in the repo's
`gloam.db` (version 7, act 1, hp 69/70, position 21 = last visited, 58 nodes) satisfies every rule
of `Run::validate`.

## Findings

| ID  | Sev | Change | Where                                                                  | Effort |
| --- | --- | ------ | ---------------------------------------------------------------------- | ------ |
| F1  | P1  | R2     | `crates/middle/src/storage.rs:62,118-144` (`MAX_TRIES`, `keep_record`) | S      |
| F2  | P1  | R2     | `crates/tui/src/main.rs:230-241` (exit warning)                        | S      |
| F3  | P2  | R2     | `crates/middle/src/storage.rs:150` (empty effects return early)        | S      |
| F4  | P2  | R2     | `crates/middle/src/storage.rs:203-209` (`kept.reported`)               | S      |
| F5  | P2  | R2     | `crates/middle/src/storage.rs` `keep_effects`, `SaveRun` arm           | S      |
| F6  | P2  | R2     | `crates/middle/tests/storage.rs` (no test at the front-end seam)       | S      |
| F7  | P2  | R2     | `crates/web/src/storage.rs:11`, `docs/architecture.md:88`              | S      |
| F8  | P2  | R6     | `crates/core/src/run.rs:368,374` (`validate`)                          | S      |
| F9  | P2  | R6     | `crates/middle/src/json_storage.rs:112-115`, `crates/store/src/lib.rs:76-79` | S  |
| F10 | P2  | R6     | `crates/harness/tests/golden/cases.rs:31-38`, `crates/core/src/run/tests.rs` | S  |
| F11 | P2  | R6     | `crates/middle/src/storage.rs` `MemoryStorage::load_run`, `crates/harness/src/main.rs:41` | S |
| F12 | P2  | R6     | `crates/core/src/run.rs:326,371`                                       | S      |
| F13 | P2  | R6     | `crates/middle/src/json_storage.rs:321` (`clear_run`)                  | S      |
| F14 | P2  | R14    | `docs/witch.md:73,76,110,126`                                          | S      |
| F15 | P2  | R14    | `crates/core/tests/no_glyphs.rs:7-13` (`WORDING`)                      | S      |
| F16 | P2  | all    | process: goldens are read at run time from a shared working copy       | M      |

### F1 (P1, R2): ten tries last about ten input events, not ten saves

- Problem: a pending record is retried on every `keep_effects` call that has effects, and each
  failed retry costs one of `MAX_TRIES = 10`. Every handled input reaches
  `Session::after_input` (`crates/tui/src/app.rs:1325`, `crates/middle/src/session/dialogs.rs:65`),
  which calls `queue_save`, which in a run always queues a `SaveRun` or (on the game over and
  victory screens) a `ClearRun` (`crates/middle/src/session/persist.rs:57-72`). Mouse moves are
  inputs too (`handle_event` -> `on_mouse` -> `after_input`). So after a failed `record`, nine more
  key presses or a short sweep of the mouse over the game-over screen give the run up for good.
  A store that is busy or full for one second loses the run just as before the fix; only the
  message is new.
- The opposite also holds: outside a run `queue_save` returns early, effects are empty, and
  nothing is retried at all (see F3). The budget is spent fastest exactly where it is least useful.
- Fix: drop the give-up counter (the `MAX_PENDING` cap already bounds memory), or count a try
  only when the batch holds a `Record`, `ClearRun` or `LoadHistory`, or space retries by time
  (the caller passes elapsed ms). Add a test that 50 `SaveRun`-only batches against a failing
  store keep the record pending.

### F2 (P1, R2): the exit warning undercounts, and the last error is thrown at a closed screen

- `main` prints `N finished run(s) could not be saved` from `kept.pending()` only. A run given up
  by F1, or dropped by the `MAX_PENDING` overflow, is no longer pending, so the game exits with
  status 0 and no word about it; the only trace was a notice that the next key press cleared.
- The final `save_runs` on exit puts `done.error` into `session.notice` after `ratatui::restore()`:
  nobody sees it. A failed last write of the run in progress (the one case where the player loses
  play time) is therefore still silent.
- Fix: keep a `lost: usize` and the last error text in `Kept`; on exit print both to stderr
  (`warning: the run in progress could not be saved: ...`, `N finished run(s) were lost`).

### F3 (P2, R2): no retry while idle, and none on exit from the menu

`keep_effects` returns before the retry loop when `effects` is empty (so the web's per-frame
`flush` stays cheap: good). But on the title, library and history screens there are no effects,
so a pending record waits until History is opened or a run is started, and quitting from the
menu prints the warning without one last try. Fix: a `Kept::retry(storage)` that the exit and
`leave` paths call unconditionally.

### F4 (P2, R2): a failure that persists is said once per session

`kept.reported` suppresses an error equal to the last one until a clean call. With a disk that
stays full, the notice shows until the next key press (`on_key` clears it) and never again, while
every save keeps failing. Fix: show it again every N failing calls, or show the pending count
somewhere that stays (the header already has room for a short tag).

### F5 (P2, R2): a pending clear can delete a save that was skipped as unchanged

After a failed `ClearRun`, `kept.state` still holds the old text. If the next `SaveRun` is that
same state, the write is skipped (`state == kept.state`), `clear_pending` stays set, and the next
call deletes the save. No screen does a clear followed by an identical save today, so this is
theoretical. Fix: set `kept.state = None` when a clear fails (the stored state is then unknown).

### F6 (P2, R2): tests stop at `keep_effects`

The twelve tests are sound and the `Flaky` double is honest (it fails before touching the inner
store, counts calls, covers each method). Two of them would pass with any implementation:
`a_clean_call_has_no_error` and `a_storage_error_is_a_one_line_notice` (it tests the new helper
against itself; the 90-character cut is not tested). Missing: a test that a failing store ends in
a notice through the function the front ends call (after R15 that is in `middle`, so it is easy),
a test for the exit count, and one for F1.

### F7 (P2, R2): docs and comments

- `crates/web/src/storage.rs:11` says "the message is only for the console"; it is now shown to
  the player, as the debug form of a `JsValue` (`localStorage: JsValue(QuotaExceededError: ...`).
  Map it to plain words ("the browser's storage is full or blocked").
- `docs/architecture.md:88` still describes only `run_effects`; nothing says that failures are
  kept, retried, capped and shown.
- `run_effects_kept` is now used by nothing (only `run_effects`, in tests): remove or mark it.
- The caps (20 and 10), the retry of a failed `ClearRun`, the de-duplication and the exit warning
  are all outside the seven steps of R2. They are reasonable, but no commit body or doc records
  why.

### F8 (P2, R6): two rules are stricter than "cannot index out of range"

- `position == visited.last()` (`run.rs:368`). It holds by construction today: only
  `begin_act` and `enter_node_raw` write the two fields, together. But it is not needed for
  safety, and a refused save is a run that silently loses its Continue. Any later feature that
  moves the player without a visit (or the reverse) turns into lost saves. Fix: require only that
  both are in range, or that `position` is in `visited`.
- `act <= Ancient::ALL.len()` (`run.rs:374`). `Ancient::for_act` wraps, so a larger act cannot
  panic; the true bound is `bosses_to_win()`. Both are 3 today. `docs` now holds drafts for more
  Ancients: adding one loosens this check without anyone deciding to.
- Checked and fine (by reading every writer, not only by the test): act start and the Ancient row
  (`None` and an empty list are equal), a run just started, shop/rest/event nodes, the Quick Play
  map (`next: [i + 1]` stays inside), the node after the boss, `left_room`, a dead run (hp 0),
  a won run (never saved: the victory screen queues `ClearRun`), every hp and max-hp writer
  (all clamp; `lose_max_hp` callers keep it at 1 or more), and the quick shop (flags and counter
  move together in `take_offer_raw`). `NextAct` is not offered on the victory screen, so act 4
  is not reachable from a front end.

### F9 (P2, R6): the reason is thrown away

`checked()` returns a sentence saying what is wrong; both decoders end in `.ok()`. A refused save
is copied aside (good) and then the game simply shows no Continue. Neither the player nor a bug
report can tell a refused save from a missing one. Fix: let `load_run` hand the reason back
(or log it to stderr and the browser console), and show it once with R2's notice.

### F10 (P2, R6): the false-positive guard sees less than its comment says

The backlog asked for the seven golden games to pass `validate` at every step; that is done, on
both backends. But the goldens are short: every header in all seven transcripts says act 1, one
(`quick_keeper`) reaches the act-complete screen, none enters act 2 or 3 and none is won. Act
transitions and late-run states are covered by reading only. `core` already plays 18 whole runs
(`bot_with` in `run/replay_tests.rs`, three characters, both modes): call `validate` there after
every step. Untested branches of `validate`: position not the last visited, `max_hp < 1`, and
more `taken` flags than the counter. None of the three new tests would pass without the fix.

### F11 (P2, R6): two loaders still skip the check

The backlog named `crates/middle/src/storage.rs:133` (`MemoryStorage::load_run`); it still filters
on the version only, so the store used by tests and scripts differs from the two real ones.
`gloam-play` (`crates/harness/src/main.rs:41`) loads a `GameFile` unchecked; it was not in the
backlog, but it is the same panic by the same road.

### F12 (P2, R6): one arithmetic panic is left

`max_hp` has no upper bound, and `heal_up_to_percent` computes `max_hp * percent + 99`
(`run.rs:326`), which runs at every act start. An edited `max_hp` above about 21 million passes
`validate` and overflows (a panic in debug builds, a wrap in release). Fix: bound `max_hp` (and
`gold`) to something generous in `validate`.

### F13 (P2, R6): the browser copies aside on save but not on clear

`JsonStorage::save_run` copies an unreadable save to `gloam.run.bak` once per session, and only
if that key is empty; `JsonStorage::clear_run` just removes the key, where SQLite's `clear_run`
copies first. R6 widens "unreadable" to "refused by `validate`", so the gap matters a little
more. It cannot be reached today (a session never clears before its first save: a refused save
leaves `saved_on_disk` false), and the stale-clear retry of R2 does not change that. Fix: copy
aside in `clear_run` too. Also note that only the first bad save is ever kept.

### F14 (P2, R14): `docs/witch.md` still shows the old wording

Lines 110 and 126 give the card texts with `½` and `2×`; line 73 states the rule that "`½` means
half"; line 76 quotes the Grow text with `’`. The card table should match the game.

### F15 (P2, R14): the allowed list is wider than `core` needs

The test is a faithful copy of `crates/middle/tests/no_glyphs.rs` (three names differ), as the
backlog asked, and it fails on each of the five characters that were fixed. But in `core/src`,
`·` and `—` appear nowhere and `→` appears once, in a doc comment (`seed.rs:88`). The comment on
`WORDING` describes strings of the harness, not of `core`. An empty list (and `->` in that
comment) would be a stronger guard and a truer comment. There are no non-Rust files under
`core/src`, so scanning `.rs` only is enough.

### F16 (P2, process): the "flaky golden" is the shared tree, not the test

No golden test depends on time, order, temporary files, environment or shared state:

- the transcripts come from a seed and a command list; nothing reads a clock;
- the only `HashMap` on the path (`summarize`, `run/record.rs:541`) is sorted with a full
  tie-break before use;
- `effects.txt` is compiled in with `include_str!`; its hashes use `DefaultHasher::new()`, which
  is stable for one toolchain but not promised across Rust releases (a toolchain bump may need
  `GLOAM_RECORD=1`; worth a comment);
- temporary directories in `store` and `harness` tests are keyed by a tag and the process id,
  and each tag is used once.

What is fragile: `golden/*.txt` and `*.cmds` are read from the source tree when the test runs
(`cases.rs:71-74`), while the text they are compared with is compiled from `core`. R14 edited
both `core` card text and `witch.txt` by hand in the same working copy and at the same time as
R2's test runs. A build made between those two edits fails once and passes on the next run.
Both golden suites passed here on every run. Verdict: not a flake in CI; a real hazard of many
agents in one working copy.

## Answers by change

### R2 (`xktxuxmp`)

1. Backlog: all seven steps are done. `Kept` has the list, `Record` failures are pushed, the list
   is retried first and in order, `Done` carries the error, a failed `LoadHistory` gives no rows,
   both front ends show a one-line notice in the existing notice line, tests use a failing store.
   Deviation: extra behaviour (F7, last bullet).
2. Correctness: the order of effects is unchanged (`take_effects` is untouched; retries go
   before, in arrival order, then the pending clear, then the batch), so the warning at
   `persist.rs:63-64` is respected and `effects.txt` did not move. A retried record lands before
   a `LoadHistory` of the same batch. No double recording was found: SQLite's `save` is one
   transaction, and the JSON store writes the history key last and returns `Err` only when that
   write failed (the log key it wrote first is overwritten by the retry, which gets the same id).
   There is no idempotency key, so a future store that half-succeeds would duplicate. Growth is
   bounded (20 records, 10 tries). The web flush per frame costs nothing when there are no
   effects, and no borrow changed in `crates/web`. Open: F1 to F5.
3. Tests: F6.
4. Scope: F7. 5. Docs: F7.

### R6 (`pozwrsnq`)

1. Backlog: `Run::validate` and `SavedRun::checked` exist, both real stores go through one
   helper, no serialised field changed, no golden changed. "Pending shop and reward indices" was
   reduced to the quick shop's counter; that is right, since `Shop` and `Rewards` hold items, not
   indices. Deviations: F11 (one named caller skipped), F8 (two rules beyond the list).
2. Correctness: no false positive found for any state a front end can save (list in F8).
   Remaining: F8, F12, F13.
3. Tests: F10. 4. Scope: small and contained. 5. Docs: nothing mentions the check; F9.

### R14 (`svnpryum`)

1. Backlog: done exactly. Five characters replaced in three files as specified.
2. Correctness: the golden diff is exactly the substitution (verified mechanically). The longer
   Sporeglass text still fits: the fit tests in `tui` pass.
3. Tests: the guard fails without the fix. 4. Scope: exact. 5. Docs: F14. The task note said
   "one golden line change"; it is 17 lines in one file (two strings).

## Process notes

- Validate against a frozen revision (a `jj workspace` per validator). R15 had already rewritten
  R2's call sites before this validation finished, and an in-flight edit of `run.rs` moved lines
  under it.
- Hand-editing a golden is fine when the substitution is checked by a tool; say so in the commit.
  The three commits have a subject and no body: the design choices of R2 are recorded nowhere.
- Not from this batch, seen while reading: a shell-quoting accident `'"'"'` sits in two comments,
  `crates/web/src/storage.rs:53` (`kurkmnyv`) and `crates/core/src/combat/mush.rs:261`
  (`vmwntlqx`).
- `rusqlite` opens with a busy timeout (5 s by default; not verified here). With R2 each pending
  record is tried again on an input, so a locked database could stall input for several seconds
  per record. Worth one manual test with a second process holding a write lock.
