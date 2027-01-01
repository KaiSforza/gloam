# Validation 4: batch 4 (R13, R20 to R43 and the follow-ups to validation 3)

Validator: agent 72. Scope: the 27 committed changes below, each read with `jj diff -r <id>`. Nothing was changed but this file.

| Change     | What                                                           |
| ---------- | -------------------------------------------------------------- |
| `rkpouwmw` | R13: player sentences moved from `tui` to `middle`, guard test |
| `vylpnkwz` | R20: view state in `session.ui`                                |
| `xxsnnlso` | validation 3 follow-ups (F1, F2, F3, F4, F5, F7, F9)           |
| `rqvzzvxx` | R21: `cargo t` alias, `required-features`                      |
| `rtktwlsm` | R32: wrong and stale doc claims                                |
| `xulunlrq` | R33: `AGENTS.md`, docs index                                   |
| `uokzmxym` | R24: every variant is in its `ALL`                             |
| `pltksrxo` | R26: CLI arguments and web keys tested                         |
| `nnwuxwzv` | R28: `build.rs` no longer asks the repository                  |
| `pknuvwwq` | R35: service worker, CSP, panic hook                           |
| `rsxwzpzz` | R29: fmt check, dev shell, flake leftovers                     |
| `tzxqnvyq` | R34: RNG crates pinned, `cargo deny`                           |
| `vnvvmups` | R22: frozen save, history and id-name fixtures                 |
| `nntlynmt` | R25: one data-driven enemy animation test                      |
| `vmmtsrzs` | R27: every golden game's log replays                           |
| `vwntytvo` | R30: `web` profile, smaller wasm                               |
| `npzsnlop` | R23: `effects.txt` is readable                                 |
| `tuwuywmt` | replay restarts the fight a log stops inside                   |
| `yunyrrkv` | R31: spent scripts deleted, `scripts/README.md`                |
| `rlonuoqq` | R38: the browser build idles                                   |
| `vowxwxzy` | R42: WAL, busy timeout, `history` table no longer written      |
| `qqkwzvrp` | R43: panic and overflow edges in `core`                        |
| `ytvvnxtv` | R40: rarity letters, bold and italic numbers, `NO_COLOR`       |
| `otyqzwlz` | R41: wording, stale comments, icon escapes                     |
| `xqmzxtvq` | R36: save only when the run changed                            |
| `rvmsrkkk` | R37: combat previews computed once per state                   |
| `ylttmnor` | R39: keyboard inspection in a fight                            |

## How it was checked

- Every diff was read, the large mechanical ones (R13, R20, R31) by script plus samples. Line numbers below are of commit `ee6649de` (`ylttmnor`, the tip of the batch).
- A frozen copy of that commit was made with `jj workspace add /tmp/claude-1000/opencode/validate-4 -r ylttmnor` and every command was run there. It was forgotten and deleted at the end. No file was edited in it, so nothing below comes from a mutation or a probe test: where a claim is "by reading", it says so.

| Command (in the frozen copy)                                                                                               | Result                                                                                                                                                         |
| -------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `nix develop -c cargo t --no-fail-fast`, three times                                                                       | each run: 50 test binaries, 2,185 passed, 0 failed, 8 ignored                                                                                                  |
| `nix develop -c cargo fmt --all -- --check`                                                                                | clean                                                                                                                                                          |
| `nix develop -c cargo clippy --workspace --all-targets -- -D warnings`                                                     | clean                                                                                                                                                          |
| `nix flake check`                                                                                                          | all 9 checks pass: `fmt`, `deny` ("bans ok, sources ok"), `clippy`, `tests` (release), `gloam`, `gloam-play`, `gloam-web`, `web-browser` (all 6 browser tests) |
| `cargo test --release -p gloam-core` for the R43 tests                                                                     | pass, including the three that return early in a debug build                                                                                                   |
| the `gloam-core` test binary with filter `event_room`, 300 times                                                           | 300 runs of 30 tests, 0 failures                                                                                                                               |
| `cargo test -p gloam --features gloam-harness/tui --test effects` (the command in `effects.rs:10`, without `GLOAM_RECORD`) | **fails**: "the package 'gloam' does not contain this feature" (F6)                                                                                            |

### The `event_room` failures an earlier agent saw

Not reproduced: 3 full runs and 300 runs of the 30 `event_room` tests, all green. No cause was found in the code either:

