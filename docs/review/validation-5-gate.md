# Validation 5: full gate re-run and re-score at 0.5.0

Validator: agent 76. Tree: jj change `nxoompyk` (`7e7fb3f0`, "chore: bump the version to 0.5.0"), frozen. Base of the original review: `afeffba1`. Nothing was changed but this file; only read-only `jj` commands were run. Everything below was run or read by this validator: no result is taken from a commit message or an earlier validation.

Skipped, as in the review: `crates/gui`, `sts2ext/`, `docs/balance/`, `docs/superpowers/`.

## 1. Verdict

- **The gate is green, with one exception: the browser `keys` test is flaky.** It fails on "Shift+Tab undoes Tab" in 2 of 6 sandboxed runs and in 7 of 9 runs outside the sandbox. The game is right; the test reads the screen too early (section 2.1).
- **Backlog: 39 done, 4 done in part with the owner's agreement, 0 missing.** (R40, R41, R42 have steps left out on purpose; R27's optional command was not built.)
- **Score: 81 / 100 (was 67).**
- **No regression in behaviour or determinism was found.** Goldens moved only where a change description says so.

## 2. Gate results

| #   | Command                                                                                                               | Result                                                                                                           |
| --- | --------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------- |
| 1   | `nix develop -c cargo fmt --all -- --check`                                                                           | exit 0, no diff                                                                                                  |
| 2   | `nix develop -c cargo clippy --workspace --all-targets -- -D warnings`                                                | exit 0 (warm cache)                                                                                              |
| 3   | `nix develop -c cargo t --no-fail-fast`, run 1                                                                        | 50 test binaries, 2,187 passed, 0 failed, 8 ignored                                                              |
| 4   | the same, run 2                                                                                                       | 50 test binaries, 2,187 passed, 0 failed, 8 ignored                                                              |
| 5   | the same, run 3                                                                                                       | 50 test binaries, 2,187 passed, 0 failed, 8 ignored                                                              |
| 6   | `nix develop .#web -c cargo clippy -p gloam-web --no-default-features --target wasm32-unknown-unknown -- -D warnings` | exit 0                                                                                                           |
| 7   | `nix develop -c cargo test --release -p gloam-core`                                                                   | 945 passed (942 + 3), 0 failed; the three release-only tests ran and passed                                      |
| 8   | `nix build .#gloam .#gloam-play .#gloam-web --no-link`                                                                | exit 0 (outputs already in the store)                                                                            |
| 9   | `nix flake check` (after `jj --no-pager st`)                                                                          | exit 0, but all 9 checks said "previously built": **nothing ran**                                                |
| 10  | `nix build .#checks.x86_64-linux.<c> --rebuild --no-link -L` for `fmt`, `deny`, `clippy`, `tests`                     | each exit 0, really run (`deny`: "bans ok, sources ok"; `tests`: 43 test binaries and the doc-tests, in release) |
| 11  | the same for `web-browser`, 6 times                                                                                   | **4 pass, 2 fail** (`keys`: "Shift+Tab undoes Tab")                                                              |
| 12  | `nix run .#gloam-browser-tests`                                                                                       | **exit 1**: 5 of 6 tests pass, `keys` fails on the same check                                                    |
| 13  | `nix run .#gloam-browser-tests -- keys`, 8 times                                                                      | **2 pass, 6 fail**, always the same check                                                                        |

- No Rust test ever failed: three runs, identical counts. The 8 ignored are the 6 browser tests (run by rows 11 to 13), `dump_frames` and the timing test in `parity.rs`.
- Test time: 13.1 s inside the tests of one run, 11.46 s of it in `tests/ui` (406 tests). At the review it was 11.6 s for 388 tests.
- Row 9 is why rows 10 and 11 exist: this nix skips a check whose output is in the store, so a cached `nix flake check` proves nothing about a flaky test.
- The flake's `clippy` check runs `cargo clippy --release -- -D warnings`, without `--all-targets`. Test code is linted only by the local gate (row 2).

### 2.1 The flaky `keys` test

