# Brother Hollow, the Almoner (design draft)

Status: DRAFT for review. No code, no sprite files. Numbers are first guesses to be tuned.

Brother Hollow is the ancient of **charity and debt**. Where the other ancients sell power for
blood or coin, he trades in *things*: relics, cards, max HP, removals, incense, and promises. His
bargains are not "gold for more gold". Most of them move value from one kind of thing into another
(gold into a relic, a card into a better card, a relic into a rarer relic). The rest are loans and
spends that live **inside a fight**: Debt (gold owed, paid from that fight's own reward when it
is won) and a relic that burns gold for Energy. Nothing is owed between fights, and nothing about
a debt is in the save outside a relic, a card or a curse (the owner rejected run-long debts).

Place in the game: act 3, in **The Ashfall** with Ashweather (see [the biome doc][biomes]).

All boons are generic: every character (Haunter, Keeper, Witch) can take all of them. Nothing here
names a character's own card or relic.

Code references are to [the ancient module][mod], [the run][run], [the shop][shop] and
[the relics][relic].

## Theme and voice

* A thin monk in a patched robe, hood always up, chest hollow like a poor-box: a cavity of
  ribs with a few coins rattling in it. His mouth is a coin slot, stitched at the corners.
* He keeps a **ledger** and an empty **alms bowl**. He never raises his voice and never threatens.
  He is sorry, and he is exact. Everything is written down; nothing is forgotten.
* Gifts are "alms" (given freely, he is glad to give). Bargains are "ledger lines" (paid now, or
  owed in the next fight). The debt bargains are where the voice should be most gentle and the
  text most plain.
* Place: **The Almshouse**, a burnt-out one in the Ashfall. Short name: **Hollow**. Full name:
  "Brother Hollow, Almoner".
* Tone targets (to sit between the others): Sethe is flat and grim, Ashweather is warm and
  motherly; Hollow is warm *and* exact, like a kind clerk.

## Greeting and prompt (ASCII only)

Greeting (`AncientSpec::greeting`):

| Character | Line                                                                              |
| --------- | --------------------------------------------------------------------------------- |
| Haunter   | "Oh. A shade at the almshouse door. Come in, come in. The bowl is empty, but it   |
|           | has never turned anyone away."                                                    |
| Keeper    | "Lamp-bearer! Mind the draught. My bowl is empty and so is my hearth, but there   |
|           | is a place for you in the ledger."                                                |
| Witch     | "A witch, in the rain, in that hat. Come in. I will not ask what is in the bag. I |
|           | will only write it down."                                                         |

Prompt (`AncientSpec::prompt`), which must say a gift is free and a bargain is not:

| Character | Line                                                                              |
| --------- | --------------------------------------------------------------------------------- |
| Haunter   | "Take what is given, friend. A gift asks nothing. A bargain asks something, now   |
|           | or by and by, and I write it all down."                                           |
| Keeper    | "Take what is offered, Keeper. A gift asks nothing. A bargain asks, now or later, |
|           | and the ledger remembers where you slept."                                        |
| Witch     | "Choose, little witch. A gift is alms and asks nothing. A bargain is a line in    |
|           | the ledger: paid now, or owed. I do not forget."                                  |

## Offer shape

Same as now: `GIFTS = 1`, `BARGAINS = 2`, rolled from the pools below (so 1 of 4 gifts and 2 of 8
bargains per visit). Only the pools are new. A boon the run cannot take (no gold, no removable
card, no free incense slot) is dropped by `Boon::available` as usual, so the offer can be short.

Quick Play has no gold. Every boon that costs, spends or owes gold (B1, B2, B3, B6, B7, B8 and
the Borrow cards of G4) is unavailable in `RunMode::Quick`: add that check to
`Boon::available`. (Debt there would always be forgiven, so those boons would be free.)

## Gifts (free, pool of 3)

### G1. Alms Bowl (relic, rarity Ancient)

* **Text:** "Whenever you enter a Shop or Event room, heal 5 HP."
* **Cost:** none. **Rarity:** Ancient (an ancient-only relic, like the other gifts).
* **Rules:** on `enter_node_raw` for a node of kind `Shop` or `Event`, `hp = min(hp + 5, max_hp)`.
  Not Quick Play shops (`QuickShop` is a free shop; still counts: it is a Shop node, so it does).
  Heals on entry, before anything in the room is chosen. Does nothing at full HP.
* **Why fun:** pulls you toward the quiet rooms and makes the map choice (shop or event vs a
  fight) matter a little more. It is "alms received".
* **Balance:** a typical act has 3 to 5 such rooms: 15 to 25 HP per act, about one rest
  (`REST_HEAL_PERCENT` is 35%). Meant to be the *modest* gift, next to the free removal.
* **Implementation:** new `relic/alms_bowl.rs` and `RelicId::AlmsBowl` (add to the registry list
  in `relic/mod.rs`, with `character() == None`, `rarity() == Rarity::Ancient`). If the relic trait
  has no room-entry hook, add `fn on_enter_room(&self, run: &mut Run, kind: NodeKind)` and call it
  from `enter_node_raw` (`run.rs`), after `self.room` is set. List it in
  `Almoner::gifts` as `gift(G::Relic(RelicId::AlmsBowl))`.
