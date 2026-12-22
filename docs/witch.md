# The Witch — character draft

The Witch raises a mushroom that stands between her and the enemy. A healthy
mushroom buys her time and makes some of her attacks and defenses stronger.
The Witch marks enemies with Spore; the mushroom turns those marks into
damage when she commands it to strike.

**Starting stats:** 64 max HP, 3 Energy per turn, and a 12-card deck:
4 Stem, 5 Cap, 1 Seed Bed, 1 Spore Shot, 1 Mush Jab. Numbers are first-pass
playtest values. The list has 26 cards, including the five starters, and 10
Witch-only relics, including her starter.

## The mushroom

- **One mushroom, one front line.** The starter relic grows it to **5/5 HP**
  at combat start. It has its own current HP and max HP, and no Block. It does not
  take turns or attack on its own. Cards call him **Mush**. When a card
  says **Mush deals damage**, it is a mushroom attack.
- **Every enemy attack hit** goes through the Witch's Block first, then mushroom
  HP, then Witch HP. Block is shared: nothing separates yours from his. A hit
  that kills the mushroom still spills through, and subsequent hits go straight
  to the Witch. Enemy debuffs still affect the Witch. Poison ticking on the
  Witch and direct HP loss bypass the mushroom. Example: with 5 Witch Block
  and 5 mushroom HP, a 12-damage hit kills the mushroom and costs the Witch
  2 HP.
- **Growth.** Like the Witch, Mush gains the same amount of current and max
  HP, so his missing HP stays the same. Seed Bed takes him from **5/5 to
  7/7** or from **1/5 to 3/7**. If he is absent, a growth card brings him
  back with current and max HP equal to its growth amount: Seed Bed brings
  him back at **2/2**. Growth does not trigger healing effects. The
  starter relic grows Mush by **1 at the start of each turn after turn
  one**, so a dead Mush is back at **1/1**.
- **Tending.** Healing cannot exceed max HP.
- **Coming back.** At 0 HP Mush is gone until something grows him again.
  Growth cards use their stated amount: Root Stitch and Last Spore
  bring him back at 5/5. He starts with no previous growth. Spore
  already on enemies stays. Neither growth nor Spore carries between fights.
- **Health scaling.** “Mush's HP” means current HP unless the card says max
  HP. Read it when resolving the effect. Scaling attacks use normal damage
  modifiers. This rewards protecting the mushroom now, even if its max HP
  has already grown.

## Spore

- **Spore** is a stack on an enemy. It deals no damage by itself and does
  not decay between turns.
- **On a mushroom hit**, add the target's full current Spore to the hit's
  base damage, apply normal attack modifiers and Block, then halve the
  Spore, rounding down. A hit absorbed by Block still halves it.
- Check each hit and each target separately. A mushroom attack that also
  applies Spore does so **after** its damage and halving.
- **On a Witch card's damage** (Stem, Spore Shot, Needle Rot...), every hit on a
  target adds that target's full Spore, read once at the start of the card's hits on
  it. After all the hits, the Spore halves once, rounding down. A card that hits all
  enemies does this for each. A card that also applies Spore does so afterwards, so
  it uses the Spore that was there before. Pustule (it reads Spore itself), Poison,
  Thorns and relic damage do not add Spore.
- Example: Mush hits an enemy with **4 Spore** for **6 + 4 = 10** before
  damage modifiers and Block. The enemy has **2 Spore** afterward. Further
  Mush hits with the same base damage deal 8 and then 7, leaving 1 and then
  0 Spore.

A compact combat readout:

```text
THE WITCH  52/64 HP  [3 Block]     MUSHROOM  7/11 HP
                                     Takes hits once Block is gone
```

## Cards

Card faces have **12 columns × 6 rows** for rules text. “All” means all
enemies and “½” means half, rounded up.

Cards say just **Grow 2**, not “Grow Mush 2”; the **Grow** hover tooltip says who:
“Mush grows: add the stated amount to his current and max HP. If he’s absent, he
appears with that much current and max HP.” **Mush**, **Heal**, **Draw**, **Thorns**
and **Energized** are highlighted card words with a tooltip too. Relics and incense
still say “Grow Mush”, because they have no tooltip.

### Starters (5)

