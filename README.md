# Gloam

A deck-building roguelike for the terminal. You climb through three acts of the Mire, one
room at a time, building a deck of cards as you go. Fight with it, rest, trade, and meet
the Ancients who offer gifts and bargains. Win by beating all three act bosses.

## Thanks

This game is heavily inspired by Slay the Spire, and I want to give a huge thanks to
the work that they did to make that game. If you at all enjoy this game, go buy and play
Slay the Spire or Slay the Spire 2.

## Requirements

- A terminal at least **150 x 40** with **mouse support** and **true colour**.
- A patched Nerd Font, a *Mono* variant, for the icons.
- Either [Nix][nix] with flakes (everything else comes with it), or a recent stable Rust
  toolchain and a C compiler (the save database, SQLite, is built from source).

## Run it

```sh
nix run .                           # a release build, straight from the flake
nix develop --command cargo run -p gloam    # or, from a dev shell
```

| Option               | What it does                                        |
| -------------------- | --------------------------------------------------- |
| `-s`, `--seed SEED`  | Fills in the seed for the new run, like `K7QM-X2PA` |
| `-a`, `--animations` | `off`, `fast` or `normal`                           |
| `--no-animations`    | The same as `--animations off`                      |
| `--db PATH`          | Where runs and the save are kept (`gloam.db`)       |
| `-h`, `--help`       | Prints the options and exits                        |

Setting `NO_COLOR` (any non-empty value) turns the colours off; bold, dim, italic and
reversed text carry the meaning instead. See [Playing Gloam][playing].

To run every test, including the harness tests that drive the terminal game, use
`nix develop -c cargo t` (an alias in `.cargo/config.toml`).

The same seed gives the same map and the same draws, so a run can be replayed. The seed
is always in the top bar and is printed when you quit.

## How to play

1. Pick a character and start a run. The game saves after every move, so you can close it
   at any time and pick up with *Continue run*.
2. Each act is a map of 15 floors. Choose a route: fights, elites, shops, rest sites,
   events and treasure. Ancients offer gifts and bargains along the way.
3. In a fight you draw a hand each turn and spend energy to play cards. Attacks hurt
   enemies, Skills give Block and other effects, Powers last for the whole fight.
   **Block** soaks up damage for one turn. Enemies show what they will do next, so plan
   around it. When you end the turn, they act.
4. After a fight, take a card, gold or a relic. Spend gold at shops, heal or upgrade a
   card at a rest site, and remove weak cards to keep the deck sharp.
5. Beat the boss at the end of each act. Beat all three to win.

### Characters

| Character   | Plays like                                             |
| ----------- | ------------------------------------------------------ |
| The Haunter | Poison, many small hits, and discards.                 |
| The Keeper  | Energy is flame: start with little and burn it well.   |
| The Witch   | Tend Mush, a small friend, and turn Spore into damage. |

## Controls

Keyboard and mouse both work everywhere. The options menu (`o`, `?` or the gear, top
right) lists the keys for the screen you are on.

| Where    | Keyboard                              | Mouse                          |
| -------- | ------------------------------------- | ------------------------------ |
| Menus    | Arrows or `hjkl`, `1`-`9`, Enter, Esc | Hover, click, right-click back |
| Map      | Left/Right pick a path, Enter go      | Click an open node             |
| Combat   | Left/Right or `1`-`9` pick a card     | Hover to pick, click to play   |
|          | Enter, Space or Up play it            |                                |
|          | `e` end turn                          | Click End Turn                 |
| Aiming   | Left/Right pick an enemy, Enter       | Hover or click an enemy        |
|          | Esc cancels                           | Right-click cancels            |
| Anywhere | `d` deck, `m` map, `q` quit           | Click the buttons, top right   |
| Combat   | `p` the piles, `c` the combat log     | Click a pile or Log            |

Rest the pointer on a card, relic, enemy or status for a moment to read what it does.

## More

Every doc is listed in the [docs index][docs]. The full guide is in
[docs/playing.md][playing]: every screen, the library of cards,
relics and enemies, and the run history. The characters' picture poses are in
[docs/poses.md][poses]. How the code is layered (`core`, `middle`, `tui`, `harness`) is
in [docs/architecture.md][architecture]. To play it as text, for scripts and AI players
(`nix run .#gloam-play -- help`), see [docs/harness.md][harness].

[architecture]: docs/architecture.md
[docs]: docs/README.md
[harness]: docs/harness.md
[nix]: https://nixos.org/
[playing]: docs/playing.md
[poses]: docs/poses.md

## AI Attribution

This game was almost completely created using AI. All commits that had any AI input
should be properly attributed to the AI, as well.
