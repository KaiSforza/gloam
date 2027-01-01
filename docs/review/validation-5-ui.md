# Validation 5 (UI): front ends, session layer, tooling and docs at the tip

Validator: agent 78. A fresh review of the tree as it is at `nxoompyk` ("bump the version to
0.5.0"), not of a batch of diffs. Nothing was changed but this file.

## How it was checked

- By reading only: the files, `grep`, and read-only `jj log` and `jj diff`. No cargo, no nix,
  no test was run (agent 76 runs the gate). Every finding below is "by reading" unless it
  names a recorded file as evidence (`effects.txt`).
- The sources of `ratzilla` and `naersk` are outside the repository and were not read. Two
  findings depend on them and say so (U1, U4).
- Skipped as asked: `crates/gui`, `sts2ext`, `docs/balance`, `docs/superpowers`.
- In the tables, a path that starts with `tui/`, `web/`, `middle/`, `core/`, `harness/` or
  `store/` is under `crates/`.

## Scores

| Area                                | Score  | Why                                             |
| ----------------------------------- | ------ | ----------------------------------------------- |
| (a) Terminal front end (`tui`)      | 7.5/10 | Clean split; modifiers ignored; a guard hole    |
| (a) Browser front end (`web`)       | 7.5/10 | Hardening is sound; two edges in keys and panic |
| (b) Session and screens (`middle`)  | 8/10   | Routing exhaustive; handlers and fights are not |
| (c) Build, flake, tooling           | 7.5/10 | Pins and checks hold; clippy misses a feature   |
| (d) Docs (README, index, reference) | 7/10   | 30 of 40 claims hold; one wrong about saves     |
| (d) `AGENTS.md` for a fresh agent   | 6.5/10 | Two commands lead astray; five rules missing    |

No P0 and no P1. Ten P2 and twelve P3.

## Findings

| ID  | Sev | Eff | Where                               | Problem                                |
| --- | --- | --- | ----------------------------------- | -------------------------------------- |
| U1  | P2  | S   | `tui/src/app.rs:1437`, `:2050`      | Ctrl, Alt and Meta chords act as keys  |
| U2  | P2  | S   | `tui/tests/no_sentences.rs:41`      | Guard skips half of `view/combat.rs`   |
| U3  | P2  | S   | `middle/src/session.rs:608`         | Every fight command queues a save      |
| U4  | P2  | S   | `web/src/main.rs:147-163`           | A second panic hides the first         |
| U5  | P2  | S   | `AGENTS.md:12`, `flake.nix:278-281` | Clippy skips the `tui` feature code    |
| U6  | P2  | S   | `AGENTS.md:56`, `golden.nu:36`      | Goldens rewritten from a stale binary  |
| U7  | P2  | S   | `docs/playing.md:60-62`, `:252`     | Says Menu abandons the run             |
| U8  | P2  | S   | `README.md:68-69`                   | Keys are listed only in a fight        |
| U9  | P2  | S   | `docs/web.md:30`, `:35`, `:50`      | Lines over 100 columns remain (F12)    |
| U10 | P2  | M   | `middle/src/session.rs:486-501`     | Handlers still drop a command silently |
| U11 | P3  | S   | `web/src/main.rs:245-256`           | Last frame of an animation is late     |
| U12 | P3  | S   | `tui/src/theme.rs:164-169`          | `NO_COLOR`: dead buttons look live     |
| U13 | P3  | S   | `tui/src/widgets/tests.rs:338`      | Gem test does not assert the letter    |
| U14 | P3  | S   | `AGENTS.md:17`, `:27`, `:67`, `:75` | Five inaccurate facts                  |
| U15 | P3  | S   | `AGENTS.md` (missing)               | Five rules a fresh agent needs         |
| U16 | P3  | S   | `docs/architecture.md:137`          | Stale doc details                      |
| U17 | P3  | S   | `tui/src/app.rs:580`, `:1792`       | Stale comments                         |
| U18 | P3  | M   | `tui/src/app.rs:252`, `:418-432`    | Incense menu state kept twice          |
| U19 | P3  | S   | `tui/src/app.rs:499-524`            | Energy, piles, End Turn: mouse only    |
| U20 | P3  | M   | `tui/src/anim/schedule.rs:97-676`   | About 60 short labels still in `tui`   |
| U21 | P3  | S   | `Cargo.toml:8`, `deny.toml`         | Small tooling gaps                     |
| U22 | P3  | S   | `tui/src/app.rs:682-684`            | Enemies tab never idles                |

### U1 (P2). A key held with Ctrl, Alt or Meta is also the game's key

- Where: `crates/tui/src/app.rs:1437` (the only modifier test in `on_key`; the other two, at
  `:787` and `:1384`, are also Ctrl-C), `:2050` (`KeyCode::Char('e') => EndTurn`),
  `crates/web/src/main.rs:52-77`, `crates/web/index.html:80`, `docs/web.md:70-72`.
- Problem: every handler matches `key.code` alone. The page leaves a chord to the browser
  (`index.html:80` returns before `preventDefault`), but the wasm still gets the key with its
  modifiers (`main.rs:73-76`; the test `modifiers_are_carried` at `:432` shows `ctrl` arrives),
  and `App` ignores them. So Ctrl+E or Alt+E (the browser's search bar or menu) ends the turn,
  Ctrl+Enter plays the selected card, Ctrl+D opens the deck, Ctrl+C opens the leave dialog.
  `docs/web.md:70-72` promises the opposite. The terminal has the same behaviour for Ctrl and
  Alt. `WebKey` has no `meta` field (`main.rs:379-384`), so Cmd+E on a Mac arrives as a plain
  `e` and cannot be told apart in Rust.
- `scripts/webkeys.py:96-104` only checks that these chords are not default-prevented; nothing
  checks that the game ignores them.
- Not verified: that `ratzilla` forwards a keydown with Ctrl held. Its source is outside the
  repository; the `ctrl` field of its event says it does.
- Fix: in `App::on_key`, after the Ctrl-C branch, return when `key.modifiers` holds `CONTROL`
  or `ALT`. For Meta, stop the event in the page: in the capture listener of `index.html`,
  call `e.stopPropagation()` when `e.ctrlKey || e.altKey || e.metaKey`. Add a unit test in
  `tests/ui/keyboard.rs` (Ctrl+E does not end the turn) and a case in `webkeys.py`.

### U2 (P2). The sentence guard stops at the first `#[cfg(test)]`

- Where: `crates/tui/tests/no_sentences.rs:41` (`src.split("#[cfg(test)]").next()`), `:118`
  (scans `src/view` only), `crates/tui/src/view/combat.rs:450`.
- Problem: `view/combat.rs` has a test module in the middle (`:450`, `mod mush_art_tests`), so
  lines 451 to 1102 of the largest view are never scanned. They hold five literals of four or
  more words that the guard would refuse: `:891` "play it, or aim it", `:911` and `:915` (the
  aim and confirm hints), `:919` "F1-F3 or click an incense", `:923` (the keep hint). The test
  passes because it does not look. The other six files under `src/view` with a `#[cfg(test)]`
  have it as their last item, so only this file is affected today.
- Fix: move `mush_art_tests` to `view/combat/tests.rs` (the file exists), and make the scanner
  skip only from the last `#[cfg(test)]` that is followed by `mod`. Then move the words of
  `key_lines` and `mode_bar` to `middle/src/text/screens/`, or list them in `ALLOWED` with the
  reason `combat.rs:908` already gives. Add a scanner test with a test module in the middle.

### U3 (P2). Inside a fight every command still queues a save (R36)

- Where: `crates/middle/src/session.rs:608` (`C::Combat(_)` is not view-only), `:469`,
  `crates/middle/src/session/dialogs.rs:68`, `crates/middle/src/session/persist.rs:70`,
  `crates/middle/src/storage.rs:265`, `crates/tui/src/app.rs:2325`.
- Problem: a fight is saved as the checkpoint taken before it (`session.rs:326-328`), so no
  fight command can change what `snapshot()` returns. Yet each one bumps `changes`, and
  `after_input` then clones the whole checkpoint `Run` and `keep_effects` turns it into JSON
  to find that it is the same. The mouse does this on every move: `on_hover` sends `HoverAway`
  for each event off the cards (`app.rs:2325`), `HoverCard` and `Target` otherwise.
- Evidence: `crates/tui/tests/effects.txt:6` is `2 Combat Char('1'): [save ms=1000]`: selecting
  a card queued a save with no field changed. Lines 6 to 15 are ten such saves in a row. So
  "save only when the run changed" holds on the map and in menus, and not where most input
  happens.
- No correctness risk: the classification errs on the safe side.
- Fix: the smallest is `C::Combat(c) => c.view_only()` with an exhaustive match in
  `command.rs` (`Select`, `HoverCard`, `HoverOffer`, `HoverAway`, `Target`, `MoveTarget`,
  `MoveOffer`, `MoveSelection`, `CancelTargeting` are looks). Better: while `combat` is open
  and the checkpoint was queued once, queue nothing until `finish_fight`. Either moves about
  100 lines of `effects.txt`; name that in the description.

### U4 (P2). The panic hook writes again on every later panic

- Where: `crates/web/src/main.rs:147-163`, `:203`, `:214`, `:230`.
- Problem: after a panic in the draw closure the `RefCell` of the app stays borrowed (the
  `web` profile aborts, nothing unwinds). The key and mouse closures are separate closures and
  call `app.borrow_mut()` (`:203`, `:214`), which panics with `BorrowMutError`. The hook runs
  again and appends another full-page `<pre>` with the same `z-index`, on top of the first.
  The player then reads "Gloam stopped: ... already borrowed" and the real message is under
  it. One mouse move after the crash is enough.
- Not verified in a browser, and it depends on how `ratzilla` wraps its callbacks.
- Fix: a `static SHOWN: AtomicBool` in `show_panics`; only the first panic writes to the page,
  the rest go to the console. Use `try_borrow_mut` in the two input closures, as `wheel.rs:125`
  and `leave_hooks` (`:301`) already do.

### U5 (P2). No clippy run compiles the harness's terminal backend

- Where: `AGENTS.md:12`, `flake.nix:278-281`, `crates/harness/src/backend.rs:7`, `:12`,
  `crates/harness/src/lib.rs:23`, `crates/harness/tests/{play_tui,golden_tui,parity}.rs`.
- Problem: the gate's clippy is `cargo clippy --workspace --all-targets -- -D warnings`. The
  feature `gloam-harness/tui` is off by default, so `backend/tui.rs`, the `tui` arm of
  `main.rs:210` and three test targets (49 tests) are compiled out and never linted. The
  flake's `clippy` check passes no feature either. `cargo t` compiles them, so they build, but
  a warning there is never an error.
- Fix: add `--features gloam-harness/tui` to the clippy line of `AGENTS.md` and a
  `cargoClippyOptions` (or `cargoBuildOptions`) entry to the flake's `clippy` check. A second
  alias in `.cargo/config.toml` (`c = "clippy --workspace --all-targets --features ..."`)
  keeps the two commands in step.

### U6 (P2). `AGENTS.md` sends an agent to rewrite goldens with whatever binary is there

- Where: `AGENTS.md:56`, `scripts/golden.nu:36-40`, `:9-11`.
- Problem: "Regenerate the transcripts only with `nu scripts/golden.nu`". The script does not
  build: it runs `target/debug/gloam-play` as it finds it and fails only if the file is
  missing. An agent who edits `core` and runs the script before any build writes the old
  text back and sees "no diff"; one with an older binary writes goldens of another commit.
  The script's own header says "Build first", `AGENTS.md` does not.
- Fix: in `AGENTS.md`, two lines: `nix develop -c cargo build -p gloam-harness`, then
  `nix develop -c nu scripts/golden.nu`. Or let the script run `cargo build -p gloam-harness`
  itself when `--bin` is not given. The same line should give the effects command with
  `nix develop -c` in front, as the gate has it.

### U7 (P2). The guide says Menu abandons the run; the code keeps it

- Where: `docs/playing.md:60-62`, `:252`; `crates/middle/src/session.rs:382-390`,
  `crates/middle/src/session/dialogs.rs:49`, `crates/tui/src/view/mod.rs:726`.
- Problem: "**Menu** (abandon the run and its save, and go back to the main menu)". In the
  code `back_to_menu` keeps a run that is still going (`resume = Some(saved)`, a `SaveOp::Write`)
  and the dialog itself says "Menu leaves it saved and goes to the main menu". `:252` calls the
  options row a shortcut "to abandon the run"; the row is labelled "Main menu". A player who
  reads the guide avoids the one safe way out, or expects the run to be gone.
- Fix: reword both places: Menu leaves the run saved, Continue picks it up; only Start new
  run, a death or a win replaces it.

### U8 (P2). The README says the options menu lists the keys of every screen

- Where: `README.md:68-69`; `crates/tui/src/view/mod.rs:686`; `docs/playing.md:252`.
- Problem: "lists the keys for the screen you are on". `draw_options` lists keys only when
  `session.combat.is_some()`. `playing.md:252` has it right ("In a fight it also lists the
  keys"). On the map, in a shop or in the library the menu shows no key.
- Fix: say "in a fight" in the README, or give `key_lines` a screen argument (the words then
  belong in `middle`, see U2).

### U9 (P2). Lines over 100 columns are still in the reference docs

- Where, prose: `docs/web.md:30` (104), `:35` (130), `:50` (130); `docs/architecture.md:86`
  (125), `:128` (104); `docs/relics.md:231` (105).
- Where, tables: `docs/enemies.md:237-247` (109), `:306-310` (104); `docs/relic-ideas.md:15-37`
  (539); `docs/design.md:50-62` (122, a history doc).
- Problem: validation 4 F12 named `web.md:49` and `architecture.md:126`. The follow-up
  (`rzmmqzmt`) changed the words of those lines and left them long. `relic-ideas.md` holds a
  23-row table of 539 columns, which no wrap can fix: it needs a list per relic.
- Not counted: the drafts on the do-not-touch list (`biomes.md:60`, `:447`) and the art
  galleries under `docs/artwork`, whose pictures are wider than 100 cells.
- Fix: `nu scripts/wrapmd.nu` on the three prose files; split the two `enemies.md` tables;
  turn the `relic-ideas.md` table into sections.

### U10 (P2). Dispatch is exhaustive for routing only (R10)

- Where: `crates/middle/src/session.rs:486-501` (`.unwrap_or_default()`), and the wildcard of
  each handler: `session/menu.rs:121`, `map.rs:54`, `shop.rs:29`, `rewards.rs:43`, `:87`,
  `pick.rs:68`, `quick.rs:63`, `choose.rs:83`, `tip.rs:164`, `overlay.rs:154`,
  `history_screen.rs:97`, `library_screen.rs:738`.
- Problem: `owner()` has no wildcard, so a new `Command` must name a handler. The handler
  still ends in `_ => None` and `do_command` turns `None` into no events. A command that is
  given an owner and no arm compiles and does nothing, which is what R10 set out to end.
- Fix: make each `apply_*` take its own enum (a `MenuCommand` and so on, converted in
  `owner`), or replace each wildcard with the list of the other handlers' variants behind a
  `debug_assert!(false, ...)`. Cheapest: `None => unreachable!` in `do_command` under
  `debug_assertions`, with one test that applies every variant of `Command`.

### U11 (P3). The browser holds the last frame of an animation for up to 100 ms

- Where: `crates/web/src/main.rs:231`, `:245-256`.
- Problem: `app.tick(dt)` runs first. In the frame where an animation, the Ancient's flourish
  or the upgrade pop-up ends, `animating()` is already false and `flourish` is `None`, so the
  frame counts as idle and the old buffer is shown again: a card stays just short of its pile,
  or the Ancient's screen stays up, until `waited` reaches 100 ms. The terminal loop draws
  straight after its tick and has no such pause.
- Fix: remember whether the last drawn frame was busy (`was_busy`), and draw once more when
  it was. The idle test then belongs in a pure function with a test (validation 4 F17 asked
  for that too; it is still eight conditions inside the closure).

### U12 (P3). `NO_COLOR`: what is off looks like what is on

- Where: `crates/tui/src/theme.rs:164-169`, `crates/tui/src/widgets/button.rs:35-40`,
  `crates/tui/src/view/mod.rs:661`.
- Problem: a solid button that cannot be used is black text on `DIM`. `strip_colors` treats
  any black-on-colour cell as a highlight and reverses it, so a dead button and a live one are
  the same. The shut row of the incense menu (`mod.rs:661`) likewise. Art is drawn as half
  blocks with two colours per cell, so a sprite loses one half of each cell, and the intro
  paints with `fg == bg` (`view/intro.rs:212`, `:234`), which becomes blank.
- Checked and right: no colour path bypasses the strip. `view::draw` is the only drawing entry
  (`main.rs:92`), it has no early return, and `strip_colors` is its last statement
  (`view/mod.rs:61-63`), after the animations, the wipe and the upgrade pop-up. The browser
  never sets `no_color`; its own pass (`use_covered_glyphs`) runs after `view::draw`.
- Fix: in `strip_colors`, when `filled` and the background is `DIM`, add `Modifier::DIM` as
  well. Say in `playing.md` ("Without colour") that pictures and the intro are not meant to
  read without colour.

### U13 (P3). The rarity gem fits, and the test would not notice if it did not

- Where: `crates/tui/src/widgets.rs:448`, `crates/tui/src/widgets/tests.rs:338`.
- Checked: every card is `CARD_W` 16 wide (`widgets.rs:28`), so the bottom border has 14
  cells. The gem ` ◆ R ` is 5 and the longest kind label of a card that has a gem, ` Attack `,
  is 8: 13 of 14. There is no narrower card: the hand overlaps cards, it never shrinks them.
- Problem: the test asserts `bottom.contains(" ◆ ")`, not the letter. A longer label would
  clip the letter and pass.
- Fix: assert `format!(" ◆ {letter} ")`.

### U14 (P3). Five facts in `AGENTS.md` are off

- `:17` "the 48 harness tests": 49 by count of `#[test]`: 32 in `tests/play/cases.rs`, 7 games
  in `tests/golden/cases.rs`, 7 games and 3 tests in `tests/parity.rs`.
- `:27` and `:30`: the crate map leaves out `tui` to `store` (`crates/tui/Cargo.toml:26`,
  feature `native`, on by default) and `harness` to `tui` (feature `tui`, which the gate turns
  on). `docs/architecture.md:19-21` has both; the copy in `AGENTS.md` lost the sentence.
- `:67`: `rand_core` is pinned too now (`Cargo.toml:18`).
- `:75` "the `ratzilla` git rev in `Cargo.toml`": it is in `crates/web/Cargo.toml:13`, and its
  hash is a second place, `flake.nix:288`, that must move with it.
- `:57`: the effects command has no `nix develop -c`, unlike the gate three sections above.

### U15 (P3). Rules a fresh agent would need and does not find

- Code in `crates/tui/src` other than `main.rs` also runs in a browser: no `std::time`,
  `std::env`, `std::fs` or threads there. Today there is none (checked by `grep`), and nothing
  says so or guards it. `Instant::now()` in `app.rs` passes the gate and panics in the page.
- The gate does not build the wasm. A change under `crates/web`, or to `tui` without
  `native`, needs `nix build .#gloam-web` or `nix flake check`.
- A new id (card, relic, encounter, incense, event) should be appended to
  `crates/middle/tests/fixtures/id_names.txt`; nothing forces it (`formats.rs:108-113` only
  counts "at least"), and `AGENTS.md` does not name `formats.rs` or its fixtures.
- Where new words go (`middle/src/text/screens/`) and the two guards that check it
  (`tui/tests/no_sentences.rs`, `middle/tests/no_glyphs.rs`).
- A new `Command` needs a handler in `owner`, a class in `view_only` (both forced by the
  compiler) and an arm in its handler (not forced, U10).
- A version bump touches `Cargo.toml`, `Cargo.lock` and the example in `docs/playing.md:224`.

### U16 (P3). Stale details in the docs

- `docs/architecture.md:137`: "`tui` the screens (`tests/ui.rs`)". R11 split it; the tests are
  `crates/tui/tests/ui/*.rs`.
- `docs/web.md:192` and `docs/playing.md:16`: `nix flake check` is said to run "tests and
  clippy". It also runs `fmt`, `deny` and, on Linux, the browser tests (`flake.nix:270-322`).
- `docs/web.md:22`: "written after every input". Since R36 a save is queued when the run
  changed.
- `README.md:27-33`: the option table has no `-V`, `--version` (`tui/src/main.rs:33`).
- `docs/web.md:60-61`: `[Testing](#testing)` is an inline link; the rule asks for reference
  style.
- `docs/web.md:147` says the browser tests take "about a minute", `:165` "about 30 s".

### U17 (P3). Stale comments in the code

- `crates/tui/src/app.rs:580`: "Enemies and relics only explain themselves to the mouse."
  Not since `i` (R39).
- `crates/tui/src/view/hand.rs:82`: "cards 14 wide, 11 apart"; `CARD_W` is 16 and the step at
  ten cards is 13.
- `crates/tui/src/app.rs:1792-1795`: the doc of `cancel` lists what it backs out of and leaves
  out inspecting (`:1799`).
- `deny.toml:4-5`: the comment (the browser build counts) does not describe the line under it
  (`all-features = false`).
- `crates/tui/src/app.rs:1727`: `rem_euclid(3)` should be `AnimSpeed::ALL.len()`.
- `crates/tui/src/lib.rs:19`: the example version is "v0.3.0".

### U18 (P3). The incense menu's state lives twice

- Where: `crates/tui/src/app.rs:252` (`App::incense_menu`), `:418-432`;
  `crates/middle/src/session.rs:136` (`ui.incense_menu`), `session/tip.rs:148-163`.
- Problem: the terminal keeps its own menu and calls `Session::incense_row` directly. The
  commands `OpenIncense`, `CloseIncense` and `IncenseRow` and the field `ui.incense_menu` are
  used by no front end in the workspace (only by `middle`'s tests and `crates/gui`). And
  `incense_row` throws away the events of the `apply` it makes (`incense.rs:102`), so the
  terminal works out "+N HP" by subtracting `run.hp` before and after (`app.rs:422-430`): a
  small piece of game knowledge, and a player-facing string, in `tui`.
- Checked and right: `incense_row` goes through `apply` for every act, so `changes` is bumped
  and the burn or drop is saved.
- Fix: the terminal sends `Command::IncenseRow(slot, row)` and reads the events; drop the
  second copy of the state, or the three commands.

### U19 (P3). Three tooltips are still mouse only

- Where: `crates/tui/src/app.rs:499-524` against `:554-573`.
- Problem: `i` cycles through you, Mush, the living enemies, the relics and the incense.
  Energy, the piles and End Turn have tooltips (`view/mod.rs:525-563`) that only the pointer
  reaches. `playing.md:174-176` lists what `i` covers and is accurate.
- Checked and right: `i` starts only when the fight waits for a card (`can_inspect`); while
  inspecting every key is taken before any play key (`app.rs:1492`); Esc is caught by
  `can_cancel` (`:1779`); a left click ends it (`:1417`); it is cleared when the fight stops
  waiting (`:1427`); it is `App` state only, so nothing is saved.
- Fix: add `Energy`, the three `Pile`s and `EndTurn` to `inspect_targets`.

### U20 (P3). Short labels and floats are still `tui`'s

- Where: `crates/tui/src/anim/schedule.rs:97` "Shuffle", `:161` "Stolen!", `:232` "Enraged!",
  `:251` "Hand is full...", `:541` "Blocked", `:676` "{} wore off"; `view/mod.rs:716-727` (the
  option rows), `view/shop.rs:688-716`, `view/history.rs:87`, `view/library.rs:609-1132`,
  `view/map.rs:192`, `:448`, `:464`, `view/overlay.rs:17`; about 60 in all.
- Problem: `AGENTS.md:38` says the words a player reads live in `middle`. The guard enforces
  four words or more, in `src/view`. The floats in `anim/` are outside it, and the harness
  cannot show them.
- Fix: decide the rule. Either write "sentences" in `AGENTS.md` and leave labels, or move
  the floats to `middle/src/text` (six constants) and widen the guard to `src/anim`.

### U21 (P3). Small gaps in the tooling

- `Cargo.toml:8-10`: no `rust-version`. The code uses `let` chains and `is_multiple_of`; an
  older stable toolchain fails with syntax errors. `README.md:17` says "a recent stable Rust".
- `deny.toml`: only `bans` and `sources` are checked (`flake.nix:305`). No `advisories` and no
  `licenses`; both need a database or a policy, so say in the file that they are left out on
  purpose.
- `flake.nix:329-341`: the dev shell has no `cargo-deny`, so the rules can only be run
  through `nix flake check`.
- `flake.nix:258-267`: `gloam-web-ts` is `gloam-web` with a host variable; one app with
  `GLOAM_WEB_HOST` would do.
- `flake.nix:37-40`: the comment says "only what cargo needs", and `./crates` brings in
  `crates/gui`, which no build of the flake uses.
- `crates/core/Cargo.toml`: `miniz_oxide = "0.9"` shapes the stored log bytes and is held
  only by `Cargo.lock`. The frozen fixtures would catch a change; a comment is enough.
- `scripts/golden.nu:15-24` repeats the game table of `tests/golden/cases.rs` (the repository
  review's B10, still open).

### U22 (P3). The library's Enemies tab never idles

- Where: `crates/tui/src/app.rs:682-684`.
- Problem: with animations on, `animating()` is true for as long as the Enemies tab is open,
  so the terminal draws every 16 ms and the browser never takes its idle path, though an idle
  step lasts at least 500 ms (`tests/idle_budget.rs:23`).
- Fix: fast frames only while the shown animation is not `idle`, or until the next step
  boundary (`anim_step_at` knows it).

## Checked and right

- **Small terminal (R5).** `draw_screen` sets `too_small` and draws only the notice and, if
  open, the quit dialog (`view/mod.rs:104-111`). `handle_event` returns first for everything
  but Ctrl-C (`app.rs:1382-1388`). `draw_version`, `finish_frame` and the upgrade pop-up all
  test the size themselves. Widgets drawn off a tiny screen are clipped by `ratatui`.
- **View-only commands (R36).** None of the 30 changes the saved run. Each writes only
  `session.ui`, or the fight's hover (`tip.rs:141-145`). `HistoryClear` clears filters, not
  the history. The direct calls a front end makes (`cancel_pick`, `close_screen`, the seed and
  character setters, `ui.viewer.tab`) do not change `snapshot()`.
- **Service worker and CSP (R35).** Same-origin GET only, `response.ok` only, the cache named
  by revision and old ones dropped; the flake now fails if the `sed` did nothing
  (`flake.nix:181`). The policy allows what the single-file page needs and no other origin;
  the panic overlay's inline style is covered by `style-src 'unsafe-inline'`.
- **Web keys (R26).** Every `KeyCode` of `ratzilla` is mapped; Shift+Tab is `BackTab`;
  `Unidentified` is dropped; three tests run natively.
- **Wheel.** One tick per 100 px, five at most, remainder kept, direction change resets.
- **Pins.** `rand`, `rand_chacha` and `rand_core` are exact (`Cargo.toml:16-18`); the `web`
  profile is as `docs/web.md` says; `effects.rs:10` now gives a command that works.
- **Links.** In the 39 markdown files in scope every reference label has a definition and
  every relative target exists. Every file under `docs/` is in the index.
- **Tables.** All aligned, but for two in files that may not be touched or are history
  (`docs/ancients/beekeeper.md:28-37`, `docs/artwork/enemy-redesign.md:31-35`).

## Claims verified

Forty claims, chosen for numbers, keys, paths and commands. 30 hold, 4 are incomplete, 6 are
wrong.

| No  | Claim                                      | Code                                | OK   |
| --- | ------------------------------------------ | ----------------------------------- | ---- |
| 1   | `README.md:15` terminal 150 x 40           | `tui/src/lib.rs:25-26`              | yes  |
| 2   | `README.md:48` 15 floors an act            | `core/src/map.rs:12`                | yes  |
| 3   | `README.md:68` keys listed everywhere      | `tui/src/view/mod.rs:686`           | no   |
| 4   | `README.md:76` Enter, Space or Up play     | `tui/src/app.rs:2047`               | yes  |
| 5   | `README.md:27-33` the options              | `tui/src/main.rs:17-33`             | part |
| 6   | `README.md:39` alias `cargo t`             | `.cargo/config.toml:3`              | yes  |
| 7   | `AGENTS.md:17` 48 harness tests            | 32 + 7 + 10 = 49                    | no   |
| 8   | `AGENTS.md:27` what `tui` depends on       | `tui/Cargo.toml:26`                 | part |
| 9   | `AGENTS.md:30` what `harness` depends on   | `harness/Cargo.toml` (`gloam`)      | part |
| 10  | `AGENTS.md:47-50` the card registry        | `core/src/card/mod.rs:934`, `:1065` | yes  |
| 11  | `AGENTS.md:40` `Seed::stream`              | `core/src/seed.rs:58`               | yes  |
| 12  | `AGENTS.md:67` the pinned crates           | `Cargo.toml:16-18`                  | part |
| 13  | `AGENTS.md:69` where `SAVE_VERSION` is     | `middle/src/save.rs:13` (8)         | yes  |
| 14  | `AGENTS.md:75` where the `ratzilla` rev is | `web/Cargo.toml:13`                 | no   |
| 15  | `docs/README.md:17` 13 event rooms         | `core/src/event_room/mod.rs:149`    | yes  |
| 16  | `architecture.md:85-87` `Storage` methods  | `middle/src/storage.rs:25-45`       | yes  |
| 17  | `architecture.md:89-91` 20, 60, 3 s, 30 s  | `middle/src/storage.rs:65-73`       | yes  |
| 18  | `architecture.md:137` `tests/ui.rs`        | `tui/tests/ui/main.rs`              | no   |
| 19  | `architecture.md:138` 32 tests, 7 games    | `harness/tests/play/cases.rs`       | yes  |
| 20  | `playing.md:21` a seed is 8 characters     | `core/src/seed.rs:18`               | yes  |
| 21  | `playing.md:60` Menu abandons the run      | `middle/src/session.rs:382-390`     | no   |
| 22  | `playing.md:128-130` history keys          | `tui/src/app.rs:986-989`            | yes  |
| 23  | `playing.md:170` the last 1000 lines       | `middle/src/combat_session.rs:12`   | yes  |
| 24  | `playing.md:176-178` inspect keys          | `tui/src/app.rs:543-549`            | yes  |
| 25  | `playing.md:183-188` viewer keys           | `tui/src/app.rs:1596-1603`          | yes  |
| 26  | `playing.md:210` overlap of 3 at ten cards | `tui/src/view/hand.rs:83-99`        | yes  |
| 27  | `playing.md:224` the version label         | `tui/src/lib.rs:20-21`              | yes  |
| 28  | `playing.md:250` 0.3 s, 0.6 s, 1 s         | `tui/src/app.rs:43-45`              | yes  |
| 29  | `playing.md:255` three rows a wheel tick   | `middle/src/scroll.rs:9`            | yes  |
| 30  | `playing.md:353` 110 cards, 11 gray        | `core/src/card/mod.rs:934`, `:1049` | yes  |
| 31  | `web.md:11` port 8000                      | `flake.nix:253`                     | yes  |
| 32  | `web.md:20` newest 500 runs                | `middle/src/json_storage.rs:48`     | yes  |
| 33  | `web.md:27` logs of 1.5 MB at most         | `middle/src/json_storage.rs:36`     | yes  |
| 34  | `web.md:68` F1-F4 and F6-F10               | `web/index.html:75`                 | yes  |
| 35  | `web.md:70` a chord is the browser's       | `tui/src/app.rs:1437` (U1)          | no   |
| 36  | `web.md:77-78` 100 px, five ticks          | `web/src/wheel.rs:18`, `:20`        | yes  |
| 37  | `web.md:112` the `web` profile             | `Cargo.toml:29-35`                  | yes  |
| 38  | `web.md:135-142` six browser tests         | `scripts/browser_tests.py:136-142`  | yes  |
| 39  | `relics.md:3` 84 relics                    | `core/src/relic/mod.rs:427`         | yes  |
| 40  | `harness.md:45-51` the subcommands         | `harness/src/main.rs:179-186`       | yes  |

## `AGENTS.md`: would a fresh agent go wrong?

Yes, in two places, and it would miss five rules.

- **Wrong result:** the golden instruction (U6) and the clippy line (U5).
- **Wrong fact, low cost:** the test count, the crate map, the pins, the place of the
  `ratzilla` rev (U14).
- **Missing:** browser-safe code in `tui`, the wasm build, the id fixture, where words go,
  the three steps of a new `Command` (U15).
- **Right:** the three gate commands are the ones the repository uses; the alias exists; the
  do-not-touch list names real files and real constants (`seed.rs:116`, `save.rs:13`,
  `store/src/lib.rs:30-92`, `persist.rs:114-128`); 90 lines, none over 100 columns; both links
  resolve.

## Order to fix

1. U6, U5 and U14: three edits to `AGENTS.md` and one to `flake.nix`. Every agent reads them.
2. U7 and U8: two wrong sentences a player reads.
3. U1: a four-line guard in `on_key`, a line in `index.html`, two tests.
4. U2, then U10: the two guards that claim more than they check.
5. U3: the rest of R36.
6. U4, U11: the browser edges.
7. The P3s as they are passed.