| Card       | Type   | Cost | Card face                                   |
| ---------- | ------ | ---- | ------------------------------------------- |
| Stem       | Attack | 1    | Deal 6 damage.                              |
| Cap        | Skill  | 1    | Gain 6 Block.                               |
| Seed Bed   | Skill  | 1    | Grow 2.                                     |
| Spore Shot | Attack | 1    | Deal 4 damage. Apply 2 Spore. Gain 7 Block. |
| Mush Jab   | Attack | 1    | Mush attacks for 1 + his HP.                |

### Common (10)

| Card         | Type   | Cost | Card face                                   |
| ------------ | ------ | ---- | ------------------------------------------- |
| Bark Tea     | Skill  | 1    | Grow 2. Gain 4 Block.                       |
| Mulch        | Skill  | 0    | Grow 2. Exhaust.                            |
| Gill Volley  | Attack | 1    | Mush deals 2 + his HP damage.               |
| Puffball     | Attack | 1    | Deal 3 damage and 1 Spore to all.           |
| Rain Jar     | Skill  | 1    | Grow 3. Draw 1.                             |
| Understory   | Skill  | 1    | Gain 3 + Mush HP Block.                     |
| Compost Dart | Attack | 0    | Deal 3 damage. If target has Spore, grow 1. |
| Root Stitch  | Skill  | 1    | Grow 5. Gain 4 Block.                       |
| Crooked Stem | Attack | 1    | Deal 5 damage. Apply 1 Weak.                |
| Needle Rot   | Attack | 1    | Deal 4 damage 2 times. Apply 4 Spore.       |

### Uncommon (10)

| Card           | Type   | Cost | Card face                                        |
| -------------- | ------ | ---- | ------------------------------------------------ |
| Sporeglass     | Attack | 1    | Mush deals 5 damage. Apply ½ his HP as Spore.    |
| Root Cellar    | Skill  | 2    | Grow 5.                                          |
| Nightcap       | Skill  | 1    | Apply 3 Spore. Gain 5 Block.                     |
| Capstone       | Skill  | 1    | Gain Block equal to Mush HP.                     |
| Fairy Ring     | Power  | 1    | Your turn end: with Mush, apply 1 Spore to all.  |
| Mushroom Milk  | Skill  | 0    | Heal Mush 3. Draw 1. Exhaust.                    |
| Rot Sling      | Attack | 2    | Deal 9 damage and 2 Spore to all.                |
| Hedge of Gills | Power  | 1    | Attack hurts Mush: give attacker 2 Spore.        |
| Pustule        | Attack | 1    | Deal damage equal to Spore + 4. Halve its Spore. |
| Moss Shield    | Skill  | 1    | Gain Block equal to all enemies' Spore.          |

### Rare (6)

| Card          | Type   | Cost | Card face                                             |
| ------------- | ------ | ---- | ----------------------------------------------------- |
| Giant Parasol | Skill  | 2    | Gain Block equal to Mush max HP.                      |
| Black Morel   | Attack | 2    | Mush deals 8 + 2× his HP damage. Remove him. Exhaust. |
| Ring of Rot   | Power  | 2    | Card heals Mush: apply 2 Spore to all.                |
| Last Spore    | Skill  | 1    | Retain. Grow 5. Full heal, +8 Block. Exhaust.         |
| Nettle Cap    | Power  | 1    | Gain 2 Thorns. Grow 1.                                |
| Deep Roots    | Power  | 2    | If Mush would die, he survives at 3 HP. Once.         |

- **Requires Mush:** Understory, Capstone, Mushroom Milk, Giant Parasol,
  and mushroom attacks. Unmarked attacks come from the Witch.
- Bark Tea grows Mush before giving Block. Compost Dart can bring
  Mush through growth if its target has Spore.
- Root Stitch and Last Spore grow Mush first, so they bring him back if he is
  gone. Last Spore heals him to full before giving Block.
- Nightcap is playable without Mush.
- Hedge of Gills triggers only when an attack hit costs Mush HP.
  Ring of Rot triggers on each card heal that restores any HP.
- Thorns trigger on every enemy attack hit, including hits Mush absorbs.
- Thorns on an enemy you hit (with Mush or with your own cards) bite Mush while he is out,
  not you: your Block takes the bite first, then Mush, once per card, never lethal (he is
  left at 1 HP). With no Mush, they bite you. A Mush that comes back mid-fight is at least
  3 HP.