- `core` has no `static mut`, no lock or atomic statics, no thread-locals, no environment, file or clock access. `Seed::random` is called only in `seed/tests.rs`. The two `HashMap`s (`run/record.rs:548`, `run/log_codec.rs:125`) are sorted before use or used as an index.
- The `event_room` tests build a `Run` from a fixed seed and touch nothing shared.
- The temp directories of the other crates (`store/src/tests.rs`, `harness/tests/play/cases.rs`) are named by tag and process id; no two tests share a tag.

What is left is a tree that moved under the compiler: the tests ran while another agent was part-way through an edit of `core` (R43 changed `seed.rs` and `run.rs`; R24 added tests to `event_room/tests.rs`). That is a guess, not a finding. A frozen copy rules it out, which is one more reason to test only in one.

## Scores

| Area             | Score  | Why                                                                                                                                                                                                                                   |
| ---------------- | ------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Correctness      | 8.5/10 | No P0 and no P1. The three riskiest changes (R36, R37, R43) hold up. The P2s are a lost retry, a replay edge and leftovers.                                                                                                           |
| Tests            | 8/10   | Most new tests fail without their fix. One is vacuous (F11), one proves half of what its name says (F4), three never run under the gate (F9), and the save fixture is strict and shallow (F5).                                        |
| Scope discipline | 7/10   | Hunks landed in the wrong commit four times. One title claims a step that was not done (F3). Two follow-ups are called closed and are half closed (F15).                                                                              |
| Docs             | 7.5/10 | `AGENTS.md`, the index and `scripts/README.md` are accurate and all links resolve. Two instructions for re-recording `effects.txt` are wrong (F6). Four changes add lines over 100 columns (F12). Asked-for measurements are missing. |

## Verdict per change

| Change     | What                    | Verdict                | Follow-ups     |
| ---------- | ----------------------- | ---------------------- | -------------- |
| `rkpouwmw` | R13                     | accept                 | none           |
| `vylpnkwz` | R20                     | accept                 | none           |
| `xxsnnlso` | validation 3 follow-ups | accept with follow-ups | F12, F15       |
| `rqvzzvxx` | R21                     | accept                 | none           |
| `rtktwlsm` | R32                     | accept with follow-ups | F12, F16       |
| `xulunlrq` | R33                     | accept with follow-ups | F6             |
| `uokzmxym` | R24                     | accept                 | none           |
| `pltksrxo` | R26                     | accept                 | none           |
| `nnwuxwzv` | R28                     | accept                 | none           |
| `pknuvwwq` | R35                     | accept with follow-ups | F14 (optional) |
| `rsxwzpzz` | R29                     | accept                 | none           |
| `tzxqnvyq` | R34                     | accept with follow-ups | F8             |
| `vnvvmups` | R22                     | accept with follow-ups | F5             |
| `nntlynmt` | R25                     | accept                 | none           |
| `vmmtsrzs` | R27                     | accept                 | none           |
| `vwntytvo` | R30                     | accept                 | none           |
| `npzsnlop` | R23                     | accept with follow-ups | F6             |
| `tuwuywmt` | replay of an open fight | accept with follow-ups | F10            |
| `yunyrrkv` | R31                     | accept with follow-ups | F12, F13       |
| `rlonuoqq` | R38                     | accept with follow-ups | F7, F17        |
| `vowxwxzy` | R42                     | accept with follow-ups | F3, F4         |
| `qqkwzvrp` | R43                     | accept with follow-ups | F9 (optional)  |
| `ytvvnxtv` | R40                     | accept with follow-ups | F11            |
| `otyqzwlz` | R41                     | accept                 | none           |
| `xqmzxtvq` | R36                     | accept with follow-ups | F1             |
| `rvmsrkkk` | R37                     | accept with follow-ups | F2             |
| `ylttmnor` | R39                     | accept                 | none           |

Nothing needs rework. The follow-ups worth doing first are F6 (two wrong instructions that every agent will read), F5 (a fixture rule that pushes towards a needless `SAVE_VERSION` bump) and F1.

## The questions asked of this validation

