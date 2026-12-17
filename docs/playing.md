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

| Where     | Keyboard                               | Mouse                           |
| --------- | -------------------------------------- | ------------------------------- |
| Anywhere  | `d` deck, `q` or Ctrl-C quit (asks)    | Click anywhere to close it      |
| Combat    | `p` draw, discard and exhaust piles    | Click the pile or deck counts   |
| Menus     | Arrows or hjkl move, `1`-`9` jump      | Hover highlights, click chooses |
|           | Enter or Space choose, Esc go back     | Right-click goes back           |
| Map       | Left/Right pick a path, Enter go       | Click an open node              |
|           | `r` go back for skipped rewards        | Click "[r] go back for them"    |
| Combat    | Left/Right or `1`-`9` select a card    | Hover selects, click plays      |
|           | Enter, Space or Up play it             | Wheel changes the selection     |
|           | `e` end turn                           | Click the End Turn button       |
| Targeting | Left/Right pick enemy, Enter confirm   | Hover or click an enemy         |
|           | Esc cancel                             | Right-click cancels             |
| Quit?     | `y` yes, `n` or Esc no, arrows + Enter | Click Yes or No                 |

`d` shows your whole deck. `p` shows what is in this fight's draw, discard and
exhaust piles. They are different things, so they have different keys.

Quitting always asks first. The dialog starts on No, so a stray Enter is safe. A second
Ctrl-C while it is open quits straight away.

## Combat details

- **Attacks always ask for a target**, even with one enemy. While you choose, the
  enemy you are pointing at shows how much damage the card will really do ("Takes 9"),
  and the card's own text changes to match.
- **Numbers change with statuses.** Damage and Block on a card use your Strength, Weak,
  Dexterity and Frail, and the enemy's Vulnerable while you aim. A number higher than
  the printed one is green; a lower one is red.
- Cards that hit every enemy say "to ALL enemies".
- Cards that make you discard (like Fade) ask you to choose the card to discard.

## A run

1. Meet the act's ancient and take one boon.
2. Pick a path on the map: fights, elites, rest sites, shops, then the boss.
3. After a win: take gold, one of 3 cards, and from elites a relic. Not
   taking a card is just continuing to the map.
4. Rest sites heal 30% of max HP, or remove a card. Shops sell cards, relics and
   card removal.

**Leaving rewards isn't final.** Choose "Continue to the map" (or press Esc) and the
rewards stay on offer: the map shows "Unclaimed rewards" and `r` (or a click) takes you
back. They are only lost when you enter the next room.

## Placeholders and known gaps

- **No animations yet.** Cards don't move; the selected card is just raised.
- **All art is placeholder**, drawn with box-drawing and block characters.
- **Elite and boss fights use stand-in groups** built from the three normal enemies
  (Hound Pack, The Wild Hunt, The Mire Court).
- **32 cards exist** (see [cards]); more are planned, plus curses and status cards.
- **Only 6 of the planned 15 relics exist**, and boss relics are not offered yet.
- Gold has no use outside shops. There are no random events or potions.
- A run does not end after the boss; the next act repeats the same content.
- Fonts differ: if the map icons or art look uneven, it is likely your font's
  box-drawing glyphs rather than the layout.

[cards]: cards.md
