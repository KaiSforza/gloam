# Gloam: Relics

85 relics: 6 starters (3 of them awakened), 17 common, 17 uncommon, 13 rare and 32
ancient. All are built in `gloam-core`. Ancients are only offered by the three
[ancients][ancients]; the awakened starters come only from the Crucible; the rest come
from elites, shops and treasure chests (see "Where they come from").

"For" is whose pool the relic is in. Percentages after an ancient's relic are the price
of taking it as a bargain: HP is current HP (a rest heals it), max HP is permanent.
`gloam-core`'s `relic/` folder is the source of truth; `scripts/relics_list.nu` prints
the live list. Ideas not yet built are in [relic-ideas][ideas].

| Relic               | Rarity   | For     | Effect                                      |
| ------------------- | -------- | ------- | ------------------------------------------- |
| Keeper's Lantern    | starter  | Keeper  | The first card you play each turn costs 1   |
|                     |          |         | less                                        |
| Pale Wick           | starter  | Haunter | First turn of each combat: draw 2 extra     |
|                     |          |         | cards                                       |
| Tin Terrarium       | starter  | Witch   | Combat start: Grow Mush 5. Each later turn: |
|                     |          |         | Grow Mush 1                                 |
| Beacon Lantern      | awakened | Keeper  | The first card you play each turn costs 2   |
|                     |          |         | less                                        |
| Dark Cave           | awakened | Witch   | Combat start: Grow Mush 7. Each later turn: |
|                     |          |         | Grow Mush 3                                 |
| Waxen Wick          | awakened | Haunter | First turn: draw 3 extra cards. Each later  |
|                     |          |         | turn: draw 1 extra                          |
| Anvil Tooth         | common   | any     | Offered cards are upgraded 50% of the time, |
|                     |          |         | not 25%                                     |
| Cap Hook            | common   | Witch   | When an enemy kills Mush: gain 4 Block      |
| Cork Waterer        | common   | Witch   | Turn start: heal Mush 3 if an attack cost   |
|                     |          |         | him HP last turn                            |
| Dew Vial            | common   | Witch   | Whenever Mush appears: gain 3 Block         |
| Gilded Tooth        | common   | any     | On pickup: gain 80 gold                     |
| Heartwood           | common   | any     | On pickup: gain 7 max HP                    |
| Marrow Bead         | common   | any     | After winning a fight: heal 4 HP            |
| Mason's Chisel      | common   | any     | On pickup: upgrade 2 random Skills          |
| Mortuary Bell       | common   | any     | Status cards you draw are exhausted at once |
| Mourning Veil       | common   | any     | End of your turn: gain 2 Block              |
| Quiet Bell          | common   | any     | When your discard is reshuffled: gain 4     |
|                     |          |         | Block                                       |
| Smith's Anvil       | common   | any     | On pickup: upgrade 2 random Attacks         |
| Soot Lens           | common   | Keeper  | Cards that cost 3 or more cost 1 less       |
| Thrifty Scribe      | common   | any     | A card reward has one more choice: 25 gold  |
|                     |          |         | instead of a card                           |
| Tin Candle          | common   | any     | First turn of each combat: gain 8 Block     |
| Whetstone Chip      | common   | any     | The first Attack each combat deals 4 extra  |
|                     |          |         | on every hit                                |
| Wick Clippings      | common   | Keeper  | When you exhaust a card: gain 1 Energized   |
| Adder Fang          | uncommon | any     | Applying Poison applies 1 more              |
| Ash Ledger          | uncommon | any     | Whenever you exhaust a card, a random card  |
|                     |          |         | in your hand costs 1 less this turn         |
| Bottomless Flask    | uncommon | Keeper  | X is 1 higher                               |
| Cinder Urn          | uncommon | Haunter | When you exhaust a card: 3 damage to a      |
|                     |          |         | random enemy                                |
| Clay Planter        | uncommon | Witch   | If Mush is gone, Grow Mush 8 instead        |
| Cutpurse's Glove    | uncommon | any     | The first 0-cost card each turn draws a     |
|                     |          |         | card                                        |
| Ember Locket        | uncommon | any     | Whenever you exhaust a card: gain 3 Block   |
| Grave Salt          | uncommon | any     | Whenever an enemy dies: gain 4 Block        |
| Hearth Tongs        | uncommon | any     | When you rest at a rest site: a random card |
|                     |          |         | in your deck is upgraded                    |
| Lucky Folio         | uncommon | any     | Combat start: add a random card to your     |
|                     |          |         | hand. It costs 0 and exhausts               |
| Opening Spark       | uncommon | any     | First turn of each combat: 1 extra Energy   |
| Pewter Rod          | uncommon | any     | Each hit that gets through your Block deals |
|                     |          |         | 1 less                                      |
| Prospector's Lens   | uncommon | any     | Rare cards appear twice as often in offers  |
| Root Spindle        | uncommon | Witch   | Excess healing from cards becomes Block     |
| Rusted Spur         | uncommon | any     | Start of combat: gain 1 Strength            |
| Smoldering Wick     | uncommon | Keeper  | Whenever you play an X-cost card: gain 4    |
|                     |          |         | Block                                       |
| Spore Sieve         | uncommon | Witch   | While Mush lives, applying Spore applies 2  |
|                     |          |         | more                                        |
| Amber Gills         | rare     | Witch   | Block stops a whole hit while Mush is out:  |
|                     |          |         | 3 Spore on the attacker                     |
| Banked Ember        | rare     | any     | The first card you would exhaust each       |
|                     |          |         | combat goes to your discard instead         |
| Banked Flame        | rare     | any     | Unspent Energy carries into the next turn   |
| Chime of Chance     | rare     | any     | Every 5th card you play in a combat returns |
|                     |          |         | a random card from your discard to your     |
|                     |          |         | hand                                        |
| Dust Mote           | rare     | any     | When you reshuffle: add a random Ethereal   |
|                     |          |         | card to the draw pile                       |
| Hollow Acorn        | rare     | Witch   | When an enemy kills Mush: add an Acorn Seed |
|                     |          |         | (a Seed Bed that exhausts)                  |
| Rain Catcher        | rare     | Witch   | Keep up to 4 Block at the start of your     |
|                     |          |         | turn                                        |
| Sagging Plate       | rare     | any     | You can't lose more than 25 HP per enemy    |
|                     |          |         | turn, in total                              |
| Stillwater Pearl    | rare     | any     | Keep up to 12 Block at the start of your    |
|                     |          |         | turn                                        |
| Tally Stick         | rare     | any     | Every 3 cards you exhaust in a turn: gain 1 |
|                     |          |         | Dexterity this turn                         |
| Wayfarer's Whistle  | rare     | any     | Draw 1 extra card each turn                 |
| Wide Loom           | rare     | any     | Every other combat, a second card reward    |
|                     |          |         | follows the first                           |
| Widow's Comb        | rare     | any     | A poisoned enemy that dies gives all its    |
|                     |          |         | Poison to one random other enemy            |
| Ashfall Hourglass   | ancient  | any     | Start of combat: +2 Dexterity, +1 Strength. |
|                     |          |         | 25% HP                                      |
| Ash Crown           | ancient  | Keeper  | +1 Energy each turn. Cards that cost 0 cost |
|                     |          |         | 1                                           |
| Barrow Dust         | ancient  | any     | Whenever you play a Power: gain 6 Block     |
| Beacon Lens         | ancient  | any     | Draw 2 extra cards each turn. 12% max HP    |
| Blood Ledger        | ancient  | any     | Whenever an enemy dies: gain 1 Energized.   |
|                     |          |         | 20% HP                                      |
| Bloodied Banner     | ancient  | any     | Start of combat: +3 Strength. Pickup: lose  |
|                     |          |         | 12 max HP                                   |
| Bone Chime          | ancient  | any     | Each fight starts with a random gray card   |
|                     |          |         | in your hand, for that fight. Draw 1 fewer  |
|                     |          |         | card each turn                              |
| Brazier Coal        | ancient  | any     | +1 Energy each turn. 10% max HP             |
| Burning Wick        | ancient  | any     | Start of combat: +2 Strength. 20% HP        |
| Chalice of Rot      | ancient  | any     | Combat start: 6 Poison to ALL enemies. No   |
|                     |          |         | rest healing                                |
| Crucible            | ancient  | any     | On pickup: your starter relic becomes its   |
|                     |          |         | awakened form                               |
| Fogbank             | ancient  | any     | Start of your turn: 1 Poison to ALL         |
|                     |          |         | enemies. 8% max HP                          |
| Furnace Door        | ancient  | Keeper  | Combat start: every card in the deck costs  |
|                     |          |         | 1 less. Draw 1 fewer each turn              |
| Grave Wax           | ancient  | any     | First turn of each combat: gain 14 Block.   |
|                     |          |         | 15% HP                                      |
| Grave-robber's Hook | ancient  | any     | After each elite fight, choose 1 of 3 gray  |
|                     |          |         | cards. 20% HP                               |
| Haggler's Lamp      | ancient  | any     | Shops have 4 gray cards, and gray cards     |
|                     |          |         | cost 40% less. 8% max HP                    |
| Hailstone           | ancient  | any     | Whenever you play an Attack: gain 2 Block.  |
|                     |          |         | 15% HP                                      |
| Heirloom Locket     | ancient  | any     | Choose a card in your deck. It is Innate    |
|                     |          |         | for the run. 10% max HP                     |
| Mender's Ash        | ancient  | any     | After each fight: heal 6 HP                 |
| Merchant's Lamp     | ancient  | any     | After each fight: gain 25 gold. 8% max HP   |
| Obsidian Crown      | ancient  | any     | +1 Energy each turn. Draw 1 fewer card each |
|                     |          |         | turn                                        |
| Oil Purse           | ancient  | any     | After each fight: gain 8 gold               |
| Orrin's Taper       | ancient  | any     | Start of combat: gain 1 Dexterity           |
| Overfull Satchel    | ancient  | any     | Draw 2 extra cards each turn. Lose 3 HP at  |
|                     |          |         | the start of each combat                    |
| Pedlar's Coin       | ancient  | any     | Choose 1 of 3 gray cards to add to your     |
|                     |          |         | deck                                        |
| Pressed Posy        | ancient  | any     | The first gray card you play each fight     |
|                     |          |         | heals 5 HP                                  |
| Rain Charm          | ancient  | any     | Start of your turn: gain 3 Block. 10% max   |
|                     |          |         | HP                                          |
| Reaper's Tally      | ancient  | any     | Whenever an enemy dies: gain 1 Strength.    |
|                     |          |         | Minions don't count. 10% max HP             |
| Sexton's Spade      | ancient  | any     | Enemies start each combat with 2            |
|                     |          |         | Vulnerable. 8% max HP                       |
| Tithe Chest         | ancient  | any     | Pickup: gain 250 gold, lose 10 max HP       |
| Warden's Keyring    | ancient  | any     | Keep up to 6 Block at the start of your     |
|                     |          |         | turn                                        |
| Weatherglass        | ancient  | any     | Enemies start each combat with 1 Weak       |