- **What fails:** `scripts/webkeys.py:136`, `ctx.check("Shift+Tab undoes Tab", ctx.text(page) == shown and tabbed != shown)`.
- **Why:** `shown` is read at `:131`, right after `wait_text(page, "Quick Play", present=False)` (`:129`). That wait ends as soon as the wipe from the menu to the library has covered the words "Quick Play", while the wipe is still on screen. So `shown` is half menu, half library, and can never equal the settled library.
- **Proof:** a probe (outside the repository) took the text at entry, 1.5 s later, and after Tab then Shift+Tab. Three runs: entry and 1.5 s later differ in 115 lines with no input (the wipe band `░░░▒▒` is in the first); the settled text before and after Tab, Shift+Tab is **equal**. The game does undo the tab.
- **Not a regression of the game.** `scripts/webkeys.py`, `browser_ctx.py` and `browser_tests.py` are unchanged since the base. Whether the failure rate rose (R38 changed when the page draws) could not be measured: the base was not built.
- **Fix (one line, in the test):** wait for the library to settle before reading `shown`, for example wait until two reads 300 ms apart are equal, or wait for the library's footer text.
- **Why it matters:** `nix flake check` on a fresh machine fails about one time in three. The next agent will see a red gate for a change that is fine.

## 3. Backlog R1 to R43

Each row was checked by reading the code at the tip. "Commit" is the jj change and its commit id.