| Question                                                                                  | Answer                                                                                                                                                                                                                                                                                                                                                                                                                    |
| ----------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| R36: a production path that changes the saved run without bumping `changes`?              | None found. Everything that writes `run` goes through `apply`, `begin`, `back_to_menu`, `finish_fight`, `record_run`, `forget_saved_run` or `load`, and each bumps. The 30 commands marked view-only write only `session.ui`. The direct calls a front end makes (`sync`, `cancel_pick`, the menu setters) do not change what `snapshot()` returns. But see F1: a save that failed is no longer retried by the next key.  |
| R36: is "only saves where nothing but play time changed" true of `effects.txt`?           | Yes. 112 lines changed: 111 were `[save ms=N]` with no other field, one was a repeated `[clear]` on the game-over screen. No line gained anything. Nothing on disk changes either: `keep_effects` already skipped a save whose run JSON was the same (`storage.rs:258-259`).                                                                                                                                              |
| R37: the `Mutex`, the `Clone`, a public-field write without `touch()`, release staleness? | The lock is held only to read or replace the slot, never across the computation, and `Clone` copies an `Arc`: no deadlock, no cost. No production code writes a public field of `Combat` outside `core` (the one write in `core`, `run.rs:1174`, is before any preview exists). No rules code reads a preview, so a stale one can only be shown, never played. The risk is acceptable; F2 says how to close it for good.  |
| R42: pragmas outside the transaction, the refusal, old readers, the two-store test?       | `busy_timeout` and `foreign_keys` are per connection and are set first; `journal_mode` and `synchronous` come after the newer-file refusal and before the migration transaction (`store/src/lib.rs:310-327`). The refusal still writes nothing. No build ever read the `history` table and `VERSION` is unchanged, so old builds open the file. The test is half a test (F4).                                             |
| R43: did a draw move for valid input? Is `Event` serialised?                              | No draw moved: `below` and `range` call `gen_range` exactly as before when the input is valid, `golden_values` and the goldens are unchanged. `Event` derives only `Clone, Debug, PartialEq, Eq` and `Misfire` holds a `&'static str`; it is stored nowhere. Every match in the workspace has the arm.                                                                                                                    |
| R40: a colour path that bypasses `strip_colors`? The browser?                             | None in the terminal: `view::draw` is the only drawing entry (`tui/src/main.rs:92`), it has no early return, and the strip is its last statement. `main.rs` prints no escape codes. The browser never sets `no_color`, as `playing.md` says.                                                                                                                                                                              |
| R38: missed redraws? `saves.tick`?                                                        | `saves.tick` and `saves.flush` run on every frame, before the idle test. A frame is drawn at least every 100 ms whatever the idle test says, which is the terminal's own rate when nothing animates (`tui/src/main.rs:94`), so the page cannot freeze.                                                                                                                                                                    |
| Replay: a log that ends on a Node for other reasons? An old stored log?                   | A fight starts only by entering a node (`run.rs:587-589`), and nothing is logged while one is open, so the last entry of such a run is always that `Node`. For a node that is not a fight, `start_room_combat` fails before it changes anything. No stored log can end that way (a run is recorded on death, which logs the fight, or on the victory screen), so old stored logs replay as before. F10 has the two edges. |
| R22: would the fixtures catch a rename? Are they vacuous?                                 | Yes and no. Renaming a card id fails three tests (the name list, the save, the frozen log bytes). The name counts equal the file's line counts, so deleting a line fails too. F5 is about the opposite problem.                                                                                                                                                                                                           |
| R31: a remaining reference to a deleted script?                                           | One that matters: `docs/biomes.md:448` (F13). `docs/artwork/enemy-redesign.md` also names them, as a frozen record. None in `flake.nix`, the crates or the tests.                                                                                                                                                                                                                                                         |
| R32: ten claims against the code                                                          | Nine hold, one is weak (F16).                                                                                                                                                                                                                                                                                                                                                                                             |

## Findings