- Black Morel removes Mush without counting as an enemy killing him.
- Deep Roots saves Mush from a hit (or Wildfire Incense) that would kill him: he is left
  at 3 HP (max HP raised to 3 if lower), nothing spills onto you, and one stack is used.
  He did not die, so Cap Hook and Hollow Acorn do not trigger. Black Morel ignores it.
- Pustule is one normal attack for Spore + 4 (Strength, Weak, Vulnerable, Ward and Thorns
  apply), then halves the target's Spore, rounded down.
- Moss Shield adds up the Spore on every living enemy, uncapped; Dexterity and Frail
  apply. It is playable without Mush or enemies.

### Draft upgrades

Upgrades keep the base effect and change only the values listed here.
Cut and Shroud set the starter damage and Block benchmarks. Spore Shot and
Crooked Stem follow Septic Cut and Sting's pattern of small damage and status
bumps. Root Cellar, Capstone, Fairy Ring, and Giant Parasol follow the
cost-only pattern used by Curdle and Miasma. Keep Exhaust on growth, healing,
and sacrifice cards that already have it.

| Card           | Upgrade                                              |
| -------------- | ---------------------------------------------------- |
| Stem           | Damage: 6 → 8.                                       |
| Cap            | Block: 6 → 9.                                        |
| Seed Bed       | Growth: 3 → 4.                                       |
| Spore Shot     | Damage: 4 → 5. Spore: 2 → 3. Block: 7 → 9.           |
| Mush Jab       | Base damage: 1 → 2.                                  |
| Bark Tea       | Block: 4 → 6.                                        |
| Mulch          | Growth: 2 → 3.                                       |
| Gill Volley    | Flat damage: 2 → 4. Still adds Mush's current HP.    |
| Puffball       | Damage: 3 → 4. Spore: 1 → 2.                         |
| Rain Jar       | Draw: 1 → 2.                                         |
| Understory     | Flat Block: 3 → 6. Still adds Mush's current HP.     |
| Compost Dart   | Growth on a target with Spore: 1 → 2.                |
| Root Stitch    | Block: 4 → 7.                                        |
| Crooked Stem   | Damage: 5 → 6. Weak: 1 → 2.                          |
| Sporeglass     | Flat damage: 5 → 8. Spore still scales with Mush HP. |
| Root Cellar    | Cost: 2 → 1.                                         |
| Nightcap       | Spore: 3 → 4. Block: 5 → 6.                          |
| Capstone       | Cost: 1 → 0.                                         |
| Fairy Ring     | Cost: 1 → 0.                                         |
| Mushroom Milk  | Heal: 3 → 5.                                         |
| Rot Sling      | Damage: 9 → 12. Spore: 2 → 3.                        |
| Hedge of Gills | Spore per trigger: 2 → 3.                            |
| Giant Parasol  | Cost: 2 → 1.                                         |
| Black Morel    | Flat damage: 8 → 14. Still adds twice Mush's HP.     |
| Ring of Rot    | Spore per trigger: 2 → 3.                            |
| Last Spore     | Block: 8 → 12.                                       |
| Nettle Cap     | Thorns: 2 → 3.                                       |
| Needle Rot     | Damage: 4 → 5. Spore: 4 → 5.                         |
| Pustule        | Flat damage: 4 → 6. Still adds the target's Spore.   |
| Moss Shield    | Block: +4 on top of the Spore total.                 |
| Deep Roots     | Stacks: 1 → 2 (saves Mush twice). Cost stays 2.      |

## Witch-only relics (10)

