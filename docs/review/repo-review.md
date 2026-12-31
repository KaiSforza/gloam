# Gloam: full repository review

Reviewed on 2026-12-31 at working copy `@` on top of `afeffba` ("feat: the Pin and Debt
statuses"). This is a read-only review: nothing but this file was created or changed.

It is written as a work backlog. Each recommendation in [the backlog][s10] is sized
so that a smaller model can do it alone, with the files, the steps and the check to run.

**Out of scope (not read):** `crates/gui`, `sts2ext/`, `docs/balance/`, `docs/superpowers/`.

**How to read the evidence:** `path:line` refers to the tree at the date above. Line numbers
drift; search for the quoted text if a line does not match.

## Contents

1. [Scores][s1]
2. [Architecture and layering][s2]
3. [Code health][s3]
4. [Correctness and determinism][s4]
5. [Tests][s5]
6. [Build, CI and tooling][s6]
7. [Performance][s7]
8. [Docs][s8]
9. [Content, data, UX and browser security][s9]
10. [Backlog][s10]
11. [Suggested order][s11]
12. [Do not touch][s12]
13. [Top 10 quick wins][s13]
14. [Questions for the owner][s14]
15. [The five most valuable changes][s15]

## 1. Scores

**Overall: 67 / 100.** A young code base (438 commits in about two weeks) with a clean
dependency graph, a spotless lint gate and 2,049 fast tests. It loses most of its points on
silent data loss paths, on run logs that are stored but never checked, and on a few very
large files that every change has to touch.

| Area                        | Score | What a 10 looks like                                      |
| --------------------------- | ----- | --------------------------------------------------------- |
| Architecture                | 7     | Rules of [architecture.md][arch] hold and are all tested  |
| Code health                 | 7     | No file over 1,000 lines, no function over 100            |
| Correctness and determinism | 6     | Every stored log replays; every format is versioned       |
| Tests                       | 7.5   | Every stored format pinned; goldens say what changed      |
| Build and tooling           | 6     | One command runs the full gate locally and in CI          |
| Performance                 | 6     | No work per mouse move; previews computed once per state  |
| Docs                        | 6     | Every claim true; an index; an `AGENTS.md`                |
| Content and data            | 8     | Registries generated or fully test-guarded                |
| Robustness                  | 5.5   | No input, save or resize can panic or lose a run silently |

Justification, two lines each:

- **Architecture 7.** Crate dependencies point one way and the compiler enforces it; the web
  build reuses the TUI cleanly. But `tui` holds 50 or more player sentences, `Session` owns
  UI state, and command dispatch is a fallthrough chain that hides unhandled commands.
- **Code health 7.** Zero `unsafe`, zero TODO, 5 `#[allow]`, clippy `-D warnings` and
  `cargo fmt --check` both clean. Against that: a 797-line function, a 9,511-line test file
  and about 100 spent scripts.
- **Correctness and determinism 6.** Seeded RNG streams, a codec fixture and a bot replay
  round trip are all there. But no production code replays a log, logs carry no rules
  version, and two RNG keys depend on presentation data.
- **Tests 7.5.** 2,049 tests in 19 s, with goldens, parity runs and input fuzzing. The
  weak spots are a hash-only golden, three harness suites that silently run zero tests
  without a feature flag, and no frozen save fixture.
- **Build and tooling 6.** The flake builds four packages and three checks. There is no CI
  definition in the repo, no fmt check, no wasm size work, and the dev shell
  lacks the `nu` and `python` that the scripts need.
- **Performance 6.** Fine for a terminal game today. Each input event, mouse moves included,
  clones and serialises the whole run, and each combat frame clones the fight several times.
- **Docs 6.** 71 claims checked: 44 true, 21 stale, 4 wrong, 2 unverifiable. Reference docs
  for cards, relics and enemies are accurate; the overview docs and the roadmap are not.
- **Content and data 8.** Every card, relic, enemy and status has art, is registered and is
  reachable, with tests that assert no placeholder is in use. Registries are kept by hand.
- **Robustness 5.5.** Storage errors are swallowed, an undecodable history is overwritten, a
  save from another version vanishes without a word, and keys act on a hidden screen when
  the terminal is too small.

### Measured facts

| Fact                                 | Value                                               |
| ------------------------------------ | --------------------------------------------------- |
| Rust files / lines                   | 596 / 95,835                                        |
| Tests (with `gloam-harness/tui`)     | 2,049 passed, 0 failed, 8 ignored, 18.8 s warm      |
| Tests (plain `--workspace`)          | 2,001 passed, 7 ignored, 13.7 s warm                |
| `cargo clippy ... -D warnings`       | exit 0                                              |
| `cargo fmt --all -- --check`         | exit 0, no diffs                                    |
| `unwrap` / `expect` in non-test code | 20 / 17                                             |
| `unsafe` / TODO, FIXME, HACK         | 0 / 0                                               |
| Lock file packages                   | 241 (143 in the workspace tree)                     |
| Release wasm                         | 3.34 MiB before `wasm-opt` (which is not run)       |
| Build directories                    | `target/` 43 GiB, `target-gui/` 14 GiB, web 1.9 GiB |

No clean build was timed: it would have rebuilt 43 GiB of artefacts. All times are warm.

## 2. Architecture and layering

### What is good

- **Direction of dependencies is clean.** `core` has no game crate above it; `middle` uses
  `core`; `tui`, `harness`, `store` and `web` use `middle`. `web` depends on `tui` with
  `default-features = false`. No cycle and no back edge was found.
- **One command surface.** Every front end goes through `Session::apply(Command)`
  (`crates/middle/src/session.rs:408`) and reads the screen back.
- **Effects, not I/O.** `middle` queues `Effect`s; the front end carries them out
  (`crates/middle/src/session/persist.rs:111`). This is what lets the browser and the
  terminal share all the rules.
- **The save checkpoint is sound.** `Session::snapshot` (`session.rs:298`) saves the run as
  it was before the fight; a reload restarts the fight with the same RNG.

### Findings

**A1. [architecture.md][arch] is out of date about the crates.** Line 3 says "Five crates".
The workspace has eight members (`Cargo.toml:3`): `art`, `core`, `middle`, `tui`, `harness`,
`store`, `web`, `browser-tests`. The diagram and the table omit `art`, `store`, `web` and
`browser-tests`.

**A2. The `tui` crate holds player-facing sentences.** The stated rule is that words live
in `middle` and glyphs in `tui`. At least 50 string literals in `tui/src/view` break it:

| File                                | Lines            | Example                            |
| ----------------------------------- | ---------------- | ---------------------------------- |
| `crates/tui/src/view/map.rs`        | 177-207, 388-457 | "The path is closed."              |
| `crates/tui/src/view/shop.rs`       | 538-577          | "Done here: one removal per shop." |
| `crates/tui/src/view/picker.rs`     | 52-69, 146       | picker prompts                     |
| `crates/tui/src/view/library.rs`    | 1116-1124        | library hints                      |
| `crates/tui/src/view/title.rs`      | 139-152          | title screen lines                 |
| `crates/tui/src/view/overlay.rs`    | 85-188           | overlay headings and hints         |
| `crates/tui/src/view/new_run.rs`    | 29-102           | new-run descriptions               |
| `crates/tui/src/view/quick_pool.rs` | 45-49            | quick-play instructions            |

The harness front end cannot show these, so the two front ends drift.

**A3. The glyph guard covers one crate.** `crates/middle/tests/no_glyphs.rs` scans only
`middle/src`. `core/src` is unguarded and has non-ASCII player text:
`keyword.rs:109,110,113` (U+2019), `card/mod.rs:320` (U+00D7, while `:365` uses `x`) and
`card/sporeglass.rs:10` (U+00BD).

**A4. Command dispatch hides unhandled commands.** `Session::do_command`
(`session.rs:447-462`) chains 13 handlers with `or_else`, each ending in `_ => None`, and
finishes with `unwrap_or_default()`. A new `Command` variant that nobody handles compiles
and silently does nothing.

**A5. `Session` and `App` are wide.** `Session` has about 40 fields and holds UI state
(tooltip, scroll, viewer, library, hover commands). `App` has about 22 public fields. Tests
reach into both, which is part of why `ui.rs` churns.

**A6. Two replay formats.** The harness keeps a `GameFile` of command text and replays all
of it on every `gloam-play` call. `core` keeps `Run.log` in a packed codec. Neither is
checked against the other.

**A7. Registries are hand-kept in four to seven places.** Adding a card means a new file
plus five to seven edits in `card/mod.rs` (`mod`, variant, `ALL` and its length, `spec`
arm, `REWARD_POOL` and its length), a count literal in `card/tests.rs:104` and an art file.
`spec()` is checked by the compiler; `ALL` is not.

**A8. Duplication across layers.**

| What                                | Where                                                   |
| ----------------------------------- | ------------------------------------------------------- |
| Carrying out effects                | `tui/src/main.rs:82` and `web/src/storage.rs:68`        |
| Run record to summary               | `middle/src/json_storage.rs:83` and `storage.rs:152`    |
| Four `buy_*_raw` functions          | `core/src/run.rs:717,742,765,791`                       |
| Five full `Rewards { .. }` literals | `core/src/run.rs` (no `Default` on `rewards.rs:176`)    |
| 28 identical `map_err`              | `core/src/run/record.rs:236-270`                        |
| Enemy animation tables              | five `tui/tests/enemy_animations_*.rs`                  |
| Golden game list                    | `scripts/golden.nu` and `harness/tests/golden/cases.rs` |

## 3. Code health

### Size by crate

| Crate           | Src files | Src lines | Test files | Test lines |
| --------------- | --------- | --------- | ---------- | ---------- |
| `core`          | 400       | 24,550    | 29         | 15,395     |
| `tui`           | 42        | 16,368    | 30         | 16,532     |
| `middle`        | 42        | 10,151    | 21         | 6,930      |
| `harness`       | 11        | 1,458     | 9          | 1,805      |
| `art`           | 3         | 615       | 2          | 388        |
| `web`           | 3         | 592       | 0          | 0          |
| `store`         | 1         | 520       | 1          | 432        |
| `browser-tests` | 1         | 1         | 1          | 98         |

Also: 324 TOML files (23k lines of art data), 98 `.nu` and 10 `.py` scripts.

### Top 25 Rust files by lines

| #   | File                                          | Lines | Kind |
| --- | --------------------------------------------- | ----- | ---- |
| 1   | `crates/tui/tests/ui.rs`                      | 9511  | test |
| 2   | `crates/core/src/combat/tests.rs`             | 5302  | test |
| 3   | `crates/tui/src/anim.rs`                      | 2400  | src  |
| 4   | `crates/tui/src/app.rs`                       | 2314  | src  |
| 5   | `crates/tui/src/anim/tests.rs`                | 2205  | test |
| 6   | `crates/core/src/combat.rs`                   | 1966  | src  |
| 7   | `crates/core/src/run/tests.rs`                | 1785  | test |
| 8   | `crates/core/src/card/mod.rs`                 | 1480  | src  |
| 9   | `crates/core/src/run.rs`                      | 1470  | src  |
| 10  | `crates/tui/src/widgets.rs`                   | 1302  | src  |
| 11  | `crates/tui/src/view/library.rs`              | 1173  | src  |
| 12  | `crates/middle/src/session/library_screen.rs` | 1150  | src  |
| 13  | `crates/tui/src/view/combat.rs`               | 1100  | src  |
| 14  | `crates/tui/src/view/mod.rs`                  | 989   | src  |
| 15  | `crates/harness/tests/play/cases.rs`          | 978   | test |
| 16  | `crates/middle/tests/screen_rules.rs`         | 927   | test |
| 17  | `crates/core/src/card/tests.rs`               | 878   | test |
| 18  | `crates/core/src/relic/mod.rs`                | 789   | src  |
| 19  | `crates/middle/tests/commands.rs`             | 763   | test |
| 20  | `crates/tui/src/widgets/tests.rs`             | 726   | test |
| 21  | `crates/tui/src/view/intro.rs`                | 708   | src  |
| 22  | `crates/tui/src/view/shop.rs`                 | 675   | src  |
| 23  | `crates/middle/src/library.rs`                | 670   | src  |
| 24  | `crates/core/src/run/relic_tests.rs`          | 645   | test |
| 25  | `crates/tui/src/view/menu.rs`                 | 643   | src  |

### Longest functions (non-test)

| Function          | Where                                     | Lines |
| ----------------- | ----------------------------------------- | ----- |
| `schedule_combat` | `crates/tui/src/anim.rs:1066`             | 797   |
| `entries`         | `crates/middle/src/session/entries.rs:15` | 364   |
| `enemy_palette`   | `crates/tui/src/widgets.rs:290`           | 328   |
| `draw` (shop)     | `crates/tui/src/view/shop.rs:180`         | 291   |
| `pages`           | `crates/tui/src/guide.rs:208`             | 200   |
| `draw_top_bar`    | `crates/tui/src/view/mod.rs:277`          | 189   |
| `run_effect`      | `crates/core/src/combat.rs:1448`          | 164   |
| (heading)         | `crates/tui/src/heading.rs:74`            | 160   |
| `draw_map`        | `crates/tui/src/view/map.rs:221`          | 155   |
| `finish_turn`     | `crates/core/src/combat.rs:1120`          | 147   |
| `on_click`        | `crates/tui/src/app.rs:2211`              | 103   |
| `on_key`          | `crates/tui/src/app.rs:1318`              | 96    |

`enemy_palette` is one `match` with an RGB set per `EnemyKind`: it is data written as code.

### Counts

| Item                        | Count | Notes                                                     |
| --------------------------- | ----- | --------------------------------------------------------- |
| `unwrap()` in non-test code | 20    | Mostly on values just checked                             |
| `expect()` in non-test code | 17    | For example `encounter/mod.rs:358,362,366,370`            |
| `unsafe`                    | 0     |                                                           |
| TODO / FIXME / HACK         | 0     |                                                           |
| `#[allow(...)]`             | 5     | 3x `too_many_arguments` at `combat.rs:355,381,405`        |
|                             |       | `view/combat.rs:37`; `large_enum_variant` `storage.rs:42` |
| Ignored tests               | 8     | 6 browser, `parity.rs` 1, `dump_frames` 1                 |
| `debug_assert!(false, ..)`  | 2     | `combat.rs:1436,1455`: silent no-op in release            |

### Churn

Of 438 commits, 162 touch `tui/tests/ui.rs`, 98 touch `tui/src/app.rs` and 83 touch
`core/src/combat.rs`. These three files are where parallel agents will collide.

### Magic numbers

- RNG stream offsets are bare literals spread over `run.rs`: `50_000` (`:276`), `20_000`
  (`:495`), `10_000` (`:566`, `:1164`), `70_000` (`:647`), `60_000` (`:1023`), `90_000`
  (`:1188`), `40_000` (`:1286`). No table says which ranges are taken.
- UI sizes are constants near the minimum: `quick_pool.rs:22-23` (148 x 38),
  `menu.rs:25-26` (100, 144), `new_run.rs:18` (104), `app.rs:231` (`HISTORY_ROWS = 28`).
- `log_codec.rs:160` caps a target index at 31 with no named constant.

### Scripts

121 tracked files under `scripts/`. About 100 are spent, broken or duplicate:

| Class         | Count | Members                                                        |
| ------------- | ----- | -------------------------------------------------------------- |
| Keep          | 7     | `browser_tests.py`, `browser_ctx.py`, `webkeys.py`,            |
|               |       | `webpersist.py`, `golden.nu`, `mdtable.nu`, `relics_list.nu`   |
| Keep+document | 8     | `balance.nu`, `balance_runs.nu`, `playtest_status.nu`,         |
|               |       | `idle-audit.nu`, `enemy-frame-sizes.nu`,                       |
|               |       | `enemy-frame-uncolor.nu`, `webshot.py`, `wrapmd.nu`            |
| Duplicate     | 5     | `md-align.nu`, `idle-measure-bosses.nu`, `sprite-color.nu`,    |
|               |       | `enemy-frame-color.nu`, `boss-color.nu`                        |
| One-off       | 8     | `boss-hits.nu`, `boss-idle.nu`, `gen-boss-frames.nu`,          |
|               |       | `golden-strip-check.nu`, `move-art.nu`, `move-ancient-art.nu`, |
|               |       | `playtest5_status.nu`, `ancient_render.py`                     |
| Broken        | 4     | `ancient_cells.py`, `ancient_parts.py`, `ancient_ruler.py`,    |
|               |       | `ancient_runs.py` (they parse a `const` that is gone)          |
| Spent groups  | 88    | `enemy-art/` (73 files), `elite_anims/` and its library (15)   |

Two of the spent scripts are dangerous to rerun: `enemy-art/export.nu` and
`move-ancient-art.nu` end with `save --force` on a Rust source file whose layout has since
changed, and `gen-boss-frames.nu` appends frames that already exist.

## 4. Correctness and determinism

### What is good

- RNG is one seeded `ChaCha8Rng` per named stream (`core/src/seed.rs:58-68`), so a draw in
  one system does not shift another.
- `seed/tests.rs` has golden values that will catch a change in the generator.
- `run/replay_tests.rs` plays a deterministic bot and checks that the log replays to the
  same run. `run/codec_tests.rs` has a byte fixture and a no-panic test on random bytes.
- `combat/tests.rs:1999` checks that random play conserves cards.

### Findings

**C1. Logs are stored but never replayed outside tests.** `Replayer`, `Run::replay` and
`Storage::run_log` have no production caller. A log that no longer replays is found by
nobody.

**C2. Records and logs carry no rules version.** `RunRecord`, the `run_log` table and the
log text (`2:<character>:<base64>`) store a codec version but not which build of the rules
made it. After any balance change an old log decodes fine and replays to a different game.

**C3. Two RNG keys depend on presentation data.**

```text
crates/core/src/run.rs:647   70_000 + self.fights * 100 + self.deck.len() as u32
crates/core/src/run.rs:1023  60_000 + self.history.len() as u32 + self.fights
```

`history` is the list of lines shown to the player. Adding or removing a history line
changes what a seed produces from that point on.

**C4. A `rand` bump changes every seed.** `seed.rs:68` uses `seed_from_u64` and `:150,155`
use `gen_range`; both are allowed to change between `rand` releases. The golden test will
catch it, which is the right guard, but the versions are not pinned (`Cargo.toml:13-14`).

`below(0)` and `range(lo > hi)` panic (`seed.rs:148` documents the first). All nine call
sites that pass a list length were read and each checks for an empty list first
(`combat.rs:1556,1621`, `quick.rs:36,41`, `combat/relic_fx.rs:81,95,156`,
`enemy/gutter_rat.rs:27`, `shop.rs:127`, `rewards.rs:140`). `shuffle` is hand-written so
that it does not depend on `rand` internals (`seed.rs:163-169`).

**C5. A save from another version is dropped without a word.** `SAVE_VERSION = 7`
(`middle/src/save.rs:11`). A mismatch reads as "no save" (`json_storage.rs:76`,
`store/src/lib.rs:319`, `storage.rs:133`). There is no migration, no message to the player
and no frozen save fixture, so an accidental format change is found only by a player.

**C6. An undecodable browser history is overwritten.**

```rust
// crates/middle/src/json_storage.rs:56
pub fn decode_history(text: &str) -> Vec<RunSummary> {
    match serde_json::from_str::<History>(text) {
        Ok(h) if h.version == HISTORY_VERSION => h.runs,
        _ => Vec::new(),
    }
}
```

`record` (`:178-218`) then writes the new list over the old text. One new required field on
`RunSummary` wipes every browser player's history on their next finished run.

**C7. A finished run can be lost silently.**

```rust
// crates/middle/src/storage.rs:83
Effect::Record(record) => {
    let _ = storage.record(&record);
}
```

A full disk, a locked database or a full `localStorage` quota loses the run. Nothing is
retried and nothing is shown. `:97` also turns a failed history read into an empty list.

**C8. SQLite migrations are not safe to interrupt.** `store/src/lib.rs:177-194` runs four
batches outside a transaction and then sets `user_version` to 4 unconditionally.

- A crash between `ALTER TABLE runs ADD COLUMN mode` (`:35`) and the version write makes
  the next start fail on a duplicate column.
- A database written by a newer build has its version set back to 4.
- There is no `busy_timeout` and no WAL, so a second running copy can fail writes, which C7
  then swallows.
- `runs()` (`:353`) loads every run's deck and lines each time. The `history` table is
  written and never read.

**C9. A dead enemy can die twice.** `Combat::hit_with` (`core/src/combat.rs:1692-1732`) has
no alive check. Hitting an enemy at 0 HP gives `hp_loss = 0`, `hp_left == 0`, and so a
second `EnemyDied` event, `kills += 1` and a second `on_enemy_died`. Callers mostly guard;
`incense/needle.rs:29` relies on its caller. Not known to be reachable today.

**C10. The log codec has two soft spots.**

- `log_codec.rs:160`: `(e as u8).saturating_add(1).min(31)` maps any target of 30 or more
  to 31, and `e as u8` wraps at 256. Harmless while fights have a handful of enemies.
- `log_codec.rs:479`: `Vec::with_capacity(n)` where `n` comes from the input. A crafted
  log inside the 8 MiB inflate limit (`:34`) can ask for hundreds of megabytes.
- A renamed `CardId`, `IncenseId` or `EncounterId` variant makes old logs and saves
  undecodable. No alias table and no frozen list of names exists.

**C11. Keys act on a hidden screen.** Below 150 x 40 the view draws "Terminal too small"
and clears click regions (`tui/src/view/mod.rs:99,258`), but `App::handle_event`
(`tui/src/app.rs:1279`) has no size check. `e`, Enter and digits still play.

**C12. A tampered browser save is trusted.** `gloam.run` in `localStorage` deserialises
straight into `Run`. An out-of-range `position` reaches `Map::node` (`core/src/map.rs:252`,
`&self.nodes[id]`) and panics. In the browser a panic is a dead page until storage is
cleared by hand.

**C13. Smaller items.**

- `status/mod.rs:351 Statuses::add` uses plain `+`. Only absurd stacks overflow; a debug
  build would panic, a release build would wrap.
- `combat.rs:1436,1455`: `debug_assert!(false)` means a wrong effect is a silent no-op in
  release.
- `Phase::Discarding` with an empty hand would wait for ever. Not reachable with today's
  cards (the only on-discard effects draw or give energy).
- `Ritual` adds Strength every enemy turn with no cap (`combat.rs:1227-1230`). This is a
  balance matter, not a bug, but it is the one unbounded number in a fight.

## 5. Tests

### Shape

| Suite                           | Tests | Time   | Notes                               |
| ------------------------------- | ----- | ------ | ----------------------------------- |
| `core` unit tests               | 910   | 0.25 s | Fast, in-crate                      |
| `tui/tests/ui.rs`               | 388   | 11.6 s | 60% of the wall time; one file      |
| Harness `golden_tui`, `parity`, | 48    | ~5 s   | Only with `--features`              |
| `play_tui`                      |       |        | `gloam-harness/tui`                 |
| Everything else                 | ~700  | ~2 s   | `middle`, `store`, `art`, the rest  |
| Browser (Playwright)            | 6     | n/a    | `#[ignore]`; run by the flake check |

### What is good

- Seven scripted games with full golden transcripts (about 420 KiB), run through both the
  session backend and the TUI backend (`parity`).
- `ui.rs:1590` has an input fuzzer with its own xorshift, so its runs are reproducible.
- `art` tests assert that no card, relic, enemy or status resolves to a placeholder
  (`tui/src/art/tests.rs:441-490`).
- `middle/tests/no_glyphs.rs` turns a layering rule into a test.

### Findings

**T1. Three harness suites run zero tests by default.** `harness/tests/parity.rs:15`,
`golden_tui.rs:4` and `play_tui.rs:4` are behind `#![cfg(feature = "tui")]`. Plain
`cargo test --workspace` reports them as passing with 0 tests. Only the flake check passes
the feature (`flake.nix:264`). Measured: 2,001 tests without it, 2,049 with it.

**T2. `tui/tests/effects.txt` is a hash golden.** Its 362 lines are `DefaultHasher` hashes
of the whole run as JSON, one per key press. Any change to how `Run` serialises rewrites
every line, and the diff says nothing about what changed. `DefaultHasher` is also not
promised to be stable across Rust releases.

**T3. `tui/tests/ui.rs` is 9,511 lines and 388 tests.** 37% of commits touch it. It mixes
rendering, mouse, keyboard, fuzzing and sprite size limits (`:5435-5453`).

**T4. No frozen fixtures for stored formats.** There is a byte fixture for the log codec,
but none for a save (`SavedRun` JSON), a history (`History` JSON) or a database from an
older schema version.

**T5. Registries are tested against themselves.** `card/tests.rs:99-108` compares `ALL`
with its own length. A variant left out of `ALL` passes.

**T6. Enemy animation tests copy data.** Five `tui/tests/enemy_animations_*.rs` files hold
hand-written tables of enemies and move hits that repeat `core` data.

**T7. Modules with no unit tests of their own** (covered only from integration tests):

- `tui/src/app.rs`, most of `tui/src/view/*`, `tui/src/main.rs` (argument parsing).
- `middle/src/session/*.rs`.
- `core/src/run/record.rs`, `core/src/effect.rs`, `core/src/combat/{mush,incense,relic_fx}.rs`.
- `web/src/main.rs` (key mapping, `use_covered_glyphs`) and `harness/src/{game,main,text}.rs`.

**T8. Sprite size limits live in the wrong place.** Enemy width and height limits are only
in `ui.rs:5435-5453` and only read the idle frame. `slag_beetle` animation frames reach 26
wide against a 23-wide idle; character poses reach 30 while only the portrait is held to 22.

## 6. Build, CI and tooling

### What exists

- `flake.nix` packages: `gloam`, `gloam-play`, `gloam-web`, `gloam-browser-tests`.
- `flake.nix` checks: `tests` (with the harness feature), `clippy`, `web-browser` (Linux).
- A dev shell with `clippy` and `rustfmt`.

### Findings

**B1. No CI definition in the repository.** There is no `.github/workflows`. `docs/web.md:138`
shows a `check.yml` as a sample only. The gate runs when someone remembers `nix flake check`.

**B2. No format check.** `cargo fmt --check` is clean today but nothing keeps it so: the
flake checks run tests and clippy only.

**B3. The dev shell cannot run the scripts.** `devShells.default` (`flake.nix:281-291`) has
neither `nushell` nor `python3`. All `nu scripts/...` calls rely on the host.

**B4. `build.rs` rebuilds the TUI on every change of head.** `crates/tui/build.rs:22-23`
watches `../../.git/HEAD` and `.git/refs/heads`. In a colocated jj repository these move
often, so the crate, and the 388-test `ui.rs` binary, relink for no code change.

**B5. No release profile.** `Cargo.toml:20-21` sets only `[profile.dev] opt-level = 1`.
The wasm is 3.34 MiB, `wasm-opt` is not run, and the file is inlined as base64 in one HTML
page (so about 4.5 MiB on the wire before compression).

**B6. Flake leftovers.**

- `flake.nix:2`: description says "Gloamspire".
- `flake.nix:88`: comment says `crates/web` is "its own workspace"; it is a root member.
- `flake.nix:252-253`: `apps.gloam-web-ts` hard-codes the address `100.64.0.8`.

**B7. Dependencies.** Duplicates in the lock file: `hashbrown` x3, `lru` x2, `syn` 2 and 3.
`ratzilla` is a git dependency pinned to rev `2f6f7eff`. `rand 0.8` is load-bearing for
seeds (see C4). No `cargo deny` or audit step.

**B8. Disk.** `target/` is 43 GiB with full debug info at `opt-level = 1`. Nothing prunes
it.

**B9. Repository oddities.** No `AGENTS.md` or `CLAUDE.md`. Tracked but odd:
`.agents/skills/jj-multi/SKILL.md` and `docs/superpowers/.gitignore`. `.gitignore` itself is
fine (`scripts/__pycache__` is ignored).

**B10. `scripts/golden.nu` repeats the game list** from `harness/tests/golden/cases.rs`. Add
a game in one place and the other goes stale.

## 7. Performance

Nothing here is a problem a player would notice today on a desktop. The items matter for
battery use in the browser, for slow terminals and for the 11.6 s UI test suite.

**P1. Every input event clones and serialises the run.** `App::handle_event`
(`tui/src/app.rs:1313`) calls `Session::after_input` (`middle/src/session/dialogs.rs:65`),
which calls `queue_save` (`session/persist.rs:57-72`), which boxes a full `snapshot()`:
deck, history and log. `run_effects_kept` (`middle/src/storage.rs:87`) then runs
`serde_json::to_string(&saved.run)` only to compare with the last save. A mouse move is an
input event.

**P2. One full redraw per event.** `tui/src/main.rs:101-116` draws, polls, handles one
event and loops. A mouse sweep is hundreds of full redraws; events are not coalesced.

**P3. Combat previews clone the fight several times per frame.**

| Call                      | Where                     | Cost per frame           |
| ------------------------- | ------------------------- | ------------------------ |
| `attacks_getting_through` | `core/src/combat.rs:738`  | 1 clone + enemy turn     |
| `intent_shown`            | `core/src/combat.rs:681`  | 1 clone per enemy        |
| `cost_after_a_play`       | `core/src/combat.rs:639`  | 1 clone per hand card    |
| Scratch `Buffer` per card | `tui/src/view/combat.rs`  | 1 buffer per hand card   |
| `finish_frame`            | `tui/src/view/mod.rs:798` | whole frame buffer clone |

With 10 cards and 3 enemies that is about 14 `Combat` clones per frame, 60 times a second
while animating. The same previews are used by `middle/src/play_text.rs:155,263`.

**P4. The browser never idles.** `web/src/main.rs:191-199` redraws on every animation
frame, runs `use_covered_glyphs` over the whole buffer each time and calls
`saves.flush` per frame (`:196`).

**P5. SQLite autosave uses default durability.** Each changed save is a full `fsync`. See
also C8 on `runs()` loading everything.

**P6. Test time.** `ui.rs` is 11.6 s of the 13.7 s plain run. P1 and P3 are part of it:
each simulated key clones and serialises the run.

## 8. Docs

### Accuracy

71 claims were checked against code: **44 true, 21 stale, 4 wrong, 2 unverifiable.**

The four wrong ones:

| Doc and line          | Claim                          | Code says                         |
| --------------------- | ------------------------------ | --------------------------------- |
| `docs/playing.md:324` | "There are no random events"   | 13 events exist                   |
| `docs/scoring.md:169` | Database in `tui/src/store.rs` | It is `crates/store/src/lib.rs`   |
| `docs/map.md:124-126` | No elites, bosses or treasure  | 53 enemy kinds; treasure is built |
| `docs/events.md:45`   | Hag: 15% HP for a 40% chance   | 100% (`knucklebone_hag.rs`)       |

Stale claims worth fixing first:

| Doc and line                   | Claim                        | Now                          |
| ------------------------------ | ---------------------------- | ---------------------------- |
| `docs/architecture.md:3,5-23`  | Five crates                  | Eight                        |
| `docs/architecture.md:86-87`   | `Storage` has 7 methods      | 8 (`run_log`)                |
| `docs/architecture.md:109,119` | All art lives in `tui`       | TOML in `crates/art/data`    |
| `docs/architecture.md:131`     | 27 play tests                | 32                           |
| `docs/map.md:116`              | "the save version is 2"      | 7                            |
| `docs/playing.md:319`          | "All art is placeholder"     | All art is drawn             |
| `docs/playing.md:196`          | Version example `v0.3.0`     | `0.4.0`                      |
| `docs/playing.md:118`          | Keyboard works everywhere    | Enemy details are mouse-only |
| `docs/design.md:9,119-122`     | One character; five events   | Three characters; 13 events  |
| `docs/art.md:73-74`            | Animator ignores hit markers | It does (`anim.rs:447`)      |
| `docs/events.md:97`            | `event_room.rs`              | `event_room/mod.rs`          |
| `docs/scoring.md:170`          | Victory screen in `app.rs`   | `view/menu.rs:295`           |

Reference docs are in good shape: every number checked in `cards.md`, `relics.md`,
`enemies.md`, `incense.md`, `scoring.md` (tables) and `quick-play.md` matched the code.

### Structure

- **No index.** The README links four docs. `docs/web.md`, `docs/gui.md`, `docs/ideas.md`,
  `docs/relic-counters.md` and all of `docs/artwork/` have no inbound link.
- **Drafts outweigh reference.** `biomes.md`, `relic-counters.md` and `ancients/*.md` are
  about 3,300 lines of unbuilt design; the docs of what exists are about 2,000.
- **Misleading titles.** `witch.md` is titled a draft but the Witch is built and `cards.md:8`
  cites it. `relic-ideas.md` says ideas but line 6 says all are built. `design.md` reads as
  current and is not.
- **Agent residue.** `ancients/beekeeper.md:4` mentions "agent 17"; `ancients/seamstress.md:3`
  says "on this date" with no date.

### Markdown form

- Inline links: 0. Every link in the docs is reference style, and all 100 local link targets
  resolve.
- `docs/enemies.md:1-3`: three blank lines before the first heading.
- Line length was not reviewed, at the owner's request.

### Proposed `AGENTS.md`

There is none. A cheaper model starting cold has to rediscover the gate, the layering rules
and the fragile files. Proposed content, about 60 lines:

1. **Gate** (the three commands in [the backlog][s10]).
2. **Crate map** (below).
3. **Rules:** words in `middle`, glyphs in `tui`; no I/O in `core` or `middle`; all
   randomness through `Seed::stream`.
4. **How to add a card, relic, enemy or status:** the edit list from A7.
5. **Goldens:** when and how to regenerate (`scripts/golden.nu`), and that a golden diff
   must be read, not just accepted.
6. **Do not touch** (section 12).
7. **Version control:** jj, not git.

Proposed crate map:

| Path                   | Role                           | May depend on           |
| ---------------------- | ------------------------------ | ----------------------- |
| `crates/core`          | Rules, RNG, run log; no I/O    | none                    |
| `crates/middle`        | Session, screens, player words | `core`                  |
| `crates/art`           | Sprite data (TOML)             | none                    |
| `crates/tui`           | Terminal UI, glyphs, animation | `core`, `middle`, `art` |
| `crates/store`         | SQLite `Storage`               | `core`, `middle`        |
| `crates/web`           | Browser front end (wasm)       | `core`, `middle`, `tui` |
| `crates/harness`       | `gloam-play`, goldens, bots    | `core`, `middle`        |
| `crates/browser-tests` | Playwright wrapper             | none                    |

Package names are `gloam-<directory>`, except `crates/tui`, whose package is `gloam`.

The "may depend on" column matches the `Cargo.toml` files today. `harness` also takes `tui`
as an optional dependency (feature `tui`), and `tui` takes `store` behind feature `native`.

## 9. Content, data, UX and browser security

### Content inventory

| Kind       | Count | Files, variants and `ALL` agree | Art present |
| ---------- | ----- | ------------------------------- | ----------- |
| Cards      | 110   | yes                             | 110 / 110   |
| Relics     | 84    | yes                             | 84 / 84     |
| Enemies    | 53    | yes                             | 53 / 53     |
| Encounters | 53    | yes                             | n/a         |
| Statuses   | 36    | yes                             | 36 / 36     |
| Incense    | 14    | yes                             | 14 / 14     |
| Events     | 13    | yes                             | n/a         |
| Ancients   | 3     | yes                             | 3 / 3       |
| Characters | 3     | yes                             | 3 / 3       |

No orphan file, no missing art, no placeholder in use, no empty description.

### Content findings

**D1. One elite can never be met.** `RESTING_ELITES` (`core/src/encounter/mod.rs:373-376`)
removes `Pallbearers` from `roll_elite`, the only elite roll. The enemy, its 10-frame sprite
and its library page stay. The comment says this is on purpose "for now".

**D2. 25 dead sprite frames.** All 16 elite and boss sprites carry one or two frames that
no animation names (for example `sexton`: breathe, blink; `lampwright`: flick, flick2).

**D3. Wording drift.**

- "Upon pickup" in four relics (`heartwood.rs:17`, `gilded_tooth.rs:15`, `tithe_chest.rs:15`,
  `bloodied_banner.rs:30`), "On pickup" in three (`masons_chisel.rs:16`, `smiths_anvil.rs:16`,
  `crucible.rs:15`).
- "fervour" and "Fervor" in one file (`enemy/charred_zealot.rs:18,25`).
- `card/mod.rs:339` can render "Full heal," with a trailing comma (not confirmed in play).
- `card/mod.rs:435` makes plurals by adding "s".

**D4. Stale code comments.** `card/mod.rs:823` and `:132-134` say curses come only from
events; enemies add Haze, Gnaw and Doubt. `encounter/mod.rs:101-111` files `ShadeAndWisp` and
`GolemAndImp` under the wrong ancient.

**D5. Ten card ids differ from their display names** (`FesteringCut` is "Septic Cut",
`RecklessDash` is "Wild Dash", and so on). Art files and docs go by id, players by name.
Renaming ids would break saves and logs (C10), so this needs an alias or stays as is.

**D6. Balance outliers** (for the owner, not for an agent to change):

| Item                        | Numbers                             | Why it stands out          |
| --------------------------- | ----------------------------------- | -------------------------- |
| Blood Price                 | 1 energy, 15 damage, lose 4 HP      | 2.5x the common median     |
| Pyre vs Lamp Swing          | 22+6 vs 23+10, both upgraded        | Common beats uncommon      |
| Flare, Trim Wick, Cold Rush | 0 cost, +1 energy                   | Free energy                |
| Chandelier + Wick Clippings | Draw N, gain N energy, uncapped     | Loops with the relic       |
| Rain Catcher (Witch only)   | Keeps 4 Block; Stillwater Pearl 12  | Same price, third the gain |
| Mortuary Bell               | Only exhausts Burn                  | No act 2 enemy adds Burn   |
| Keeper reward pool          | 22 cards (Haunter 29, Witch 26)     | Thinner pool               |
| Gravewarden elites          | 96-116 HP; two normals have 118-142 | Elites softer than normals |
| Boss pairs                  | Slag Titan +22% HP vs Ashen Tempest | Uneven act 3 bosses        |
| `ShadeAndWisp`              | 21-28 HP in the normal pool         | Below every easy fight     |

### Accessibility and UX

**U1. A Nerd Font is required and there is no fallback.** All 135 icons and the room,
intent, pile and gold glyphs are private-use code points (`tui/src/icons.rs:13-44`). There
is no ASCII mode. Without the font, map nodes and statuses are identical boxes.

**U2. No `NO_COLOR` handling.** Every colour is `Color::Rgb`; a 16-colour terminal gets
whatever its emulator approximates.

**U3. Colour is the only cue in six places.**

| What                       | Where                                |
| -------------------------- | ------------------------------------ |
| Card rarity                | `tui/src/widgets.rs:868-869`         |
| Unplayable or unaffordable | `tui/src/widgets.rs:852-858,937-945` |
| Modified damage or block   | `tui/src/widgets.rs:768-774`         |
| Discounted cost            | `tui/src/widgets.rs:896-897`         |
| Attack fully blocked       | `tui/src/view/combat.rs:559-560`     |
| Buff versus debuff         | `tui/src/theme.rs:153-171`           |

The palette also has three near-identical reds (`theme.rs:9,13,17`).

**U4. Enemy details are mouse-only.** `app.rs:496` says so in a comment. An enemy's name,
intent text and status meanings cannot be reached from the keyboard during a fight.

**U5. A hard 150 x 40 minimum** (`tui/src/lib.rs:25-26`), with layouts fixed near that size
that do not grow on a larger terminal. See also C11.

**U6. Silent truncation.** No ellipsis is used anywhere: `widgets/button.rs:61`,
`view/shop.rs:612` (names cut at 19), `view/combat.rs:282`.

**U7. Papercuts.**

- `tui/src/icons.rs:32`: a garbled line with the cog glyph assigned twice in a comment.
- `tui/src/icons.rs:20`: the Stunned intent is the Debian logo glyph.
- `tui/src/icons.rs:13-43`: raw private-use characters mixed with `\u{..}` escapes; the raw
  ones are invisible in most editors and diffs.
- `view/combat.rs:574`: the debuff intent is purple while debuffs elsewhere are red.
- `widgets.rs:952-959`: a name that wraps to two lines loses its `+`.
- 19 glyphs are shared between a relic and a status or incense.

### Browser and save security

The threat model is small: a single-player game, no server, no accounts. The realistic
risks are a broken page for one player and data loss, not theft.

**S1. Unchecked save.** See C12: a hand-edited `gloam.run` can panic the page.

**S2. Service worker caches everything.** `crates/web/sw.js:4` has a fixed
`CACHE = "gloam-v1"`. `:23-26` puts every fetched response in the cache with no
`response.ok`, method or origin check. An error page served once is kept, old entries are
never dropped, and a new build cannot evict the old cache because the name never changes.

**S3. No Content-Security-Policy** in `crates/web/index.html`. The page inlines its script
and wasm, so a strict policy needs `'unsafe-inline'` and `'wasm-unsafe-eval'`, but
`default-src 'self'` with those two would still block foreign loads.

**S4. `inner_html` in the DOM backend.** The pinned `ratzilla` sets `inner_html` to each
cell's symbol (`src/backend/dom.rs:354` at rev `2f6f7ef`). A cell is one grapheme, so no tag
fits. Low risk; worth a note in case cells ever carry longer strings.

**S5. No explicit panic hook in `gloam-web`.** `rg panic crates/web/src/main.rs` finds
nothing. Whether `ratzilla` installs `console_error_panic_hook` was not verified. Either
way the player sees a frozen page with no message.

**S6. Shared origin storage.** Keys `gloam.run`, `gloam.history` and `gloam.log.<id>` are
shared with anything else on the same origin, and there is no export or import. A cleared
browser profile loses everything.

**S7. Page behaviour.** `index.html:7` sets `user-scalable=no` (blocks pinch zoom, an
accessibility fault). `index.html:48` steals focus on a 250 ms `setInterval`.

**S8. Typo.** `crates/web/src/storage.rs:53` has the doc comment text `page'"'"'s`, a shell
quoting artefact.

## 10. Backlog

### How to use it

- One recommendation is one change (one jj change, one review).
- **The gate.** Run all three before and after; every one must pass:

```nu
nix develop -c cargo fmt --all -- --check
nix develop -c cargo clippy --workspace --all-targets -- -D warnings
nix develop -c cargo test --workspace --features gloam-harness/tui
```

- Expected today: 2,049 passed, 0 failed, 8 ignored.
- **Effort:** S is under an hour, M is half a day, L is more than a day or needs splitting.
- **Goldens.** If a change alters golden transcripts on purpose, regenerate with
  `nu scripts/golden.nu`, read the diff, and say in the change description what moved.
  If a recommendation says "no golden change" and a golden moves, stop: the change is wrong.
- **Parallel-safe with** lists what can be done at the same time without merge conflicts.
  "Any" means it touches no shared file.

### Index

| ID  | Pri | Title                                              | Effort |
| --- | --- | -------------------------------------------------- | ------ |
| R1  | P0  | Do not kill a dead enemy twice                     | S      |
| R2  | P0  | Stop swallowing storage errors                     | M      |
| R3  | P0  | Never overwrite an undecodable history             | S      |
| R4  | P0  | Make SQLite migrations atomic and forward-safe     | S      |
| R5  | P0  | Ignore input while the terminal is too small       | S      |
| R6  | P0  | Validate a loaded save before using it             | M      |
| R7  | P0  | Bound the log decoder's allocation                 | S      |
| R8  | P0  | Stamp records and logs with a rules version        | M      |
| R9  | P0  | Take presentation data out of RNG keys             | M      |
| R10 | P1  | Make command dispatch exhaustive                   | M      |
| R11 | P1  | Split `tui/tests/ui.rs` into modules               | M      |
| R12 | P1  | Split `schedule_combat`                            | M      |
| R13 | P1  | Move player sentences from `tui` to `middle`       | L      |
| R14 | P1  | Guard `core` text against non-ASCII                | S      |
| R15 | P1  | One effect runner for both front ends              | S      |
| R16 | P1  | `Rewards: Default` and one shop purchase helper    | S      |
| R17 | P1  | Name the RNG stream offsets                        | S      |
| R18 | P1  | Turn `enemy_palette` into a table                  | M      |
| R19 | P1  | Split `entries` and the shop `draw` by screen part | M      |
| R20 | P1  | Move UI state out of `Session` into one sub-struct | L      |
| R21 | P2  | Run the harness TUI tests by default               | S      |
| R22 | P2  | Frozen fixtures for save, history and id names     | M      |
| R23 | P2  | Make `effects.txt` readable                        | M      |
| R24 | P2  | Test that every variant is in its `ALL`            | S      |
| R25 | P2  | One data-driven enemy animation test               | M      |
| R26 | P2  | Unit tests for web keys and CLI arguments          | S      |
| R27 | P2  | Replay stored logs as a check                      | M      |
| R28 | P2  | Stop `build.rs` rebuilding on every head move      | S      |
| R29 | P2  | Add a fmt check; fix the dev shell and flake       | S      |
| R30 | P2  | Shrink the wasm                                    | M      |
| R31 | P2  | Delete spent scripts; add `scripts/README.md`      | M      |
| R32 | P2  | Fix wrong and stale doc claims                     | S      |
| R33 | P2  | Add `AGENTS.md` and a docs index                   | S      |
| R34 | P2  | Pin the RNG crates and add a dependency check      | S      |
| R35 | P2  | Harden the service worker and the page             | S      |
| R36 | P3  | Save only when the run changed                     | M      |
| R37 | P3  | Compute combat previews once per state             | M      |
| R38 | P3  | Let the browser idle                               | S      |
| R39 | P3  | Keyboard inspection of enemies                     | M      |
| R40 | P3  | Non-colour cues and `NO_COLOR`                     | M      |
| R41 | P3  | Content tidy: comments, wording, dead frames       | S      |
| R42 | P3  | SQLite: WAL, busy timeout, lazy `runs()`           | S      |
| R43 | P3  | Harden small panic and overflow edges in `core`    | S      |

### P0: bugs, determinism, data loss

#### R1. Do not kill a dead enemy twice

- **Why:** C9. A hit on an enemy at 0 HP emits a second `EnemyDied`, counts a second kill
  and runs `on_enemy_died` again (relic and status triggers fire twice).
- **Where:** `crates/core/src/combat.rs:1692-1732` (`hit_with`).
- **Change:**
  1. Add a test in `crates/core/src/combat/tests.rs`: set an enemy's HP to 0, call the
     smallest public path that hits it again, assert `kills` and the `EnemyDied` count do
     not change. Watch it fail.
  2. In `hit_with`, read whether the target enemy was alive (`hp > 0`) before the damage.
  3. Run the death branch only if it was alive before and `hp_left == 0`.
  4. Leave the `Damage` event and the player branch untouched.
- **Accept:** the gate; the new test passes; **no golden change**.
- **Risk:** low. If a golden moves, some path was relying on the double death: stop and
  report it, do not regenerate.
- **Effort:** S. **Depends on:** none. **Parallel-safe with:** all but R37.

#### R2. Stop swallowing storage errors

- **Why:** C7. A failed `record` loses a finished run with no trace; a failed `runs()`
  shows an empty history.
- **Where:** `crates/middle/src/storage.rs:75-101`; callers `crates/tui/src/main.rs:82` and
  `crates/web/src/storage.rs:68`.
- **Change:**
  1. Give `Kept` a second field: a list of `RunRecord`s that failed to store.
  2. In `Effect::Record`, on `Err` push the record on that list instead of dropping it.
  3. At the start of each `run_effects_kept` call, retry the list in order; keep what
     still fails.
  4. Return the last error text alongside the history (a small struct instead of
     `Option<Vec<RunSummary>>`), so a front end can show it.
  5. In `Effect::LoadHistory`, on `Err` return no history rather than an empty one.
  6. In both front ends, pass the error text to the app as a one-line notice (reuse an
     existing notice or log line; do not design a new widget).
  7. Tests in `crates/middle/src/storage.rs` with a `Storage` that fails once: the record
     is stored on the second call; a failed load leaves the old history.
- **Accept:** the gate; new tests pass; no golden change.
- **Risk:** medium. Do not change the order of effects (`persist.rs:64` warns about it).
  No save format change.
- **Effort:** M. **Depends on:** none. **Parallel-safe with:** all but R15, R36.

#### R3. Never overwrite an undecodable history

- **Why:** C6. One incompatible field wipes every browser player's run history.
- **Where:** `crates/middle/src/json_storage.rs:56-61` and `record` at `:178-218`.
- **Change:**
  1. Make `decode_history` return `Result<Vec<RunSummary>, ()>`-like: empty text is
     `Ok(empty)`, a decode failure or a version mismatch is `Err`.
  2. In `record`, on `Err` first copy the old text to a new key `gloam.history.bak` (only
     if that key is empty), then continue with an empty list.
  3. Add `#[serde(default)]` to every `RunSummary` field that can have a sensible default,
     so adding a field later does not fail the decode.
  4. Tests: garbage text is backed up before the first write; a summary without an
     optional field still decodes.
- **Accept:** the gate; new tests pass.
- **Risk:** low. Reads of today's stored histories must still succeed: add one fixture
  string copied from a real `gloam.history` value (see R22).
- **Effort:** S. **Depends on:** none. **Parallel-safe with:** all but R22.

#### R4. Make SQLite migrations atomic and forward-safe

- **Why:** C8. A crash mid-migration bricks the database; a newer database is downgraded.
- **Where:** `crates/store/src/lib.rs:177-194`.
- **Change:**
  1. If `version > VERSION`, return an error ("database is from a newer Gloam") and do not
     write. Check how `crates/tui/src/main.rs` treats a store error and make sure the game
     still starts without a store.
  2. Wrap all batches and the `user_version` write in one transaction.
  3. Set `user_version` only when it rose.
  4. Do **not** edit the text of `SCHEMA`, `SAVED_SCHEMA`, `MODE_SCHEMA` or `LOG_SCHEMA`.
  5. Tests in the same file: open a version-3 database twice; open one with
     `user_version = 99` and get the error with the version left at 99.
- **Accept:** the gate; new tests pass.
- **Risk:** low. Only touches open-time code.
- **Effort:** S. **Depends on:** none. **Parallel-safe with:** all but R8, R42.

#### R5. Ignore input while the terminal is too small

- **Why:** C11. Keys play the game behind the "Terminal too small" message.
- **Where:** `crates/tui/src/app.rs:1279` (`handle_event`); `crates/tui/src/view/mod.rs:99`.
- **Change:**
  1. Add a private `too_small: bool` to `App`, set by the view where it already branches
     on the size (`view/mod.rs:99`).
  2. At the top of `handle_event`, if `too_small`, return. Let Ctrl-C through (see how
     `upgrade_pop_input` at `app.rs:697-705` lets it pass) so the game can still be quit.
  3. Add a test in `crates/tui/tests/ui.rs` next to the existing too-small test: draw at
     100 x 30, send Enter, draw at 150 x 40, assert the screen is unchanged.
- **Accept:** the gate; the new test fails before the change and passes after.
- **Risk:** low. The web build shares this path; run
  `nix build .#checks.x86_64-linux.web-browser` if available.
- **Effort:** S. **Depends on:** none. **Parallel-safe with:** all but R11 (same test file).

#### R6. Validate a loaded save before using it

- **Why:** C12 and S1. A damaged or edited save panics instead of reading as "no save".
- **Where:** new `Run::validate` in `crates/core/src/run.rs`; callers
  `crates/middle/src/json_storage.rs:74`, `crates/store/src/lib.rs:304-325`,
  `crates/middle/src/storage.rs:133`.
- **Change:**
  1. Add `pub fn validate(&self) -> Result<(), String>` on `Run`. Check at least:
     `position` and every visited node id are inside `map.nodes`; `hp` is within
     `0..=max_hp`; `act` is a real act; pending shop and reward indices are in range.
  2. Call it in one place both stores go through (add a helper in
     `crates/middle/src/save.rs`, for example `SavedRun::checked`), and treat `Err` as no
     save.
  3. Tests: a valid snapshot passes; a snapshot with `position` out of range is refused
     and does not panic.
  4. Do not change any serialised field.
- **Accept:** the gate; new tests pass; no golden change.
- **Risk:** low to medium. Too strict a check would refuse good saves: run the seven
  golden games through `validate` at every step in a test.
- **Effort:** M. **Depends on:** none. **Parallel-safe with:** all but R22.

#### R7. Bound the log decoder's allocation

- **Why:** C10. A length read from the input sizes an allocation.
- **Where:** `crates/core/src/run/log_codec.rs:479` and `:160`.
- **Change:**
  1. Replace `Vec::with_capacity(n)` with a capacity capped by the bytes left to read.
  2. In `target` (`:160`), add `debug_assert!(e < 31)` and a named constant for 31.
  3. Add a case to `run/codec_tests.rs`: a header claiming a huge count with a short body
     returns `Err` quickly.
  4. Do not change any byte the encoder writes.
- **Accept:** the gate; the existing byte fixture test passes unchanged.
- **Risk:** low if step 4 is respected.
- **Effort:** S. **Depends on:** none. **Parallel-safe with:** any.

#### R8. Stamp records and logs with a rules version

- **Why:** C2. Without it, an old log cannot be told from a broken one.
- **Where:** `crates/core/src/score.rs:400` (`RunRecord`); `crates/middle/src/save.rs:35,122`
  (`RunSummary`, `RunLog`);
  `crates/store/src/lib.rs` (a version-5 migration); `crates/middle/src/json_storage.rs`.
- **Change:**
  1. Add `pub const RULES_VERSION: &str = env!("CARGO_PKG_VERSION");` in `gloam-core`.
  2. Add `rules: String` with `#[serde(default)]` to the record and summary types.
  3. Store: add `RULES_SCHEMA` (`ALTER TABLE runs ADD COLUMN rules TEXT NOT NULL DEFAULT ''`),
     apply it at `version < 5`, raise `VERSION` to 5.
  4. Fill the field where a record is built (`session/persist.rs:23`, `record_run`).
  5. Tests: an old history JSON without `rules` decodes with an empty string; a version-4
     database migrates.
- **Accept:** the gate; new tests pass.
- **Risk:** medium: a schema change. Do R4 first so the migration is atomic. Ask the owner
  (question 1) whether the crate version is the right stamp.
- **Effort:** M. **Depends on:** R4. **Parallel-safe with:** all but R3, R22, R42.

#### R9. Take presentation data out of RNG keys

- **Why:** C3. A new history line changes what a seed rolls.
- **Where:** `crates/core/src/run.rs:647` and `:1023`.
- **Change:**
  1. **Get the owner's answer to question 2 first.** This changes outcomes for every seed.
  2. Add a counter field on `Run` (for example `rolls: u32`, `#[serde(default)]`) that is
     incremented at each of the two call sites.
  3. Key the two streams on `fights` and that counter instead of `history.len()` and
     `deck.len()`.
  4. Bump `SAVE_VERSION` (the meaning of a saved run changes).
  5. Regenerate goldens and `tui/tests/effects.txt`; state in the description that this is
     an intended reseed.
- **Accept:** the gate after regeneration; a new test shows that pushing a history line
  does not change the next gray-card offer.
- **Risk:** high. Rewrites all goldens, invalidates in-progress saves and old logs. Do it
  alone, not alongside any other gameplay change.
- **Effort:** M. **Depends on:** owner approval; R8 (so old logs are told apart).
  **Parallel-safe with:** nothing that touches goldens.

### P1: structure

#### R10. Make command dispatch exhaustive

- **Why:** A4. An unhandled `Command` variant is silently ignored.
- **Where:** `crates/middle/src/session.rs:447-462` and the 13 `apply_*` functions.
- **Change:**
  1. Add one function `fn owner(cmd: &Command) -> Handler` with an exhaustive `match` and
     **no** wildcard arm, where `Handler` is a private enum with one variant per `apply_*`.
  2. In `do_command`, `match owner(&cmd)` and call exactly that handler.
  3. Where a command is handled by more than one function today (the chain falls through
     on `None`), keep that order explicitly in the match arm. Find these by temporarily
     logging which handler returned `Some` while running the test suite.
  4. Keep each `apply_*` body as is; only their wildcard arms may become `unreachable!`
     in a later change, not this one.
- **Accept:** the gate; **no golden change**; adding a dummy variant to `Command` locally
  fails to compile (try it, then remove it).
- **Risk:** medium. The fallthrough order is behaviour. The harness goldens and
  `middle/tests/commands.rs` are the safety net.
- **Effort:** M. **Depends on:** none. **Parallel-safe with:** all but R20.

#### R11. Split `tui/tests/ui.rs` into modules

- **Why:** T3. 9,511 lines, touched by 37% of commits: the main merge-conflict source.
- **Where:** `crates/tui/tests/ui.rs`.
- **Change:**
  1. Create `crates/tui/tests/ui/main.rs` holding the shared helpers (`seed`, `render_at`,
     `render`, key and mouse helpers, the fuzz `Rng`) as `pub(crate)` in a `common` module.
  2. Move tests into sibling modules by the section comments already in the file (for
     example `combat.rs`, `map.rs`, `shop.rs`, `library.rs`, `mouse.rs`, `fuzz.rs`,
     `sprites.rs`). Aim for no module over 1,000 lines.
  3. Keep **one** test binary (`tests/ui/main.rs` with `mod` lines), so link time does not
     multiply.
  4. Pure move: no test body changes, no renames.
- **Accept:** the gate; `cargo test -p gloam --test ui` reports the same 388 tests.
- **Risk:** low, but it conflicts with every open change that touches `ui.rs`. Do it when
  no other agent is in that file.
- **Effort:** M. **Depends on:** none. **Parallel-safe with:** nothing touching `ui.rs`
  (R5, R25).

#### R12. Split `schedule_combat`

- **Why:** One 797-line function turns every combat event into animation.
- **Where:** `crates/tui/src/anim.rs:1066`.
- **Change:**
  1. Find the top-level `match` on the event inside the function.
  2. Extract each arm of more than about 20 lines into a private method on the same type,
     named for the event (`schedule_damage`, `schedule_draw`, and so on).
  3. Pass shared locals (the clock cursor, anchors) through one small context struct
     rather than many arguments.
  4. No behaviour change; no timing constant changes.
  5. Optionally move the extracted methods to `crates/tui/src/anim/schedule.rs`.
- **Accept:** the gate; `crates/tui/src/anim/tests.rs` (2,205 lines) passes unchanged; no
  function in `anim.rs` over 150 lines.
- **Risk:** medium: the order in which the clock cursor advances is behaviour. The
  animation tests are thorough.
- **Effort:** M. **Depends on:** none. **Parallel-safe with:** all but changes to `anim.rs`.

#### R13. Move player sentences from `tui` to `middle`

- **Why:** A2. The harness front end cannot show text that lives in `tui`.
- **Where:** the eight files in the A2 table.
- **Change:** one file per change, in this order: `map.rs`, `shop.rs`, `picker.rs`,
  `overlay.rs`, `new_run.rs`, `title.rs`, `library.rs`, `quick_pool.rs`.
  1. For each literal sentence, add a function in the matching `middle` module (next to
     the existing text for that screen) that returns the `String`.
  2. Call it from the view; keep layout, colour and glyphs in `tui`.
  3. Leave key-hint fragments that are built from glyphs in `tui`.
  4. After the last file, add a test like `no_glyphs.rs` in `crates/tui/tests/` that fails
     on a string literal of four or more words in `tui/src/view` (with an allow list).
- **Accept:** the gate per file; rendered goldens unchanged (the sentences are the same).
- **Risk:** low per file. `ui.rs` tests assert on these strings, so they catch a typo.
- **Effort:** L in total, S per file. **Depends on:** none.
  **Parallel-safe with:** each file is independent of the others; not with R19 (`shop.rs`).

#### R14. Guard `core` text against non-ASCII

- **Why:** A3. Three files in `core` carry characters the `middle` guard forbids.
- **Where:** `crates/core/src/keyword.rs:109,110,113`; `crates/core/src/card/mod.rs:320`;
  `crates/core/src/card/sporeglass.rs:10`; new `crates/core/tests/no_glyphs.rs`.
- **Change:**
  1. Copy `crates/middle/tests/no_glyphs.rs` to `crates/core/tests/`, pointed at
     `core/src`, with the same three allowed marks.
  2. Replace U+2019 with `'`, U+00D7 with `x` (as `:365` already does) and U+00BD with
     "half".
  3. Regenerate goldens if card text appears in them, and read the diff: only those
     characters may change.
- **Accept:** the gate; the new test passes.
- **Risk:** low. Golden text may move by a few characters; tooltip fit tests
  (`tui/src/widgets/tests.rs:297,447,647`) will catch a line that now overflows.
- **Effort:** S. **Depends on:** none. **Parallel-safe with:** all but golden-changing work.

#### R15. One effect runner for both front ends

- **Why:** A8. `save_runs` and `Saves::flush` do the same job twice.
- **Where:** `crates/tui/src/main.rs:82-95`; `crates/web/src/storage.rs:68`;
  `crates/middle/src/json_storage.rs:83` and `crates/middle/src/storage.rs:152`.
- **Change:**
  1. Add to `middle` one function that takes `&mut Session` (or what both call sites
     share), `&mut dyn Storage` and `&mut Kept`, takes the effects, runs them and hands the
     history back to the session.
  2. Call it from both front ends; delete the two copies.
  3. Make `MemoryStorage::runs` and `json_storage::summarize` share one conversion.
- **Accept:** the gate; browser tests pass (`nix flake check` on Linux).
- **Risk:** low.
- **Effort:** S. **Depends on:** R2 if both are planned (do R2 first).
  **Parallel-safe with:** all but R2, R36.

#### R16. `Rewards: Default` and one shop purchase helper

- **Why:** A8. Five full struct literals and four near-identical purchase functions.
- **Where:** `crates/core/src/rewards.rs:175-176`; `crates/core/src/run.rs:717-817`.
- **Change:**
  1. Derive or implement `Default` for `Rewards` (all `None` or empty).
  2. Replace the five literals with `Rewards { field: .., ..Default::default() }`.
  3. Extract what `buy_card_raw`, `buy_relic_raw`, `buy_gray_raw` and `buy_incense_raw`
     share (index check, price check, gold and `spent` update) into one private helper.
  4. Do not add or remove a serde attribute.
- **Accept:** the gate; no golden change; `effects.txt` unchanged.
- **Risk:** low. If `effects.txt` changes, serialisation moved: revert.
- **Effort:** S. **Depends on:** none. **Parallel-safe with:** all but R9, R17.

#### R17. Name the RNG stream offsets

- **Why:** Magic numbers; nobody can see which index ranges are free.
- **Where:** `crates/core/src/run.rs:276,495,566,647,1023,1164,1188,1286`;
  `crates/core/src/seed.rs`.
- **Change:**
  1. Add a `mod keys` in `seed.rs` with one named `const` per literal, each with a comment
     giving the range it can span.
  2. Use the constants at the eight call sites. **Values must not change.**
  3. Add a test listing each range and asserting no two overlap within one `Stream`.
- **Accept:** the gate; `seed/tests.rs` golden values and all goldens unchanged.
- **Risk:** low if values are copied exactly.
- **Effort:** S. **Depends on:** none. **Parallel-safe with:** all but R9, R16.

#### R18. Turn `enemy_palette` into a table

- **Why:** A 328-line `match` of RGB values is data.
- **Where:** `crates/tui/src/widgets.rs:290-617`.
- **Change:**
  1. Move the function to a new `crates/tui/src/art/palette.rs`.
  2. Keep the exhaustive `match` on `EnemyKind` (it makes a new enemy a compile error) but
     have each arm return a `const` palette defined in a table above it.
  3. No colour value changes.
- **Accept:** the gate; rendered goldens unchanged; `widgets.rs` under 1,000 lines.
- **Risk:** low.
- **Effort:** M (mostly mechanical). **Depends on:** none. **Parallel-safe with:** all but
  edits to `widgets.rs`.

#### R19. Split `entries` and the shop `draw` by screen part

- **Why:** 364 and 291 lines in one function each.
- **Where:** `crates/middle/src/session/entries.rs:15`; `crates/tui/src/view/shop.rs:180`.
- **Change:**
  1. In `entries`, extract one private function per `Screen` arm.
  2. In shop `draw`, extract one function per region (wares, gray shelf, relics, incense,
     removal, receipt).
  3. Two separate changes, one per file. Pure moves.
- **Accept:** the gate; no golden change.
- **Risk:** low.
- **Effort:** M. **Depends on:** none. **Parallel-safe with:** all but R13 (`shop.rs`).

#### R20. Move UI state out of `Session` into one sub-struct

- **Why:** A5. About 40 fields; rules state and view state are mixed.
- **Where:** `crates/middle/src/session.rs` (the struct) and `session/*.rs`.
- **Change:**
  1. List the fields that are not needed to resume a run (tooltip, scroll offsets, viewer,
     library state, hover).
  2. Move them into `pub struct Ui { .. }` held as `session.ui`.
  3. Update uses; no logic change.
  4. Split into two or three changes by field group if the diff exceeds about 400 lines.
- **Accept:** the gate; no golden change.
- **Risk:** medium: wide mechanical diff; conflicts with everything in `middle/src/session`.
- **Effort:** L. **Depends on:** R10 landed first. **Parallel-safe with:** nothing in
  `middle/src/session`.

### P2: tests, tooling, CI, docs

#### R21. Run the harness TUI tests by default

- **Why:** T1. 48 tests are skipped by a plain `cargo test`.
- **Where:** new `.cargo/config.toml`; `crates/harness/Cargo.toml`; `README.md`.
- **Change:**
  1. Add an alias: `t = "test --workspace --features gloam-harness/tui"`.
  2. Document `cargo t` in the README and in `AGENTS.md` (R33).
  3. Consider `required-features = ["tui"]` on the three `[[test]]` targets so they are
     listed as skipped rather than as "0 passed".
- **Accept:** `nix develop -c cargo t` reports 2,049 passed.
- **Risk:** none.
- **Effort:** S. **Depends on:** none. **Parallel-safe with:** any.

#### R22. Frozen fixtures for save, history and id names

- **Why:** T4, C5, C10. A format change should fail a test, not a player's save.
- **Where:** new files under `crates/middle/tests/fixtures/`; new test
  `crates/middle/tests/formats.rs`; new test in `crates/core/src/run/codec_tests.rs`.
- **Change:**
  1. Generate one `SavedRun` JSON mid-run from a fixed seed and commit it as
     `save_v7.json`. Test: it decodes, and re-encodes to the same JSON value.
  2. Same for a `History` JSON with two runs.
  3. Commit a text file with the serialised name of every `CardId`, `RelicId`, `EnemyKind`,
     `EncounterId`, `IncenseId`, `StatusId` and `EventId`. Test: every name in the file
     still deserialises (names may be added, never removed or renamed).
  4. Put a comment at the top of each fixture: "if this fails, bump `SAVE_VERSION` or add
     an alias; do not regenerate".
- **Accept:** the gate; renaming one card id locally makes the test fail.
- **Risk:** none (tests only).
- **Effort:** M. **Depends on:** none; do before R8 and R9 so they show up as diffs.
  **Parallel-safe with:** all but R3, R6, R8.

#### R23. Make `effects.txt` readable

- **Why:** T2. A hash says that something changed, never what.
- **Where:** `crates/tui/tests/effects.rs` and `effects.txt`.
- **Change:**
  1. Replace the `DefaultHasher` of the run JSON with a short stable line per key press:
     effect kind plus a few fields (floor, HP, gold, deck size, fights).
  2. Regenerate the file once.
  3. Keep the regeneration method described at the top of `effects.rs`.
- **Accept:** the gate; a one-field change to a run alters only the lines for that field.
- **Risk:** low; the test gets slightly weaker (it no longer covers every field). R22
  covers the format.
- **Effort:** M. **Depends on:** R22. **Parallel-safe with:** all but R9.

#### R24. Test that every variant is in its `ALL`

- **Why:** T5, A7. `ALL` is hand-kept and only checked against its own length.
- **Where:** `crates/core/src/{card,relic,enemy,encounter,status,incense,event_room}/tests.rs`.
- **Change:**
  1. For each id enum add a private `fn ordinal(self) -> usize` written as an exhaustive
     `match` (the compiler then forces an arm for a new variant).
  2. Test: the set of `ordinal` over `ALL` is exactly `0..ALL.len()`, and `ALL.len()`
     equals the number of arms (keep the count as a `const` next to the match).
  3. Test: every `REWARD_POOL`, `GRAY` and `OFFERABLE` entry is in `ALL` and appears once.
- **Accept:** the gate; removing one entry from `ALL` locally fails a test.
- **Risk:** none.
- **Effort:** S. **Depends on:** none. **Parallel-safe with:** any.

#### R25. One data-driven enemy animation test

- **Why:** T6, T8. Five files copy `core` data; size limits read only the idle frame.
- **Where:** `crates/tui/tests/enemy_animations_{act1,act2,act3,elites,bosses}.rs`;
  `crates/tui/tests/ui.rs:5435-5453`.
- **Change:**
  1. Write one `enemy_animations.rs` that loops over `EnemyKind::ALL` and derives the
     expected moves and hit counts from the enemy's `core` definition.
  2. Keep any expectation that cannot be derived in one small table with a comment.
  3. Move the sprite size limits there and apply them to **every** frame, not only idle.
     If a current sprite fails (see T8: `slag_beetle`), record it in an allow list with
     its real size rather than editing art.
  4. Delete the five old files.
- **Accept:** the gate; the new test covers all 53 kinds (assert the count).
- **Risk:** low. Do not edit sprite TOML.
- **Effort:** M. **Depends on:** none. **Parallel-safe with:** all but R11.

#### R26. Unit tests for web keys and CLI arguments

- **Why:** T7. Two input parsers have no tests.
- **Where:** `crates/web/src/main.rs` (key mapping, `use_covered_glyphs` at `:256`);
  `crates/tui/src/main.rs:53-63`.
- **Change:**
  1. Extract the argument parsing in `tui/src/main.rs` into a function that takes a slice
     of strings and returns a struct or an error; test `--seed`, `-s`, `-a`,
     `--no-animations`, `--db`, `-h` and an unknown flag.
  2. Add `--version` printing the crate version and the `GLOAM_REV` stamp.
  3. In `web`, make the key mapping a pure function and test the keys named in
     `docs/web.md`.
  4. List `-s` and `-h` in the README options table.
- **Accept:** the gate; the new tests pass on the native target.
- **Risk:** low. Web code must still build for wasm: `nix build .#gloam-web`.
- **Effort:** S. **Depends on:** none. **Parallel-safe with:** all but R15, R28.

#### R27. Replay stored logs as a check

- **Why:** C1. The log is written by every run and verified by none.
- **Where:** `crates/harness/tests/` (new test); optionally `crates/harness/src/main.rs`.
- **Change:**
  1. New test: for each of the seven golden games, play it, take `Run.log`, replay it with
     `Run::replay`, and assert the result equals the final run.
  2. Optionally add `gloam-play verify <db>` that replays each stored log with a matching
     rules version (R8) and reports mismatches.
- **Accept:** the gate; the new test passes for all seven games.
- **Risk:** it may find real replay bugs. Report them; do not weaken the test.
- **Effort:** M. **Depends on:** R8 for the optional command.
  **Parallel-safe with:** any.

#### R28. Stop `build.rs` rebuilding on every head move

- **Why:** B4. Needless relinks of the largest test binary.
- **Where:** `crates/tui/build.rs:20-23`.
- **Change:**
  1. Keep `rerun-if-env-changed=GLOAM_REV` (the flake sets it).
  2. Drop the two `rerun-if-changed=../../.git/...` lines; without `GLOAM_REV`, stamp
     the build as `dev`.
  3. Check what the title screen and `docs/playing.md:196` show for a dev build and
     adjust the doc.
- **Accept:** `cargo build -p gloam` twice with a `jj new` in between rebuilds nothing.
- **Risk:** dev builds no longer show a commit id. Ask the owner if that matters.
- **Effort:** S. **Depends on:** none. **Parallel-safe with:** all but R26.

#### R29. Add a fmt check; fix the dev shell and flake leftovers

- **Why:** B2, B3, B6.
- **Where:** `flake.nix`.
- **Change:**
  1. Add a `fmt` check to `checks` running `cargo fmt --all -- --check`.
  2. Add `nushell` and `python3` to `devShells.default`, so `nu scripts/...` works inside
     `nix develop`.
  3. Fix `flake.nix:2` (description says "Gloamspire") and `:88` (stale comment).
  4. Replace the hard-coded `100.64.0.8` (`:252-253`) with an environment variable that
     defaults to `127.0.0.1` (see owner question 9).
- **Accept:** `nix flake check` passes; `nix develop -c nu --version` works.
- **Risk:** low. Commit before running nix; never use a `path:` flake reference.
- **Effort:** S. **Depends on:** none. **Parallel-safe with:** all but R30, R34.

#### R30. Shrink the wasm

- **Why:** B5. 3.34 MiB unoptimised, inlined as base64.
- **Where:** `Cargo.toml` (profiles); `flake.nix` (`gloam-web` build).
- **Change:**
  1. Add `[profile.web]` inheriting `release` with `opt-level = "s"`, `lto = true`,
     `codegen-units = 1`, `strip = true`, `panic = "abort"`.
  2. Build `gloam-web` with that profile.
  3. Run `wasm-opt -Os` (from `binaryen`) on the result in the flake.
  4. Record the size before and after in `docs/web.md`.
- **Accept:** browser tests pass; the wasm is measurably smaller (expect 30% or more).
- **Risk:** medium. `panic = "abort"` changes what a panic looks like in the browser: do
  R35 step 5 in the same change or first.
- **Effort:** M. **Depends on:** none. **Parallel-safe with:** all but R29.

#### R31. Delete spent scripts; add `scripts/README.md`

- **Why:** About 100 of 121 files are spent, broken or duplicate; three can damage source
  files if rerun.
- **Where:** `scripts/` (see the table in section 3).
- **Change:**
  1. **Get the owner's answer to question 6 first.**
  2. Delete the 4 broken and 8 one-off scripts and `md-align.nu`,
     `idle-measure-bosses.nu`.
  3. Merge the three colourers into `enemy-frame-color.nu` (the superset); update
     `docs/art.md:181`.
  4. Delete `scripts/enemy-art/` and `scripts/elite_anims/` with `elite-anims-lib.nu`,
     unless the owner says the `.txt` sources in `enemy-art/anim/` are still the source of
     truth for those 11 sprites.
  5. Regenerate nothing: `docs/artwork/enemy-redesign.md` stays as a frozen record.
  6. Write `scripts/README.md`: one row per kept script with its purpose and a usage line.
  7. Replace `for .. in` loops in kept scripts with `each`.
- **Accept:** `rg -l "scripts/" docs flake.nix crates` shows no reference to a deleted
  file; `nix flake check` passes.
- **Risk:** low; history keeps everything.
- **Effort:** M. **Depends on:** owner approval. **Parallel-safe with:** all but R29.

#### R32. Fix wrong and stale doc claims

- **Why:** Section 8: 4 wrong and 21 stale claims.
- **Where:** the two tables in section 8.
- **Change:**
  1. Fix the four wrong claims. For `events.md:45`, the code is the truth unless the owner
     says otherwise (question 5).
  2. Rewrite `architecture.md:3-23` with the eight-crate table from section 8.
  3. Fix each row of the stale table.
  4. Retitle `witch.md` (it is reference now) and `relic-ideas.md`; add a line at the top
     of `design.md`: "historical; see the docs index for what is built".
  5. Remove the agent residue in `ancients/beekeeper.md:4` and `seamstress.md:3` (these
     are uncommitted drafts: check with the owner before touching them).
  6. Remove the three blank lines at the top of `docs/enemies.md`.
- **Accept:** each corrected claim cites a `path:line` that a reviewer can check; all
  links still resolve.
- **Risk:** none.
- **Effort:** S. **Depends on:** none. **Parallel-safe with:** all but R33.

#### R33. Add `AGENTS.md` and a docs index

- **Why:** B9 and section 8. Nothing tells an agent the gate, the rules or the fragile files.
- **Where:** new `AGENTS.md`; new `docs/README.md`; `README.md`.
- **Change:**
  1. Write `AGENTS.md` from the outline in section 8, under 100 lines.
  2. Write `docs/README.md` with three lists: reference (what is built), drafts (not
     built), history (`design.md`, `artwork/`).
  3. Link `docs/README.md` from the README.
- **Accept:** every doc under `docs/` (outside the skipped directories) is linked from the
  index; all links resolve.
- **Risk:** none.
- **Effort:** S. **Depends on:** R32 is better first. **Parallel-safe with:** all but R32.

#### R34. Pin the RNG crates and add a dependency check

- **Why:** C4, B7. `Cargo.toml:13-14` asks for `rand = "0.8"` and `rand_chacha = "0.3"`.
  A routine `cargo update` or a bump to `rand 0.9` can change what `gen_range` and
  `seed_from_u64` return, which reseeds every run, every golden and every stored log.
- **Where:** `Cargo.toml:13-14`; `crates/core/src/seed.rs:68,150,155`; `flake.nix` (checks).
- **Change:**
  1. Read the exact versions in `Cargo.lock` and pin them with `=` in `Cargo.toml`
     (for example `rand = "=0.8.5"`), with a comment: "seeds depend on this; see
     `seed/tests.rs`".
  2. Add a doc comment on `Rng::below` and `Rng::range` naming `seed/tests.rs golden_values`
     as the guard.
  3. Extend `golden_values` if it does not already cover all four of: `below`, `range`,
     `shuffle` and one `stream_n` derivation. Add cases only; do not change existing ones.
  4. Add a `deny` check to the flake running `cargo deny check bans sources` (these two
     need no network) with a `deny.toml` that allows the one git source (`ratzilla`) and
     warns on duplicate versions.
- **Accept:** the gate; `Cargo.lock` is unchanged by step 1 (`jj diff Cargo.lock` is
  empty); no golden change.
- **Risk:** low. If `Cargo.lock` moves, the pin is wrong: revert and read the lock again.
- **Effort:** S. **Depends on:** none. **Parallel-safe with:** all but R29, R30.

#### R35. Harden the service worker and the page

- **Why:** S2, S3, S5, S7, S8.
- **Where:** `crates/web/sw.js`; `crates/web/index.html`; `crates/web/src/main.rs`;
  `crates/web/src/storage.rs:53`.
- **Change:**
  1. In `sw.js`, cache a response only if `response.ok`, the method is GET and the URL is
     same-origin.
  2. Put the build revision in the cache name (the flake can substitute it), so a new
     build drops the old cache through the existing `activate` handler (`:15`).
  3. Add a `Content-Security-Policy` meta tag: `default-src 'self'`, with
     `'unsafe-inline'` and `'wasm-unsafe-eval'` for scripts as the inlined build needs.
  4. Remove `user-scalable=no` from `index.html:7` unless a browser test depends on it.
  5. Install a panic hook in `web/src/main.rs` that writes the message into the page.
  6. Fix the comment at `storage.rs:53` to read "the page's storage".
- **Accept:** all six browser tests pass (`nix flake check` on Linux); the page works
  offline after one load.
- **Risk:** medium: a too-strict policy blanks the page. The browser tests are the check.
- **Effort:** S. **Depends on:** none. **Parallel-safe with:** all but R30.

### P3: later

#### R36. Save only when the run changed

- **Why:** P1. A snapshot and a JSON encode per mouse move.
- **Where:** `crates/middle/src/session/dialogs.rs:65`; `session/persist.rs:57-72`;
  `crates/middle/src/storage.rs:86-91`.
- **Change:**
  1. Add a private change counter on `Session`, incremented in `apply` when a command
     returned events or changed the screen.
  2. In `queue_save`, skip when the counter equals the one at the last queued save.
  3. Keep the `kept` comparison as the second line of defence.
  4. Test: 100 calls of `after_input` with no command queue one save, not 100.
- **Accept:** the gate; `effects.txt` unchanged in effect order; `ui.rs` runs faster (note
  the time before and after).
- **Risk:** medium: a missed increment loses a save. `parity.rs` compares effects with and
  without `after_input`.
- **Effort:** M. **Depends on:** R2, R15. **Parallel-safe with:** all but those.

#### R37. Compute combat previews once per state

- **Why:** P3. About 14 `Combat` clones per frame.
- **Where:** `crates/core/src/combat.rs:639,681,738`; `crates/tui/src/view/combat.rs`;
  `crates/middle/src/play_text.rs:155,263`.
- **Change:**
  1. Add one `Combat::preview(&self) -> Preview` that clones once, simulates the enemy
     turn once and returns intents, attacks getting through and per-card costs.
  2. Cache the `Preview` in the session keyed by a counter that `Combat` bumps on every
     mutation.
  3. Switch the three call sites to read from it.
- **Accept:** the gate; no golden change.
- **Risk:** medium: a stale cache shows wrong intents. Keep a debug assertion that
  compares against a fresh computation in tests.
- **Effort:** M. **Depends on:** R1. **Parallel-safe with:** all but edits to `combat.rs`.

#### R38. Let the browser idle

- **Why:** P4. Redraw, glyph pass and flush on every animation frame.
- **Where:** `crates/web/src/main.rs:191-199`.
- **Change:**
  1. Skip the draw when no animation is playing and no input arrived since the last frame.
  2. Call `saves.flush` only after input, not per frame.
  3. Run `use_covered_glyphs` only on frames that were drawn.
- **Accept:** browser tests pass; CPU use on an idle tab drops (note the numbers).
- **Risk:** low to medium: a missed redraw looks like a frozen screen.
- **Effort:** S. **Depends on:** none. **Parallel-safe with:** all but R35.

#### R39. Keyboard inspection of enemies

- **Why:** U4. Enemy names, intent text and status meanings are mouse-only.
- **Where:** `crates/tui/src/app.rs:65-74,496-505`.
- **Change:**
  1. Add an "inspect" key that cycles `HoverTarget` through the player, each enemy, relics
     and incense, reusing the tooltip that the mouse already shows.
  2. Esc leaves inspect mode.
  3. Add the key to the guide and to `docs/playing.md`; correct line 118.
- **Accept:** the gate; a new `ui.rs` test reaches an enemy tooltip without mouse events.
- **Risk:** low. Needs an owner decision on the key (question 11).
- **Effort:** M. **Depends on:** R11 preferred. **Parallel-safe with:** all but `app.rs`
  work.

#### R40. Non-colour cues and `NO_COLOR`

- **Why:** U1, U2, U3.
- **Where:** `crates/tui/src/widgets.rs:852-897`; `crates/tui/src/theme.rs`;
  `crates/tui/src/icons.rs`.
- **Change:**
  1. Rarity: a letter (C, U, R) beside the diamond at `widgets.rs:868`.
  2. Modified numbers: an up or down arrow, or `+`/`-`, beside the value.
  3. Honour `NO_COLOR` in `theme.rs` by mapping the palette to the terminal default plus
     bold and dim.
  4. Separate change: an ASCII icon table chosen by an option, for terminals without a
     Nerd Font.
- **Accept:** the gate; card fit tests pass (`widgets/tests.rs:297,447,647`).
- **Risk:** medium: every rendered golden with a card changes. Regenerate and review.
- **Effort:** M per step. **Depends on:** owner decision (question 8).
  **Parallel-safe with:** all but golden-changing work.

#### R41. Content tidy: comments, wording, dead frames

- **Why:** D2, D3, D4, U7.
- **Where:** `crates/core/src/card/mod.rs:132-134,823`;
  `crates/core/src/encounter/mod.rs:101-111`; the seven relic files in D3;
  `crates/core/src/enemy/charred_zealot.rs:18`; `crates/tui/src/icons.rs:20,32`.
- **Change:**
  1. Fix the two stale comments.
  2. Pick "On pickup" or "Upon pickup" (question for the owner; default to the majority,
     "Upon pickup") and apply it; update `docs/relics.md`.
  3. Pick "fervor" or "fervour".
  4. Fix the garbled comment at `icons.rs:32`; write every glyph in `icons.rs` as a
     `\u{..}` escape with the glyph name in a comment.
  5. Separate change, with owner approval: remove the 25 unreferenced frames from the 16
     elite and boss sprites.
- **Accept:** the gate; goldens change only in the reworded phrases.
- **Risk:** low. Step 5 edits art TOML by hand: `idle_budget.rs` and the animation tests
  must still pass.
- **Effort:** S. **Depends on:** none. **Parallel-safe with:** all but golden-changing work.

#### R42. SQLite: WAL, busy timeout, lazy `runs()`

- **Why:** C8, P5.
- **Where:** `crates/store/src/lib.rs:177-194,353`.
- **Change:**
  1. Set `journal_mode = WAL`, `synchronous = NORMAL` and `busy_timeout = 2000` at open.
  2. Make `runs()` select only the columns the history list shows; load decks and lines
     for one run on demand.
  3. Either read the `history` table somewhere or stop writing it (owner question 12).
- **Accept:** the gate; store tests pass; a second process opening the same file does not
  error.
- **Risk:** low. WAL adds `-wal` and `-shm` files next to the database: mention it in
  `docs/scoring.md`.
- **Effort:** S. **Depends on:** R4. **Parallel-safe with:** all but R4, R8.

#### R43. Harden small panic and overflow edges in `core`

- **Why:** C4, C13. None is reachable in normal play today; each is one careless caller
  away from a panic or a silent wrong result.
- **Where:** `crates/core/src/seed.rs:149-156`; `crates/core/src/status/mod.rs:351`;
  `crates/core/src/combat.rs:1436,1455`; `crates/core/src/map.rs:252`.
- **Change:**
  1. `Rng::below(0)`: keep the panic in debug (`debug_assert!(n > 0)`) and return 0 in
     release **without drawing**, so no RNG stream shifts for valid input.
  2. `Rng::range`: `debug_assert!(lo <= hi)`; in release swap the bounds.
  3. `Statuses::add`: use `saturating_add`.
  4. `combat.rs:1436,1455`: keep the `debug_assert!(false)` and add a combat log line or
     an `Event` in release, so a wrong effect is visible rather than a silent no-op.
  5. Add `Map::get(id) -> Option<&Node>` next to `node` and use it wherever the id comes
     from a save or from input (R6 covers the save path).
  6. One test per item.
- **Accept:** the gate; `seed/tests.rs golden_values` unchanged; **no golden change**.
- **Risk:** low if step 1 never draws for `n == 0` and draws exactly as before otherwise.
  Any golden change means an RNG draw moved: revert.
- **Effort:** S. **Depends on:** R34 (guards in place first). **Parallel-safe with:** all
  but R1, R9, R17.

## 11. Suggested order

Three lanes can run in parallel. Within a lane, go top to bottom.

| Step | Lane A: data safety     | Lane B: rules and structure | Lane C: tooling, docs |
| ---- | ----------------------- | --------------------------- | --------------------- |
| 1    | R22 (fixtures first)    | R1                          | R21                   |
| 2    | R3                      | R7                          | R32                   |
| 3    | R4                      | R17                         | R33                   |
| 4    | R2                      | R24                         | R34, then R29         |
| 5    | R6                      | R14                         | R28                   |
| 6    | R15                     | R10                         | R31 (after owner)     |
| 7    | R8                      | R16                         | R35                   |
| 8    | R27                     | R5, then R11                | R30                   |
| 9    | R42                     | R12, R18, R19, R25          | R26                   |
| 10   | R36                     | R13 (per file), R23         | R38                   |
| Last | R9 (alone, after owner) | R20, R37, R39, R40, R41     | R43                   |

Rules of thumb:

- Do R22 before anything that could change a stored format, so the change shows up.
- Do R11 at a quiet moment: it conflicts with every change to `ui.rs`.
- Do R9 alone. It rewrites every golden.
- Never run two golden-changing changes (R9, R14, R40, R41) in parallel.

## 12. Do not touch

These are fragile. Change them only as part of a recommendation that names them.

| What                                             | Why                                         |
| ------------------------------------------------ | ------------------------------------------- |
| `crates/core/src/seed.rs` hashing and streams    | Any change reseeds every run and golden     |
| `rand` and `rand_chacha` versions                | `gen_range`, `seed_from_u64` may change     |
| `Stream` variant order; RNG offsets in `run.rs`  | Same; see R17 for the only safe edit        |
| Order of RNG draws in `combat.rs`, `finish_turn` | One moved draw shifts everything after      |
| `crates/core/src/run/log_codec.rs` byte layout   | Stored logs must keep decoding              |
| Serialised names of id enums and `Run` fields    | Saves and logs break (see R22)              |
| `SAVE_VERSION` (`middle/src/save.rs:11`)         | A bump discards every in-progress save      |
| `SCHEMA` strings in `crates/store/src/lib.rs`    | Shipped migrations must stay as shipped     |
| Effect order in `session/persist.rs`             | Front ends rely on it (`:63-64`)            |
| `crates/harness/tests/golden/*.txt`              | Only via `scripts/golden.nu`; read the diff |
| `crates/tui/tests/effects.txt`                   | Same; a full rewrite means the format moved |
| `play_text` output format                        | Bots and goldens parse it                   |
| `crates/art/data/**/*.toml`                      | Hand-drawn; budgets are tested              |
| `crates/tui/src/icons.rs` raw glyphs             | Private-use glyphs are invisible in editors |
| `ratzilla` git rev in `Cargo.toml`               | The web backend depends on its internals    |
| `flake.lock`                                     | Modified in the working copy by the owner   |
| `docs/ancients/*.md`, `docs/biomes.md`,          | Uncommitted owner drafts in `@`             |
| `docs/relic-counters.md`                         |                                             |
| `crates/gui`, `sts2ext/`                         | Out of scope; separate workspaces           |

## 13. Top 10 quick wins

Each is under 30 minutes and touches one or two files.

| #   | Change                                         | Where                                  |
| --- | ---------------------------------------------- | -------------------------------------- |
| 1   | "Five crates" to the eight-crate table         | `docs/architecture.md:3-23`            |
| 2   | Drop two false "known gaps" lines              | `docs/playing.md:319,324`              |
| 3   | Correct the two file paths                     | `docs/scoring.md:169-170`              |
| 4   | Save version 2 to 7; drop stale gaps           | `docs/map.md:116,124-126`              |
| 5   | Cap `Vec::with_capacity(n)` (R7 step 1)        | `crates/core/src/run/log_codec.rs:479` |
| 6   | Alive check before the death branch (R1)       | `crates/core/src/combat.rs:1724`       |
| 7   | `cargo t` alias with the harness feature (R21) | `.cargo/config.toml`                   |
| 8   | Fix description, stale comment                 | `flake.nix:2,88`                       |
| 9   | Fix the shell-quoting typo in a doc comment    | `crates/web/src/storage.rs:53`         |
| 10  | Delete the four broken `ancient_*.py` scripts  | `scripts/`                             |

## 14. Questions for the owner

1. **Are run logs meant to be replayed** (bug reports, verification, sharing)? If yes, R8
   and R27 matter and the crate version may not be a fine enough stamp. If no, the log
   table and codec could go.
2. **Is a seed promised to give the same run across versions?** R9 breaks that once to make
   it more stable afterwards. If seeds are per-version anyway, R9 is cheap.
3. **Is losing an in-progress run on a `SAVE_VERSION` bump acceptable?** If not, a message
   to the player or a migration path is needed.
4. **Are the Pallbearers resting for good?** If so, should the library still list them?
5. **Knucklebone Hag, "Give blood":** the code gives the relic every time; `events.md:45`
   says 40%. Which is intended?
6. **May about 100 spent scripts be deleted?** In particular: are the `.txt` files in
   `scripts/enemy-art/anim/` still the source for 11 sprites, or is the TOML edited by hand
   now?
7. **Where should CI run?** There is no workflow file. The remote host decides its shape.
8. **Are 150 x 40 and a Nerd Font firm requirements?** Or is an ASCII fallback wanted?
9. **Is `100.64.0.8` in the flake intended to stay?** It looks like one machine's address.
10. **Should the browser offer save export and import?** Today a cleared profile loses all.
11. **Which key should inspect enemies** (R39)?
12. **Is the `history` table for something planned?** It is written and never read.
13. **Should dev builds show a commit id** on the title screen (R28 removes it)?

## 15. The five most valuable changes

1. **Stop losing data silently (R2, R3, R4).** Three small changes close the paths where a
   finished run, a whole history or a database is lost without a message.
2. **Freeze the stored formats in tests, then stamp them (R22, R8, R27).** After this, a
   change that breaks saves or logs fails a test instead of a player.
3. **Make command dispatch exhaustive (R10).** It turns the most likely future bug, a new
   command that does nothing, into a compile error.
4. **Split the two giant files (R11, R12).** `ui.rs` and `schedule_combat` are where
   parallel agents collide; splitting them is mechanical and unblocks everything else.
5. **Give agents a map and a full gate (R21, R33, R32, R29).** An `AGENTS.md`, true
   overview docs and one command that runs every test make each later task cheaper.

[arch]: ../architecture.md
[s1]: #1-scores
[s2]: #2-architecture-and-layering
[s3]: #3-code-health
[s4]: #4-correctness-and-determinism
[s5]: #5-tests
[s6]: #6-build-ci-and-tooling
[s7]: #7-performance
[s8]: #8-docs
[s9]: #9-content-data-ux-and-browser-security
[s10]: #10-backlog
[s11]: #11-suggested-order
[s12]: #12-do-not-touch
[s13]: #13-top-10-quick-wins
[s14]: #14-questions-for-the-owner
[s15]: #15-the-five-most-valuable-changes