| ID  | Sev | Change                             | Where                                                                                                                 | Effort |
| --- | --- | ---------------------------------- | --------------------------------------------------------------------------------------------------------------------- | ------ |
| F1  | P2  | `xqmzxtvq`                         | `crates/middle/src/session/dialogs.rs:68`, `crates/middle/src/storage.rs:147-149`, `:257-268`                         | S      |
| F2  | P2  | `rvmsrkkk`                         | `crates/core/src/combat.rs:716-729`, `crates/middle/src/combat_session.rs:66`, `crates/tui/tests/ui/inspect.rs:10`    | M      |
| F3  | P2  | `vowxwxzy`                         | `crates/store/src/lib.rs:566-568`, the commit title                                                                   | S to M |
| F4  | P2  | `vowxwxzy`                         | `crates/store/src/tests.rs:41-58`, `docs/scoring.md` ("Files beside the database")                                    | S      |
| F5  | P2  | `vnvvmups`                         | `crates/middle/tests/formats.rs:1-7`, `:31-38`, `fixtures/save_v8.json`                                               | S      |
| F6  | P2  | `npzsnlop`, `xulunlrq`             | `crates/tui/tests/effects.rs:9-11`, `AGENTS.md:55-56`                                                                 | S      |
| F7  | P2  | `rlonuoqq`                         | `crates/web/src/main.rs:28` (and `crates/core/src/combat/mush.rs:261`)                                                | S      |
| F8  | P2  | `tzxqnvyq`                         | `Cargo.toml:13-16`                                                                                                    | S      |
| F9  | P2  | `qqkwzvrp`                         | `crates/core/src/seed/tests.rs:249`, `:274`, `crates/core/src/combat/tests.rs:5380`, `crates/core/src/run.rs:546-550` | S      |
| F10 | P2  | `tuwuywmt`                         | `crates/core/src/run/record.rs:373-380`                                                                               | S      |
| F11 | P2  | `ytvvnxtv`                         | `crates/tui/tests/ui/no_color.rs:47-61`, `crates/tui/src/theme.rs:161-173`                                            | S      |
| F12 | P2  | four changes                       | `docs/web.md:49`, `docs/scoring.md:88-98`, `docs/architecture.md:126`, `docs/art.md:183`                              | S      |
| F13 | P2  | `yunyrrkv`                         | `docs/biomes.md:448`, `scripts/wrapmd.nu:28`                                                                          | S      |
| F14 | P2  | `pknuvwwq`, `rsxwzpzz`             | `flake.nix:179`, `crates/web/src/main.rs:149`                                                                         | S      |
| F15 | P2  | `xxsnnlso`                         | `crates/middle/src/json_storage.rs:243-257`, `docs/web.md:47-49`                                                      | S      |
| F16 | P2  | `rtktwlsm`                         | `docs/scoring.md:214`, `docs/architecture.md:86`                                                                      | S      |
| F17 | P2  | `rlonuoqq`, `xqmzxtvq`, `rvmsrkkk` | `crates/web/src/main.rs:227-261`, the three commit descriptions                                                       | S      |

### F1 (P2, R36). A save that failed is no longer tried again by the next key

- Problem: before R36 every input queued a save, and `keep_effects` wrote it whenever the run differed from the last one **written** (`kept.state`). So a save that failed was tried again on the next key press or mouse move. Now `after_input` queues only when `changes` moved (`dialogs.rs:68`), and the timer retries only finished runs and the clear (`retry_due`, `storage.rs:147-149`). A `SaveRun` that fails (`storage.rs:260-266`) waits for the next command that changes the run, or for a clean exit (`on_exit` queues without asking).
- Found by reading; no test covers it. Cost today: one step of a run if the process is killed between a failed save and the next real command. The notice line still shows the failure.
- Fix: let the store layer say so. Either `keep_session` clears `queued_at` when the batch had a failed `SaveRun` (a `Session::save_failed()`), or `Kept` holds the failed save and the timer retries it like a record. Add a test: a store that refuses once, then 3 view-only commands, then one `SaveRun` must arrive.

### F2 (P2, R37). The stale-preview check is debug-only and the field is still public

- What is there is sound: `rev` and the cache are private, `apply` and `cut_cost` bump, `CombatSession::combat_mut` and `Game::session_mut` bump for tests, and a debug build compares every cached preview with a fresh one (`combat.rs:718-723`). All goldens and UI tests run in debug under the gate.
- What is left: `CombatSession::combat` is `pub` (`combat_session.rs:66`) and so are the fields of `Combat`, so `ui.combat.player.block = 3` compiles anywhere and bumps nothing. `tests/ui/inspect.rs:10`, written one change later, already does it (harmless there: no preview was cached yet). `nix flake check` runs the tests in release, where the assertion is compiled out.
- A cheap check in release does not exist (the preview depends on the whole fight), so do not add one. Fix the shape instead: make the field private, with `combat()` for readers and `combat_mut()` for writers. Then a write that skips `touch()` does not compile outside `core`. About 80 mechanical test edits.

### F3 (P2, R42). The title says the history list loads lazily; it does not

- `runs()` is unchanged but for a comment: "this still reads them for every run; a lazy list needs a trait change in `middle`" (`store/src/lib.rs:566-568`). Step 2 of R42 was not done, and the subject line says it was.
- Fix: reword the description (`jj describe`), and either do the step (a `RunSummary` without deck and lines, and a `Storage::run_detail(id)`) or put it back in the backlog.

### F4 (P2, R42). The two-store test passes without the change, but for one assert