## Who offers the ancients

- **Lamplighter:** gifts Orrin's Taper, Oil Purse and Pedlar's Coin. Bargains: Burning
  Wick, Beacon Lens, Merchant's Lamp, Haggler's Lamp. Built-in price: Tithe Chest,
  Overfull Satchel.
- **Gravewarden:** gifts Warden's Keyring, Barrow Dust and the Crucible. Bargains:
  Brazier Coal, Sexton's Spade, Blood Ledger, Grave Wax, Reaper's Tally, Grave-robber's
  Hook. Built-in price: Bone Chime, Bloodied Banner, Obsidian Crown.
- **Ashweather:** gifts Mender's Ash, Weatherglass and Pressed Posy. Bargains: Rain
  Charm, Ashfall Hourglass, Hailstone, Fogbank, Heirloom Locket. Built-in price: Chalice
  of Rot, Ash Crown, Furnace Door (the last two for the Keeper).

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
- **Widow's Comb:** gives the dead enemy's full Poison to one random other living enemy.
  It also works when Poison itself kills. Nothing happens if it was the last enemy.
- **Reaper's Tally:** killing a minion (a summoned enemy, marked *Minion* on its status
  row) gives no Strength.
- **Cinder Urn:** only the Haunter is offered it.
- **Grave Salt:** triggers for every enemy that dies, including ones that split or
  summon. Mush is not an enemy.
