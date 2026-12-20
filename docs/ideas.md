# Ideas

Things worth building later. Nothing here is promised or balanced.

## Incense

Queued, not started. A new kind of item: a one-use consumable that is carried from fight
to fight. It is meant to play like a potion in other deckbuilders, but the name and the
fiction are ours: you **burn** it.

- Burning one is a free action on your turn. It goes away for the rest of the run, unless
  you find another.
- They persist between floors. They are offered as rewards after some fights (often, not
  always) and can also turn up in events and shops.
- They are the same for every character.

Starting ideas, to be used as inspiration and not as a list:

| Incense        | Effect                                                                              |
| -------------- | ----------------------------------------------------------------------------------- |
| Stone Incense  | Gain 14 Block                                                                       |
| Fervor Incense | Gain 3 Strength                                                                     |
| Life Incense   | Heal 20% of max HP                                                                  |
| Bloody Incense | Deal 10 damage to ALL enemies                                                       |
| Crate Incense  | Add 3 random cards to your hand for this combat: one common, one uncommon, one rare |

Open questions for when it is picked up:

- How many can you carry (a small number of slots), and what happens at a full belt?
- Is Strength from Fervor Incense for the fight or for the turn?
- How does a player burn one in the TUI and in the play harness, and how is it shown on
  the combat screen and the map?
- Which relics interact with them (extra slot, a free burn, a refund)?
- Reward weights: how often a fight drops one, how rarity is split, shop prices.

## The Keeper

A lamp-keeper. Starts with 2 energy. Energy is flame: gain it, spend it, make cards
cheaper. Two builds: many small hits that stack Strength, and a few heavy hits that cost
3 or 4. Called only "The Keeper"; the name is meant to make the player wonder a little.

The tension to design for: with 2 energy, a 3-cost card can't be played without help, and
every way of getting help costs cards or energy of its own.

### Starter deck

Twelve cards, like the Haunter's. No card in it exhausts.

| Count | Card     | Cost | Effect                           |
| ----- | -------- | ---- | -------------------------------- |
| 5     | Singe    | 1    | Deal 6 damage.                   |
| 5     | Shutter  | 1    | Gain 5 Block.                    |
| 1     | Kindling | 0    | Gain 1 Energy next turn. Draw 1. |
| 1     | Flare    | 0    | Deal 4 damage. Gain 1 Energy.    |

The starter relic is Keeper's Lantern: the first card you play each turn costs 1 less.
With 2 energy and the Lantern, the first turn plays like the Haunter's. The two 0-cost
cards soften a bad opening hand. There is no heavy card in the deck: the first one should
arrive as a reward, with a reason to build toward it.

### Built

All of the Keeper's cards and relics are in the game (see [cards] and [relics]). Names
that were too long for a card title were shortened: Trim Wick, Bank Coals, Lamp Swing
(was Lantern Swing), Fan Flame, Open Flue (was Open the Flue) and Long Night.

The engine grew to fit them: energy next turn, X cards, a cost layer (cuts, relic and
status modifiers, a card that gets cheaper with each card played), end-of-turn hooks
for relics, a hook for powers once the hand is drawn, and exhausting the whole hand.

### Open questions

- Nothing in the Keeper's pool gives Block or heals beyond Shutter; he may need more.
- Upgrades are first guesses, and none of the numbers have been balanced.

[cards]: cards.md
[relics]: relics.md