- `two_stores_on_one_file_can_both_write` writes from two connections one after the other. That works in rollback mode too; only `assert_eq!(mode, "wal")` needs the change. Nothing tests a writer that has to wait, which is what the busy timeout is for.
- Note that 2 s is shorter than the 5 s `rusqlite` sets by default. That is what validation 3 F5 asked for; say it in the comment at `lib.rs:307-310`, which reads as if there was none before.
- Not said in `scoring.md`: `synchronous = NORMAL` can lose the last writes on a power cut (never corrupt), and WAL does not work on a network file system. `pragma_update_and_check` ignores the mode SQLite answers, so a refusal is silent, which is the right choice; one sentence in the doc is enough.
- Fix: hold an immediate transaction on `a`, save on `b` from a thread, commit `a` after 100 ms, and assert that `b` succeeded.

### F5 (P2, R22). The save fixture forbids what the code base does, and covers little

- The test decodes `save_v8.json` and asserts that encoding it again gives the same JSON (`formats.rs:37`). A new field with `#[serde(default)]` keeps every old save readable, and fails this test, because the encoder now writes one more key. The header (`formats.rs:3-7`) gives two ways out, "bump `SAVE_VERSION`" or "add a serde alias", and forbids regenerating. Neither fits an added field. `xxsnnlso` added exactly such fields (`rules_rev`, `rules`) two changes earlier, on purpose without a bump. The next author who does the same is told to bump, and a bump discards every saved run.
- The fixture is a run standing in its first fight: `room` is `"Fight"`, `rewards` is null, the log has one entry, one relic. A renamed field of `Rewards`, of a shop, of an event room or of most `LogEntry` variants is not seen.
- Fix: two asserts with two rules. (1) The frozen text must decode: never regenerate. (2) Every key of the frozen JSON must still be in the re-encoded one with the same value (a subset check): new keys are allowed. Add a second fixture taken in a shop with rewards waiting and a longer log. Name `formats.rs` in `AGENTS.md`.
- Checked and right: `EnemyKind` and `Status` derive no serde, so leaving them out of `id_names.txt` is correct.

### F6 (P2, R23 and R33). Both instructions for re-recording `effects.txt` are wrong

- `effects.rs:9-11` says `GLOAM_RECORD=1 cargo test -p gloam --features gloam-harness/tui --test effects`. Cargo refuses it: "the package 'gloam' does not contain this feature: gloam-harness/tui" (run in the frozen copy). The test needs no feature; `cargo test -p gloam --test effects` is the command.
- `AGENTS.md:55-56` names the effects log and then says "Regenerate only with `nu scripts/golden.nu`". That script writes only `crates/harness/tests/golden/*.txt` and never touches `effects.txt`.
- Fix: correct the command in `effects.rs`, and give `AGENTS.md` one sentence per file.

### F7 (P2, R38). A new `'"'"'` in a comment

- `web/src/main.rs:28`: `the terminal'"'"'s own loop`. R35 removed the same shell-quoting accident from `web/src/storage.rs` four changes earlier. An older one is still at `core/src/combat/mush.rs:261`. Fix both; a one-line guard in `no_glyphs.rs` would end the series.

### F8 (P2, R34). `rand_core` is not pinned, and the comment credits the wrong crate

- `Cargo.toml:13-14` says the seeds depend on `gen_range` and `seed_from_u64` of the two pinned crates. `seed_from_u64` is a provided method of `rand_core::SeedableRng`, and `rand_core` (0.6.4 in the lock) is a transitive dependency with no pin. `Cargo.lock` holds it until someone runs `cargo update`; `golden_values` would then catch a change. So the guard works, the pin is incomplete.
- Fix: add `rand_core = "=0.6.4"` as a direct dependency of `gloam-core` (unused, with a comment), or name `Cargo.lock` and `golden_values` as the guard for it. `Cargo.lock` must not move.
- Checked and right: `=0.8.8` and `=0.3.1` are the versions in the lock, the lock is unchanged, the new golden cases only add, and `cargo deny --offline check bans sources` passes in the sandbox.

### F9 (P2, R43). Three tests never run under the gate; one check comes after the write

- `below_zero_returns_zero_without_drawing`, `reversed_range_swaps_in_release` and `a_misplaced_effect_is_seen_in_release` return at once in a debug build. The gate is debug, so they pass whatever the code does. They do run, and pass, in the release `tests` check of the flake. Say that in a comment, or mark them `#[cfg(not(debug_assertions))]` so that a debug run lists fewer tests instead of three that prove nothing.
- `enter_node_raw` clears `rewards` and `left_room` (`run.rs:546-547`) and only then looks the node up (`:548-550`). The lookup cannot fail after `available_nodes().contains(&id)` passed, unless the map is damaged; move it above the two writes so "on error nothing changes" holds.
- `Map::get` is used in 4 places in `core`. `middle` and `tui` still index with `map.node(p)` for a position that comes from a save (`session/dialogs.rs:198`, `play_text.rs:49`, `view/map.rs:176`). `Run::validate` guards the load, so this is belt and braces only.

