# Ideas

Things worth building later. Nothing here is promised or balanced.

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

Eighteen rewards are in the game (see [cards]); names that were too long for a card
title were shortened: Trim Wick, Bank Coals, Lamp Swing (was Lantern Swing), Fan Flame,
Long Night. Wick Trimmer brought a new status, also called Wick Trimmer.

### Still to build

| Card                  | Cost | Effect                                                  |
| --------------------- | ---- | ------------------------------------------------------- |
| Open the Flue (Power) | 1    | Start of turn: a random card in hand costs 1 less.      |
| Final Wick            | 4    | Deal 36 damage. Costs 1 less per card played this turn. |

[cards]: cards.md

### Chandelier

**Chandelier** (X cost, doesn't repeat). Exhaust every card in your hand, then draw that
many cards and gain that much energy. It needs a hand worth burning, and a way to play
what you draw. It is an X-cost card whose cost just spends all your energy, so it needs
two new effects: exhaust the whole hand, and draw / gain energy equal to the number
exhausted. Check how the card text should read before building it.

### Relics

| Relic            | Rarity   | Effect                                                 |
| ---------------- | -------- | ------------------------------------------------------ |
| Keeper's Lantern | Starter  | The first card you play each turn costs 1 less.        |
| Soot Lens        | Common   | Cards that cost 3 or more cost 1 less.                 |
| Bottomless Flask | Uncommon | X is 1 higher.                                         |
| Wick Clippings   | Common   | When you exhaust a card, gain 1 Energy next turn.      |
| Banked Flame     | Rare     | Unspent Energy (up to 2) carries into the next turn.   |
| Ash Crown        | Boss     | Gain 1 Energy each turn. Cards that cost 0 cost 1.     |
| Furnace Door     | Boss     | Start of combat: every card in your deck costs 1 less. |

### What would need new engine

- **Final Wick** needs a cost that depends on the turn (cards played so far). Either a
  per-card cost hook, or a count of cards played this turn that relics and statuses can
  read. The Keeper's Lantern needs the same count.
- **Open the Flue** needs a status that does something at the start of the turn.
- **Banked Flame** needs a hook at the end of the turn.
- **Wick Clippings** needs a hook when a card is exhausted.
- **Furnace Door** needs cuts that last the whole fight to be applied to the whole deck
  at once (the cut table gets one entry per card, which is fine at 12 to 30 cards).
- Everything else fits the engine as it is: the energy and cost effects, X cards, the
  cost hooks on relics and statuses, and the X bonus.
