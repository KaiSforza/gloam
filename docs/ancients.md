# Ancients

An ancient greets you at the start of each act and offers **three boons**, always in
this order:

1. one **gift**: good, and free;
2. two **bargains**: stronger, but each has a cost.

Each boon is a *gain* plus an optional *cost*. No cost means it is a gift. The three
ancients draw from their own pools, so each has a flavor:

| Ancient               | Style                                        |
| --------------------- | -------------------------------------------- |
| Orrin the Lamplighter | Gifts of light: gold, cards, a thinner deck. |
| Sethe, Gravewarden    | Mostly bargains: blood for gold and relics.  |
| Mother Ashweather     | Mending and thinning the deck.               |

Each act has its own ancient, in a fixed order: the Lamplighter, then the Gravewarden,
then Mother Ashweather. Each brings their own enemies; see [enemies][enemies].

## Gains

| Gain             | What you get                                            |
| ---------------- | ------------------------------------------------------- |
| Gold             | A flat amount of gold.                                  |
| Max HP percent   | That % of max HP as max HP, and healed by the same.     |
| Full heal        | HP to full (only offered when you are hurt).            |
| Gain a card      | A specific card added to the deck.                      |
| Remove cards     | Remove copies of a specific card (needs enough copies). |
| Card choice      | Choose 1 of 3 cards. Opens as a rewards screen.         |
| Rare card choice | The same, but all three are rare.                       |
| Random relic     | A relic you don't own. Decided when offered, so you see |
|                  | which one it is before you choose.                      |

A card choice uses the normal rewards screen, so "Continue to the map" sets it aside and
it can be reopened until you enter the next room.

## Costs

HP costs are percentages of max HP, so they stay meaningful as max HP grows. Gold costs
are flat.

| Cost       | What it takes                                                     |
| ---------- | ----------------------------------------------------------------- |
| HP percent | That % of max HP as current HP. Never kills: you keep at least 1. |
| Max HP %   | That % of max HP, permanently (current HP drops with it).         |
| Gold       | A flat amount of gold.                                            |

A boon is not offered if you can't pay: not enough gold, not enough HP to survive the
loss, or max HP that would fall below 10.

## Current pools

Percentages are of max HP (70 at the start, so 15% is 10 HP).

| Ancient     | Tier    | Boon                                                      |
| ----------- | ------- | --------------------------------------------------------- |
| Lamplighter | Gift    | 50 gold; +10% max HP; choose a card; Venom Kiss, Flurry   |
|             |         | or Gale; remove 1 Cut                                     |
| Lamplighter | Bargain | Rare card choice, lose 75 gold; random relic, lose 15% HP |
|             |         | gain 150 gold, lose 10% max HP                            |
| Gravewarden | Gift    | 50 gold; +10% max HP; choose a card                       |
| Gravewarden | Bargain | 160 gold for 10% max HP; 90 gold for 6% max HP; Gale or   |
|             |         | Flurry for 9% max HP; random relic for 10% max HP or 15%  |
|             |         | HP; rare card choice for 75 gold                          |
| Ashweather  | Gift    | Full heal; +10% max HP; 50 gold; remove 1 Cut             |
| Ashweather  | Bargain | Remove 2 Cut or 2 Shroud for 10% HP; +20% max HP for 75   |
|             |         | gold; random relic for 15% HP                             |

The rare card bargain costs 75 gold, not 100, because a run starts with 99 gold and a
boon you can't pay for is never offered.

## Adding more

Everything lives in `crates/core/src/ancient.rs`: add a variant to `Gain` or `Cost`,
handle it in `Boon::description`, `Cost::affordable` and `Run::apply_boon`, then put
boons in an ancient's `pool`. Tests check that every ancient can always fill one gift
and two bargain slots at the start of a run.

[enemies]: enemies.md
