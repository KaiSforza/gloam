# Gloam: notes for agents

Gloam is an original deck-building roguelike for the terminal and the browser, written in
Rust as one Cargo workspace. Read the [docs index][docs] to find the doc for what you touch.

If you have read this file, start your first reply in a new session with
`=<< I HAVE READ THIS >>=`. This is a hard requirement.

## Working style

- Be terse. Work on your own and ask only real questions.
- When a task needs a choice the owner has not made, ask before you build it.
- Report results as they are: a failing test is reported with its output, and a skipped
  step is named as skipped.

## Safety

- Change files only inside this repository or a temporary directory.
- Search only inside this repository or a temporary directory. Never run `find` elsewhere.
- Never use `path:` in a nix flake reference (`path:.` included). If nix needs files that
  are not committed yet, describe them into a jj change first; jj makes it easy to edit
  later.

## Running commands

- Run commands with the built-in `shell` tool. It runs Nushell with the owner's config, so
  write Nushell, not bash or POSIX shell. Do not run commands through any other route.
- Never start bash, zsh, sh or another shell yourself (`bash -c`, `sh -c`, ...).
- If `shell` behaves like bash (`&&` works, `$VAR` expands), Nushell is not loaded. Tell
  the owner instead of working around it.
- Nushell specifics:
  - Separate commands with newlines or `;`. There is no `&&` or `||`.
  - Redirect with `o>`, `e>` and `o+e>|`, not `2>&1`. Use `| ignore` instead of
    `> /dev/null`.
  - Use `$list | each {|item| ...}`, or `par-each` for parallel work. Never
    `for ... in ... { ... }`.
  - A call returns only its last pipeline. `print` each result you need, or collect them
    in a record and end with `| to yaml`. Prefer `to yaml` to `to json`; use neither for a
    single value.
  - Measure text width with `str length -g` (graphemes).
  - Write `let x = command arg | other`, not `let x = (command arg | other)`: `let` takes a
    pipeline.
  - Give custom commands types: every parameter, and the input and output
    (`def name [x: string]: nothing -> string { ... }`).
  - Do not name a custom command after a Nushell keyword or built-in (`do`, `run`,
    `whoami`, ...); check with `scope commands | where name == X`.
  - `rm` needs `--permanent`.
- Prefer one command per call. Write longer scripts over several lines: indent every line
  after the first by two spaces, and put each stage of a long pipeline on its own line,
  indented two more spaces. Nushell has no backslash line continuation.
- The terminal is 120 columns wide. Tables are already formatted for it, so do not truncate
  or reformat them.
- Write any script (Python or otherwise) to a file so it can be rerun or changed. Keep
  throwaway scripts in a temporary directory, not in the repository.

## Tools

- The tools you have are in the dev shell (`nix/shells.nix`): use `nix develop -c <command>`.
  It has the Rust toolchain, `nu` and `python3`. `flake.nix` only lists the parts in `nix/`.
- A missing command: try `comma <cmd>`. If that fails, find the package with
  `nix locate <cmd>` and ask the owner to install it. Use `flox` to add or remove packages.
- Never use `uvx`, `pipx` or any other environment manager or runner besides `nix`, `flox`
  and `comma`.
- If nix fails to write its cache, set `XDG_CACHE_HOME` to a writable temporary directory.
- nix reads the repository through git, so it sees only what jj has snapshotted. Run
  `jj --no-pager st` before a nix build, or new files are invisible to it.

## The gate

Run all three before and after a change. Every one must pass:

```nu
nix develop -c cargo fmt --all -- --check
nix develop -c cargo clippy --workspace --all-targets --features gloam-harness/tui -- -D warnings
nix develop -c cargo t
```

- `cargo t` is an alias in `.cargo/config.toml` for
  `cargo test --workspace --features gloam-harness/tui`. A plain `cargo test` skips the 49
  harness tests that drive the terminal game, and plain clippy skips their code.
- The gate does not build the wasm. After a change under `crates/web`, or to `tui` code
  outside its `native` feature, also run:

  ```nu
  nix develop .#web -c cargo clippy -p gloam-web --no-default-features --target wasm32-unknown-unknown -- -D warnings
  nix build .#gloam-web --no-link
  ```

- Before calling a larger piece of work done, run `nix flake check` too. It runs fmt,
  `cargo deny`, clippy, the release tests, the three packages and, on Linux, the six
  browser tests. A cached check runs nothing; to force one, rebuild a single check with
  `nix build .#checks.x86_64-linux.<name> --rebuild --no-link`.
- The browser tests alone: `nix run .#gloam-browser-tests`.

## Crate map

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

- `tui` also depends on `store` through its `native` feature, which is on by default.
- `harness` depends on `tui` through its `tui` feature, which the gate turns on.
- Package names are `gloam-<directory>`, except `crates/tui`, whose package is `gloam`.
- `crates/gui` is not in the workspace. Leave it and `sts2ext/` alone.
- See [architecture][architecture] for how the layers talk to each other.

## Rules

- **Words:** every sentence the player reads lives in `middle`, under `text/screens/`, in
  ASCII. Glyphs and drawing live in `tui`. Two tests guard this:
  `tui/tests/no_sentences.rs` (no literal of four or more words in `tui/src/view`) and
  `middle/tests/no_glyphs.rs`. Short labels (one to three words) and the animation floats
  in `tui/src/anim` are not guarded yet; put new ones in `middle` too.
- **Browser-safe `tui`:** all `tui` code except `main.rs` also runs in the browser. Do not
  use `std::time`, `std::env`, `std::fs` or threads there; take the time or a setting as an
  argument instead.
- **No I/O in `core` or `middle`:** a session queues `Effect`s, and the front end carries
  them out.
