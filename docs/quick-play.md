# Quick Play

A short run: pick up to 3 of 20 cards, walk seven fixed stops, take 3 of 6 free offers
at the shop, and beat an act 3 boss. Winning needs that one boss. Quick Play is the
second entry of the title menu (below Start run). From the text harness, start one with
`gloam-play new FILE --mode quick` (see [the harness][harness]).

## The route

One line, no branches: the Ancient, then seven stops, then the boss.

| Stop | Room     | Enemies                  |
| ---- | -------- | ------------------------ |
| 1    | Fight    | act 1, easy groups       |
| 2    | Fight    | act 1, easy groups       |
| 3    | Shop     | the free shop (below)    |
| 4    | Fight    | act 2, normal groups     |
| 5    | Elite    | act 2 elite              |
| 6    | Treasure | a chest                  |
| 7    | Rest     | a rest site              |
| Boss | Fight    | act 3 boss, ends the run |

The table is `PLAN` in `crates/core/src/quick.rs`; the route itself is `Map::quick()`.

## The card pool

After the Ancient you see 20 distinct cards of your character. Take up to 3 (0 is fine)
and confirm. Each of the 20 slots rolls its rarity from the run seed: 50 percent common,
40 uncommon, 10 rare. Starter, curse and status cards are never in it. A rarity that has
run out of cards (the Witch has only 10 commons) falls back to one that still has some.
The pool grid uses compact tiles so all 20 fit on one screen.

## The free shop

Stop 3 has no gold. It shows 6 different offers drawn from 9 kinds; take 3 of them.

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
it. A relic that pays gold may still add to a hidden total that nothing can spend.

## Records

A finished Quick run is stored with `mode = 'quick'` in `gloam.db` (older databases get
the column with every old run as `normal`). The run history marks it with a "Quick" tag.

## Harness commands

- `choose N` toggles pool card N (up to 3 selected) or, in the shop, takes offer N.
- `choose done` confirms the pool (with 0 to 3 selected). `choose leave` leaves the shop.
- `show` lists the 20 cards with the selected ones marked `[x]`, then `Confirm (n/3)`;
  in the shop it lists the offers, taken ones marked `TAKEN`.
- `map` prints the 7 floors and the boss.

## Tuning

- Which act the boss comes from: `BOSS_ACT` in `crates/core/src/quick.rs`.
- Which act and difficulty each stop draws from: `PLAN` in the same file.
- Pool size, picks, rarity odds, shop offers and picks: `POOL_SIZE`, `POOL_PICKS`,
  `POOL_ODDS`, `SHOP_OFFERS` and `SHOP_PICKS` there too.
- What the shop offers give: `crates/core/src/quick_shop.rs` (`VITALITY` and the
  `OfferKind` list).

[harness]: harness.md