* **Tests:** entering a Shop at 40/80 gives 45; at 78/80 gives 80; a Fight node heals nothing.

### G2. Unburdening

* **Text:** "Remove a card of your choice from your deck."
* **Cost:** none. **Rarity:** gift.
* **Rules:** the player picks 1 card from the deck. Eternal cards cannot be picked
  (`RunError::Eternal`). Curses and status cards can be picked. Does not touch `Run::removals`
  (so it does not raise the shop's removal price; see open question 4).
* **Why fun:** a clean, always-useful free removal, the thing players actually want from charity.
* **Balance:** worth about one shop removal (75 gold plus 25 per removal so far). It is the
  "safe" option beside the bargains.
* **Implementation:** new `Gain::RemoveChosen(u32)` in `ancient/mod.rs` (next to
  `RemoveCards`, which names a fixed card). `Boon::name` and `Boon::description` get arms
  ("Remove 1 card.", "Remove 2 cards."). `available`: the deck has at least `n` non-Eternal cards.
  Applying it needs the player's pick, see "Picks" below.

### G3. Offering Sticks

* **Text:** "Gain 2 random incense (as many as you have room for)."
* **Cost:** none. **Rarity:** gift.
* **Rules:** let `free` = empty slots in `Run::incense` (there are `SLOTS = 3`). Gain
  `min(2, free)` distinct random incense from `IncenseId::ALL`, none that the run already holds.
  Unavailable when `free == 0`. The roll uses `seed.stream_n(Stream::Events, 200 + act)`.
* **Why fun:** one-use consumables ("potions") are a different axis from relics and cards.
* **Balance:** incense are one-use and priced by `Incense::price`; two is about a shop visit's
  worth. Gift level, not bargain level.
* **Implementation:** new `Gain::RandomIncense(u32)`; applied in `Run::apply_boon` through
  the existing `Run::gain_incense`. `available` checks a free slot.
* **Tests:** with 2 free slots the run holds 2 more; with 1 free slot, 1 more; with 0 the boon is
  not offered.

### G4. Line of Credit (Borrow cards)

* **Text:** "Choose 1 of 3 Borrow cards. They give something now and owe gold when you win."
* **Cost:** none. **Rarity:** gift.
* **Rules:** 3 distinct random cards from the six Borrow cards (see "Borrow cards"), one is
  chosen and added to the deck. The card choice reuses the reward flow `Gain::CardChoice`
  opens. The risk is in the card: each play adds Debt, paid from that fight's reward.
  Unavailable in Quick Play (no gold).
* **Why fun:** "useful but dangerous": a free card whose price is the gold you would have kept.
  Players who plan to be poor (or rich) can take a strong card; the others take a risk.
* **Balance:** one card, not a relic; the Debt is what the player decides to pay each fight.
  See the card table for the numbers.
* **Implementation:** new `Gain::BorrowChoice` (a card choice from the Borrow list) and the
  six cards; `available` is false in Quick Play.

## Bargains (pool of 8, two are offered)

All gold prices are first guesses next to shop prices (`shop.rs`): removal is 75 gold plus 25 per
earlier removal; check the relic price range there when tuning.

### B1. Bought Keepsake (gold into a relic)

* **Text:** "Gain a random relic. Lose 140 gold."
* **Rules:** `Cost::Gold(140)`, `Gain::RandomRelic` (resolved by `candidates` with
  `roll_elite_relic`, so Starter and Ancient relics never come up). Needs 140 gold.
* **Why fun:** turns a pile of gold into a relic *now*, at the very start of the act, instead of
  hoping a shop stocks one.
* **Balance:** about the price of a shop relic with no random-stock wait. This is the plain
  trade; it exists so the pool has a baseline.
* **Implementation:** nothing new: `deal(G::RandomRelic, C::Gold(140))`.

### B2. Tithe of Marrow (gold into max HP)

* **Text:** "Gain 12% max HP (and heal that much). Lose 90 gold."
* **Rules:** `Cost::Gold(90)`, `Gain::MaxHpPercent(12)`. At 70 max HP that is +8.
* **Why fun:** gold has a sink that is not a card or relic: permanent health.
* **Balance:** the Quick Play shop's Vitality is +8 for free, so this is priced at a real cost;
  `percent_of` makes it scale with the run.
* **Implementation:** nothing new.

### B3. Quiet Penance (gold into removals)

* **Text:** "Remove 2 cards of your choice from your deck. Lose 100 gold."
* **Rules:** `Cost::Gold(100)`, `Gain::RemoveChosen(2)`: the player picks 2 distinct cards,
  not Eternal. Needs 100 gold and at least 2 removable cards.
* **Why fun:** deck thinning is the roguelike lever; two at once is a real decision.
* **Balance:** two shop removals cost 75 + 100 = 175 on the first shop. 100 is a discount that
  grows if removals were already bought (price rises 25 each).
* **Implementation:** `Gain::RemoveChosen`, as G2.

### B4. Ransom of Keepsakes (a relic given, a better relic received)

* **Text:** "Give away 1 relic of your choice. Gain a random relic of a higher rarity."
* **Rules:** the player picks 1 relic from `Run::relics` that is not Starter or Ancient rarity.
  It is removed (anything it did on pickup, like max HP, is *not* undone). The new relic is rolled
  from `RelicId::offerable_for(character)` with rarity one step up: Common to Uncommon,
  Uncommon to Rare, Rare to a different Rare. Never a relic already held. Unavailable if there is
  no giveable relic, or if no higher relic can be rolled.
* **Why fun:** a relic is rarely a *loss*; this makes it a trade and lets a player cash out a
  weak relic for a strong one, or sell a relic a build has outgrown.
* **Balance:** "up one rarity" is mild. Relic order matters (relics with ordering effects), so the
  UI must show which relic is removed before the player confirms.
* **Implementation:** new `Cost::GiveRelic`, new `Gain::RelicUpward`; a `Run::lose_relic` in
  `run.rs` (counterpart of `gain_relic`; check relics that cache a counter). A roll function next
  to `roll_elite_relic` in `relic/mod.rs` with a rarity filter.
* **Tests:** giving a Common never returns a Common; a Starter is not giveable; the given relic
  is gone and the new one is held.

### B5. Pawned Prize (a card given, a better card received)

* **Text:** "Give away 1 card of your choice (not a Starter, curse or status card). Choose 1 of 3
  cards of the next rarity up. A Rare card gives a random relic."
* **Rules:** the player picks 1 deck card whose `CardRarity` is Common, Uncommon or Rare (not
  Starter, Special, Status, Curse; not Eternal). It leaves the deck. Then: Common gives a pick of
  3 Uncommon cards, Uncommon gives 3 Rare cards, Rare gives a random relic (rolled as in B1).
  The 3 cards come from `roll_cards_of(rarity, character, 3, rng)`, the same function as
  `Gain::CardChoice(Some(rarity))`, so they are the character's own pool.
* **Why fun:** a deck-shaping trade-up. Players keep cards they love and sell the ones they do
  not. Never a net gain in card *count*: one out, one in.
* **Balance:** deck size stays the same, quality goes up one step: a good deal, but it costs a
  real card. Starters cannot be pawned (use G2 or B3 for those).
* **Implementation:** `Cost::GiveCard`; new `Gain::TradeUp`, resolved in `apply_boon` after the
  card is removed; the card choice reuses the reward flow `Gain::CardChoice` opens
  (`self.rewards = Some(Rewards { cards: ... })`).

### B6. Penny Stove (a relic that spends gold for Energy)

* **Text:** "At the start of each turn, if you have 5 gold to spend, spend it and gain 1 Energy.
  At most 3 times each combat."
* **Rules:** a relic (`PennyStove`, Ancient). This is a real **spend**, not a Debt: no
  forgiveness, the gold is gone. Gold "to spend" this fight is the purse at the start of the
  fight plus gold gained during the fight so far, minus gold already spent this fight. With
  less than 5 available (or after the 3rd use) the turn is normal: no Energy, nothing spent.
  The drawback is the whole price (`Boon::intrinsic`, `Drawback::Ongoing`), so nothing is
  taken when the boon is chosen.
* **Mechanic needed:** a per-fight `gold_spent: i32` on `Combat` (and `gold_gained: i32` if gold
  can be gained mid-fight) with the purse snapshot `purse_at_start`. The relic's turn-start
  hook reads `available = purse_at_start + gold_gained - gold_spent`, and if it is 5 or more
  adds 5 to `gold_spent` and grants 1 Energy (the same way other turn-start Energy relics do).
  The spent gold is deducted from `Run.gold` **when the fight is won**, before the fight's own
  reward is paid and before any Debt (so spent gold never comes out of the reward). It cannot
  go below 0 because it was counted from the purse. A **lost fight** ends the run: nothing is
  deducted and nothing is scored. A save mid-fight stores `gold_spent` in the `Combat`; a save
  between fights holds nothing extra and no `Run` field is added.
* **Why fun:** the owner's intent: it pressures the player to buy less in shops or to live with
  0 gold, because the Energy only comes while there is gold to burn. A rich player gets Energy;
  a poor player gets a normal turn.
* **Balance (recommendation: 5 gold per Energy, at most 3 uses a fight):** a normal fight pays
  12-20 gold, an elite 25-38, a boss 90-110; a typical act is about 10 fights, so roughly 275
  gold. Spending 5 gold on every turn (about 5 or 6 turns a fight) is 25 to 30 gold a fight
  and about 250 to 300 gold an act: **more than the whole income**, which would make the
  relic a "never shop again" tax, and sink the player to 0 in the second act. Options:
  (a) per fight, at most 15 gold (3 Energy): 150 gold of 275, leaves a shop budget; (b) a cap
  of 2 Energy (10 gold): 100 gold, a mild relic; (c) uncapped, rejected: it leaves nothing
  to spend. **Recommend (a): 5 gold per turn, at most 3 uses (15 gold) a fight.** A normal
  fight earns about 16, so a fully used Stove eats about the whole reward and the player lives
  near 0; with 15 gold the Stove is a clear choice. Compare Quick Loan's rate (6 gold per Energy).
* **UI:** a counter under the relic, like other counters (the shared relic-counter display of
  the [Beekeeper's plumbing][beekeeper]): `10/15` gold spent this fight, `0/15` between fights.
  At turn start the log says "Penny Stove: -5 gold, +1 Energy." The combat HUD's gold chip
  shows the purse minus gold already spent this fight, so the player sees what is left.
* **Implementation:** new `relic/penny_stove.rs`, `RelicId::PennyStove`; `gold_spent` on
  `Combat` and the deduction in the same place that pays the Debt (`Run::finish_combat`).
  **Not offered in Quick Play** (no gold: `available` is false there).
* **Tests:** with 40 gold the first 3 turns give +1 Energy and spend 15; with 7 gold only
  one turn does and 2 remain; with 0 gold none; a won fight leaves purse minus spent; a lost
  fight changes nothing; the counter shows 3 turns' worth.

### B7. Open Account (a relic: a strong effect, and Debt every fight)

* **Text:** "Draw 1 extra card each turn. At the start of each combat, owe 10 gold (Debt 10)."
* **Rules:** a relic (`OpenAccount`, Ancient) with the extra draw (the existing bonus-draw
  hook) and a `Trigger::CombatStart` script that applies `Status::Debt` 10 to the player. The
  drawback is the whole price (`Boon::intrinsic`, `Drawback::Ongoing`), so no HP and no gold
  is taken when the boon is chosen. The Debt is the combat-scoped status in "The Debt status".
* **Why fun:** a real engine (one more card every turn) paid for in a slice of every fight's
  winnings, never in HP. The player can see the price on turn 1 of every fight.
* **Balance:** a normal fight pays 12-20 gold, so 10 is about 60% of it: about 100 gold an act
  on 10 fights (a guess), paid from the reward first, so a player with an empty purse still
  keeps part of the reward. It is a tax; tune the 10 (8 to 14) first, then the draw. A second
  line ("Debt +5 each turn after turn 3") is the dial if it is too cheap.
* **Implementation:** new `relic/open_account.rs`, `RelicId::OpenAccount`. Not offered in Quick
  Play (no gold: the Debt would always be forgiven and the relic free).
* **Tests:** a fight with Open Account starts with Debt 10; a won fight with a 14 gold reward
  and a 40 purse pays 10 from the reward; with a 9 reward and 0 purse pays 9 and forgives 1.

### B8. Pawned Hours (a Rare now, a Pawn Ticket curse that owes gold)

* **Text:** "Choose 1 of 3 Rare cards. A Pawn Ticket (a curse) joins your deck."
* **Rules:** `Gain::CardChoice(Some(CardRarity::Rare))` and `Cost::Curse(CardId::PawnTicket)`
  (the curse cost the Seamstress draft also needs: one shared `Cost::Curse`).
* **Pawn Ticket (new curse card):** "Unplayable. If this is in your hand at the end of your
  turn, owe 6 gold." It is drawn like any card, goes to the discard, and is removable in a shop
  or by an unburden, like Gnaw. The Debt is `Effect::Owe(6)` on the end-of-turn trigger that
  Gnaw already uses for its HP loss (unchecked: the exact hook). Variant: "When you draw
  this, owe 6" if the engine has an on-draw trigger.
* **Why fun:** a Rare to build around, with a card in the deck that nags the purse, not the
  body. The curse is gentler than Gnaw (gold, no HP): this ancient's "debt, not blood".
* **Balance:** a 20-card deck draws the Ticket about once a fight: about 6 gold a fight, about
  60 an act, until it is removed (a shop removal costs 75 gold). A Rare is worth that. If it
  is too light, raise the Debt to 10.
* **Implementation:** `card/pawn_ticket.rs` (`CardKind::Curse`, unplayable, not Eternal), the
  `Effect::Owe` effect, `Cost::Curse`. Not offered in Quick Play (no gold: nothing would ever
  be owed).
* **Tests:** a Pawn Ticket in hand at end of turn adds Debt 6; in the draw pile it adds
  nothing; removing it from the deck stops the Debt.

### Considered, not in the pool

* **A collector-style relic** ("whenever you play a card that costs 3 or more, owe 5"). It
  works, but a penalty per play makes the Debt hard to read. Left out; Open Account is the
  relic with a Debt.
* **Debt on the enemy turn** (an enemy that applies Debt to you). No enemy does this today; the
  owner's rule is that Debt comes from the player's own picks.
* **Penny Stove uncapped** (5 gold a turn, no cap): rejected, see its balance note.

### Why these fit "more than gold for gold"

| Axis                  | Boons                                                 |
| --------------------- | ----------------------------------------------------- |
| gold into non-gold    | B1 relic, B2 max HP, B3 two removals                  |
| give away, get other  | B4 relic into relic, B5 card into card or relic       |
| gold spent in a fight | B6 Penny Stove (a real spend for Energy)              |
| combat Debt           | B7 relic (Debt each fight), B8 curse (owes), G4 cards |
| alms (free)           | G1 heals, G2 removal, G3 incense, G4 Borrow cards     |

Nothing here pays out gold: gold is only ever spent, or owed in a fight to be paid from that
fight's own reward first.

## Summary table

| id  | name                | tier    | gives                          | costs                |
| --- | ------------------- | ------- | ------------------------------ | -------------------- |
| G1  | Alms Bowl           | gift    | relic: heal 5 HP on Shop/Event | -------------------- |
| G2  | Unburdening         | gift    | remove 1 chosen card           | -------------------- |
| G3  | Offering Sticks     | gift    | up to 2 random incense         | -------------------- |
| G4  | Line of Credit      | gift    | pick 1 of 3 Borrow cards       | (Debt, when played)  |
| B1  | Bought Keepsake     | bargain | random relic                   | 140 gold             |
| B2  | Tithe of Marrow     | bargain | +12% max HP (and heal)         | 90 gold              |
| B3  | Quiet Penance       | bargain | remove 2 chosen cards          | 100 gold             |
| B4  | Ransom of Keepsakes | bargain | random relic, a rarity up      | give 1 relic         |
| B5  | Pawned Prize        | bargain | pick 1 of 3, a rarity up       | give 1 card          |
| B6  | Penny Stove         | bargain | relic: 5 gold = 1 Energy       | gold, max 15 a fight |
| B7  | Open Account        | bargain | relic: +1 card drawn each turn | Debt 10 every fight  |
| B8  | Pawned Hours        | bargain | pick 1 of 3 Rare cards         | curse: Pawn Ticket   |

(Old B6 Borrowed Light and old B7 Pawned Hours, with their run-long debts, are **rejected**.
The new B8 reuses the name Pawned Hours for the curse-card form.)

## Picks (cards or relics the player chooses)

G2, B3, B4 and B5 need the player to choose something from their deck or relics. The existing
`choose_boon_raw(index)` takes only the offer index. Proposal, to avoid a half-finished pending
state in the save:

* The screen collects the pick(s) *before* committing, and sends them with the choice:
  `choose_boon_with(index, picks: &[usize])` (`picks` are deck or relic indices). `choose_boon`
  stays for boons with no pick.
* Validation happens in the core: wrong count, a repeated index, an Eternal card, a Starter
  relic: `RunError::BadChoice` (or `RunError::Eternal`), and the offers stay.
* The decision log (`LogEntry::Boon(usize)` in `run/record.rs`) gains a new variant at the end,
  `LogEntry::BoonPicked { index: usize, picks: Vec<usize> }`, replayed by the same call.
  `run/log_codec.rs` must encode it; an older log never has it, so old logs still replay.
* Nothing is stored between the choice and the result, so a save never holds a half-done boon.

(The alternative is a `pending_pick` field like `innate_pending`. It adds a state that must
block `enter_node_raw` and `next_act_raw`, and is more code for the same result.)

## Borrow cards (colorless, useful but dangerous)

A Borrow card gives something now and puts gold into the combat-scoped Debt (see the next
section). Debt is paid when the fight is won, first from that fight's gold, then from the
purse, and the rest is forgiven; so a Borrow card is a loan against the *fight's own reward*,
and the danger is spending the reward you wanted for the shop.

### Where colorless cards live today (checked in the repo)

* `CardId::GRAY` (`card/mod.rs`, `GRAY: [CardId; 11]`) is the colorless list: `character()`
  is `None`, `is_gray()` is true, and they are **never in `CardId::REWARD_POOL`**, so a combat
  card reward cannot offer them. They are found in **shops** (`shop.rs`: `gray_choice` fills the
  gray slots, price one and a half times a normal card of that rarity, `gray_price`), in
  Ancient relics and in events. Examples: Blood Price, Temper, Borrowed Hand, Hired Knife,
  Stolen Hour (all `character() == None`).
* So **a colorless pool exists**. A new Borrow card is just another gray card: a file in
  `card/`, a `CardId` variant, `CardId::GRAY` (the array length grows by the new cards), and
  the `spec` match.
* One thing to avoid: adding to `GRAY` changes `gray_choice`'s shuffle, so the shop gray
  slots of every *existing seed* would roll differently. Gate it behind the new rules
  generation (V2, see [the biome doc][biomes]) or keep a separate `CardId::BORROW` list that
  the shops draw from only under V2.

### The six cards (all gray: `character() == None`)

Rarity: C common, U uncommon, R rare. "Owe N" is N gold of Debt.

| Card              | Rar | Cost | Kind           | Text                             | Upgrade    |
| ----------------- | --- | :--: | -------------- | -------------------------------- | ---------- |
| Credit Slip       | C   | 0    | Skill, Exhaust | Draw 3 cards. Owe 6.             | draw 4     |
| Pledged Shield    | C   | 1    | Skill          | Gain 14 Block. Owe 8.            | 18 Block   |
| Quick Loan        | U   | 0    | Skill, Exhaust | Borrow: gain 2 Energy, owe 12.   | owe 8      |
| Writ of Execution | U   | 2    | Attack         | Deal 26 damage. Owe 10.          | 34 damage  |
| Rented Might      | U   | 1    | Power          | Gain 2 Strength. Owe 14.         | 3 Strength |
| Revolving Credit  | R   | 1    | Power          | Each turn: gain 1 Energy, owe 3. | cost 0     |

Notes on the numbers: the rate is about **5 to 6 gold per Energy-equivalent** (Quick Loan 2
Energy for 12, Revolving Credit 1 Energy for 3 a turn, so about 4 turns is 12). A normal fight
pays 12-20 gold, so one Borrow card a fight is a 30% to 80% bite out of the reward. The Power
cards pay once (Rented Might) or every turn (Revolving Credit, the dangerous one: five turns is
15 gold, a whole normal fight's reward). Quick Loan and Credit Slip use `Effect::Borrow` and
`Effect::Owe`; the Revolving Credit needs a per-turn power status (a `Status` with a turn-start
trigger like Ritual's, unchecked) that applies a `Borrow { energy: 1, debt: 3 }` each turn.
Writ of Execution's 26 damage for 2 is above a normal 2-cost attack (unchecked: compare with the
characters' own attacks); lower it if playtests say so.

### How the player gets them

* **The Almoner's gift G4, Line of Credit** (see the Gifts): choose 1 of 3 random distinct
  Borrow cards, added to the deck.
* **Shops (proposal, v2):** the gray slots of a shop may roll a Borrow card (the shop's gray
  price: 1.5x the card's rarity price). Only after the generation gate above, so old seeds are
  safe.
* **Not in combat rewards** (gray cards are never in `REWARD_POOL`; changing that would put them
  in every character's reward rolls) and **not in Quick Play** (no gold, so the Debt would
  always be forgiven and the cards free).

## The Debt status (combat-scoped)

The owner **rejected run-long debts**: nothing here is owed between fights, and no debt is in
the save outside a relic, a card or a curse. The first draft's `Run.debts`, `DebtTerms`,
`Cost::Debt`, "due at the next shop or the boss", the max HP shortfall and the history kinds
are **deleted**. Debt is the combat status `Status::Debt`, which already has a file in the
working tree (`status/debt.rs`; the card effects `Effect::Borrow { energy, debt }` and
`Effect::Owe(n)` are in `effect.rs`, and the payment is in `Run::finish_combat`). The rules
below are the owner's; check the code before relying on a detail.

### The rules

* **`Status::Debt N`** is on the player and means "N gold owed". It stacks (Debt 8 and Debt 8
  is Debt 16). It lives only in the `Combat`, like every other status.
* **Sources:**
  * `Effect::Borrow { energy, debt }`: gain `energy` Energy now and owe `debt` gold (cards).
  * `Effect::Owe(n)`: owe `n` gold, with nothing in return (a curse, a relic, a card).
  * A relic applies it at combat start (`Trigger::CombatStart`, `apply_self`); a curse card
    adds it from its own text (Pawn Ticket).
* **Payment, when the fight is WON:** the Debt is paid **first from that fight's gold reward,
  then from the purse** (`Run.gold`), **never below 0**, and the **remainder is forgiven**.
  It is gold only: **never HP, never max HP, never a card**. It is **never carried** to the
  next fight: it ends with the combat.
* **Order of the win:** Penny Stove's spent gold comes out of the purse first, then the
  fight's reward is added, then the Debt is paid from the reward and the purse. Fare Jar
  reads its gold before the fight's own reward, so Debt does not change it.
* **When it is not paid:** if the fight is lost the run is over and nothing is collected.
* **No state in the run:** there is no `Run` field, no save-format change and no `SAVE_VERSION`
  bump. A save made mid-fight carries the Debt in the combat it already stores; a save between
  fights carries none. Old saves are unaffected. Replays need no log entry (it is derived
  from the fight).

### What the player sees

* **Offer screen** (`tui/src/view/ancient.rs`): Open Account says
  `Draw 1 extra card each turn. Owe 10 gold at the start of each combat.`; Pawned Hours says
  `A Pawn Ticket joins your deck (in hand at turn end: owe 6 gold).`; Penny Stove says
  `Spend 5 gold at turn start for 1 Energy, up to 3 times a fight.` Plain text, no interest or
  deadline.
* **In the fight:** the status row shows `Debt 10` with the coin mark (tone Gold), and the
  status text reads "You owe 10 gold. Winning this fight pays it from the fight's gold, then
  your purse; the rest is forgiven." Borrow and Owe card texts state their own numbers.
* **After a win** (reward screen, one line, once): `Debt paid: -10 gold (reward 14).`,
  `Debt paid: -14 gold (reward 9, purse 5).` or `Debt paid: -9 gold, 1 forgiven.` Nothing is
  shown at 0.
* **No map line and no banner later:** there is nothing between fights to remind the player
  of, by design.

### Edge cases

| case                            | rule                                                          |
| ------------------------------- | ------------------------------------------------------------- |
| Death in the fight              | Run ends; nothing is collected or deducted; no score effect.  |
| Won, reward 14, Debt 10         | 10 from the reward; the player keeps 4 of it and the purse.   |
| Won, reward 9, purse 5, Debt 15 | 9 from the reward, 5 from the purse, 1 forgiven.              |
| Won, purse 0, Debt 15           | The whole reward goes to the Debt; the rest is forgiven.      |
| Won, a fight with no gold       | Paid from the purse only; zero purse, all forgiven.           |
| A Borrow on the winning turn    | Still pays: it is in the fight.                               |
| Several sources                 | Add up (Open Account 10 + two Pawn Tickets 6 = 22).           |
| Debt higher than the purse      | The remainder is forgiven: a poor player owes less in effect. |
| Next fight                      | Starts at 0 plus what the relics apply; none is carried.      |
| Save and load                   | Not saved outside the combat; no run field exists.            |
| Giving away Open Account (B4)   | Allowed: the relic leaves and so does its Debt.               |
| Quick Play (no gold)            | Not offered: B6, B7, B8, G4.                                  |
| Boss and elite wins             | Same rule; their rewards are larger, so the reward pays more. |
| Pawn Ticket removed             | It stops adding Debt the next fight.                          |

### Tests to write

Won fight pays from the reward, then the purse; never below 0; the rest forgiven; Debt is not
carried to the next fight; no `Run` field changes and old saves load; a lost fight pays
nothing; `Effect::Borrow` gives the Energy and the Debt; Open Account's Debt is 10 at combat
start; Pawn Ticket adds 6 only if in hand at turn end; each Borrow card's numbers; Quick Play
does not offer B6, B7, B8 or G4; Penny Stove (see B6); the reward line text.

## Implementation map

| file                           | change                                                   |
| ------------------------------ | -------------------------------------------------------- |
| core/src/ancient/almoner.rs    | new: Almoner spec (name, lines, gifts, bargains)         |
| core/src/ancient/mod.rs        | Ancient::Almoner; new Gain: RemoveChosen, RandomIncense, |
|                                | RelicUpward, TradeUp, BorrowChoice; new Cost: GiveCard,  |
|                                | GiveRelic, Curse (shared with the Seamstress);           |
|                                | description(), available() arms; gold boons off in Quick |
| core/src/relic/alms_bowl.rs    | new relic AlmsBowl (RelicId, registry, room hook)        |
| core/src/relic/penny_stove.rs  | new relic PennyStove: 5 gold for 1 Energy, max 3 a fight |
| core/src/relic/open_account.rs | new relic OpenAccount: +1 draw, Debt 10 at combat start  |
| core/src/card/pawn_ticket.rs   | new curse: unplayable, owe 6 if in hand at turn end      |
| core/src/card/ (6 files)       | the Borrow cards; `GRAY` (or a V2 `BORROW` list)         |
| core/src/combat.rs             | `purse_at_start`, `gold_spent` for Penny Stove           |
| core/src/status/debt.rs        | Status::Debt, Effect::Borrow/Owe (already in the tree)   |
| core/src/run.rs                | apply_boon; choose_boon_with; lose_relic; finish_combat  |
|                                | deducts spent gold, then pays the Debt                   |
| core/src/run/record.rs         | LogEntry::BoonPicked (and log_codec.rs)                  |
| tui view/ancient.rs            | pick screens; offer text for B6, B7, B8 and G4           |
| tui art/ancients.rs            | name arm; art/data/ancients/almoner.toml                 |
| core/src/ancient/tests.rs      | the tests above                                          |

No change to `Run`, `HistoryKind` or `RunStats` for debts: there are none outside a fight.

## Open questions for the user

1. **Which act?** **Decided** (see [the biome doc][biomes]): act 3, in **The Ashfall**, with
   Ashweather, drawn by seed (no weights). His place is a burnt-out almshouse.
2. **Settle early?** **Superseded.** There is no run-long debt to settle; Debt is paid in the
   fight it is made in.
3. **A third debt kind?** **Superseded.** The combat-scoped `Status::Debt` and its sources
   (`Borrow`, `Owe`) are the one mechanic; a "fight modifier" kind is not needed.
4. **Do G2 and B3 count in `Run::removals`?** Draft says no (they are charity, not shop buys).
5. **GIFTS and BARGAINS** are global constants (1 and 2). Keep them, or make the Almoner offer
   2 gifts and 2 bargains because his pool is wider (4 gifts, 8 bargains)?
6. **Interest.** **Superseded.** Debt has no interest; the price is the fixed number (10 a
   fight for B7, 6 per Pawn Ticket turn for B8, 3 to 14 per Borrow card). Are those the right
   sizes against a fight's reward (12-20, elite 25-38)?
7. **Giving a relic with a pickup effect** (B4): leave the gain in place (draft), or forbid
   giving those relics?
8. **Name.** "Brother Hollow" and "The Almshouse": keep, or something less close to
   "hollow" ("The Hollow Orchard" now exists)?
9. **Can the player clear Debt in a fight** (a card or a relic that pays it early at a price)?
   This draft says no; Debt is only ever paid by winning.
10. **Quick Play:** leave B6, B7, B8 and G4 out (this draft), or offer them with the Debt
    forgiven?
11. **Penny Stove cap:** 5 gold per turn, at most 3 uses (15 gold) a fight is recommended.
    Prefer 2 uses (10 gold), or per-turn with no cap?
12. **Borrow cards in shops:** only from the Almoner (this draft's v1), or also in the gray
    shop slots under the V2 rules (needs the generation gate)?

## Draft portraits

Rough, for the artist. The real file would be `crates/art/data/ancients/almoner.toml` with an
`idle` frame (about 80 columns wide like the others) and a 10-column `emblem`. These are
smaller sketches in the same glyph vocabulary (blocks, shades, box drawing).

### Portrait A: the standing almoner (bowl held out)

```
                ▄▄▄▄▄▄▄▄▄▄▄▄
            ▄▄██▀▀▀▀▀▀▀▀▀▀▀▀██▄▄
         ▄▄██▀▀              ▀▀██▄▄
       ██▀    ╲─────    ─────╱    ▀██
       ██      ◉◉          ◉◉      ██
       ██                          ██
       ██           ╞══╡           ██
       ██▄                        ▄██
     ▀██▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄██▀
     █▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓█
    █▓▓▓▓▓▓▓▓▓▓▓▓╭────────╮▓▓▓▓▓▓▓▓▓▓▓█
    █▓▓▓▓▓▓▓▓▓▓▓▓│ ░░  ░░ │▓▓▓▓▓▓▓▓▓▓▓█
    █▓▓▓▓▓▓▓▓▓▓▓▓│ ══════ │▓▓▓▓▓▓▓▓▓▓▓█
    █▒▒▒▒▒▒▒▒▒▒▒▒│ ░ ◉◉ ░ │▒▒▒▒▒▒▒▒▒▒▒█
    █▒▒▒▒▒▒▒▒▒▒▒▒╰────────╯▒▒▒▒▒▒▒▒▒▒▒█
   ▐█▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓█▌
   ▐█▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒█▌
   ▐█▌▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▐█▌
  ╱██▒▒▒▒▒▒▒▒▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▒▒▒▒▒▒▒▒██╲
 ▐███▀▀▀▀▀▀▀▀▀▀█▀▀▀▀▀▀▀▀▀▀▀▀█▀▀▀▀▀▀▀▀▀▀███▌
              ·  ◉  ◉ ·  ◉  ·
             ▄▄▄██▄▄◉▄▄◉▄▄██▄▄▄
             ▀███▄▄▄▄▄▄▄▄▄▄███▀
    ▒▒│▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒▒│▒▒
   ░░│░░░░░│░░░░░░░░░░░░░░░░░░░░│░░░░░│░░
  ░░░│░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░│░░░
  · ░  ·  ░   ·  ░        ░  ·   ░  ·  ░ ·
```

Notes: the hollow chest (rows 10 to 14) is the character: ribs (`═`) and coins (`◉`) in a dark
cavity. The bowl and its coins sit at the bottom centre, held in two sleeves. Eyes closed
(the lid lines `╲───`) above two open eye glyphs would read as "tired"; one of the two is to
be chosen by the artist. Frame 2 (animation): one coin falls from the bowl into the chest.

### Portrait B: the poor-box face (bust, for the offer screen close-up)

```
           ▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄
        ▄▄██▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀██▄▄
      ▄██▀▀                      ▀▀██▄
     ██▀                            ▀██
    ██                                ██
    ██    ╲───────        ───────╱    ██
    ██     ◉◉                  ◉◉     ██
    ██                                ██
    ██                ◉               ██
    ██        ╭──────────────╮        ██
    ██        ╞══════════════╡        ██
    ██        ╰──────────────╯        ██
    ██▄                              ▄██
     ▀██▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄██▀
       ▀▀██▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄██▀▀
   ▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄
```

Notes: the mouth is a coin slot with one coin falling into it (animation: the coin drops and the
eyes close, as if swallowing a donation).

### Portrait C: the map emblem (10 columns wide, 5 rows)

```
 ▄▄████▄▄ 
▐▓◉▓▓▓▓◉▓▌
 ▀▓╞══╡▓▀ 
▄▄██████▄▄
 ·  ◉◉  · 
```

(Every row is padded to exactly 10 cells, as the emblem format requires.)

### Colour-role legend

The art format gives each ancient its own roles (see [the art doc][art]): `body`, `fold`, `glow`,
`eye`, and a role per object, with `_line` for its thin lines. Proposed:

| Role        | Used for                                             | Glyphs in the draft   |
| ----------- | ---------------------------------------------------- | --------------------- |
| `hood`      | the hood and shoulders (dark patched cloth)          | `▄ ▀ █` in rows 0-9   |
| `hood_line` | the hood's edge and eye lids                         | `╲ ╱ ─` near the eyes |
| `body`      | the face, hands, the bowl's sleeves                  | `▐ ▌` at the sleeves  |
| `eye`       | the eyes                                             | `◉◉` in the face      |
| `robe`      | the robe below the chest                             | `▓ ▒ ░`               |
| `robe_line` | the folds and the hem                                | `│` runs in the lower |
|             |                                                      | rows                  |
| `rib`       | the ribs and the chest frame (pale, bone-like)       | `╭ ╮ ╰ ╯ │ ═` chest   |
| `coin`      | coins in the bowl and chest (maps to `glow`, the one | `◉` outside the face  |
|             | bright accent)                                       |                       |
| `bowl`      | the alms bowl                                        | `▄▄▄██▄▄ ... ▀███▄▄`  |
| `slot`      | the coin-slot mouth                                  | `╞══╡` and `╭──╮`     |
| `mote`      | dust and ground specks                               | `·` and the last row  |

Emblem uses the capital roles (`F`, `B`, `G`, `M`): outline `F`, body `B`, coin `G`, specks `M`.

[biomes]: ../biomes.md
[beekeeper]: beekeeper.md
[mod]: ../../crates/core/src/ancient/mod.rs
[run]: ../../crates/core/src/run.rs
[shop]: ../../crates/core/src/shop.rs
[relic]: ../../crates/core/src/relic/mod.rs
[art]: ../art.md
