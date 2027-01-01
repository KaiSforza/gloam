# Relic design notes (built, except Reliquary Key)

Numbers are first guesses and none are balanced. "Revision" is what changed after each
round of notes; "Notes" is for you.

**Built:** every relic in the table, and listed in [relics][relics]. Differences from the
text below: Tally Stick counts exhausts per turn and its Dexterity ends with the turn;
Thrifty Scribe's gold choice is an entry beside "Add a card to your deck" on the rewards
screen (not inside the card picker); Wide Loom puts a second card choice behind the first,
and it steps forward when the first is taken, skipped or swapped for gold; the Crucible
is spent when taken. Banked, not built: Reliquary Key (below).

[relics]: relics.md

## The relics

### Pewter Rod

Uncommon, any character, category Hit reduction.

- **Effect:** Each hit that gets through your Block deals 1 less.
- **Engine needs:** Flat reduction in the combat damage path, per hit.
- **Revision:** Round 1: uncommon only, no longer a Gravewarden gift.

### Sagging Plate

Rare, any character, category Hit reduction.

- **Effect:** You can't lose more than 25 HP per enemy turn, in total.
- **Engine needs:** A per-turn HP-loss tally for the whole enemy phase, with a cap.
- **Revision:** Round 2: a total for the whole turn, not per enemy. Strong on purpose; it
  only matters in a few places (Eye of the Storm, a room of three). 25 is a guess.

### Cinder Urn

Uncommon, any character, category Exhaust.

- **Effect:** When you exhaust a card, deal 3 damage to a random enemy.
- **Engine needs:** Exhaust trigger with a damage script.
- **Revision:** Unchanged.

### Ash Ledger

Uncommon, any character, category Exhaust.

- **Effect:** Whenever you exhaust a card, a random card in your hand costs 1 less this
  turn.
- **Engine needs:** Exhaust trigger with a cost cut (the cost layer already has one).
- **Revision:** Round 1: replaced the draw, which was too close to Cutpurse's Glove. Round
  2: kept.

### Mortuary Bell

Common, any character, category Exhaust.

- **Effect:** Status cards you draw (Burn, Gnaw) are exhausted at once.
- **Engine needs:** A draw hook for status cards.
- **Revision:** Round 1: no Block.

### Banked Ember

Rare, any character, category Exhaust.

- **Effect:** The first card you would exhaust each combat goes to your discard instead.
- **Engine needs:** An exhaust interception, once per combat.
- **Revision:** Unchanged.

### Tally Stick

Rare, any character, category Exhaust.

- **Effect:** Every 3 cards you exhaust in a turn: gain 1 Dexterity this turn.
- **Engine needs:** A per-turn exhaust counter, and Dexterity that ends with the turn.
- **Revision:** Round 1: Dexterity, not Strength. Round 3: counted and lasting per turn,
  not per combat.

### Lucky Folio

Uncommon, any character, category Random cards.

- **Effect:** Combat start: add 1 random card from your pool to your hand. It costs 0 and
  exhausts.
- **Engine needs:** Add-to-hand with a cost override.
- **Revision:** Unchanged.

### Chime of Chance

Rare, any character, category Random cards.

- **Effect:** Every 5th card you play in a combat returns a random card from your discard
  pile to your hand.
- **Engine needs:** A card-played counter, and a "random non-Status card from the discard"
  pick.
- **Revision:** Round 1: brings a card back instead of making one, never a Status card.
  Round 2: kept.

### Dust Mote

Rare, any character, category Random cards.

- **Effect:** When you reshuffle, add a random Ethereal card to the draw pile.
- **Engine needs:** Shuffle trigger with add-to-draw, and a per-card Ethereal override.
- **Revision:** Round 1: Ethereal, and rare.

### Wide Loom

Rare, any character, category Rewards.

- **Effect:** Every other combat, offer a second card reward (one more pick, another 3
  cards).
- **Engine needs:** A second card reward on the reward screen, and a counter of won
  fights.
- **Revision:** Round 1: not a 4th card in every choice.

### Prospector's Lens

Uncommon, any character, category Rewards.