- **Banked Flame:** at the end of your turn, before the hand is discarded; all of the
  unspent Energy comes with you, into the next turn of the same fight only.
- **Ember Locket, Wick Clippings, Cinder Urn, Ash Ledger and Tally Stick:** trigger on
  every exhaust, including Ethereal cards at turn end. Tally Stick counts per turn, and
  its Dexterity ends with the turn (after your end-of-turn Block).
- **Banked Ember:** the first card that would be exhausted goes to the discard pile
  instead, with no exhaust trigger. It never saves a Status or Curse card, and the Ember
  stays unspent until a real card is saved.
- **Mortuary Bell:** a Status card (Burn; not a Curse like Gnaw) exhausts the moment it
  is drawn, so it also triggers the exhaust relics above.
- **Pewter Rod:** shaves each attack hit (and Thorns, and Burn) by 1 after your Block, and
  before Mush takes the rest. Poison and HP loss are not hits.
- **Sagging Plate:** caps the HP the whole enemy turn takes off you. Block and Mush soak
  first. It does not cap what you lose on your own turn.
- **Lucky Folio, Chime of Chance and Dust Mote:** random cards come from the pool of
  cards the character can be offered. The Folio card costs 0 and exhausts for this
  fight only. Chime returns a random card (never a Status or Curse) from the discard
  pile if the hand has room. The Dust Mote card is Ethereal: lost if not played the turn
  it is drawn.