| Relic         | Rarity   | Effect                                          |
| ------------- | -------- | ----------------------------------------------- |
| Tin Terrarium | Starter  | Combat start: Grow Mush 5. At the start of each |
|               |          | later turn, Grow Mush 1, so a dead Mush returns |
|               |          | at 1/1.                                         |
| Dew Vial      | Common   | Whenever the mushroom appears, gain 3 Block.    |
| Cork Waterer  | Common   | At turn start, heal the mushroom for 3 if it    |
|               |          | lost HP to an attack on the last enemy turn.    |
| Cap Hook      | Common   | Whenever an enemy kills your mushroom, gain 4   |
|               |          | Block after that hit resolves.                  |
| Root Spindle  | Uncommon | Excess mushroom healing from cards becomes      |
|               |          | an equal amount of Block for you.               |
| Spore Sieve   | Uncommon | While the mushroom is alive, whenever you apply |
|               |          | Spore to an enemy, apply 2 more.                |
| Clay Planter  | Uncommon | If Mush is gone, Grow Mush 8 instead.           |
| Rain Catcher  | Rare     | Keep up to 4 Block at the start of your turn.   |
| Amber Gills   | Rare     | Whenever your Block stops an entire attack hit  |
|               |          | while the mushroom is out, apply 3 Spore to the |
|               |          | attacker.                                       |
| Hollow Acorn  | Rare     | Whenever an enemy kills the mushroom, put       |
|               |          | a Seed Bed that Exhausts into your hand.        |

An excess heal is the portion beyond missing HP, including a heal on a full
mushroom. Hollow Acorn creates **Acorn Seed**, a Seed Bed that Exhausts. It
follows the ordinary hand limit; if the hand is full, put it in the discard
pile instead.

## What to test first

- **Can she recover when the mushroom dies?** Test early multi-hit groups
  with Seed Bed as the starter deck's only way back. With drafted growth
  cards, check whether cheap regrowth makes losing Mush too easy to recover
  from.
- **Does treating HP as a resource work?** Compare draws with strong mushroom
  scaling against the same draws after a heavy hit. Gill Volley and
  Understory should get worse when it is hurt, without making every Witch
  draft dependent on maintaining full HP. Check whether Mushroom Milk and
  Last Spore feel valuable for recovering missing HP.
- **Does banking Spore create a choice?** Compare spending it early with
  saving it for an HP-scaling attack. Try Fairy Ring and Ring of Rot
  together: if the engine builds too much damage without effort, tune the
  passive application rates first.
- **Does defense snowball?** Try Rain Catcher alongside Capstone and Giant
  Parasol in long fights. Test repeated regrowth with Hollow Acorn and
  retaliation against multi-hit enemies. Try Black Morel as a finisher and
  as a gamble that leaves the Witch exposed.

## Artwork

### The Witch portrait

Approved sketch, **20 columns × 9 rows** inside the guide. A hooked hat,
short nose, and a staff made from a thin mushroom. The little russet cap
and pale stalk should read against her moss-green cloak even with no pet on
the field.

```text
╭────────────────────╮
│        ╭──╴        │
│       ╭╯▓╲         │
│      ╱▓▓▓▒╲        │
│   ╶━━┷━━━━┷━━━╸    │
│      ▐▓ ◉╲    ╭─╮  │
│      ▐▓▒░ ╲   ╰┬╯  │
│     ▄▓▓▒░╭╯    │   │
│    ▟▓▓▓▒╲──────┤   │
│   ╱▒╲▒╱░       ╵   │
╰────────────────────╯
```

### Mushroom growth

Draft stage thresholds use **max HP**, so a wounded mushroom keeps its
silhouette. Dim the cap when it is hurt. Seed Bed's 2/2 regrowth starts at
Button; Clay Planter's 8/8 regrowth starts at Cap. Keep the roots on the same
ground line. The growth animation can unfold the cap in place; reserve
the forward snap for card-directed attacks.

```text
  1–7 · Button         8–11 · Cap          12–17 · Parasol      18+ · Greatcap
╭───────────────────╮  ╭───────────────────╮  ╭───────────────────╮  ╭───────────────────╮
│                   │  │                   │  │                   │  │     ╭───────╮     │
│                   │  │                   │  │     ╭───────╮     │  │  ╭─╯ ·  ◦  · ╰─╮  │
│                   │  │      ╭─────╮      │  │    ╱ ·  ◦  · ╲    │  │ ╱░░░░░░░░░░░░░░░╲ │
│                   │  │     ╱ ·   · ╲     │  │   ╱░░░░░░░░░░░╲   │  │╱▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒╲│
│        ╭─╮        │  │    ╱░░░░░░░░░╲    │  │  ╱▒▒▒▒▒▒▒▒▒▒▒▒▒╲  │  │╰──┬─────┬─────┬──╯│
│      ╱  ·  ╲      │  │    ╰────┬────╯    │  │  ╰─┬────┬────┬─╯  │  │   ╵    │▓│    ╵   │
│      ╰──┬──╯      │  │        │││        │  │     ╵  │││  ╵     │  │      ╭─┤▓├─╮      │
│         │         │  │        │││        │  │        │││        │  │      ╰─┤▓├─╯      │
│        ╱┴╲        │  │       ╱─┴─╲       │  │       ╱─┴─╲       │  │       ╱─┴─╲       │
╰───────────────────╯  ╰───────────────────╯  ╰───────────────────╯  ╰───────────────────╯
```

