# The Keeper: engine design

Status: awaiting approval. This is the first of three parts (engine, character
plumbing, content) for a second playable character, **The Keeper**.

## Intent

The Keeper is a lamp-keeper who burns things dry: energy is flame. He starts every
combat with 2 energy and builds around getting more of it, spending it well, and making
cards cheaper. Two builds share that core: many small hits (Strength scaling), and a
few heavy hits that cost 3 or 4 and can't be played without help.

The game has none of the mechanics that needs. This part adds them to the combat
engine, and nothing else: no Keeper cards, relics or character selection yet. The
Haunter must play exactly as it does now.

## Goals

- Base energy per character: the Haunter 3, the Keeper 2.
- Energy that arrives at the start of next turn.
- X-cost cards.
- Cost changes: cheaper cards this turn, this combat, or "your next card", from cards,
  relics and powers.
- All of it visible: a card shows what it costs right now, and the player can see
  energy that is on its way.
- Every mechanic covered by tests, using throwaway test cards (not shipped content).

## Non-goals and anti-goals

- No Keeper content, and no character select, run field or save change.
- Choosing which card to discount (it needs a new prompt screen).
- Rebalancing the Haunter. Any change to its fights is a failure.
- Costs that go up. Reductions only; a cost never drops below 0.

## Constraints

- Everything stays deterministic from the seed. A "random card in hand" uses the
  existing shuffle stream.
- Combat is not saved, so these changes need no `SAVE_VERSION` bump.
- The UI assumes a 150x40 terminal. Nerd Font icons only.
- Card text is generated from effects; new effects need text, and `docs/` stays in
  step (lines of 90 columns, aligned tables, reference links).

## Approaches

Three ways to build the cost side:

| Approach                             | Trades off                                   |
| ------------------------------------ | -------------------------------------------- |
| A. A cost layer inside combat        | Every cost read moves to one function (~6).  |
| B. A cost override on each card      | Touches `Card`, built by hand in many tests. |
| C. Global discounts from powers only | Can't say "this card costs less".            |

**Chosen: A.** Card definitions stay fixed. Combat keeps a table of cost changes per
card, and `Combat::cost_of(card)` answers what a card costs right now.

## The design

**Base energy.** `Character` gets a `Keeper` variant and `base_energy()`. `Combat` takes
the base as a constructor argument (the old constructors pass 3). Relics that add
energy still add to it. The Energy keyword text stops saying "3".

**Energy next turn.** A new effect `EnergyNext(n)` adds to `Combat.next_turn_energy`.
At the start of the player's next turn the energy is the base plus relic bonuses plus
that amount, and the amount is cleared. Energy applies at the same point as the base
(`combat.rs` start of turn), before relic turn-start hooks. If the fight ends first, the
queued amount is simply dropped.

**X cost.** `CardDef` gets an `x_cost` flag; such a card shows "X" and is always
playable. Playing it spends all energy. X is the energy spent plus a new defaulted hook
`Relic::x_bonus()` (so a relic can make X `bonus` even at 0 energy). What X does is up
to the card, with a second flag `x_repeats`:

- `x_repeats` set (the usual): the whole effect list resolves X times. At X = 0 it does
  nothing but is still played (discarded or exhausted as usual), unless a relic gives a
  bonus. A repeating X card may not have any effect that asks the player to choose
  (today only `Discard`); a test enforces it. The repeats are unrolled into a flat list,
  and an effect aimed at something that died earlier in the list does nothing (no
  retargeting), as multi-hit attacks behave now.
- `x_repeats` clear: the effects resolve once and X plays no part. The card just
  spends all your energy as its price. Chandelier (see `docs/ideas.md`) is one: it
  exhausts the hand, then draws and gains energy by the number of cards exhausted, which
  needs two new effects (exhaust the hand, and "draw / gain energy equal to what was
  exhausted"). Those two are content and wait for the Keeper's cards; the flag exists
  now so it fits.

Cost reductions don't apply to X cards, and they don't use up a `CutNextCard` discount.

**Cost changes.** One function decides what a card costs:

    cost_of = max(0, printed cost
                     + relic and status modifiers
                     + the card's entries in the cost table
                     + "next card" discount)

- New effects: `CutCostRandom { amount }` (one random card in hand, this turn),
  `CutCostHand { amount }` (every card in hand, this turn) and
  `CutNextCard { amount }` (the next card played this turn, then it is used up). Any
  card played uses it up, even one that costs 0, but an X card does not.
  `CutCostRandom` only picks cards in hand that can be played, aren't X cards and cost
  more than 0 now; with none, it does nothing and draws no random number (otherwise one
  draw from the shuffle stream).
- A table entry is `(uid, amount, until)`, `until` being end of turn or end of combat.
  A card keeps its entry as it moves between piles. Entries for a turn end with the
  turn.
- Hooks for the rest: `Relic::cost_modifier(combat, card)` and
  `StatusSpec::cost_modifier(stacks, card)`, both returning a negative number to
  discount and defaulting to 0.
- Spending uses `cost_of`; so do `can_play`, the Cutpurse's Glove and the pile screens'
  cost badges.

**Showing it.** The hand shows `cost_of` on each card, green when it is below the
printed cost. The energy display uses the character's base for its orbs, and a small
"+N next turn" marker sits by it when something is queued. Card text for the new
effects: "Gain N Energy next turn.", "A random card in your hand costs N less this
turn.", "Cards in your hand cost N less this turn.", "Your next card costs N less."
and, for X cards, "Costs X. Deal 3 damage X times." The exact wording is left to the
builder, but each must mention what it does. New keyword: **X**.

## Left to the builder

- Exact card text, glyphs and the colour of the next-turn marker.
- Where the throwaway test cards live (they must not appear in the library or any
  reward pool).
- How the animations treat queued energy (no new animation is required).

## Next

After this: ideas for Keeper cards and relics (see `docs/ideas.md`), then character
plumbing, then the content.
