# Quick Play

A short run of three acts: pick up to 3 of 20 cards at the start, then play three short
routes of seven fixed stops each, with a free shop (take 3 of 6 offers) and an act boss
at the end of each. Winning needs 3 bosses, as in a normal run; a Quick run is about half
the rooms of one (24 against about 48). Quick Play is the second entry of the title menu
(below Start run). From the text harness, start one with
`gloam-play new FILE --mode quick` (see [the harness][harness]).

## The route

Every act is the same line, no branches: the Ancient, then seven stops, then that act's
boss. Enemies come from the normal pools of the act you are in (act 1's Mire, act 2's
Barrow, act 3's Ashfall), as in a normal run: the first two stops are easy groups.

| Stop | Room     | Enemies                 |
| ---- | -------- | ----------------------- |
| 1    | Fight    | the act's easy groups   |
| 2    | Fight    | the act's easy groups   |
| 3    | Shop     | the free shop (below)   |
| 4    | Fight    | the act's normal groups |
| 5    | Elite    | the act's elite         |
| 6    | Treasure | a chest                 |
| 7    | Rest     | a rest site             |
| Boss | Fight    | the act's boss          |

After a boss (acts 1 and 2) the usual act-complete screen follows, then the next
Ancient and the next route. The deck, relics, incense and HP carry over. The third boss
ends the run in victory. The table is `PLAN` in `crates/core/src/quick.rs`; the route
itself is `Map::quick()`, built for each act.

## The card pool

Only at the very start, after the first Ancient, you see 20 distinct cards of your
character. Take up to 3 (0 is fine) and confirm. Acts 2 and 3 have no pool. Each of the
20 slots rolls its rarity from the run seed: 50 percent common, 40 uncommon, 10 rare.
Starter, curse and status cards are never in it. A rarity that has run out of cards (the
Witch has only 10 commons) falls back to one that still has some. The pool grid uses
compact tiles so all 20 fit on one screen.

## The free shop

Stop 3 of each act has no gold. It shows 6 different offers drawn from 9 kinds; take 3
of them. Each act's shop rolls its own offers.

| Kind             | Gives                                   |
| ---------------- | --------------------------------------- |
| Random relic     | One uncommon or rare relic.             |
| Rare card choice | Pick 1 of 3 rare cards.                 |
| Two cards        | Two uncommon cards, both added.         |
| Random upgrade   | One random upgradable card is upgraded. |
| Pick an upgrade  | Choose a card to upgrade.               |
| Remove a card    | Choose a card to remove.                |
| Incense          | One random incense.                     |
| Heal             | Heal to full.                           |
| Vitality         | +8 max HP and heal 8.                   |

Rules worth knowing:

- An offer that cannot be used (an upgrade with nothing upgradable, incense with full
  slots, removal with only Eternal cards) is never drawn, so the shop may show fewer
  than 6.
- The Heal offer ignores the Chalice of Rot: that relic only blocks the rest-site heal.
- The rare-card offer counts as one of the 3 picks as soon as it is opened. Leaving its
  screen without taking a card loses the offer; it does not come back.
- The shop stays open after the third pick until you leave it; the other offers are then
  shown as unavailable ("you already took 3 offers") and a fourth pick is refused.

## Gold

Gold is not given or used in Quick Play. Fights offer a card (and a relic for elites),
never gold; the status bar, the spoils, the harness header and the result do not show
it. The Ancient does not offer Oil Purse, Merchant's Lamp or Tithe Chest here. A relic
that pays gold from another source (Gilded Tooth) may still add to a hidden total that
nothing can spend.

## Gray cards

Quick Play has no [gray cards][cards] and no gray relics. They are not in the card pool
or the free shop, and the Ancient never offers Pedlar's Coin, Haggler's Lamp,
Grave-robber's Hook, Bone Chime, Pressed Posy or Heirloom Locket. The Ancient's other
offers are the same as in a normal run.

## The Ancient

Each Ancient heals you to full HP at the start of an act, before you choose, as in a
normal run. The deck, relics and incense carry over from one act to the next.

## Records

A finished Quick run is stored with `mode = 'quick'` in `gloam.db` (older databases get
the column with every old run as `normal`). The run history marks it with a "Quick" tag.

## Harness commands

- `choose N` toggles pool card N (up to 3 selected) or, in the shop, takes offer N.
- `choose done` confirms the pool (with 0 to 3 selected). `choose leave` leaves the shop.
- `show` lists the 20 cards with the selected ones marked `[x]`, then `Confirm (n/3)`;
  in the shop it lists the offers, taken ones marked `TAKEN`.
- `map` prints the 7 floors and the boss of the current act.

## Tuning

- The route of each act: `PLAN` in `crates/core/src/quick.rs`.
- Pool size, picks, rarity odds, shop offers and picks: `POOL_SIZE`, `POOL_PICKS`,
  `POOL_ODDS`, `SHOP_OFFERS` and `SHOP_PICKS` there too.
- What the shop offers give: `crates/core/src/quick_shop.rs` (`VITALITY` and the
  `OfferKind` list).
- The enemies, easy floors and bosses are the normal run's (`EASY_FLOORS` and the act
  pools in `crates/core/src/encounter/`).

[cards]: cards.md
[harness]: harness.md
