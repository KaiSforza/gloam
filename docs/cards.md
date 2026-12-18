# Cards

39 cards: 4 starters, 27 you can be offered, 2 that only exist mid-fight (the Sliver
token and the Burn status card) and 6 curses from events. Numbers are base values,
before Strength, Weak, Dexterity and so on.

Rarity decides how often a card shows up (see [rewards]) and what it costs in a shop
(common 50, uncommon 75, rare 150). A colored `◆` at the bottom of a card marks it:
grey common, blue uncommon, gold rare.

| Rarity   | Normal fight | Elite fight | Cards |
| -------- | ------------ | ----------- | ----- |
| Common   | 55%          | 40%         | 11    |
| Uncommon | 40%          | 50%         | 9     |
| Rare     | 5%           | 10%         | 7     |

The rest are never offered. Starter cards are only in your first deck. Special cards
(the Sliver) only exist when another card makes them. Status cards (Burn) are put in your
deck by enemies, and Curse cards by events. All of these have no gem.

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

| Card   | Cost | Effect                                                             |
| ------ | ---- | ------------------------------------------------------------------ |
| Doubt  | -    | Unplayable.                                                        |
| Ache   | -    | Unplayable. End of turn, if in hand: Take 1 damage.                |
| Haze   | -    | Unplayable. Ethereal.                                              |
| Gnaw   | -    | Unplayable. End of turn, if in hand: Lose 2 HP.                    |
| Torpor | -    | Unplayable. End of turn, if in hand: Draw 2 fewer cards next turn. |
| Brand  | -    | Unplayable. Eternal. Can't be removed or transformed.              |

Doubt and Ache come from The Pale Tithe, Haze from the Fog Peddler, Gnaw from the
Hungry Reeds, Torpor from the Sleeper's Bed and Brand from the Faceless Smith. See
[event] for what each costs and gives.

## Upgrades

At a rest site you can **upgrade a card** instead of resting (or removing a card). Each
card can be upgraded once, for the rest of the run. An upgrade is a modest bump: a few
points, one more stack, or a lower cost. It never changes what the card is, and its
keywords (Exhaust, Retain, ...) stay. Upgraded cards show a green name with a `+`.

| Card         | Before                         | After                          |
| ------------ | ------------------------------ | ------------------------------ |
| Cut          | Deal 6 damage.                 | Deal 8 damage.                 |
| Shroud       | Gain 5 Block.                  | Gain 7 Block.                  |
| Fade         | Gain 7 Block.                  | Gain 10 Block.                 |
| Sting        | Deal 3 damage. Apply 1 Weak.   | Deal 4 damage. Apply 2 Weak.   |
| Venom Kiss   | Apply 5 Poison.                | Apply 7 Poison.                |
| Flurry       | Deal 3 damage 3 times.         | Deal 4 damage 3 times.         |
| Gale         | Deal 4 damage to ALL enemies.  | Deal 6 damage to ALL enemies.  |
| Siphon       | Draw 2.                        | Draw 3.                        |
| Creeping Rot | Apply 4 Poison.                | Apply 6 Poison.                |
| Septic Cut   | Deal 4 damage. Apply 3 Poison. | Deal 5 damage. Apply 4 Poison. |
| Curdle       | Costs 1.                       | Costs 0.                       |
| Wither       | 2x the target's Poison.        | 3x the target's Poison.        |
| Plague Cloud | Apply 3 Poison to ALL.         | Apply 4 Poison to ALL.         |
| Miasma       | Costs 1.                       | Costs 0.                       |
| Fangs        | Costs 1.                       | Costs 0.                       |
| Skitter      | Deal 2 damage 2 times.         | Deal 3 damage 2 times.         |
| Needle Storm | Deal 3 damage 2 times to ALL.  | Deal 4 damage 2 times to ALL.  |
| Sliver Storm | Add 3 Slivers.                 | Add 4 Slivers.                 |
| Sliver       | Deal 4 damage.                 | Deal 6 damage.                 |
| Shuffle Step | Draw 2.                        | Draw 3.                        |
| Lost Lullaby | Gain 6 Block.                  | Gain 9 Block.                  |
| Deep Sleep   | Gain 12 Block.                 | Gain 15 Block.                 |
| Wild Dash    | Discard 2 at random.           | Discard 1 at random.           |
| Grudge       | 3 damage per discard.          | 4 damage per discard.          |
| Dusk Cloak   | Turn end: 3 Block.             | Turn end: 4 Block.             |
| Slink        | Gain 8 Block.                  | Gain 11 Block.                 |
| Slipstream   | Gain 4 Block.                  | Gain 6 Block.                  |
| Swift Shadow | Gain 2 Dexterity.              | Gain 3 Dexterity.              |
| Dread Gaze   | 1 Weak, 1 Vulnerable to ALL.   | 2 Weak, 2 Vulnerable to ALL.   |
| Cold Rush    | Draw 2.                        | Draw 3.                        |
| Ambush       | Deal 8 damage.                 | Deal 11 damage.                |
| Fleeting Cut | Deal 7 damage.                 | Deal 10 damage.                |

Only the changed part is listed; everything else on the card stays the same. Sting is the
example from the design: Weak lasts 2 turns instead of 1, and it hits for 1 more.

Press `u` in the deck viewer, the pile viewer or the library to see every card upgraded.

## Keywords in card text

Game words in card text are highlighted (cyan). The card the player is looking at (the
selected card in hand, the highlighted reward, the card under the cursor in the library)
gets a popup that says what the card's upgrade does and explains each of its game words.
The explanations live in `crates/core/src/keyword.rs`.

[rewards]: design.md
[event]: events.md
