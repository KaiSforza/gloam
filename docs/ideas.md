# Ideas

Things worth building later. Nothing here is promised or balanced.

## Incense

Built: see [incense]. Still open:

- An event that gives incense.
- Which relics interact with them (extra slot, a free burn, a refund)?
- Drop rates and shop prices are first guesses, not balanced.

## Gray cards

Cards that belong to no character. Things that don't fit one class: good draw, odd
powers, attacks with a special effect. They should be in shops and come from some events,
and be fairly rare, so they can be strong. Open questions:

- How rare: a slot in the shop, a small chance on a card reward, or events only?
- A third colour in the card pool and the library, and a "no character" filter.
- Which ones are too strong for a starter deck but fine as a late find?

## The Witch's Spore

Spore should also add to the damage of the Witch's own attacks, not only to Mush's hits.
That fixes one of her problems: with enough Spore she works without a healthy Mush, since
Stem and Spore Shot would grow too. Open questions:

- Does her own attack spend (halve) the Spore like Mush's hit does? If not, it is free
  damage on every hit and may be too much.
- Does it apply to every hit of a multi-hit card?
- Spore Sieve, Nightcap, Puffball and Fairy Ring need a second look if it does.

## More Witch cards (saved)

Left over from the first batch (Deep Roots, Needle Rot, Pustule and Moss Shield are built):

- **Spore Bloom** (Power, 1): whenever you apply Spore, Grow 1, at most once a card. Links
  her Spore cards to Mush's HP.
- **Mycelial Mat** (Power, 2): at the start of your turn, Grow 2.
- **Rotting Gaze** (Skill, 1): apply 3 Spore and 1 Weak, draw 1. Judged a bit much.
- **Spore Tide** (Skill, 1, Exhaust): double the Spore on an enemy, a "Curdle" for the Witch.

## The combat screen

The hand now hangs low, its cards overlap, and the stage has about 15 rows more (see
[playing]). Next:

- **Larger character art.** The stage is 31 rows at 150x40 and a panel is 16, so the
  player can be about ten rows taller. The panel height should become a function of the
  stage's height.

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
[incense]: incense.md
[playing]: playing.md
[relics]: relics.md
