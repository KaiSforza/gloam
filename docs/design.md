# Gloam: Design Notes

> Historical; see the [docs index][index] for what is built.

A deck-building roguelike for the terminal. Original game; it shares a genre with
other deckbuilders but not their names, text or art. For local testing only.

## Scope

- One mode: a standard run. No custom or timed modes, no multiplayer (yet).
- Three characters now (`crates/core/src/character/mod.rs:35`): the Haunter, the Keeper
  and the Witch. This note began with the Haunter alone.
- Keyboard and mouse controls, colors, animations, ASCII card art (placeholder
  art first, real art last).
- Anything beyond this list is asked about before it is added.

## Architecture

- `crates/core` (`gloam-core`): pure, deterministic logic. No I/O, no rendering.
- `crates/middle` (`gloam-middle`): the game as a player drives it (`Session`,
  `Command`, `GameEvent`, the wording, the save format and the `Storage` trait). No
  terminal, no database. See [architecture][architecture].
- `crates/tui` (`gloam`): ratatui + crossterm front end. See [playing][playing] for
  controls. The UI keeps no game rules: it turns input into commands and draws the
  session's state. Each frame records clickable regions, so mouse input always matches
  what is on screen. The layout is designed for a 150x40 minimum terminal.
- `crates/harness` (`gloam-harness`): the game as text, `gloam-play`, on a bare
  `Session`; the terminal's `App` is an optional backend. See [harness][harness].
- `cargo run -p gloam --example dump` prints each screen as plain text, for checking
  layout without a terminal.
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

| Rule            | Value                                                                                                |
| --------------- | ---------------------------------------------------------------------------------------------------- |
| Energy per turn | 3 (Haunter), 2 (Keeper), plus relics                                                                 |
| Cards drawn     | 5, hand cap 10                                                                                       |
| Block           | Clears at the start of its owner's turn                                                              |
| Attack damage   | (base + Str), x0.75 if Weak, x1.5 if target Vulnerable                                               |
| Block gained    | (base + Dexterity), x0.75 if Frail                                                                   |
| Weak/Vuln/Frail | Lose 1 stack when their side's turn ends (enemies together)                                          |
| Debt            | Gold owed. Paid when the fight is won: its gold first, then the purse; the rest is forgiven          |
| Poison          | Lose HP = stacks at turn start (ignores block), then -1. All enemies tick, in order, before any acts |
| Discard effects | The player chooses; must be the last effect on a card                                                |
| Played cards    | Go to discard, or to exhaust if the card exhausts                                                    |
| Empty draw pile | Discard pile is shuffled into it                                                                     |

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
  boons; the player takes one. Act 1 is the Lamplighter's, act 2 the Gravewarden's and
  act 3 Ashweather's, each with its own enemies and a harder boss.
- Everything an ancient offers is a relic, from their own six (rarity Ancient): see
  [ancients][ancients].

## Rewards

`Run::finish_combat(combat, RoomKind)` rolls rewards after a win, from the
`Rewards` stream keyed by fight number. Each reward is claimed on its own. Winning
ends the fight room at once and opens the map; unclaimed rewards stay claimable
until the player enters the next room (or act), which forfeits what is left. The UI
uses this so a player can skip the reward screen and come back to it
(`Run::leave_rewards` forfeits explicitly). `Run::start_combat` still refuses to
start directly while rewards are pending.

| Reward      | Normal room         | Elite room            |
| ----------- | ------------------- | --------------------- |
| Gold        | 12-20               | 25-38                 |
| Card choice | 3 distinct, or skip | 3 distinct, or skip   |
| Relic       | none                | 1, weighted by rarity |

Bosses offer 90–110 gold and a choice of three rare cards. The next act starts
with a full heal and an ancient's relic offers.

Elite relics are never starter, ancient, or already owned. Rarity weights are common 50,
uncommon 33, rare 17. A rarity with nothing left to give is skipped, and the weights
are renormalised over what remains.

## Roadmap

1. Seed and RNG streams. Done.
2. Headless combat engine, first enemies and groups. Done.
3. Relics, ancients, run state, rewards. Done.
4. Map, rest sites, shops ([map][map]). Done in the engine. Elite and boss enemies
   are in too. Random events: 13 now
   (`crates/core/src/event_room/mod.rs:50-76`, [events]).
5. TUI: combat, map, menus, keyboard, mouse, colors, UI tests. Done, but static:
   no animations yet.
6. Animation layer driven by the event log. Next.
7. More Haunter cards, relics, potions, [enemies][enemies].
8. ASCII card art.

## Dev notes

- Toolchain comes from `flake.nix`. Run commands with `nix develop --command cargo test`.
- In the sandbox, set `XDG_CACHE_HOME` and `CARGO_HOME` to a writable temp dir.
- After editing docs, run `nu scripts/mdtable.nu docs/*.md` to align tables.

[architecture]: architecture.md
[enemies]: enemies.md
[harness]: harness.md
[map]: map.md
[playing]: playing.md
[relics]: relics.md

[events]: events.md
[index]: README.md
[ancients]: ancients.md