- **Effect:** Rare cards appear twice as often in card rewards.
- **Engine needs:** A reward weight modifier.
- **Revision:** Unchanged.

### Anvil Tooth

Common, any character, category Rewards.

- **Effect:** Cards offered in rewards and shops are upgraded 50% of the time, not 25%.
- **Engine needs:** `UPGRADED_PERCENT` made dynamic.
- **Revision:** Unchanged.

### Mason's Chisel

Common, any character, category Upgrades.

- **Effect:** On pickup, upgrade 2 random Skills in your deck (all of them if there are
  fewer).
- **Engine needs:** Deck change on pickup, filtered by card kind.
- **Revision:** Round 1: split from Smith's Coin. Round 2: renamed from Mason's Coin.

### Smith's Anvil

Common, any character, category Upgrades.

- **Effect:** On pickup, upgrade 2 random Attacks in your deck (all of them if there are
  fewer).
- **Engine needs:** Deck change on pickup, filtered by card kind.
- **Revision:** Round 1: split from Smith's Coin. Round 2: renamed from Smith's Coin.

### Hearth Tongs

Uncommon, any character, category Upgrades.

- **Effect:** Whenever you rest at a rest site, a random card in your deck is upgraded.
- **Engine needs:** A rest-site hook (only when you choose Rest).
- **Revision:** Round 1: triggers on resting, not on upgrading. Round 2: kept. Make it
  rare if it proves too strong.

### Thrifty Scribe

Common, any character, category Rewards.

- **Effect:** The card reward screen has one more choice: take 25 gold instead of a card.
- **Engine needs:** An extra menu item on the card reward screen.
- **Revision:** Round 1: a menu choice, not a skip trigger.

### Crucible

Ancient gift (Sethe), any character, category Relic change.

- **Effect:** On pickup, your starter relic becomes its awakened form.
- **Engine needs:** A swap-on-pickup, one pair per character.
- **Revision:** Round 2: the awakened starters are no longer separate gifts; this is the
  one way to get them. Replaces the old ancient-relic idea. Pale Wick becomes Waxen Wick,
  Keeper's Lantern becomes Beacon Lantern, Tin Terrarium becomes Dark Cave. Round 3: a
  gift from Sethe, the second ancient.

### Waxen Wick

Crucible only, for Haunter, category Relic change.

- **Effect:** Replaces Pale Wick: draw 3 extra cards on the first turn, 1 extra on each
  later turn.
- **Engine needs:** See Crucible.
- **Revision:** Round 1: 3 / 1, not 4 / 1. Round 2: kept as is.

### Beacon Lantern

Crucible only, for Keeper, category Relic change.

- **Effect:** Replaces Keeper's Lantern: the first card you play each turn costs 2 less.
- **Engine needs:** See Crucible.
- **Revision:** Round 1: one card at 2 less, not two cards at 1 less. Round 2: kept.

### Dark Cave

Crucible only, for Witch, category Relic change.

- **Effect:** Replaces Tin Terrarium: Grow Mush 7 at combat start, then Grow Mush 3 each
  turn.
- **Engine needs:** See Crucible.
- **Revision:** Round 1: 7 / 3, not 8 / 2, and called Greenhouse. Round 2: renamed Dark
  Cave, because mushrooms are not plants.


## Banked and dropped

- **Reliquary Key:** banked for later. After an elite, choose 1 of 3 relics instead of
  getting 1. You called it too strong. A weaker form from your notes: shop relics can be
  re-rolled once.
- **Crate of Odds:** dropped as a relic. It moved to Incense (see `ideas.md`) as Crate
  Incense, which is now Talon, Mantle and Sigil Incense: choose 1 of 3 Attacks, Skills
  or Powers to add to your hand for that combat.
- **Crucible's old form:** upgrading an ancient relic. Replaced by the starter swap
  above, which needs far less work.

## UI note

- When the hand is full and cards can't be drawn or added, show a short line in the
  character's voice, such as "Hand is full...". Today the draw just stops, and created
  cards go to the discard pile without a word. Waxen Wick's behavior stays as it is.
