# Gloam: Relics

58 relics: 3 starters, 12 common, 11 uncommon, 7 rare and 25 ancient. All are built in
`gloam-core`. Ancients are only offered by the three [ancients][ancients]; the rest come
from elites, shops and treasure chests (see "Where they come from").

"For" is whose pool the relic is in. Percentages after an ancient's relic are the price
of taking it as a bargain: HP is current HP (a rest heals it), max HP is permanent.
`gloam-core`'s `relic/` folder is the source of truth; `scripts/relics_list.nu` prints
the live list.

| Relic              | Rarity   | For     | Effect                                      |
| ------------------ | -------- | ------- | ------------------------------------------- |
| Keeper's Lantern   | starter  | Keeper  | The first card you play each turn costs 1   |
|                    |          |         | less                                        |
| Pale Wick          | starter  | Haunter | First turn of each combat: draw 2 extra     |
|                    |          |         | cards                                       |
| Tin Terrarium      | starter  | Witch   | Combat start: Grow Mush 5. Each later turn: |
|                    |          |         | Grow Mush 1                                 |
| Cap Hook           | common   | Witch   | When an enemy kills Mush: gain 4 Block      |
| Cork Waterer       | common   | Witch   | Turn start: heal Mush 3 if an attack cost   |
|                    |          |         | him HP last turn                            |
| Dew Vial           | common   | Witch   | Whenever Mush appears: gain 3 Block         |
| Gilded Tooth       | common   | any     | On pickup: gain 80 gold                     |
| Heartwood          | common   | any     | On pickup: gain 7 max HP                    |
| Marrow Bead        | common   | any     | After winning a fight: heal 4 HP            |
| Mourning Veil      | common   | any     | End of your turn: gain 2 Block              |
| Quiet Bell         | common   | any     | When your discard is reshuffled: gain 4     |
|                    |          |         | Block                                       |
| Soot Lens          | common   | Keeper  | Cards that cost 3 or more cost 1 less       |
| Tin Candle         | common   | any     | First turn of each combat: gain 8 Block     |
| Whetstone Chip     | common   | any     | The first Attack each combat deals 4 extra  |
|                    |          |         | on every hit                                |
| Wick Clippings     | common   | Keeper  | When you exhaust a card: gain 1 Energized   |
| Adder Fang         | uncommon | any     | Applying Poison applies 1 more              |
| Bottomless Flask   | uncommon | Keeper  | X is 1 higher                               |
| Clay Planter       | uncommon | Witch   | If Mush is gone, Grow Mush 8 instead        |
| Cutpurse's Glove   | uncommon | any     | The first 0-cost card each turn draws a     |
|                    |          |         | card                                        |
| Ember Locket       | uncommon | any     | Whenever you exhaust a card: gain 3 Block   |
| Grave Salt         | uncommon | any     | Whenever an enemy dies: gain 4 Block        |
| Opening Spark      | uncommon | any     | First turn of each combat: 1 extra Energy   |
| Root Spindle       | uncommon | Witch   | Excess healing from cards becomes Block     |
| Rusted Spur        | uncommon | any     | Start of combat: gain 1 Strength            |
| Smoldering Wick    | uncommon | Keeper  | Whenever you play an X-cost card: gain 4    |
|                    |          |         | Block                                       |
| Spore Sieve        | uncommon | Witch   | While Mush lives, applying Spore applies 2  |
|                    |          |         | more                                        |
| Amber Gills        | rare     | Witch   | Block stops a whole hit while Mush is out:  |
|                    |          |         | 3 Spore on the attacker                     |
| Banked Flame       | rare     | any     | Unspent Energy carries into the next turn   |
| Hollow Acorn       | rare     | Witch   | When an enemy kills Mush: add an Acorn Seed |
|                    |          |         | (a Seed Bed that exhausts)                  |
| Rain Catcher       | rare     | Witch   | Keep up to 4 Block at the start of your     |
|                    |          |         | turn                                        |
| Stillwater Pearl   | rare     | any     | Keep up to 12 Block at the start of your    |
|                    |          |         | turn                                        |
| Wayfarer's Whistle | rare     | any     | Draw 1 extra card each turn                 |
| Widow's Comb       | rare     | any     | A poisoned enemy that dies spreads its      |
|                    |          |         | Poison to the others                        |
| Ashfall Hourglass  | ancient  | any     | Start of combat: +2 Dexterity, +1 Strength. |
|                    |          |         | 25% HP                                      |
| Ash Crown          | ancient  | Keeper  | +1 Energy each turn. Cards that cost 0 cost |
|                    |          |         | 1                                           |
| Barrow Dust        | ancient  | any     | Whenever you play a Power: gain 6 Block     |
| Beacon Lens        | ancient  | any     | Draw 2 extra cards each turn. 12% max HP    |
| Blood Ledger       | ancient  | any     | Whenever an enemy dies: gain 1 Energized.   |
|                    |          |         | 20% HP                                      |
| Bloodied Banner    | ancient  | any     | Start of combat: +3 Strength. Pickup: lose  |
|                    |          |         | 12 max HP                                   |
| Brazier Coal       | ancient  | any     | +1 Energy each turn. 10% max HP             |
| Burning Wick       | ancient  | any     | Start of combat: +2 Strength. 20% HP        |
| Chalice of Rot     | ancient  | any     | Combat start: 6 Poison to ALL enemies. No   |
|                    |          |         | rest healing                                |
| Fogbank            | ancient  | any     | Start of your turn: 1 Poison to ALL         |
|                    |          |         | enemies. 8% max HP                          |
| Furnace Door       | ancient  | Keeper  | Combat start: every card in the deck costs  |
|                    |          |         | 1 less. Draw 1 fewer each turn              |
| Grave Wax          | ancient  | any     | First turn of each combat: gain 14 Block.   |
|                    |          |         | 15% HP                                      |
| Hailstone          | ancient  | any     | Whenever you play an Attack: gain 2 Block.  |
|                    |          |         | 15% HP                                      |
| Mender's Ash       | ancient  | any     | After each fight: heal 6 HP                 |
| Merchant's Lamp    | ancient  | any     | After each fight: gain 25 gold. 8% max HP   |
| Obsidian Crown     | ancient  | any     | +1 Energy each turn. Draw 1 fewer card each |
|                    |          |         | turn                                        |
| Oil Purse          | ancient  | any     | After each fight: gain 8 gold               |
| Orrin's Taper      | ancient  | any     | Start of combat: gain 1 Dexterity           |
| Overfull Satchel   | ancient  | any     | Draw 2 extra cards each turn. Lose 3 HP at  |
|                    |          |         | the start of each combat                    |
| Rain Charm         | ancient  | any     | Start of your turn: gain 3 Block. 10% max   |
|                    |          |         | HP                                          |
| Reaper's Tally     | ancient  | any     | Whenever an enemy dies: gain 1 Strength.    |
|                    |          |         | 10% max HP                                  |
| Sexton's Spade     | ancient  | any     | Enemies start each combat with 2            |
|                    |          |         | Vulnerable. 8% max HP                       |
| Tithe Chest        | ancient  | any     | Pickup: gain 250 gold, lose 10 max HP       |
| Warden's Keyring   | ancient  | any     | Keep up to 6 Block at the start of your     |
|                    |          |         | turn                                        |
| Weatherglass       | ancient  | any     | Enemies start each combat with 1 Weak       |

