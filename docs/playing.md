# Playing Gloam

## Running

Needs a terminal of at least 150x40 with mouse support.

```sh
nix develop path:. --command cargo run -p gloam -- --seed K7QM-X2PA
```

Leave out `--seed` for a random one. The seed is always shown in the top bar and
printed when you quit, so you can replay the same run. A seed is 8 characters
(`K7QM-X2PA`); case and the dash don't matter.

In the sandbox, set `XDG_CACHE_HOME` and `CARGO_HOME` to a writable temp dir first.

## Controls

Keyboard and mouse both work everywhere.

| Where     | Keyboard                                | Mouse                           |
| --------- | --------------------------------------- | ------------------------------- |
| Anywhere  | `d` deck and piles, `q` or Ctrl-C quit  | Click to close the deck view    |
| Menus     | Arrows or hjkl move, `1`-`9` jump       | Hover highlights, click chooses |
|           | Enter or Space choose, Esc go back      | Right-click goes back           |
| Map       | Left/Right pick a path, Enter go        | Click an open node              |
| Combat    | Left/Right or `1`-`9` select a card     | Hover selects, click plays      |
|           | Enter, Space or Up play it              | Wheel changes the selection     |
|           | `e` end turn                            | Click End Turn                  |
| Targeting | Left/Right pick an enemy, Enter confirm | Click an enemy                  |
|           | Esc cancel                              | Right-click cancels             |

With one living enemy, attacks pick it automatically. Cards that make you discard
(like Fade) ask you to choose the card to discard.

## A run

1. Meet the act's ancient and take one boon.
2. Pick a path on the map: fights, elites, rest sites, shops, then the boss.
3. After a win: take gold, one of 3 cards (or skip), and from elites a relic.
4. Rest sites heal 30% of max HP, or remove a card. Shops sell cards, relics and
   card removal.

## Placeholders and known gaps

- **No animations yet.** Cards don't move; the selected card is just raised.
- **Card, enemy and player art is placeholder ASCII.**
- **Elite and boss fights use stand-in groups** built from the three normal enemies
  (Hound Pack, The Wild Hunt, The Mire Court).
- **Only 8 cards exist**, 4 of them as rewards, so card choices repeat a lot.
- **Only 6 of the planned 15 relics exist**, and boss relics are not offered yet.
- Gold has no use outside shops. There are no random events or potions.
- A run does not end after the boss; the next act repeats the same content.