Possible Nerd Font Mono marks: `󰟟` for the mushroom and `󰂵` for Spore.
The dot cluster is distinct from the Poison drop.

### Card art direction

First-pass sketches for all **26 cards**, each on a **12-column × 5-row**
canvas inside the guide. Use sharp strokes for attacks, dots for Spore,
and gills, caps, or roots for tending. Jars and tools help distinguish
the Witch's work from the mushroom's own strikes.

#### Starters

```text
Stem             Cap              Seed Bed
╭────────────╮   ╭────────────╮   ╭────────────╮
│  ╭───╮     │   │    ╭───╮   │   │     ╭─╮    │
│ ╱ · · ╲    │   │  ╭─╯ · ╰─╮ │   │    ╰─┬─╯   │
│ ╰─┬─┤━━━╸  │   │ ╱▒▒▒▒▒▒▒▒▒╲│   │      │     │
│   │││      │   │ ╰────┬────╯│   │  ▒▒▒▒┼▒▒▒▒ │
│  ╱─┴─╲     │   │     ╱┴╲    │   │    ╱─┴─╲   │
╰────────────╯   ╰────────────╯   ╰────────────╯

Spore Shot
╭────────────╮
│    ╭─╮     │
│   ╭┴─┴╮    │
│   │◦◦ ├╴·· │
│   │▒░ │  ◦ │
│   ╰───╯    │
╰────────────╯
```

#### Common

```text
Bark Tea         Mulch            Gill Volley
╭────────────╮   ╭────────────╮   ╭────────────╮
│   ˙  ·     │   │   ╷ ╷      │   │ ╭────╮  ╱  │
│ ╭─╯ ╭─╮    │   │  ╱╲ ╱╲     │   │╱ ·  · ╲╱   │
│ │   ╰┬╯    │   │ ╔══╧╧════╗ │   │╰┬┬┬┬┬─╋━━╸ │
│ ╰╮▒▒▒│╭╯   │   │ ║▓▒▓▒▓▒▓▒║ │   │   ││  ╲    │
│  ╰────╯    │   │ ╚════════╝ │   │  ╱┴┴╲  ╲   │
╰────────────╯   ╰────────────╯   ╰────────────╯

Puffball         Rain Jar         Understory
╭────────────╮   ╭────────────╮   ╭────────────╮
│    ╭─╮     │   │  ╭──────╮  │   │ ╭────────╮ │
│   ╱░░░╲    │   │  │╵ ╵ ╵ │  │   │╱░░░░░░░░░░╲│
│  │░◦░◦░│╌◦ │   │  │  ╭─╮ │  │   │╰────┬─────╯│
│   ╲░░░╱ ·  │   │  │≈≈╰┬╯≈│  │   │   ◦ │ ╭─╮  │
│    ╰─╯  ˙  │   │  ╰───┴──╯  │   │  ╱╲ │ ╰┬╯  │
╰────────────╯   ╰────────────╯   ╰────────────╯

Compost Dart     Root Stitch      Crooked Stem
╭────────────╮   ╭────────────╮   ╭────────────╮
│  ╭─╮ ·     │   │    ╭──╮    │   │    ╭╮      │
│ ╱▒░╰╮   ◦  │   │    ╰┬─╯    │   │    ╰╮╲     │
│ ╰┬──╯━━━╸  │   │     │      │   │  ╭──╯│     │
│  ╵ ▒░  ·   │   │  ╲  │  ╱   │   │ ╭╯ ╭─╯     │
│  ░▒░ ░     │   │  ═╪═╧═╪══  │   │ ╰╴ ╰╴      │
╰────────────╯   ╰────────────╯   ╰────────────╯

Needle Rot
╭────────────╮
│  ╷  ╷  ╷   │
│  │  │  │   │
│  ╽  ╽  ╽   │
│ ▒░▒░▒░▒░   │
│  ░ ▒ ░ ·   │
╰────────────╯
```

