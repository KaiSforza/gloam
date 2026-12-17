# Cards

32 cards: 4 starters, 27 you can be offered, and 1 token. Numbers are base values,
before Strength, Weak, Dexterity and so on.

Rarity decides how often a card shows up (see [rewards]) and what it costs in a shop
(common 50, uncommon 75, rare 150). A colored `◆` at the bottom of a card marks it:
grey common, blue uncommon, gold rare.

| Rarity   | Normal fight | Elite fight | Cards |
| -------- | ------------ | ----------- | ----- |
| Common   | 60%          | 50%         | 11    |
| Uncommon | 37%          | 40%         | 10    |
| Rare     | 3%           | 10%         | 6     |

Starter cards are only in your first deck. Special cards only exist when another card
makes them.

## Keywords

| Keyword   | Meaning                                                          |
| --------- | ---------------------------------------------------------------- |
| Exhaust   | Removed for the rest of the fight when played.                   |
| Retain    | Stays in your hand at end of turn instead of being discarded.    |
| Ethereal  | Exhausted if still in your hand at end of turn.                  |
| Innate    | Always in your opening hand.                                     |
| Discarded | "If discarded" works when a card effect discards it, not at turn |
|           | end.                                                             |
| Power     | Stays in play for the whole fight and is never in a pile.        |

## Starter

| Card   | Cost | Effect                       |
| ------ | ---- | ---------------------------- |
| Cut    | 1    | Deal 6 damage.               |
| Shroud | 1    | Gain 5 Block.                |
| Fade   | 1    | Gain 7 Block. Discard 1.     |
| Sting  | 0    | Deal 3 damage. Apply 1 Weak. |

## Poison

| Card          | Rarity   | Cost | Effect                                       |
| ------------- | -------- | ---- | -------------------------------------------- |
| Venom Kiss    | Common   | 1    | Apply 5 Poison.                              |
| Creeping Rot  | Common   | 1    | Apply 4 Poison. Apply 1 Weak.                |
| Festering Cut | Common   | 1    | Deal 4 damage. Apply 3 Poison.               |
| Plague Cloud  | Uncommon | 1    | Apply 3 Poison to ALL enemies.               |
| Curdle        | Uncommon | 1    | Double the target's Poison. Exhaust.         |
| Wither        | Rare     | 2    | Deal damage equal to 2x the target's Poison. |
|               |          |      | Exhaust.                                     |
| Miasma        | Rare     | 1    | Power. Turn start: 1 Poison to ALL enemies.  |
| Fangs         | Rare     | 1    | Power. Your Attacks apply 1 Poison.          |

## Many small hits

| Card         | Rarity   | Cost | Effect                                |
| ------------ | -------- | ---- | ------------------------------------- |
| Skitter      | Common   | 0    | Deal 2 damage 2 times.                |
| Flurry       | Common   | 1    | Deal 3 damage 3 times.                |
| Gale         | Common   | 1    | Deal 4 damage to ALL enemies.         |
| Needle Storm | Uncommon | 2    | Deal 3 damage 2 times to ALL enemies. |
| Sliver Storm | Uncommon | 1    | Add 3 Slivers to your hand. Exhaust.  |
| Sliver       | Special  | 0    | Deal 4 damage. Exhaust.               |

## Discard

| Card          | Rarity   | Cost | Effect                                       |
| ------------- | -------- | ---- | -------------------------------------------- |
| Shuffle Step  | Common   | 0    | Draw 2. Discard 1.                           |
| Lost Lullaby  | Uncommon | 1    | Gain 6 Block. If discarded: gain 1 Energy.   |
| Deep Sleep    | Uncommon | 2    | Gain 12 Block. If discarded: draw 2.         |
| Reckless Dash | Uncommon | 0    | Draw 3. Discard 2 cards at random.           |
| Grudge        | Rare     | 1    | Power. Whenever you discard: 3 damage to ALL |
|               |          |      | enemies.                                     |

## Block

| Card         | Rarity | Cost | Effect                         |
| ------------ | ------ | ---- | ------------------------------ |
| Slipstream   | Common | 1    | Gain 4 Block. Draw 1.          |
| Slink        | Common | 1    | Gain 8 Block. Retain.          |
| Dusk Cloak   | Rare   | 1    | Power. Turn end: gain 3 Block. |
| Swift Shadow | Rare   | 1    | Power. Gain 2 Dexterity.       |

## Debuffs, energy and card flow

| Card          | Rarity   | Cost | Effect                                        |
| ------------- | -------- | ---- | --------------------------------------------- |
| Siphon        | Common   | 1    | Draw 2. Exhaust.                              |
| Ambush        | Common   | 1    | Deal 8 damage. Innate.                        |
| Haunting Gaze | Uncommon | 1    | Apply 1 Weak and 1 Vulnerable to ALL enemies. |
| Cold Rush     | Uncommon | 0    | Gain 1 Energy. Draw 2. Exhaust.               |
| Fleeting Cut  | Uncommon | 0    | Deal 7 damage. Ethereal.                      |

[rewards]: design.md
