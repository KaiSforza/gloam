# The Witch — character draft

The Witch raises a mushroom that stands between her and the enemy. A healthy
mushroom buys her time and makes some of her attacks and defenses stronger.
She can sling poisonous spores herself, but tending her mushroom is how she
keeps applying pressure through a long fight.

**Starting stats:** 64 max HP, 3 Energy per turn, and a 12-card deck:
5 Needlecast, 5 Capguard, 1 Seed Bed, 1 Spore Shot. Numbers are first-pass
playtest values. The list has 25 cards, including the four starters, and 10
Witch-only relics, including her starter.

## The mushroom

- **One mushroom, one front line.** The starter relic plants it at **5/5 HP**
  at combat start. It has its own current HP, max HP, and Block. It does not
  take turns or attack on its own.
- **Every enemy attack hit** goes through mushroom Block, then mushroom HP,
  then Witch Block and Witch HP. A hit that kills the mushroom still spills
  through, and subsequent hits go straight to the Witch. Enemy debuffs still
  affect the Witch. Poison ticking on the Witch and direct HP loss bypass the
  mushroom. Example: with 2 mushroom Block, 5 mushroom HP, and 3 Witch Block,
  a 12-damage hit kills the mushroom and costs the Witch 2 HP.
- **Tending.** Mushroom Block normally clears at the start of the Witch's
  turn. Healing cannot exceed max HP. Growing raises max HP without healing;
  cards that do both grow first. The starter relic gives **+1 max HP at the
  start of each turn after turn one** while the mushroom is alive.
- **Replanting.** At 0 HP the mushroom is gone until a card plants it again.
  A new mushroom starts at 5/5 with no Block and none of the old one's growth.
  Nothing carries between fights. Mushroom-only cards are unplayable while
  it is gone; cards with an explicit fallback still work.
- **Health scaling.** “Mushroom HP” means current HP unless the card says max
  HP. Read it when resolving the effect. Scaling attacks use normal damage
  modifiers. This rewards protecting the mushroom now, even if its max HP
  has already grown.

A compact combat readout:

```text
THE WITCH  52/64 HP  [3 Block]     MUSHROOM  7/11 HP  [4 Block]
                                     Intercepts enemy attacks
```

## Cards

### Starters (4)

| Card       | Type   | Cost | Effect                                               |
| ---------- | ------ | ---- | ---------------------------------------------------- |
| Needlecast | Attack | 1    | Deal 6 damage.                                       |
| Capguard   | Skill  | 1    | Mushroom gains 6 Block. If absent, you gain 5 Block. |
| Seed Bed   | Skill  | 1    | Plant a mushroom. If alive, heal it for 4 instead.   |
| Spore Shot | Attack | 1    | Deal 4 damage. Apply 2 Poison.                       |

### Common (9)

| Card         | Type   | Cost | Effect                                            |
| ------------ | ------ | ---- | ------------------------------------------------- |
| Bark Tea     | Skill  | 1    | Mushroom gains 4 Block. Heal it for 4.            |
| Mulch        | Skill  | 0    | Grow the mushroom by 2 max HP. Exhaust.           |
| Gill Volley  | Attack | 1    | Requires a mushroom. Deal 2 damage plus its HP    |
|              |        |      | (up to 8 bonus damage).                           |
| Puffball     | Attack | 1    | Deal 3 damage and apply 1 Poison to all enemies.  |
| Rain Jar     | Skill  | 1    | Heal the mushroom for 5. Draw 1.                  |
| Understory   | Skill  | 1    | Requires a mushroom. You gain 3 Block plus its HP |
|              |        |      | (up to 6 bonus Block).                            |
| Compost Dart | Attack | 0    | Deal 3 damage. If the enemy has Poison, heal the  |
|              |        |      | mushroom for 2.                                   |
| Root Stitch  | Skill  | 1    | Plant a mushroom if absent. It gains 4 Block.     |
| Crooked Stem | Attack | 1    | Deal 5 damage. Apply 1 Weak.                      |

### Uncommon (8)