### F10 (P2). Replay: the fix is in `Run::replay` only, and has no test in `core`

- `Replayer`, which a viewer steps through and `harness/tests/play/cases.rs:151` uses, ends one fight short of `Run::replay` on the same log. Put the step in `Replayer` (a `finish()`), or say in its doc that the two differ.
- The run a save holds while a fight is open is the checkpoint from before the fight. `Run::replay` of that run's log now returns the fight started (`fights + 1`, `last_enc` set), so it no longer equals the saved `Run`. It does equal what the session holds after Continue, which starts the fight again. Nothing compares the two today; write the rule down where `replay` is documented.
- The only tests are the two golden games. Add two in `core/src/run/replay_tests.rs`: a log that ends on a rest or shop node replays to an unchanged run, and one that ends on a fight node has one more fight.
- Validation 3 F14 is still open: no replayer reads `rules_rev`. R27's optional `gloam-play verify` was not built.

### F11 (P2, R40). One `NO_COLOR` test cannot fail, and some meaning is colour only

- `the_selected_card_stays_visible_with_no_color` asserts that some cell of the frame is bold or reversed. Any combat frame has bold text, with or without the switch. Fix: find the selected card's rectangle (`Hit::Card(i)`) and assert a reversed or bold cell inside it that the unselected cards do not have.
- `strip_colors` keeps a highlight only when the text on it is black (`theme.rs:164`). What is told by colour alone is lost: an intent badge that dims when Block soaks the hit, the health bar turning blue under Block (the number stays), keyword colours. None was asked for by R40; list them in `playing.md` under "Without colour" so the limits are known.
- Lower numbers are italic, which many terminals do not draw. The backlog offered an arrow or a sign; bold and italic were chosen so that no text moves and no golden changes. Fair, and stated in the description.
- Checked and right: the letter widens the mark from 3 to 5 cells and the card fit tests pass; `a_combat_frame_with_no_color_has_no_colors` counts every cell and is real.

### F12 (P2). New doc lines over 100 columns

- `docs/web.md:49` (132, `xxsnnlso`), the table at `docs/scoring.md:88-98` (101, widened by `xxsnnlso`, kept by `vowxwxzy`), `docs/architecture.md:126` (109, `rtktwlsm`), `docs/art.md:183` (120, `yunyrrkv`, in the paragraph that documents the wrapping script). Run `scripts/wrapmd.nu` on the four files.
- Checked and right: `AGENTS.md` (89 lines), `README.md`, `docs/README.md` and `scripts/README.md` have no long line. All reference links in the 39 markdown files outside the skipped directories have a definition and a target that exists. Every file under `docs/` is linked from the index.

### F13 (P2, R31). One reference to a deleted directory; a quirk in a script that is now recommended

- `docs/biomes.md:448` still says "generated animations from `scripts/enemy-art`". It is a draft on the do-not-touch list, so the change could not fix it: tell the owner. R31's accept line (`rg -l "scripts/" docs ...` shows no deleted file) does not hold for it.
- The description does not say that the owner answered question 6, nor whether the `.txt` files in `enemy-art/anim/` were still the source of 11 sprites (step 4). History keeps them.
- `scripts/wrapmd.nu:28`: `1..$lead_len` with a lead of 0 is the range `1..0`, which Nushell counts down, so a wrapped paragraph with no list marker gets two spaces before each continuation line. Older than this batch (the rewrite kept it), but `AGENTS.md` now points at the script. Use `'' | fill -w $lead_len`.
- Checked and right: 104 files deleted, no `for .. in` loop left in `scripts/`, `flake.nix` refers only to `browser_tests.py`, which is there.

### F14 (P2, R35 and R29). Small things in the web hardening

