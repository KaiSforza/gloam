# Gloam: Map, Rest Sites and Shops

The numbers here are defaults chosen to get started. Items marked **(review)** were
not discussed and are easy to change. Event rooms have a page of their own: [events].

## Flow of an act

1. Meet the act's ancient and choose one boon.
2. Pick a node on the map, then play that room.
3. Fights: win, then optionally claim rewards. Rest and shop: act, then leave. Events:
   choose, see what happened, then continue.
   Unclaimed rewards stay available until the next room is entered.
4. Beat the boss to finish the act. The next act has a new map and the next ancient, and
   you arrive at the ancient fully healed.

`Run::available_nodes` lists where the player may go. It is empty while a boon or
room is still pending, and once the boss is beaten. Unclaimed rewards don't block
it; heading on forfeits them.

## The map

- 15 floors of up to 7 columns, plus a boss node above the top floor. **(review)**
- Built from 6 random paths from the bottom to the top. Paths can share nodes, split
  and merge, but never cross. Each step moves at most one column.
- The first two paths start in different columns, so the first floor always has a
  real choice.
- Seeded from the `Map` stream, keyed by act number.

| Rule                   | Value                                         |
| ---------------------- | --------------------------------------------- |
| Floor 1                | Always a fight                                |
| Last floor before boss | Always a rest site                            |
| Floor 8                | Always a rest site, so every path has one     |
| Floor 7, 9 or 10       | All treasure chests (one of them, random)     |
| Elites                 | Floor 6 and up                                |
| Rest sites             | Floor 4 and up, not next to a guaranteed rest |
| Shops                  | Floor 3 and up                                |
| Events                 | Floor 2 and up                                |
| Back to back           | Elite, rest, shop and event never follow      |
|                        | themselves                                    |
| Weights                | Fight 55, event 12, rest 14, elite 10, shop 6 |
| Minimums               | 4 shops, 6 rests, 8 events, 4 to 6 elites     |
| Spread                 | Each third of the map (floors 1-5, 6-10,      |
|                        | 11-15) gets its share: 1 shop, 1 rest, 2      |
|                        | events, and 1 elite in each of the last two   |
| A shop on the way      | Every starting room leads to a shop, and a    |
|                        | route round the shops always exists           |

Rooms are promoted from fights (or from a kind in surplus) to reach the minimums. A map
too narrow to meet them is walked again. The counts are for the whole map, including the
two all-rest floors.

The act's boss is fixed by the seed when the act begins, so the map shows it from the
first step: a one-row, 7-cell icon at the top, specific to that boss (Mother Mire, the
Lampwright, the Sexton, the Cairn King, the Ashen Tempest or the Slag Titan). Each boss's
icon is in `tui/src/art/enemies.rs`. Below the first floor stands an emblem of the
act's ancient, about 10 by 5 (a hooded lamplighter, a cemetery gate under an eye, or a
storm cloud over falling ash), with a line up to every room you may begin in; it lives in
the ancient's file under `ancient/`. The map needs 39 rows with its frame, so it fills the
screen of the 150 by 40 minimum. The top bar shows the icon of the room you are in after
the floor.

## Treasure floor

One floor of every map, chosen by the seed from floor 7, 9 or 10 (not 8, which is the rest
site), is made only of treasure chests, so every path crosses it. Stepping onto a chest
opens the rewards screen at once with a relic in it: a random **common or uncommon**
relic you don't own (weighted like an elite's drop, never a rare). Take it, or leave it
and head on; it stays until you enter the next room. If you somehow own every common and
uncommon relic, the chest holds 50 gold instead.

## Rest site

Choose one. **(review)**

| Option  | Effect                           |
| ------- | -------------------------------- |
| Rest    | Heal 35% of max HP, up to max HP |
| Upgrade | Upgrade one card, once per card  |

## Shop

| Stock        | Count                  | Price                                       |
| ------------ | ---------------------- | ------------------------------------------- |
| Cards        | Up to 5, distinct      | 50 / 75 / 150 by rarity, 20% either way     |
| Relics       | 2, distinct, not owned | Common 150, uncommon 250, rare 300, 20% too |
| Gray cards   | 2, distinct            | 75 / 110 / 225 by rarity, 20% either way    |
| Card removal | 1 per shop             | 75, plus 25 for each removal earlier in run |

Every card and relic price is rolled for the shop: its usual price give or take 20%, in
steps of 5. An upgraded card costs the same as a plain one. One of the five cards, picked
at random, is marked down by half; it shows SALE and the old price struck through.

The gray row is a second row of small cards, below the cards and next to the incense.
These are [gray cards][cards], from no character's pool. They are never marked down by
SALE and never offered upgraded. The row is rolled last, so the rest of a shop is the
same as it was before gray cards existed. With **Haggler's Lamp** a shop has 4 gray
cards, and each costs 40% less than its rolled price (rounded to 5). Buy one with Enter
or a click, or `buy gray N` in the [harness][harness].

### The shop screen

The shop is a little stage. The player stands on the left; the cards are real cards in
a row, with their prices under them. On the right are the relics (an icon, its name and
its price), a crossed-out box for card removal, and a wonky cash register.

- **Looking at things:** a card, relic or the removal box explains itself after a short
  pause, like cards in a fight. Relics and removal show their price, and how many gold
  you are short when you can't pay.
- **Can't afford it:** cards and relics you can't pay for are grayed out.
- **The register:** its display counts the gold spent in every shop this run. Looking at
  it prints a receipt: what was bought in this shop, the totals and the gold left.
- **Buying:** Enter (or a click) buys. A bought item leaves a dashed SOLD slot. Leave
  is the button at the bottom right.
- **Saved runs:** the total is kept in the run's stats (`spent`). Saves from before it
  existed are not offered by Continue run (the save version is 8,
  `crates/middle/src/save.rs:13`).

Each card in a shop or card reward has a 25% chance of being offered already upgraded.

Relics use the same rarity weights as elite drops (common 50, uncommon 33, rare 17).

## Also built

Elite and boss enemies and treasure rooms exist: see `NodeKind::{Elite, Treasure, Boss}`
(`crates/core/src/map.rs:37-44`) and [enemies]. Events are in [events].

[cards]: cards.md
[enemies]: enemies.md
[events]: events.md
[harness]: harness.md