| Card           | Type   | Cost | Effect                                              |
| -------------- | ------ | ---- | --------------------------------------------------- |
| Sporeglass     | Attack | 1    | Requires a mushroom. Deal 5 damage. Apply Poison    |
|                |        |      | equal to half its current HP, rounded up (max 6).   |
| Root Cellar    | Skill  | 2    | Grow the mushroom by 5 max HP. Heal it for 5.       |
| Nightcap       | Skill  | 1    | Apply 3 Poison to an enemy. Mushroom gains 5 Block. |
|                |        |      | Playable while the mushroom is absent.              |
| Capstone       | Skill  | 1    | Requires a mushroom. It gains Block equal to its    |
|                |        |      | current HP (max 12).                                |
| Fairy Ring     | Power  | 1    | At the end of your turn, if the mushroom is alive,  |
|                |        |      | apply 1 Poison to all enemies.                      |
| Mushroom Milk  | Skill  | 0    | Heal the mushroom for 3. Draw 1. Exhaust.           |
| Rot Sling      | Attack | 2    | Deal 9 damage and apply 2 Poison to all enemies.    |
| Hedge of Gills | Power  | 1    | The first time the mushroom loses HP to an attack   |
|                |        |      | each enemy turn, apply 2 Poison to the attacker.    |

### Rare (4)

| Card          | Type   | Cost | Effect                                              |
| ------------- | ------ | ---- | --------------------------------------------------- |
| Giant Parasol | Skill  | 2    | Requires a mushroom. It and the Witch each gain     |
|               |        |      | Block equal to half its max HP, rounded up          |
|               |        |      | (max 10 each).                                      |
| Black Morel   | Attack | 2    | Requires a mushroom. Deal 8 damage plus twice its   |
|               |        |      | current HP (up to 18 bonus damage), then remove     |
|               |        |      | the mushroom. Exhaust.                              |
| Ring of Rot   | Power  | 2    | The first time a card heals the mushroom each turn, |
|               |        |      | apply 2 Poison to all enemies.                      |
| Last Spore    | Skill  | 1    | Retain. Plant a mushroom if absent, then heal it    |
|               |        |      | to full and give it 8 Block. Exhaust.               |

Bark Tea, Mulch, Rain Jar, Root Cellar, and Mushroom Milk also require a
living mushroom. Passive bonuses do nothing when their target is absent.
Black Morel removes the mushroom without counting as an enemy killing it.
Ring of Rot counts actual HP restored by a card, once per turn per copy.

## Witch-only relics (10)

| Relic         | Rarity   | Effect                                           |
| ------------- | -------- | ------------------------------------------------ |
| Tin Terrarium | Starter  | Combat start: plant a 5/5 mushroom. At the start |
|               |          | of each later turn, it gains 1 max HP if alive.  |
| Dew Vial      | Common   | Whenever you plant a mushroom, give it 3 Block.  |
| Cork Waterer  | Common   | Start of turn 2: heal the living mushroom for 3. |
| Cap Hook      | Common   | First time each fight an enemy kills your        |
|               |          | mushroom, gain 4 Block after that hit resolves.  |
| Root Spindle  | Uncommon | Once per turn, turn up to 3 excess mushroom      |
|               |          | healing from a card into mushroom Block.         |
| Spore Sieve   | Uncommon | If the mushroom is alive, the first Poison       |
|               |          | application to an enemy each turn adds 2 more.   |
| Clay Planter  | Uncommon | The first replant each fight starts at 8/8 HP.   |
| Rain Catcher  | Rare     | Mushroom keeps up to 5 Block at turn start.      |
| Amber Gills   | Rare     | Once each enemy turn, when the mushroom blocks   |
|               |          | all damage from a hit, apply 3 Poison to its     |
|               |          | attacker.                                        |
| Hollow Acorn  | Rare     | First time an enemy kills the mushroom each      |
|               |          | fight, put a Seed Bed into your hand that        |
|               |          | Exhausts when played.                            |

An excess heal is the portion beyond missing HP, including a heal on a full
mushroom. Hollow Acorn's temporary Seed Bed follows the ordinary hand limit;
if the hand is full, put it in the discard pile instead.

## What to test first

- **Can she recover when the mushroom dies?** Test early multi-hit groups
  with Seed Bed as the only replant. The baseline deck should still be
  playable when the mushroom is gone, and replanting should feel worth 1 Energy.
- **Does treating HP as a resource work?** Compare draws with strong mushroom
  scaling against the same draws after a heavy hit. Gill Volley and
  Understory should get worse when it is hurt, without making every Witch
  draft dependent on maintaining full HP.
- **Does poison still feel like hers?** Build around Fairy Ring or Ring of Rot
  and compare that with plain Spore Shot drafting. The strongest engine
  should come from keeping the mushroom healthy, rather than duplicating
  the Haunter's discard and Dexterity play.
- **Does defense snowball?** Try Rain Catcher alongside Capstone and Giant
  Parasol, and compare long boss fights with short fights. Test Black Morel
  as a finisher and as a gamble that leaves the Witch exposed.
