# Gloam: notes for agents

Gloam is an original deck-building roguelike for the terminal (and a browser). Rust, one
workspace. Read the [docs index][docs] to find the doc for what you touch.

## The gate

Run all three before and after a change. Every one must pass:

```nu
nix develop -c cargo fmt --all -- --check
nix develop -c cargo clippy --workspace --all-targets --features gloam-harness/tui -- -D warnings
nix develop -c cargo t
```

`cargo t` is an alias (`.cargo/config.toml`) for
`cargo test --workspace --features gloam-harness/tui`. A plain `cargo test` skips the 49
harness tests that drive the terminal game, and plain clippy skips their code.

The gate does not build the wasm. After a change under `crates/web`, or to `tui` without its
`native` feature, run `nix build .#gloam-web` or `nix flake check`.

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

`tui` also depends on `store` (feature `native`, on by default) and `harness` on `tui`
(feature `tui`, which the gate turns on). Package names are `gloam-<directory>`, except
`crates/tui`, whose package is `gloam`. `crates/gui` is not in the workspace. See
[architecture][architecture].

## Rules

- Words the player reads live in `middle` (`text/screens/`); glyphs and drawing live in
  `tui`. Guards: `tui/tests/no_sentences.rs`, `middle/tests/no_glyphs.rs`.
- `tui` code other than `main.rs` also runs in the browser: no `std::time`, `std::env`,
  `std::fs` or threads there.
- No I/O in `core` or `middle`. A session queues `Effect`s; the caller carries them out.
- All randomness goes through `Seed::stream`. Never call a bare RNG in game code.
- A front end holds no game logic: it turns a key or click into a `Command` and draws.
- Old saves and run logs must keep decoding. Never rename a serialised id.
- Do not run `git`; this repo uses `jj`. One change per recommendation.

## Adding a card, relic, enemy or status

There is no single registry. Adding a card means a new file under `crates/core/src/card/`
plus edits in `card/mod.rs` (`mod`, the variant, `ALL` and its length, the `spec` arm,
`REWARD_POOL` and its length), the count literal in `card/tests.rs`, and an art file in
`crates/art/data/cards/`. Relics, enemies and statuses follow the same pattern in their
own module. `spec()` is checked by the compiler; `ALL` is not, so a test must cover it.
Append every new id (card, relic, encounter, incense, event) to
`crates/middle/tests/fixtures/id_names.txt`; `tests/formats.rs` only counts "at least".

A new `Command` needs an `owner` handler and a `view_only` class (the compiler forces both)
and an arm in its handler (it does not: an unmatched command is silently ignored).

A version bump touches `Cargo.toml`, `Cargo.lock` and the example in `docs/playing.md`.

## Goldens

The golden transcripts are `crates/harness/tests/golden/*.txt`; the effects log is
`crates/tui/tests/effects.txt`. Regenerate the transcripts only with
`nix develop -c nu scripts/golden.nu` (it builds `gloam-play` first) and the effects log
only with `GLOAM_RECORD=1 nix develop -c cargo test -p gloam --test effects`. Read the
diff: do not accept it blindly. If a change should not move a golden and one moves, the
change is wrong. Say in the change description what moved and why.

## Do not touch

Change these only as part of a task that names them:

- `crates/core/src/seed.rs` hashing and streams; `Stream` variant order; the order of RNG
  draws in `combat.rs`. Any change reseeds every run and golden.
- `rand`, `rand_chacha` and `rand_core` versions (pinned in `Cargo.toml`).
- `crates/core/src/run/log_codec.rs` byte layout, and `SAVE_VERSION` in
  `crates/middle/src/save.rs` (a bump discards every saved run).
- `SCHEMA` strings in `crates/store/src/lib.rs`: shipped migrations stay as shipped.
- The effect order in `crates/middle/src/session/persist.rs`.
- `play_text` output format: bots and goldens parse it.
- `crates/art/data/**/*.toml` (hand-drawn) and the private-use glyphs in
  `crates/tui/src/icons.rs`.
- The `ratzilla` git rev in `crates/web/Cargo.toml` (its hash in `flake.nix` moves with
  it), and `flake.lock`.
- The drafts `docs/ancients/*.md`, `docs/biomes.md`, `docs/relic-counters.md`, and
  `docs/balance`, `docs/superpowers`, `docs/review`.

## Markdown

Lines at most 100 columns (except URLs), reference-style links, aligned table rows.
`scripts/mdtable.nu` aligns tables and `scripts/wrapmd.nu` wraps prose.

## Version control

`jj`, not `git`. Describe each change with a short subject. Credit any AI input in the
change description with a `Co-Authored-By:` line.

[architecture]: docs/architecture.md
[docs]: docs/README.md