- `flake.nix:179` puts the commit into `sw.js` with `sed 's/^const REV = "dev"/.../'`. If that line of `sw.js` is ever reworded, the `sed` does nothing, every build is named `gloam-dev` and an old cache is never dropped. Add `grep -q 'const REV = "${rev}"' $out/sw.js` after it.
- The panic text "Gloam stopped: ..." (`web/src/main.rs:149`) is a sentence the player reads, in `web`. The rule puts words in `middle`; a constant there is enough.
- Checked and right: only a good, same-origin GET is cached; `event.waitUntil` is called while the `respondWith` promise is pending, which is allowed; the policy passes all 6 browser tests, including the worker test and "no console errors"; the hook is installed first in `main` and runs before the abort of the `web` profile.

### F15 (P2). Two follow-ups are called closed and are half closed

- Validation 3 F2 had two parts. The leaked log key is fixed (`json_storage.rs:331-336`, with a test). The other part is not: `write_history` (`:243-257`) still removes old logs after **any** failed write, not only "no room", and goes on until a write works. If none does, the logs of the copied-aside history are gone and the write still failed.
- Validation 3 F7 asked for three things. The docs and the SQLite row are done. The game still shows nothing (`docs/web.md:49` says so), and the reason text was not looked at.
- The description does list what it leaves open (F6, F8, F10 to F14). That is the habit validation 3 asked for; only the two "closed" are too generous.
- A small loss, known: a run started between R9 and this change has no stamp, reads as rev 0 and so shows as not replayable, though it was played under rev 2. Development builds only.

### F16 (P2, R32). One weak citation, one short list

- `docs/scoring.md:214`: "`crates/tui/src/view/menu.rs`: the victory screen (`Screen::Victory`, line 295)". Line 295 is the arm that picks the character's pose. Cite the function that draws the screen, or drop the line number.
- `docs/architecture.md:86` lists the `Storage` methods and leaves out `run_from_other_version` (`storage.rs:32`).
- Line numbers in prose go stale fast: the citation R32 added to `playing.md` was rewritten by R39 the same day. Prefer a symbol name.
- The other nine claims checked hold: the crate table and both feature sentences against the eight `Cargo.toml`s; 32 play tests; `character/mod.rs:35`; 13 events at `event_room/mod.rs:50-76`; the Hag's blood option is a sure relic (`knucklebone_hag.rs:27-32`); `SAVE_VERSION` 8 at `save.rs:13`; `NodeKind` at `map.rs:37-44`; hit markers read in `anim.rs` near the cited lines; `v0.4.0`.

### F17 (P2). No numbers, and the idle test is not testable

- R36, R37 and R38 each asked for a measurement (test time, clones per frame, CPU of an idle tab). No description has one. R30 shows how: a table in `docs/web.md` with before, after and what was tried and dropped.
- R38's idle decision is eight conditions inside the draw closure (`web/src/main.rs:245-252`). Move it to a pure function over a small struct and test the cases (input, resize, a long gap, a pending tooltip, a changed notice). `wheel.rs` is the pattern.
- R38 kept `saves.flush` on every frame where the backlog said "only after input". That is right (the retry timer needs it) and the comment says why.

## Per change

### `rkpouwmw` R13: accept

A pure move, checked by script on two files and by the tests that assert the strings. The guard scans `tui/src/view` for literals of four or more words and has a test of its own scanner. Landed as one commit, not one per file as the backlog asked; the diff is mechanical enough that it did not matter.

### `vylpnkwz` R20: accept

Of 542 added lines, 82 are not a plain `.ui.` rename: the `Ui` struct with its `Default`, and `library_art_rect` with a test that uses invented wide, tall and lunging frames. That second part is validation 3 F9, closed properly, in the wrong commit (`xxsnnlso` says so).

### `xxsnnlso` validation 3 follow-ups: accept with follow-ups

F1 (the stamp is taken at the start, kept through saves, and the pair is pinned), F3 (the log-key check on every record), F4 (a read error is not a failed save), F5 (a round ends at the first failure, order and tries kept) are closed and tested. F2 and F7: see F15. Two long lines: F12.

### `rqvzzvxx` R21: accept

The alias, the three `required-features`, the README. 2,185 tests now run under `cargo t`.

### `rtktwlsm` R32: accept with follow-ups

F16, F12.

### `xulunlrq` R33: accept with follow-ups

The crate map matches the manifests, the gate commands pass as written, the do-not-touch list is sensible, 89 lines. One wrong sentence: F6.

### `uokzmxym` R24: accept

Seven enums, each with an exhaustive `ordinal`, a count and a test that `ALL` is a permutation; `REWARD_POOL` and `GRAY` are checked against `ALL`.

### `pltksrxo` R26: accept

`parse_args` is pure and tested for every flag; `--version` added; the web key tests run natively (9 tests in `gloam-web`). The README rows for `-s` and `-h` landed in R21's commit.