| ID  | State        | Commit                                       | Evidence at the tip                                                                                                                                                                                                                                      |
| --- | ------------ | -------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| R1  | done         | `pkqsnswn` `d7d78ee5`                        | `crates/core/src/combat.rs:1826` (`was_alive`), `:1843`; test `combat/tests.rs:5339`                                                                                                                                                                     |
| R2  | done         | `xktxuxmp` `f96ba3fd`, `wslxplmq` `3eefaeb9` | `crates/middle/src/storage.rs:78-98` (`Kept`: pending, lost, failure), `:188-218`, `:225-314`; shown by `keep_session` `:320-352`; exit report `crates/tui/src/main.rs:262`                                                                              |
| R3  | done         | `sqmoytmq` `06955612`, `ouwuvmxq` `d0f6625a` | `crates/middle/src/json_storage.rs:75` (`Result`), `:234-239` (`back_up` returns the error), `:278` (copy before any write)                                                                                                                              |
| R4  | done         | `nspporzv` `2fe90570`                        | `crates/store/src/lib.rs:321-323` (newer file refused before any write), `:330-354` (one immediate transaction, version written only when it rises); tests `store/src/tests.rs:741,765,811`                                                              |
| R5  | done         | `yqzktsks` `cd4187aa`                        | `crates/tui/src/view/mod.rs:104`, `crates/tui/src/app.rs:1382-1388` (Ctrl-C passes); test `tests/ui/render.rs:20`                                                                                                                                        |
| R6  | done         | `pozwrsnq` `0a6afa1e`, `pmvwkwut` `1c10f489` | `crates/core/src/run.rs:371-404`, `crates/middle/src/save.rs:36,50-61`; both stores read through it (`store/src/lib.rs:75`, `json_storage.rs:125`); every golden step validated (`harness/tests/golden/cases.rs:31-38`)                                  |
| R7  | done         | `ptoqkvnu` `73e05dec`                        | `crates/core/src/run/log_codec.rs:40` (`MAX_TARGET`), `:164`, `:491` (`up_front`); test `codec_tests.rs:215`; no encoder byte changed                                                                                                                    |
| R8  | done         | `vupvwspl` `242f33de`                        | `crates/core/src/lib.rs:5,17`; `crates/core/src/score.rs:424`; `crates/store/src/lib.rs:24` (`VERSION = 5`), `:63-65`, `:349`; test `store/src/tests.rs:666`                                                                                             |
| R9  | done         | `ovmzwuur` `40c94d84`                        | `crates/core/src/run.rs:156` (`rolls`), `:699-700`; `crates/middle/src/save.rs:13` (`SAVE_VERSION = 8`); test `run/relic_tests.rs:391`. Owner approved (description)                                                                                     |
| R10 | done         | `nkunwzst` `c70e5870`                        | `crates/middle/src/session.rs:485-502`, `:634` (`owner`, no wildcard arm)                                                                                                                                                                                |
| R11 | done         | `ryyswzum` `7588f801`                        | `crates/tui/tests/ui/main.rs` and 22 modules, the largest 897 lines; one binary, 406 tests                                                                                                                                                               |
| R12 | done         | `qokolkvz` `bbb0a161`                        | `crates/tui/src/anim/schedule.rs:88`. `schedule_combat` is 198 lines (was 797); the accept line asked for none over 150                                                                                                                                  |
| R13 | done         | `rkpouwmw` `0393a1f6`                        | guard `crates/tui/tests/no_sentences.rs:117` (7 allowed literals, `:9`); text in `crates/middle/src/text/screens`                                                                                                                                        |
| R14 | done         | `svnpryum` `9d95cfe2`                        | `crates/core/tests/no_glyphs.rs`; golden `witch.txt` moved 17 lines, only `½` to `half` and `×` to `x`                                                                                                                                                   |
| R15 | done         | `nnxlrskn` `bd758dba`                        | `crates/middle/src/storage.rs:320` (`keep_session`), called at `crates/tui/src/main.rs:98,105,253` and `crates/web/src/storage.rs:74`; one `summarize` (`storage.rs:411`)                                                                                |
| R16 | done         | `lwsnywwv` `7c4f657d`                        | `crates/core/src/rewards.rs:175` (`Default`); `crates/core/src/run.rs:787-811` (`take_shop_item`), used at `:814,824,832,844`                                                                                                                            |
| R17 | done         | `zvnmrwyu` `441fb110`                        | `crates/core/src/seed.rs:149-197` (`mod keys`); test `seed/tests.rs:155`; no golden value removed or changed in `seed/tests.rs`                                                                                                                          |
| R18 | done         | `ltqsmylt` `96147607`                        | `crates/tui/src/art/palette.rs:335`; `widgets.rs` is 972 lines                                                                                                                                                                                           |
| R19 | done         | `vsktqvuy` `e49991c7`, `tqnpntsp` `aa494e1b` | `crates/middle/src/session/entries.rs:192,519` (one function per screen, the longest 103 lines); no function over 90 lines left in `view/shop.rs`                                                                                                        |
| R20 | done         | `vylpnkwz` `3b447cc6`                        | `crates/middle/src/session.rs:116` (`Ui`, 11 fields), `:178`; `Session` has 27 fields (was about 40)                                                                                                                                                     |
| R21 | done         | `rqvzzvxx` `4e96bf45`                        | `.cargo/config.toml:3`; `crates/harness/Cargo.toml:16,20,24`; gate rows 3 to 5                                                                                                                                                                           |
| R22 | done         | `vnvvmups` `ed9e4cf1`, `sqrwkqly` `ca8abe28` | `crates/middle/tests/formats.rs:34,48,106`; `tests/fixtures/{save_v8.json,history_v1.json,id_names.txt}`. The save fixture is one fight in (no shop, rewards or event room)                                                                              |
| R23 | done         | `npzsnlop` `b844b2fb`                        | `crates/tui/tests/effects.rs:5-12`; `effects.txt` is one readable line per key press (362 lines)                                                                                                                                                         |
| R24 | done         | `uokzmxym` `d7064b7e`                        | exhaustive `ordinal` and `every_variant_is_in_all_once` in seven `tests.rs` (`card/tests.rs:885,1011,1030,1041`, `relic/tests.rs:271,362,381`, and five more)                                                                                            |
| R25 | done         | `nntlynmt` `80aac6d6`                        | `crates/tui/tests/enemy_animations.rs:114` (all kinds), `:291` (every frame measured); the five old files are gone                                                                                                                                       |
| R26 | done         | `pltksrxo` `ec32dac2`                        | `crates/tui/src/main.rs:53` (`parse_args`), `:61` (`--version`), 8 tests; `crates/web/src/main.rs:374`, 9 tests                                                                                                                                          |
| R27 | done in part | `vmmtsrzs` `74727254`, `tuwuywmt` `1902e760` | `crates/harness/tests/replay_golden.rs:9-42`, all seven games. The optional `gloam-play verify` was not built: no production code replays a log or reads `rules_rev`                                                                                     |
| R28 | done         | `nnwuxwzv` `3e3b718b`                        | `crates/tui/build.rs:8` (only `rerun-if-env-changed=GLOAM_REV`)                                                                                                                                                                                          |
| R29 | done         | `rsxwzpzz` `1ac21329`                        | `flake.nix:2`, `:308-317` (`fmt` check), `:339-340` (`nushell`, `python3`), `:263` (`GLOAM_WEB_HOST`, default `127.0.0.1`)                                                                                                                               |
| R30 | done         | `vwntytvo` `48bfaf8c`                        | `Cargo.toml:29-35`; `flake.nix:108-112`; sizes in `docs/web.md:119-123`. `wasm-opt` tried and dropped, with the reason                                                                                                                                   |
| R31 | done         | `yunyrrkv` `d405a759`                        | `scripts/` holds 16 scripts and `README.md` (was 121 files). Done with the owner's approval                                                                                                                                                              |
| R32 | done         | `rtktwlsm` `96a689dd`                        | the four wrong claims are fixed (`docs/playing.md:137`, `docs/scoring.md:218`, `docs/map.md:116,125`, `docs/events.md:45`); `docs/architecture.md:3` says eight crates                                                                                   |
| R33 | done         | `xulunlrq` `db5e83c8`                        | `AGENTS.md` (90 lines); `docs/README.md` (92 lines) names every doc outside `docs/review`; `README.md` links it                                                                                                                                          |
| R34 | done         | `tzxqnvyq` `ef88ea9f`, `sqrwkqly` `ca8abe28` | `Cargo.toml:16-18` (`rand`, `rand_chacha`, `rand_core` pinned with `=`); `deny.toml`; `flake.nix:284-307`                                                                                                                                                |
| R35 | done         | `pknuvwwq` `e34b44ab`                        | `crates/web/sw.js:7-8,26-27,32`; `crates/web/index.html:13` (policy; no `user-scalable`); `crates/web/src/main.rs:147-164` (panic hook)                                                                                                                  |
| R36 | done         | `xqmzxtvq` `4725d8a9`                        | `crates/middle/src/session/dialogs.rs:68`; `session/persist.rs:59`; `session.rs:469,521-613` (`view_only`, no wildcard); test `middle/tests/screen_rules.rs:305`                                                                                         |
| R37 | done         | `rvmsrkkk` `ea7dc1e4`, `wlnklpqo` `af50ccc5` | `crates/core/src/combat.rs:168-202`, `:716-729`; `crates/middle/src/combat_session.rs:68-82` (`Watched`: a mutable borrow calls `touch`)                                                                                                                 |
| R38 | done         | `rlonuoqq` `f9c712f8`                        | `crates/web/src/main.rs:245-256` (an idle frame copies the last buffer; a real draw at least every `IDLE_REDRAW_MS`)                                                                                                                                     |
| R39 | done         | `ylttmnor` `ee6649de`                        | `crates/tui/src/app.rs:280`, `:486-549`, `:1497`; test `tests/ui/inspect.rs:18`. The key is `i`                                                                                                                                                          |
| R40 | done in part | `ytvvnxtv` `5f2856c4`                        | step 1 `widgets.rs:447`; step 2 is bold and italic (`widgets.rs:436,574`), not `+`/`-`, at the owner's request; step 3 `theme.rs:154,161`, `tui/src/main.rs:237`; step 4 (ASCII icons) not done, at the owner's request: the game needs Nerd Font glyphs |
| R41 | done in part | `otyqzwlz` `8a74107c`                        | steps 1 to 4 done ("Upon pickup" in all 7 relics; no "fervour"; `icons.rs` has no raw private-use character); step 5 (remove 25 unused frames) not approved                                                                                              |
| R42 | done in part | `vowxwxzy` `eb14ca4b`                        | `crates/store/src/lib.rs:311,327-328` (busy timeout, WAL, `NORMAL`), `:413` (`history` table no longer written). Step 2 not done: `runs()` still reads everything (`:567-569` says so)                                                                   |
| R43 | done         | `qqkwzvrp` `721058d0`, `wlnklpqo` `af50ccc5` | `crates/core/src/seed.rs:210-222`; `status/mod.rs:352`; `combat.rs:1552-1555` and `event.rs:145` (`Misfire`); `map.rs:257` (`Map::get`)                                                                                                                  |

