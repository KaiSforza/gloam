# Ideas

Things worth building later. Nothing here is promised or balanced.

## Incense

Built: see [incense]. Still open:

- An event that gives incense.
- Which relics interact with them (extra slot, a free burn, a refund)?
- Drop rates and shop prices are first guesses, not balanced.

## Gray cards

Built: 11 cards, a shop row, six Ancient relics and four events (see [cards]). Open
questions:

- How rare: they come only from shops, relics and events. Should there be a small chance
  on a card reward too?
- Which ones are too strong for a starter deck but fine as a late find? None of the
  numbers have been balanced.

Saved from the gray card design, not built:

- **Pawn Ticket** (0, Skill, Exhaust): lose 4 HP, gain 12 gold. Held back until gold has
  more uses in a fight.
- A run-long Debt: an event that gives gold now and puts a Debt curse in the deck. It
  would be an event option, not a card. See [The Salesman][salesman].

### Saved systems

Ideas from the same design talk, not built:

- **Pocket:** a one-card slot that carries between fights.
- **Inscriptions:** cards that modify another card in your hand for the fight.
- **Bounties:** a mark on an enemy that pays a reward when it dies.
- **Hirelings:** a generic ally for a fight. Needs a decision on what the ally slot can
  do.

## Crate split

An idea, not built. Today `gloam-core` holds the rules and `gloam` (the `tui` crate)
holds the screens and the text harness. A cleaner split, with arrows meaning "depends
on":

    harness <- {gui, tui} <- middle <- core

- **core:** rules, data and the run, with no I/O.
- **middle:** what every front end shares: the app state, views as data, input as
  commands and the save and replay code.
- **gui, tui:** two front ends that only draw and read keys or the mouse.
- **harness:** a headless backend that drives `middle` with no screen, so it can run
  many games at once for balance work.

Open: where `App` and the `Screen` types would live, and how much of the layout code
the two front ends can share.

## New characters

Ideas for characters built around a new system, not built yet. Names are placeholders.

### The Salesman (WIP name)

Built around two systems used together, **Fuses** and **Debt**. The character builds up
damage, status or energy for later, and pays for it now with gold or energy.

- **Fuses:** a card goes into a new zone and fires N turns later, usually bigger than
  the same effect played now. The UI shows a countdown on the card. Enemy intents are
  shown a turn early, so this is the player's version of a telegraphed move.
- **Debt:** a status card for one combat only, like Burn. Unplayable. When drawn, lose 1
  Energy next turn and it exhausts itself. Borrowing means gaining Energy now and
  shuffling Debt into the draw pile, so the cost comes back later. If the fight ends
  first, it is never paid.
- **Gold as a resource in combat:** the Salesman can spend gold in a fight, which no
  other character does. This needs a way to spend gold from a card, and hidden gold
  cards in Quick Play (it has no gold).
- Example cards (rough): Quick Loan (0, gain 3 Energy, shuffle in 1 Debt), Time Bomb (1,
  in 2 turns deal 30 damage to ALL enemies), Long Game (0, in 3 turns gain 3 Energy and
  draw 4), Mortgage (Power, gain 1 Energy each turn, add a Debt each turn).

Open: starting Energy, the starter deck and relic, what Debt does to a deck with many
loans, how Fuses interact with Exhaust and with the end of a fight, and whether a Fuse
that never fires (the fight ends) is a loss or a freebie.

## More Witch cards (saved)

Left over from the first batch (Deep Roots, Needle Rot, Pustule and Moss Shield are
built):

- **Spore Bloom** (Power, 1): whenever you apply Spore, Grow 1, at most once a card. Links
  her Spore cards to Mush's HP.
- **Mycelial Mat** (Power, 2): at the start of your turn, Grow 2.
- **Rotting Gaze** (Skill, 1): apply 3 Spore and 1 Weak, draw 1. Judged a bit much.
- **Spore Tide** (Skill, 1, Exhaust): double the Spore on an enemy, a "Curdle" for the
  Witch.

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
[salesman]: #the-salesman-wip-name