- **Anvil Tooth, Prospector's Lens:** change the odds of offered cards in rewards, shops
  and event card choices. A boss still offers only rares.
- **Mason's Chisel, Smith's Anvil, Hearth Tongs:** upgrade only cards that can still be
  upgraded; a coin with fewer than two to upgrade upgrades what there is.
- **Thrifty Scribe:** an entry beside "Add a card to your deck" on the rewards screen.
  **Wide Loom:** the second choice steps forward when the first is taken, skipped or
  swapped for gold.
- **Crucible:** the starter relic takes its awakened form in the same place on the belt,
  and the Crucible itself is spent. Awakened starters are never offered anywhere else.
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
- **The gray relics** (see "Gray cards" in [cards][cards]): **Pedlar's Coin** opens a
  choice of 3 gray cards as soon as you take it. **Grave-robber's Hook** queues a choice
  of 3 behind the card reward of every elite fight (after Wide Loom's second one).
  **Haggler's Lamp** makes each shop you enter have 4 gray cards for 40% less.
  **Bone Chime** adds a random gray card to your hand as each fight starts, for that
  fight only (a full hand sends it to the discard pile) and takes 1 card off every
  draw. **Pressed Posy** heals 5 HP, up to max HP, on the first gray card you play in a
  fight, whether it came from the deck or Bone Chime. **Heirloom Locket** opens the
  deck picker once you take it, and nothing else can be done until you pick: the card
  stays Innate for the run and shows "Innate." in the deck. A Curse, a Status card or
  a card that is Innate already can't be chosen; if no card qualifies there is no pick.
- **Quick Play:** the six gray relics, Oil Purse, Merchant's Lamp and Tithe Chest are
  never offered by the Ancient there (there are no gray cards and no gold).
- **A full hand:** drawing into a full hand (10 cards) stops, and a created card goes to
  the discard pile; either way the log and the screen say "Hand is full...".

## Where they come from

- **Starter:** Pale Wick for the Haunter, Keeper's Lantern for the Keeper, Tin Terrarium
  for the Witch. Their awakened forms come from the Crucible.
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
[cards]: cards.md
[ideas]: relic-ideas.md