Totals: **39 done, 4 done in part (R27, R40, R41, R42), 0 missing.** The three deliberate partials are the owner's decisions; R27's missing part was optional.

Three accept lines that do not hold as written, though the work was done:

- **R12:** `schedule_combat` is 198 lines, not under 150.
- **R36:** "`ui.rs` runs faster" is not shown: 11.46 s for 406 tests against 11.6 s for 388. No description gives a number.
- **R42:** the subject of `vowxwxzy` still says "the history list loads lazily". The code and `scoring.md` were corrected; the description was not.

## 4. Scores

The original total (67) is 1.4 above the plain mean of its nine areas (59 of 90, or 65.6). The new areas add up to 72 of 90 (80.0). With the same offset the new total is **81 / 100**.

| Area                        | Old | New | Change |
| --------------------------- | --- | --- | ------ |
| Architecture                | 7   | 8.5 | +1.5   |
| Code health                 | 7   | 8   | +1     |
| Correctness and determinism | 6   | 8   | +2     |
| Tests                       | 7.5 | 8   | +0.5   |
| Build and tooling           | 6   | 7.5 | +1.5   |
| Performance                 | 6   | 7.5 | +1.5   |
| Docs                        | 6   | 8   | +2     |
| Content and data            | 8   | 8.5 | +0.5   |
| Robustness                  | 5.5 | 8   | +2.5   |
| **Sum of 90**               | 59  | 72  | +13    |

