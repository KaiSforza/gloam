# Gloam: Relics

48 relics: 2 starters, 9 common, 8 uncommon, 4 rare, 7 boss and 18 ancient (only the
ancients offer these; see [ancients][ancients]). All are built in `gloam-core`.

| Relic            | Rarity   | Effect                                                   |
| ---------------- | -------- | -------------------------------------------------------- |
| Pale Wick        | starter  | First turn of each combat: draw 2 extra cards            |
| Marrow Bead      | common   | Heal 4 HP after winning a fight                          |
| Mourning Veil    | common   | Start of your turn: gain 2 Block                         |
| Heartwood        | common   | On pickup: gain 7 max HP                                 |
| Quiet Bell       | common   | When your discard is reshuffled: gain 4 Block            |
| Whetstone Chip   | common   | Each hit of the first Attack each combat deals 4 extra   |
| Rusted Spur      | uncommon | Start of combat: gain 1 Strength                         |
| Adder Fang       | uncommon | Applying Poison to an enemy applies 1 more               |
| Cutpurse's Glove | uncommon | The first 0-cost card you play each turn draws a card    |
| Widow's Comb     | rare     | When a poisoned enemy dies, its Poison spreads to all    |
|                  |          | other living enemies                                     |
| Stillwater Pearl | rare     | Keep up to 12 Block at the start of your turn            |
| Obsidian Crown   | boss     | Gain 1 Energy each turn. Draw 1 fewer card each turn     |
| Bloodied Banner  | boss     | Start of combat: gain 3 Strength. On pickup: lose 12 max |
|                  |          | HP                                                       |
| Overfull Satchel | boss     | Draw 2 extra cards each turn. Lose 3 HP at the start of  |
|                  |          | each combat (Block doesn't help)                         |
| Chalice of Rot   | boss     | Enemies start combat with 4 Poison. No healing at rest   |
|                  |          | sites                                                    |

## How they work

- **Whetstone Chip:** the first Attack you play gets +4 damage on every hit it makes,
  against every enemy it hits. It is added to the printed damage, so Strength, Weak and
  Vulnerable all apply to it. Later Attacks are normal.
- **Quiet Bell:** triggers whenever the draw pile runs out and the discard is shuffled
  back in, even mid-turn.
- **Cutpurse's Glove:** "0-cost" means the card's cost is 0. Once per
  turn.
- **Widow's Comb:** spreads the dead enemy's full Poison to every other living enemy. It
  also works when Poison itself kills. Nothing happens if it was the last enemy.
- **Stillwater Pearl:** at the start of your turn your Block drops to 12 if it is higher,
  and is otherwise all kept (so it stacks, up to 12).
- **Obsidian Crown:** the extra Energy and the smaller draw both apply from turn 1.
- **Overfull Satchel:** the 3 HP is lost once, as the combat starts, before you draw.
  It ignores Block and can kill you.
- **Bloodied Banner:** the Strength arrives with each combat. The max HP loss happens
  once, on pickup, and never takes you below 1.
- **Chalice of Rot:** stops the "Rest" option at rest sites (you can still upgrade a card
  there). It does not stop Marrow Bead, an ancient's full heal or an
  event's heal.

## More relics

Everyone can be offered these, except the Keeper's Smoldering Wick.

| Relic              | Rarity   | Effect                                            |
| ------------------ | -------- | ------------------------------------------------- |
| Tin Candle         | common   | First turn of each combat: gain 8 Block           |
| Gilded Tooth       | common   | On pickup: gain 80 gold                           |
| Ember Locket       | uncommon | Whenever you exhaust a card, gain 3 Block         |
| Grave Salt         | uncommon | Whenever an enemy dies, gain 4 Block              |
| Opening Spark      | uncommon | First turn of each combat: 1 extra Energy         |
| Wayfarer's Whistle | rare     | Draw 1 extra card each turn                       |
| Tithe Chest        | boss     | On pickup: gain 250 gold, lose 10 max HP          |
| Smoldering Wick    | uncommon | Keeper only: playing an X-cost card gives 4 Block |

- **Tin Candle** and **Opening Spark:** only the first turn of a combat.
- **Grave Salt:** triggers for every enemy that dies, including ones that split or
  summon.
- **Ember Locket:** triggers on every exhaust, including Ethereal cards at turn end.
- **Tithe Chest:** the max HP loss never takes you below 1.

## The Keeper's relics

These are only offered to the Keeper (the Haunter's relics are offered to both).

| Relic            | Rarity   | Effect                                                |
| ---------------- | -------- | ----------------------------------------------------- |
| Keeper's Lantern | starter  | The first card you play each turn costs 1 less        |
| Soot Lens        | common   | Cards that cost 3 or more cost 1 less                 |
| Wick Clippings   | common   | When you exhaust a card, gain 1 Energy next turn      |
| Bottomless Flask | uncommon | X is 1 higher                                         |
| Banked Flame     | rare     | Unspent Energy (up to 2) carries into the next turn   |
| Ash Crown        | boss     | Gain 1 Energy each turn. Cards that cost 0 cost 1     |
| Furnace Door     | boss     | Start of combat: every card in your deck costs 1 less |

- **Soot Lens:** goes by the printed cost, so a card cut to 3 doesn't count, and X cards
  and unplayable cards never do.
- **Wick Clippings:** triggers on every exhaust, including Ethereal cards at turn end.
- **Banked Flame:** at the end of your turn, before the hand is discarded.
- **Ash Crown:** the printed 0 becomes 1; X cards are unchanged.
- **Furnace Door:** covers the deck as the fight starts; cards made mid-fight aren't cut.
  Unlike the other boss relics it has no drawback yet.

## Where they come from

- **Starter:** Pale Wick for the Haunter, Keeper's Lantern for the Keeper.
- **Elite drops and shops:** any common, uncommon or rare relic you don't own. Elites
  roll rarity 50 / 33 / 17 (common / uncommon / rare). Shop prices are 150 / 250 / 300.
- **Treasure chests:** one floor of every map is all chests. Each holds a random common
  or uncommon relic you don't own (rarity 50 / 33, never rare).
- **Ancients:** each of the three ancients offers their own six relics (rarity
  Ancient), a gift or a bargain at the start of the act. No other source gives them. See
  [ancients][ancients].
- **Bosses:** beating the boss offers a choice of 3 boss relics (fewer if you already own
  some). Taking one forfeits the others. Boss relics are never dropped, sold or offered by
  ancients. Each has a drawback. The reward screen has a "Choose a relic" option that
  opens them side by side, like a card choice; rest on one for its details.

[ancients]: ancients.md