- **Randomness:** all of it goes through `Seed::stream`. Never call a bare RNG in game code.
- **Front ends hold no game logic:** a front end turns a key or a click into a `Command`
  and draws the result.
- **Compatibility:** old saves, histories and run logs must keep decoding. Never rename a
  serialised id. Add new serialised fields with `#[serde(default)]`.

## Adding content

- **Cards:** there is no single registry. A new card needs:
  - a file under `crates/core/src/card/`;
  - in `card/mod.rs`: the `mod` line, the variant, the entry in `ALL` and its length, the
    `spec` arm, and the entry in `REWARD_POOL` and its length;
  - the count literal in `card/tests.rs`;
  - an art file in `crates/art/data/cards/`.
- **Relics, enemies and statuses** follow the same pattern in their own module. `spec()` is
  checked by the compiler. `ALL` is checked by a test in each module's `tests.rs`.
- **Ids:** append every new card, relic, encounter, incense and event id to
  `crates/middle/tests/fixtures/id_names.txt`. `tests/formats.rs` only checks "at least",
  so nothing forces this.
- **Commands:** a new `Command` needs an `owner` handler and a `view_only` class (the
  compiler forces both) and an arm in its `apply_*` handler. The last is not forced: an
  unmatched command is silently ignored.
- **Version bump:** change `Cargo.toml`, `Cargo.lock` (`cargo update --workspace
  --offline`) and the version example in `docs/playing.md`.

## Goldens

- The golden transcripts are `crates/harness/tests/golden/*.txt`. Regenerate them only with
  `nix develop -c nu scripts/golden.nu`, which builds `gloam-play` first.
- The effects log is `crates/tui/tests/effects.txt`. Regenerate it only with
  `GLOAM_RECORD=1 nix develop -c cargo test -p gloam --test effects`.
- The frozen formats in `crates/middle/tests/fixtures/` are never regenerated. If one fails,
  the change broke an old save or log: fix the change, or add a serde alias.
- Read every golden diff; never accept one blindly. If a change should not move a golden
  and one moves, the change is wrong.
- When a change moves a golden, its description body says what moved and why.

## Do not touch

Change these only as part of a task that names them:

- `crates/core/src/seed.rs` hashing and streams, the `Stream` variant order, and the order
  of RNG draws in `combat.rs`. Any change reseeds every run and every golden.
- The `rand`, `rand_chacha` and `rand_core` versions, pinned with `=` in `Cargo.toml`.
- The byte layout in `crates/core/src/run/log_codec.rs`.
- `SAVE_VERSION` in `crates/middle/src/save.rs` (a bump discards every saved run) and
  `RULES_REV` in `crates/core/src/lib.rs` (a bump marks every stored log not replayable).
- `SCHEMA` strings in `crates/store/src/lib.rs`: shipped migrations stay as shipped.
- The effect order in `crates/middle/src/session/persist.rs`.
- The `play_text` output format: bots and goldens parse it.
- `crates/art/data/**/*.toml` (hand-drawn art) and the private-use glyphs in
  `crates/tui/src/icons.rs`. The game requires a Nerd Font; do not add ASCII fallbacks.
- The `ratzilla` git rev in `crates/web/Cargo.toml` (its hash in `nix/checks.nix` moves with it)
  and `flake.lock`.
- The design drafts `docs/ancients/*.md`, `docs/biomes.md` and `docs/relic-counters.md`,
  and `docs/balance`, `docs/superpowers` and `docs/review`.

## Sub-agents

- Sub-agents run on Claude Sonnet by default, not Opus. Use a stronger model only when the
  owner asks for one, or for an independent review or validation the owner has approved.
- Give each sub-agent everything it needs in its brief: the task, the files it owns, the
  gate, and the rules from this file that matter for the task (Nushell only, no `path:` in
  flake references, no `git`, the do-not-touch list).
- Give parallel agents files that do not overlap, and give each its own jj workspace in a
  temporary directory so builds never see another agent's half-done edits. Only the lead
  creates, rebases, abandons or removes changes and workspaces. Each workspace has its own
  `target/` of about 5 GB; remove it as soon as its change is stacked.
- Work that regenerates goldens, `effects.txt` or `Cargo.lock` runs alone.
- Every few changes, an independent validator reviews the batch, read-only, and writes its
  report under `docs/review/`. Its P0 and P1 findings are fixed before new work starts.

### Playtest agents

- A playtest agent is long-running. Keep one agent session alive across many games and send
  it follow-ups, rather than starting a fresh agent per game, so it learns the cards,
  enemies and strategies and its later reports get sharper. It keeps a notebook of what it
  learned and does not edit code.
- Give every playtest agent [PLAYTEST.md][playtest] to read first. It covers what the
  runner reads, how it plays and reports, and how the controller runs a round with the
  framework in `docs/balance/`.

## Markdown

- Lines at most 100 columns, except URLs and code blocks that cannot wrap.
- Reference-style links only.
- Align table rows so they read well unrendered. `scripts/mdtable.nu` aligns tables and
  `scripts/wrapmd.nu` wraps prose.

## Version control

- This repository uses `jj`. Never run `git`. Prefer `jj` to find repository information,
  and always pass `--no-pager`.
- Refer to changes by jj change id (the letters, such as `kkmpptxz`), not by commit hash.
- Describe changes with `jj describe -m`; never use interactive flags such as `-i`.
- One change per task, with a short subject. Give the body the why: design choices, what
  was left out, and what moved in any golden.
- Credit AI input in the description with a trailer, for example
  `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.
- Never push or move a bookmark unless the owner asks.

[architecture]: docs/architecture.md
[docs]: docs/README.md
[playtest]: PLAYTEST.md