### `nnwuxwzv` R28: accept

The build script reads one environment variable and nothing else. `playing.md` says a cargo build shows `dev`.

### `pknuvwwq` R35: accept with follow-ups

All six steps done. F14 is optional.

### `rsxwzpzz` R29: accept

The fmt check runs and passes in the sandbox; `nushell` and `python3` are in the shell; the hard-coded address is gone. It also carries the `sw.js` substitution that belongs to R35.

### `tzxqnvyq` R34: accept with follow-ups

F8.

### `vnvvmups` R22: accept with follow-ups

F5.

### `nntlynmt` R25: accept

Five files of copied data became one test over `EnemyKind::ALL` (53, asserted), with tiers, hit counts and move kinds read from `core` and every frame measured. The two allow lists are small and fail when they go stale. One comment says a boss needs an animation for each move; the code asks it only for moves that deal no damage (`enemy_animations.rs:240`, `:283-285`).

### `vmmtsrzs` R27: accept

Seven games, compared as JSON, with the fields that differ named in the failure. It found a real gap and ignored two tests with the reason instead of weakening them.

### `tuwuywmt`: accept with follow-ups

The right fix for what R27 found; log bytes, `SAVE_VERSION` and goldens unchanged, as stated. F10.

### `vwntytvo` R30: accept

35% smaller. `wasm-opt` was tried, broke the page and was dropped, with the numbers in `docs/web.md`.

### `npzsnlop` R23: accept with follow-ups

One readable line per key press, fields shown only when they change. F6.

### `yunyrrkv` R31: accept with follow-ups

F13, F12.

### `rlonuoqq` R38: accept with follow-ups

F7, F17.

### `vowxwxzy` R42: accept with follow-ups

F3, F4. `move_aside` already carries the `-wal` and `-shm` files, so the doc's "the game does so" is true.

### `qqkwzvrp` R43: accept with follow-ups

Six items, each with a test. F9 is optional.

### `ytvvnxtv` R40: accept with follow-ups

F11.

### `otyqzwlz` R41: accept

The 18 changed lines of `icons.rs` decode to the same characters as before (compared by script). "Upon pickup" and "fervor" are now the only spellings in the crates. One golden line moved and the description names it.

### `xqmzxtvq` R36: accept with follow-ups

`view_only` has no wildcard arm, so a new command must be classified. Both new tests fail without the change. F1.

### `rvmsrkkk` R37: accept with follow-ups

F2.

### `ylttmnor` R39: accept

`i` starts only when a fight waits for a card; while inspecting every key is taken (Ctrl-C is handled earlier), Esc or `i` leaves, a left click leaves. Tab and Shift+Tab are already the game's in the browser and Esc reaches it. It is app state only: no command, so no save. The test reaches an enemy's tooltip with no mouse event. Inspection works in fights only, as the guide and `playing.md` say.

## Process notes

- **A frozen copy by `jj workspace add` works well.** One command, its own target directory, and `nix develop` and `nix flake check` run in it because jj makes a git worktree for it. `jj workspace forget` removed the worktree again.
- **The main working copy changed while this ran.** `lvzvyqqr` was empty at the start; at the end it held a change to `.agents/skills/jj-multi/SKILL.md`. It is not from this validation and was left alone.
- **Hunks in the wrong commit, four times.** F9's code is in R20, R26's README rows are in R21, R26's `--version` sentence is in R28, R35's `sw.js` substitution is in R29. Each pair had one agent or one file in common: squashing by path again.
- **Descriptions got better, unevenly.** `xxsnnlso`, `tuwuywmt`, `ytvvnxtv`, `otyqzwlz` and `vwntytvo` say what moved, what was left and why. The other 22 have a subject line only. None says how its new test failed before the change, which validation 3 asked for; F4 and F11 would have been caught by writing that sentence.
- **Owner questions.** R31 (question 6), R39 (the key), R40 (question 8), R41 (the wording) and R42 (question 12) each depended on an answer. No description records one.
- **Debug and release each hide something.** The gate is debug: R43's three release tests do nothing there. The flake is release: R37's assertion and R43's two `should_panic` tests are compiled out there. Both run before a merge, so nothing is untested, but say which build a test needs.
- **Still open from earlier validations:** validation 3 F6, F8, F10 to F14 (listed by `xxsnnlso`), and the halves in F15.
- The diffs and the four logs of this validation are in `/tmp/claude-1000/opencode/v4-logs` (outside the repository; safe to delete).
