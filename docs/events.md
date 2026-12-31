# Event Rooms

The `?` rooms on the map. You walk into a short story with two or three choices. Each
choice says what it costs and what it gives before you pick it, and the text on the
button is made from the same data as the effect, so the two can't drift apart.

Events show up from floor 2, weighted 12 against fight 55, rest 14, elite 10 and shop 6,
and never back to back on a path. An event you have met doesn't come again until you
have met them all.

## How an option works

An option has an optional **cost**, an optional **chance**, and a list of **gains**.

- **Costs** are gold, a share of your max HP taken as damage (this can't kill you), or
  max HP. An option you can't pay for, or that has nothing to work on, is grayed out.
- **A chance** makes the gains happen only that often. The cost is paid either way.
- **Gains** are gold, a random relic, a card, healing, a card from your deck to work on
  (upgrade, remove or transform), a fight, or two kinds of gray card: **a choice of 3**
  (the usual card reward screen, with gray cards in it) and **N random** ones (distinct,
  and Rare only for the Auction's blood bid; fewer if fewer exist). An option that gives
  a choice of 3 is grayed out while other rewards are still waiting.
- Rest the mouse on an option (or leave the cursor on it) and every gain is shown under
  it: a card you would be given is drawn with its keywords explained, and a random
  relic, healing, gold, a card to work on or a fight gets a short note. Two of the same
  thing share one note ("2 random relics").
- An option that works on a card opens the usual card picker. Nothing is paid until you
  have chosen one, and backing out costs nothing. Upgrades show what the card becomes
  first.
- After you choose, the screen says what happened and offers Continue. Walking on has no
  result screen: it leaves at once.
- A choice of 3 gray cards opens the card reward screen at once. If you leave it
  without taking a card, the result screen has a **Choose a card** entry above
  Continue that opens it again. The price stays paid. Continue forfeits the choice when
  you enter the next room, like any unclaimed reward.
- What you chose is kept in the run history (kind `event`, with " (lost)" after a gamble
  that failed).

Rolls use the `Events` stream, keyed by act and room, so a seed always plays the same.

## The events

| Event                 | Kind   | Choices                                                |
| --------------------- | ------ | ------------------------------------------------------ |
| The Knucklebone Hag   | Gamble | 40 gold for 50% to win 120. 15% HP for a relic.        |
| The Wick Shrine       | Shrine | 8% HP: upgrade a card. 50 gold: remove a card.         |
| The Mirror Pool       | Shrine | Transform a card (free), or drink to heal 25%.         |
| The Pale Tithe        | Curse  | A relic and a Doubt, or 150 gold and an Ache.          |
| A Lamp in the Reeds   | Ambush | Follow the light: an elite fight and its rewards.      |
| The Fog Peddler       | Curse  | 100 gold and 2 Haze, or upgrade a card and 1 Haze.     |
| The Hungry Reeds      | Curse  | A Gnaw and an upgrade, or a Gnaw and 200 gold.         |
| The Sleeper's Bed     | Curse  | Heal 40% and a Torpor, or just heal 15%.               |
| The Faceless Smith    | Rare   | Two relics and a Brand, or one relic for 10% max HP.   |
| The Tinker's Cart     | Shrine | 60 gold: choose 1 of 3 gray cards. Or remove a card    |
|                       |        | and take 1 random gray card.                           |
| The Lost and Found    | Gamble | Rummage (free): 50% for 1 random gray card. Or 10% HP: |
|                       |        | choose 1 of 3 gray cards.                              |
| The Stranger's Ledger | Curse  | Choose 1 of 3 gray cards and a Doubt. Or 2 random      |
|                       |        | gray cards and a Gnaw.                                 |
| The Auction           | Rare   | 120 gold: 2 random gray cards. Or 20% max HP: 1        |
|                       |        | random rare gray card.                                 |

The last four give [gray cards][cards]. Every event can also be walked past. The ambush
fight is saved like any other, as it was before it began.

## Curses

A curse is a card you take on by choice. It is a new kind of card (shown as "Curse" with
a dark gray border), it never appears as a reward or in a shop, and it can't be upgraded.
Once it is in your deck it is yours until you pay to remove it (at a shop), or
transform it at the Mirror Pool. The exception is **Eternal**.

| Card   | Cost | Effect                                                             |
| ------ | ---- | ------------------------------------------------------------------ |
| Doubt  | -    | Unplayable.                                                        |
| Ache   | -    | Unplayable. End of turn, if in hand: Take 1 damage.                |
| Haze   | -    | Unplayable. Ethereal.                                              |
| Gnaw   | -    | Unplayable. End of turn, if in hand: Take 3 damage. Ethereal.      |
| Torpor | -    | Unplayable. End of turn, if in hand: Draw 2 fewer cards next turn. |
| Brand  | -    | Unplayable. Eternal.                                               |

All of them are unplayable, so they are dead draws that thin your hand. The rest:

- **Ache** hurts like any damage: Block soaks it up.
- **Gnaw** hurts like any damage: Block soaks it up. It is Ethereal: it bites once,
  then is exhausted for the rest of the fight.
- **Haze** is Ethereal: it clogs one hand, then is exhausted for the rest of the fight.
- **Torpor** takes 2 off your draw at the start of your next turn (more with more
  Torpors in hand). It only affects that one turn, and never draws below nothing.
- **Brand** is **Eternal**: it can't be removed at a shop or a shrine, and
  can't be transformed. Shops gray it out in the picker. It is only given
  by the Faceless Smith. The Faceless Smith and the Auction are rare: weighted 2 against
  10 for every other event.

## Adding an event

Add a variant to `EventId` in `crates/core/src/event_room/mod.rs`, give it a name, a story
and its options (data, no code), and add it to `EventId::ALL`. A test checks that every
event has text, a way out, and a description for each option.

[cards]: cards.md
