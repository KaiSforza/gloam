# Gloam: Design Notes

A deck-building roguelike for the terminal. Original game; it shares a genre with
other deckbuilders but not their names, text or art. For local testing only.

## Scope

- One mode: a standard run. No custom or timed modes, no multiplayer (yet).
- One character: **The Haunter**. Chosen for a varied set of effects to test.
- Keyboard and mouse controls, colors, animations, ASCII card art (placeholder
  art first, real art last).
- Anything beyond this list is asked about before it is added.

## Architecture

- `crates/core` (`gloam-core`): pure, deterministic logic. No I/O, no rendering.
- `crates/tui` (not yet created): ratatui + crossterm front end.
- The engine emits an **event log** (`Event`). The UI animates from the log, so
  logic never depends on rendering and rendering never mutates state.
- Drive combat with `Combat::apply(Action) -> Result<Vec<Event>, ActionError>`.
  An error leaves state unchanged.

## Seeds and randomness

- A seed is 40 bits, shown as `K7QM-X2PA` (Crockford base32). It is randomly
  generated at the start of a run, shown to the player, and can be entered to
  replay a run. Parsing ignores case and dashes, and maps `O` to `0` and `I`/`L`
  to `1`.
- All randomness comes from named **streams** derived from the seed: Map,
  Encounters, Combat, EnemyAi, Rewards, Shop, Events. A choice in one stream
  never shifts rolls in another. `stream_n` adds an index (e.g. the fight number).
- Stream ids and the algorithm are pinned by a golden test. Changing them changes
  what every existing seed plays, so do that deliberately.

## Combat rules (current)

| Rule            | Value                                                   |
| --------------- | ------------------------------------------------------- |
| Energy per turn | 3                                                       |
| Cards drawn     | 5, hand cap 10                                          |
| Block           | Clears at the start of its owner's turn                 |
| Attack damage   | (base + Str), x0.75 if Weak, x1.5 if target Vulnerable  |
| Block gained    | (base + Dexterity), x0.75 if Frail                      |
| Weak/Vuln/Frail | Lose 1 stack at the end of their owner's turn           |
| Poison          | Lose HP = stacks at turn start (ignores block), then -1 |
| Discard effects | The player chooses; must be the last effect on a card   |
| Played cards    | Go to discard, or to exhaust if the card exhausts       |
| Empty draw pile | Discard pile is shuffled into it                        |

## Haunter cards (current)

| Card       | Cost | Effect                       |
| ---------- | ---- | ---------------------------- |
| Cut        | 1    | Deal 6 damage                |
| Shroud     | 1    | Gain 5 Block                 |
| Fade       | 1    | Gain 7 Block. Discard 1      |
| Sting      | 0    | Deal 3 damage. Apply 1 Weak  |
| Venom Kiss | 1    | Apply 5 Poison               |
| Flurry     | 1    | Deal 3 damage 3 times        |
| Gale       | 1    | Deal 4 damage to all enemies |
| Siphon     | 1    | Draw 2. Exhaust              |

Starting deck: 5 Cut, 5 Shroud, 1 Fade, 1 Sting.

## Runs, relics and ancients

- `Run` holds what persists between fights: HP, deck, relics, act, and the ancient
  currently offering boons. `Run::start_combat` refuses to start while a boon is
  still pending.
- Relics are listed in [relics][relics]. Combat relics are applied inside `Combat`
  and emit `RelicTriggered` so the UI can flash them. Run-level relics (healing,
  max HP) are applied by `Run`.
- An **ancient** greets the player at the start of each act and offers up to three
  boons; the player takes one. The seed shuffles the three ancients, so each appears
  once before any repeats.

| Ancient               | Style    | Offers                                        |
| --------------------- | -------- | --------------------------------------------- |
| Orrin the Lamplighter | Gifts    | Three relics, take one                        |
| Sethe, Gravewarden    | Bargains | Strong relics that cost max HP                |
| Mother Ashweather     | Mending  | Full heal, +max HP, remove cards, gain a card |

## Roadmap

1. Seed and RNG streams. Done.
2. Headless combat engine, first enemies and groups. Done.
3. Minimal TUI: combat screen, keyboard, mouse, colors, snapshot tests.
4. Animation layer driven by the event log.
5. Run structure: map, rewards, rest sites, shops, elites, boss.
6. More Haunter cards, relics, potions, [enemies][enemies].
7. ASCII card art.

## Dev notes

- Toolchain comes from `flake.nix`. Run commands with `nix develop path:.
  --command cargo test`.
- In the sandbox, set `XDG_CACHE_HOME` and `CARGO_HOME` to a writable temp dir.
- After editing docs, run `nu scripts/mdtable.nu docs/*.md` to align tables.

[enemies]: enemies.md
[relics]: relics.md
