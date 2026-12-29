# Ancients

An ancient greets you at the start of each act and offers **three relics**, always in
this order:

1. one **gift**: good, and free;
2. two **bargains**: stronger, but each has a cost.

Every offer is a relic. Each ancient has three gifts and six to nine bargains.
You heal to full before choosing. These relics have the rarity
**Ancient**: only that ancient ever offers them. They never drop from elites, appear in
shops or come from bosses. A relic you already own is not offered again.

| Ancient               | Style                                          |
| --------------------- | ---------------------------------------------- |
| Orrin the Lamplighter | Light: energy, cards, gold, early Strength.    |
| Sethe, Gravewarden    | Death and blood: Block, kills feed you.        |
| Mother Ashweather     | Weather and mending: healing, Weak and Poison. |

Each act has its own ancient, in a fixed order: the Lamplighter, then the Gravewarden,
then Mother Ashweather. Each brings their own enemies; see [enemies][enemies].

## Costs

If a relic has a built-in drawback, that is the entire price of the bargain.
Otherwise, the ancient charges a percentage of max HP.

| Cost       | What it takes                                                     |
| ---------- | ----------------------------------------------------------------- |
| HP percent | That % of max HP as current HP. Never kills: you keep at least 1. |
| Max HP %   | That % of max HP, permanently (current HP drops with it).         |
| Gold       | That much gold (Pedlar's Coin: 50). Not offered if you have less. |

A bargain is not offered if you can't pay: not enough HP to survive the loss, or max HP
that would fall below 10. Percentages are of max HP (70 at the start, so 15% is 10 HP).

## Current pools

| Ancient    | Tier    | Relic               | Effect                               | Cost       |
| ---------- | ------- | ------------------- | ------------------------------------ | ---------- |
| Orrin      | Gift    | Orrin's Taper       | Combat start: 1 Dexterity            | free       |
| Orrin      | Gift    | Oil Purse           | After a fight: 8 gold                | free       |
| Orrin      | Bargain | Pedlar's Coin       | Choose 1 of 3 gray cards             | 50 gold    |
| Orrin      | Bargain | Burning Wick        | Combat start: 2 Strength             | 20% HP     |
| Orrin      | Bargain | Beacon Lens         | Draw 2 extra cards a turn            | 12% max HP |
| Orrin      | Bargain | Merchant's Lamp     | After a fight: 25 gold               | 8% max HP  |
| Orrin      | Bargain | Haggler's Lamp      | Shops: 4 gray cards, 40% off         | 8% max HP  |
| Orrin      | Bargain | Tithe Chest         | Gain 250 gold                        | 10 max HP  |
| Orrin      | Bargain | Overfull Satchel    | Draw 2 extra cards a turn            | 3 HP/fight |
| Sethe      | Gift    | Warden's Keyring    | Keep up to 6 Block                   | free       |
| Sethe      | Gift    | Barrow Dust         | Playing a Power: 6 Block             | free       |
| Sethe      | Gift    | Crucible            | Starter becomes awakened             | free       |
| Sethe      | Bargain | Brazier Coal        | +1 Energy each turn                  | 10% max HP |
| Sethe      | Bargain | Sexton's Spade      | Enemies start Vulnerable (2)         | 8% max HP  |
| Sethe      | Bargain | Blood Ledger        | Enemy dies: 1 Energized              | 20% HP     |
| Sethe      | Bargain | Grave Wax           | First turn: 14 Block                 | 15% HP     |
| Sethe      | Bargain | Reaper's Tally      | Enemy dies: 1 Strength (not minions) | 10% max HP |
| Sethe      | Bargain | Grave-robber's Hook | Elite fight: choose 1 of 3 gray      | 20% HP     |
| Sethe      | Bargain | Bone Chime          | Fight start: a gray card in hand     | -1 draw    |
| Sethe      | Bargain | Bloodied Banner     | Combat start: 3 Strength             | 12 max HP  |
| Sethe      | Bargain | Obsidian Crown      | +1 Energy each turn                  | -1 draw    |
| Ashweather | Gift    | Mender's Ash        | After a fight: heal 6 HP             | free       |
| Ashweather | Gift    | Weatherglass        | Enemies start Weak (1)               | free       |
| Ashweather | Gift    | Pressed Posy        | First gray card each fight: heal 5   | free       |
| Ashweather | Bargain | Rain Charm          | Turn start: 3 Block                  | 10% max HP |
| Ashweather | Bargain | Ashfall Hourglass   | Combat start: 2 Dex, 1 Str           | 25% HP     |
| Ashweather | Bargain | Hailstone           | Playing an Attack: 2 Block           | 15% HP     |
| Ashweather | Bargain | Fogbank             | Turn start: 1 Poison to all          | 8% max HP  |
| Ashweather | Bargain | Heirloom Locket     | A deck card is Innate for the run    | 10% max HP |
| Ashweather | Bargain | Chalice of Rot      | Enemies start with 6 Poison          | No resting |
| Ashweather | Bargain | Ash Crown           | +1 Energy each turn                  | 0 costs 1  |
| Ashweather | Bargain | Furnace Door        | Deck costs 1 less per card           | -1 draw    |

Ash Crown and Furnace Door are Keeper-only. Draw penalties apply every turn.

The six gray relics (Pedlar's Coin, Haggler's Lamp, Grave-robber's Hook, Bone Chime,
Pressed Posy, Heirloom Locket) joined the pools later. A bigger pool changes
which relics a seed offers, so a seed's offers are not what they were before. They are
not offered in Quick Play, and neither are Oil Purse, Merchant's Lamp and Tithe Chest
(see [quick play][qp]). Each one is described in [relics].

Relics that change your base Energy each turn (Brazier Coal, Obsidian Crown, Ash Crown)
are never offered by the first ancient; they come only from the later ones. Energy for a
single turn (Opening Spark) is fine anywhere.
Chalice of Rot blocks rest healing but still allows upgrades and ancient healing.

## Adding more

Write the relic's file in `crates/core/src/relic/` with the rarity `Ancient`, list it in
`RelicId`, and put it in the `gifts` or `bargains` of one ancient in
`crates/core/src/ancient/`. Tests check that every ancient relic is offered by exactly
one ancient, and that every ancient can always fill one gift and two bargain slots.

[enemies]: enemies.md
[qp]: quick-play.md
[relics]: relics.md