## Who offers the ancients

- **Lamplighter:** gifts Orrin's Taper and Oil Purse. Bargains: Burning Wick, Beacon
  Lens, Merchant's Lamp. Built-in price: Tithe Chest, Overfull Satchel.
- **Gravewarden:** gifts Warden's Keyring and Barrow Dust. Bargains: Brazier Coal,
  Sexton's Spade, Blood Ledger, Grave Wax, Reaper's Tally. Built-in price: Bloodied
  Banner, Obsidian Crown.
- **Ashweather:** gifts Mender's Ash and Weatherglass. Bargains: Rain Charm, Ashfall
  Hourglass, Hailstone, Fogbank. Built-in price: Chalice of Rot, Ash Crown, Furnace Door
  (the last two for the Keeper).

## How they work

- **Statuses:** relics that change a rule put a status under you as the combat starts,
  so you can see what they will do before they do it: Murk (Mourning Veil), Power
  (Whetstone Chip), Steadfast (Stillwater Pearl, Warden's Keyring, Rain Catcher), Tally,
  Dawnward, Bracing (Grave Wax), Soot Lens, First Light and Ashen. Two relics of one
  kind add up: Pearl plus Keyring keep up to 18 Block.
- **Block:** a relic's Block is an ordinary Block gain. Dexterity adds to it once per
  gain and Frail takes a quarter off the total. Kept Block is only a cap on what is left
  at your next turn: new Block stacks on top.
- **Whetstone Chip:** gives you 4 **Power**, spent by the first Attack you play. That
  Attack gets +4 damage on every hit, against every enemy it hits. It is added to the
  printed damage, so Strength, Weak and Vulnerable all apply. Later Attacks are normal.
- **Quiet Bell:** triggers whenever the draw pile runs out and the discard is shuffled
  back in, even mid-turn.
- **Cutpurse's Glove:** "0-cost" means the card's cost is 0. Once per turn.
- **Widow's Comb:** spreads the dead enemy's full Poison to every other living enemy. It
  also works when Poison itself kills. Nothing happens if it was the last enemy.
- **Grave Salt:** triggers for every enemy that dies, including ones that split or
  summon. Mush is not an enemy.
- **Banked Flame:** at the end of your turn, before the hand is discarded; all of the
  unspent Energy comes with you, into the next turn of the same fight only.
- **Ember Locket and Wick Clippings:** trigger on every exhaust, including Ethereal
  cards at turn end.
- **Soot Lens:** goes by the printed cost, so a card cut to 3 doesn't count, and X cards
  and unplayable cards never do. **Ash Crown:** the printed 0 becomes 1; X cards are
  unchanged. **Furnace Door:** covers the deck as the fight starts; cards made mid-fight
  aren't cut.
- **Energy and draw relics** (Obsidian Crown, Brazier Coal, Ash Crown, Overfull Satchel,
  Beacon Lens) apply from turn 1. Satchel's 3 HP is lost once as the combat starts,
  before you draw, ignores Block and can kill you.
- **Bloodied Banner and Tithe Chest:** the max HP loss happens once, on pickup, and never
  takes you below 1. **Chalice of Rot:** stops the "Rest" option at rest sites (you can
  still upgrade a card there). It does not stop Marrow Bead, an ancient's full heal or
  an event's heal.
- **Oil Purse, Merchant's Lamp and Mender's Ash** pay after every won fight: normal,
  elite and boss.

## Where they come from

- **Starter:** Pale Wick for the Haunter, Keeper's Lantern for the Keeper, Tin Terrarium
  for the Witch.
- **Elite drops and shops:** any common, uncommon or rare relic you don't own that is in
  your pool. Elites roll rarity 50 / 33 / 17 (common / uncommon / rare). Shop prices are
  150 / 250 / 300. A shop never sells a relic that gives back less gold than it costs
  (so never Gilded Tooth, 80 gold).
- **Treasure chests:** one floor of every map is all chests. Each holds a random common
  or uncommon relic you don't own (rarity 50 / 33, never rare).
- **Ancients:** each of the three ancients offers its own exclusive relics (rarity
  ancient), a gift or a bargain at the start of the act. No other source gives them. See
  [ancients][ancients].

[ancients]: ancients.md