- **Architecture 7 to 8.5.** Command dispatch is exhaustive: `owner` and `view_only` have no wildcard arm (`session.rs:521,634`), so a new `Command` does not compile until it is placed. Player sentences left `tui`, with a guard that allows 7 literals (`tui/tests/no_sentences.rs`). `core` has the glyph guard that only `middle` had. View state is in `session.ui`. One effect runner serves both front ends (`storage.rs:320`). Held back: `App` still has 24 fields, 23 of them public (it was about 22); the two replay formats are still not checked against each other in production; registries are still kept by hand.
- **Code health 7 to 8.** The 9,511-line test file is 23 files of at most 897 lines. The 797-line function is 198. `enemy_palette`, `entries` and the shop `draw` are split. `scripts/` went from 121 files to 17. Still zero `unsafe` and zero TODO. Held back: 12 Rust files are over 1,000 lines (`combat/tests.rs` 5,396; `app.rs` 2,444, up from 2,314; `combat.rs` 2,086, up from 1,966). About 38 functions are over 100 lines (`main` of `tui/examples/dump.rs` 339, `guide.rs` `pages` 205, `schedule_combat` 198, `draw_top_bar` 189). `#[allow]` went from 5 to 28: the split left `#[allow(unused_imports)]` on 22 test modules.
- **Correctness and determinism 6 to 8.** Records, logs and runs carry `RULES_VERSION` and `RULES_REV`. The two RNG keys no longer read presentation data (`run.rs:699`). The three RNG crates are pinned. Stream keys are named and a test forbids overlap. Every golden game's log replays to the same run. A dead enemy dies once. Checked here: no golden value in `seed/tests.rs` was removed or changed, and the log encoder writes the same bytes. Held back: no production code replays a stored log or reads `rules_rev`, so a log that stops replaying is still found only by a test. No golden game reaches the two rolls that R9 reseeded (its description says so). The stale-preview check is compiled only in debug.
- **Tests 7.5 to 8.** 2,187 tests (was 2,049), three identical runs. The 48 harness tests run under `cargo t`. Stored formats have frozen fixtures with a subset rule. `effects.txt` is readable. Every id enum is checked against its `ALL`. One data-driven animation test covers all enemies and every frame. Held back, and the reason this is only +0.5: the browser `keys` test is flaky, so the gate is not repeatable (section 2.1). Also the save fixture is shallow, the browser idle decision has no test, and `tests/ui` is still 11.5 s in one binary.
- **Build and tooling 6 to 7.5.** The flake has nine checks with `fmt` and `deny`. The dev shell has `nu` and `python3`. `build.rs` no longer reruns on a head move. The `web` profile cut the wasm by 35%. Held back: there is still no CI definition (owner question 7). `nix flake check` can fail on the flaky test and, when cached, runs nothing. The flake's clippy has no `--all-targets`. The built page is 7.88 MiB in one `index.html`. A build from a jj working copy is always stamped `-dirty` (`flake.nix:65`), so two different builds can share one service-worker cache name.
- **Performance 6 to 7.5.** A save is queued only when the run changed (`dialogs.rs:68`). Previews are computed once per state (`combat.rs:716`). The browser copies the last frame when idle (`web/src/main.rs:253-255`). SQLite uses WAL. Held back: no change recorded a measurement, and the one number available here (the UI suite) did not move. The terminal still does a full redraw per event with no coalescing (`tui/src/main.rs:92-99`). `runs()` still loads every deck and line each time the history opens.
- **Docs 6 to 8.** `AGENTS.md` and a docs index exist and match the code. In 44 markdown files every reference link resolves, none is undefined and there is no inline link. The four wrong claims are fixed. `scripts/README.md` lists every script. Held back: `docs/web.md:30,35,50` and `docs/architecture.md:86,128` are still over 100 columns, though `rzmmqzmt` says F12 is closed. `docs/biomes.md:448` names a deleted directory (a protected draft). The README options table has no `-V`. `docs/review` is not in the index.
- **Content and data 8 to 8.5.** The registries are now guarded by a test the compiler forces to stay complete. Wording is one spelling. Stale comments are fixed. Icons are escapes with names. Held back: registries are still hand-kept in five to seven places; 25 unused frames remain (not approved); Pallbearers cannot be met; the balance list is untouched (the owner's).
- **Robustness 5.5 to 8.** A failed save is kept, retried on a timer and reported on exit. An undecodable history or save is copied aside before it is replaced, and the write stops if the copy fails. Migrations are one transaction and a newer database is refused untouched. Input is ignored behind "Terminal too small". A loaded save is validated. A save from another version gets a message. The page shows a panic. Held back: `Run::validate` checks the map links, position, health and act, but not a node's `col` or `floor`, the deck, or what a room holds (section 6, risk 4). Only the first unreadable text is ever kept. The browser has no export or import.

## 5. Regressions since the review

**Behaviour and determinism: none found.**

Golden transcripts, `jj diff --from afeffba --to @` over `crates/harness/tests/golden/`:

| File               | Lines | Commit           | Said in the description?                                           |
| ------------------ | ----- | ---------------- | ------------------------------------------------------------------ |
| `witch.txt`        | 17    | `svnpryum` (R14) | no body; the backlog item names it. Only `½` to `half`, `×` to `x` |
| `quick_keeper.txt` | 1     | `otyqzwlz` (R41) | yes: "On pickup" to "Upon pickup"                                  |
| `cases.rs`         | +6    | `pozwrsnq` (R6)  | no body; `validate` after every step (a stronger test, as R6 asks) |
| the other 5 `.txt` | 0     |                  |                                                                    |
| all 7 `.cmds`      | 0     |                  |                                                                    |

`crates/tui/tests/effects.txt`, four commits:

| Commit           | Lines | Said?                                                                                                                        |
| ---------------- | ----- | ---------------------------------------------------------------------------------------------------------------------------- |
| `ovmzwuur` (R9)  | 349   | yes: save hashes only (intended reseed)                                                                                      |
| `xxsnnlso`       | 349   | yes: state hashes only (two new `Run` fields)                                                                                |
| `npzsnlop` (R23) | 349   | no body; it is the format change the item asks for                                                                           |
| `xqmzxtvq` (R36) | 112   | **no body.** Checked here: 111 removed lines are a bare `[save ms=N]`, one is a repeated `[clear]`; every added line is `[]` |

Also checked: `crates/art/data` is untouched; `Cargo.lock` moved only by the workspace version and one `rand_core` dependency line; the `Stream` enum is unchanged; `seed.rs` lost only two doc comment lines.

Smaller things that got worse:

1. **The gate can be red for no reason** (the `keys` race). The script is unchanged since the base, so this may be older than the backlog, but nobody reported it and the flake check now depends on it.
2. `#[allow]` count 5 to 28.
3. `app.rs` (+130 lines) and `combat.rs` (+120 lines) grew; they were the two most-collided files after `ui.rs`.
4. Three changes moved golden data with no body in the description (`svnpryum`, `npzsnlop`, `xqmzxtvq`), against the backlog's rule (now also in `AGENTS.md`). What moved was right each time.
5. Five doc lines over 100 columns in files a follow-up said it had wrapped.

## 6. Top 10 remaining risks

| #   | Risk                                                                                                                                                                                                                                                             | Where                                                                  | Effort |
| --- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------- | ------ |
| 1   | The browser `keys` test fails about one run in three in the sandbox. A fresh `nix flake check` is not trustworthy until it is fixed                                                                                                                              | `scripts/webkeys.py:129-136`                                           | S      |
| 2   | No CI. The gate runs when someone remembers, and a cached `nix flake check` runs nothing                                                                                                                                                                         | owner question 7                                                       | S      |
| 3   | Stored logs are never replayed by the product. `rules_rev` is written and no code acts on it beyond a flag; a log that no longer replays is found by nobody                                                                                                      | `crates/core/src/run/record.rs:384`; no `gloam-play verify`            | M      |
| 4   | `Run::validate` is shallow. A hand-edited save with a huge `col` or `floor` reaches `n.col as u16 * COL_STEP` (overflow panics in a debug build; a release build wraps and draws at a wrong place). Deck and room contents are not checked. Read, not reproduced | `crates/core/src/run.rs:371-404`, `crates/tui/src/view/map.rs:133-138` | S      |
| 5   | The frozen save is one fight in. A renamed field of `Rewards`, a shop, an event room or most log entries would pass the fixture test                                                                                                                             | `crates/middle/tests/fixtures/save_v8.json`                            | S      |
| 6   | No golden game reaches the gray-card offer or the random upgrade, the two rolls R9 reseeded. A future change to them moves no golden                                                                                                                             | `crates/harness/tests/golden/*.cmds`                                   | M      |
| 7   | The history list is not lazy: every open loads each run's deck and lines (SQLite has no cap on runs)                                                                                                                                                             | `crates/store/src/lib.rs:567-570`                                      | M      |
| 8   | Big shared files keep growing: `app.rs` 2,444, `combat.rs` 2,086, `combat/tests.rs` 5,396. These are where parallel agents collide                                                                                                                               | section 4, code health                                                 | M      |
| 9   | The web page is 7.88 MiB in one file, and a build from a working copy is always `-dirty`, so two builds can share a cache name and an old page can stay cached                                                                                                   | `flake.nix:65,179`                                                     | S      |
| 10  | Three performance changes have no measurement and the browser idle rule has no test (eight conditions in a closure). A wrong condition shows as a frozen page                                                                                                    | `crates/web/src/main.rs:245-252`                                       | S      |

Known and accepted by the owner, so not ranked: a Nerd Font is required, the terminal must be 150 x 40, 25 unused frames stay, Pallbearers rest.

## 7. How it was checked

- One background job ran gate rows 1 to 9 and 12 in order, each with its exit code and output kept. A second ran row 10 and the first run of row 11; a third ran row 11 five more times; row 13 ran in the foreground.
- The table in section 3 was filled by opening each cited file at the tip. Counts (files, lines, function lengths, fields, `#[allow]`) come from three small scripts kept outside the repository, with the logs, in the session scratch directory under `v5/` (safe to delete).
- Function lengths are from a scan for a `fn` line and the next `}` at the same indentation; one-line trait methods that it reported by mistake were discarded by hand.
- `unwrap()` and `expect()` in non-test code, counted up to the first `#[cfg(test)]` of each file: 2 and 17 (the review counted 20 and 17, by a method it does not give).
- Not done: the base was not built, so "since the review" for the flaky test is open. No mutation test was run: nothing was edited.