#### Uncommon

```text
Sporeglass       Root Cellar      Nightcap
╭────────────╮   ╭────────────╮   ╭────────────╮
│   ╭────╮   │   │  ╔══╦═══╗  │   │    ☾    ·  │
│   │◦  ◦│   │   │ ╔╝  ║    ╚╗│   │  ╭─────╮   │
│   │╭──╮│   │   │ ║ ╭─╮╭─╮  ║│   │ ╱▓ · ░  ╲  │
│   │╰┬─╯│   │   │ ║ ╰┬╯╰┬╯  ║│   │ ╰───┬───╯  │
│   ╰─┴──╯   │   │ ╚══╧══╧═══╝│   │   · │ ◦    │
╰────────────╯   ╰────────────╯   ╰────────────╯

Capstone         Fairy Ring       Mushroom Milk
╭────────────╮   ╭────────────╮   ╭────────────╮
│  ╔══════╗  │   │    ╭─╮     │   │     ╭╮     │
│ ╔╝ ╭──╮ ╚╗ │   │ ╭╮ ╰┬╯ ╭╮  │   │    ╭┴┴╮    │
│ ║  ╰┬─╯  ║ │   │ ╰┬╯   ╰┬╯  │   │    │░░│    │
│ ║   │    ║ │   │  ╰╌·◦·╌╯   │   │    │╭╮│    │
│ ╚═══╧════╝ │   │    ╵ ╵     │   │    ╰┴┴╯    │
╰────────────╯   ╰────────────╯   ╰────────────╯

Rot Sling        Hedge of Gills   Pustule
╭────────────╮   ╭────────────╮   ╭────────────╮
│ ╲   ╱      │   │ ▲   ▲   ▲  │   │  ╭───╮     │
│  ╲ ╱  ╭─╮  │   │ ╭╮ ╭╮ ╭╮   │   │ ╱ ◦ ▒ ╲    │
│   ╳───╰┬╯  │   │╱▓▓╲▓▓╲▓▓╲  │   │ │▒ ● ░│    │
│   │  ·  ◦  │   │╰┬┬┴┬┬┴┬┬╯  │   │ ╲ ░ ◦ ╱    │
│   ╵ · ◦    │   │ ││ ││ ││   │   │  ╰─┬─╯     │
╰────────────╯   ╰────────────╯   ╰────────────╯

Moss Shield
╭────────────╮
│ ╭───────╮  │
│ │▒░▒░▒░▒│  │
│ │░▒░▒░▒░│  │
│  ╲▒░▒░▒╱   │
│   ╰───╯    │
╰────────────╯
```

#### Rare

```text
Giant Parasol    Black Morel      Ring of Rot
╭────────────╮   ╭────────────╮   ╭────────────╮
│  ╭──────╮  │   │    ╱▓╲     │   │     ◦      │
│╭─╯·  ◦ ·╰─╮│   │   ╱╳╳╳╲  ✦ │   │  ╭─╮ ╭─╮   │
│╰─┬──────┬─╯│   │  │╳▓╳▓╳╲  ·│   │ ╭╯▒╰─╯▒╰╮  │
│  │ ╭─╮  │  │   │   ╲╳╳╳╯  · │   │ ╰╮▒◦─◦▒╭╯  │
│  ╵ ╰┬╯  ╵  │   │    ╵ ╰╴    │   │  ╰─────╯   │
╰────────────╯   ╰────────────╯   ╰────────────╯

Last Spore       Deep Roots
╭────────────╮   ╭────────────╮
│     ✦      │   │   ╭───╮    │
│     ◦      │   │   │ ◉ │    │
│    ╭─╮     │   │  ╱╰─┬─╯╲   │
│   ╰─┬─╯    │   │ ╱ ╱ │ ╲ ╲  │
│   ▒▒┴▒▒    │   │ ╵ ╵ ╵ ╵ ╵  │
╰────────────╯   ╰────────────╯
```
