# Tamsin the Seamstress (design draft)

Status: draft for review. No code, no sprite files. Every code claim below was read in the repo
on this date; "unchecked" marks the few places I did not open.

## 1. Theme and voice

Tamsin keeps a shop where every garment is a deck. She mends, cuts, re-stitches, lets out and
takes in. Her fantasy is **reshaping what you already own**: where Orrin hands over light and
Sethe sells you death, Tamsin hands over *a better version of your own cards*.

Voice: brisk, dry, a little bossy, pins held in the mouth ("hold still"). She talks in cloth
words: seam, hem, selvage, bolt, scrap, basting, unpick. She is fond of her customers and
unsentimental about their cards. ASCII only in every line she speaks.

Place: not decided (see questions). Working name "The Hemline". Short name for labels: "Tamsin".
Full name: "Tamsin the Seamstress".

Rules she follows, so her offers stay generic:

* Every card she hands out comes from the *current character's* pool, through
  `CardId::reward_pool_for` / `CardId::of_rarity(rarity, character)` ([card/mod.rs][card-mod]),
  the same way the Mirror Pool event and card rewards already do. No Haunter, Keeper or Witch
  card is ever named in her pools.
* She never touches Eternal cards (`CardRef::removable()` is false for them).
* Curses and Status cards are fine to cut or unpick (the Mirror Pool test
  `curses_cannot_be_upgraded_but_can_be_transformed_away` already says curses may be
  transformed), but never to copy or merge.

## 2. Greeting and prompt (per character)

Tone matched to Orrin, Sethe and Ashweather: the greeting names the character's look, the prompt
says a gift is free and a bargain is not.

| Character | Greeting                                                                        |
| --------- | ------------------------------------------------------------------------------- |
| Haunter   | "Hold still, shade. You are coming apart at every seam, and I cannot pin mist." |
| Keeper    | "Lamp-bearer! Keep that flame off my cloth. Hold still, let me see your hem."   |
| Witch     | "That cap has lost its stitching and the cloak is held up by spite. Sit, dear." |

| Character | Prompt                                                                             |
| --------- | ---------------------------------------------------------------------------------- |
| Haunter   | "Pick one. A gift is a loose thread, yours to pull. A bargain is cut cloth, and I  |
|           | charge by the inch."                                                               |
| Keeper    | "Pick one, Keeper. A gift is a loose thread, free to pull. A bargain is cut cloth, |
|           | and cloth is paid for."                                                            |
| Witch     | "Pick one, Witch. A gift is a loose thread, free to pull. A bargain is cut cloth,  |
|           | and cloth is paid for."                                                            |

(In code these are one `&'static str` each, like [lamplighter.rs][lamplighter]. The wrapped rows
above are only for this document.)

## 3. What the code gives us today

Read from [`ancient/mod.rs`][ancient-mod], [`run.rs`][run], [`event_room/mod.rs`][event-mod],
[`rewards.rs`][rewards] and [`middle/src/session/pick.rs`][pick].

* A boon is `Boon { gain: Gain, cost: Option<Cost> }`. Tier is "has a cost" (or a relic with a
  drawback). Offers are 1 gift + 2 bargains drawn from the ancient's pools (`roll_offers`).
* `Gain` today: `Gold`, `MaxHpPercent`, `HealFull`, `GainCard`, `RemoveCards{card,count}` (a
  *named* card, not a chosen one), `CardChoice(Option<CardRarity>)`, `RandomRelic`, `Relic`.
* `Cost` today: `Gold`, `HpPercent`, `MaxHpPercent`. **There is no curse cost.** Curse cards
  that exist: Brand, Torpor, Gnaw, Haze, Ache, Doubt (`card/*.rs`, `CardKind::Curse`).
* `apply_boon` (run.rs, `fn apply_boon`) pays the cost and applies the gain **immediately**. It
  can open a *card reward* (`CardChoice` sets `self.rewards`), but it cannot ask "which card of
  your deck?".
* A pick-a-deck-card step **does exist**, but only elsewhere:
  * Events: `Gain::Pick(PickKind::{Upgrade, Remove, Transform})`, resolved by
    `resolve_event(index, pick)`; the UI is `Pick::Event(option)`.
  * Rest upgrade, shop removal, Quick Play offers: `Pick::RestUpgrade`, `Pick::ShopRemoval`,
    `Pick::QuickOffer`.
  * Heirloom Locket: the closest model for us. It sets `run.innate_pending += 1`; the session
    opens `Pick::Innate` by itself (session.rs, near `innate_pending > 0 && picking.is_none()`),
    the player cannot leave it (`BackFromPick` is refused), and `Run` refuses to move on
    (`RunError::InnatePending`, checked in four places in run.rs) until it is done.
* Today's transform (`PickKind::Transform`, event_room/mod.rs) = one random card from
  `reward_pool_for(character)` excluding the same id. No rarity floor, no choice, and the
  upgrade is lost. Tamsin's Re-Cut is different on purpose: the result **keeps** the upgrade
  (decided). The Mirror Pool event is not changed by this draft (question 6).
* `CardRef { id, upgraded, innate }` is plain data, so copying a card is `deck.push(card)`.
* The card reward screen (`Rewards.cards`, `push_card_choice`, `roll_cards_of`,
  `roll_cards_boosted`, `card_weight`) already shows N cards and takes one. Whether it can be
  skipped and whether N may be 2: unchecked, see section 7.

So the cheap design space is: new `Cost::Curse`, boons that need no pick, and boons that reuse
the Locket-style "pending pick" pattern. The expensive part is a *two-result* choice and a
*two-card* pick.

## 4. Gifts (free): three, clearly different

Each ancient shows 1 gift of its pool, so a run sees one of these three. They must stand alone.

### G1. Re-Cut (a better transform)

* Rules text: "Transform a card of your choice. Two new cards are cut for it (Uncommon or
  Rare, never the same card): choose one. It is upgraded if the old card was."
* Upgrade rule (**decided by the owner**): the transform result is upgraded **iff the source
  card was upgraded**. Both of the two offered cards are shown in that state (upgraded if the
  source was), so the player picks with the real text in front of them. The upgrade is
  carried by `CardRef.upgraded`; a card with no upgraded form cannot be upgraded, so it
  carries nothing (the result is simply not upgraded; an Uncommon or Rare of the character's
  pool always has an upgraded form today, unchecked).
* Cost: none. Power: strong (the headline gift).
* Roll: two distinct cards from `of_rarity(Uncommon | Rare, character)`, picked with the Elite
  weights in `card_weight` with Common removed (Uncommon 50 : Rare 10, so about 1 in 6 each is
  Rare). Seeded from `Stream::Events` like `Gain::CardChoice`.
* Why fun: it turns the worst card in the deck (a Strike, a curse) into a *decision*. Two
  results fix the main complaint about the Mirror Pool, which is a coin flip that can hand you
  a worse card.
* Balance: a starter card becoming a chosen Uncommon is better than a shop removal and about as
  good as an elite card reward. Keeping the upgrade only matters if the target was upgraded
  (an upgraded Strike becomes an upgraded Uncommon: a free upgrade on the new card). It is
  the owner's rule; if playtests say the result is too strong, the lever is to restrict the
  roll to Uncommon, not to drop the upgrade.
* Needs: new `Gain::Recut`, pick step with two-result screen. **Size: M-L** (foundation
  in section 6, plus the two-result screen).

### G2. Doubled Thread (copy a card)

* Rules text: "Choose a Common or Uncommon card in your deck. Add a copy of it to your deck
  (upgraded if it is)."
* Cost: none. Power: strong in the right deck, dull in the wrong one.
* Why fun: finds the deck's engine. Players already ask "can I have two of this"; here the
  answer is yes, but not for Rares (those are the bargain, B2).
* Balance: excluded rarities are Starter, Rare, Special, Status, Curse. Deck bloat is the
  built-in downside. Copy keeps `upgraded`; `innate` is not copied (the Locket's choice is
  per card).
* Needs: new `Gain::CopyCard { max_rarity }`. **Size: S on top of the foundation** (it is
  `deck.push(card)`).

### G3. Unpick (thin the deck)

* Rules text: "Choose 2 cards in your deck. Remove them."
* Cost: none. Power: modest, reliable.
* Why fun: the dull, safe option, and a pointed one: it is the only free way to shed two junk
  cards at once, and it is the natural pairing with the merge bargain below.
* Balance: shop removal is one card at a rising price, so this is about two shop visits. It is
  not offered if fewer than 2 removable cards exist. Adds 2 to `stats.pruned`.
* Needs: new `Gain::Unpick(u8)`, reuses the foundation with a count of 2. **Size: S on top
  of the foundation**; M if it is the first thing built (the foundation is the work).

Considered and left out of the gifts: "upgrade a card". It is already everywhere (rest,
Wick Shrine, Hungry Reeds, Mason's Chisel) and the feedback was explicit.

## 5. Bargains: six

Each ancient shows 2 of these.

### B1. Master Re-Cut (guaranteed rare transform)

* Rules text: "Transform a card of your choice. Three Rare cards are cut for it: choose one.
  It is upgraded if the old card was. Lose 25% of max HP as current HP."
* Cost: `Cost::HpPercent(25)`. Power: very strong.
* Why fun: a Strike becomes the card your build wanted. Pick-of-three Rares is what a boss
  reward gives; here you pay HP for it.
* Balance: HP comes back at rests, so this is a price you recover from; the card is permanent.
  With the keep-the-upgrade rule an upgraded source gives an upgraded Rare, so this is the
  strongest line in the pool. If too strong, make it Gold(150) or two results instead of three.
* Needs: `Gain::Recut` with a `Some(Rare)` setting. Same work as G1, nothing new.

### B2. Master's Copy (copy anything)

* Rules text: "Choose any card in your deck (Rares too). Add a copy of it to your deck. Lose 8%
  of your max HP."
* Cost: `Cost::MaxHpPercent(8)`. Power: very strong with a Rare engine card.
* Why fun: a permanent cost for a permanent second copy of your best card.
* Balance: `MIN_MAX_HP` floor (10) already guards the cost. Same exclusions as G2 except Rare is
  allowed.
* Needs: `Gain::CopyCard { max_rarity: None }`. Free once G2 exists.

### B3. The Join (merge two cards into a better one)

* Rules text: "Choose 2 cards of the same rarity (Starter counts as Common). Both are taken out
  of your deck. Two cards one rarity higher are cut: choose one. Lose 15% of your max HP."
* Ladder: Starter or Common -> Uncommon, Uncommon -> Rare. Rares cannot be merged.
* Cost: `Cost::HpPercent(15)`. Power: strong, and it shrinks the deck by one.
* Why fun: "Strike + Strike = an Uncommon" is a story. It rewards a deck-building plan.
* Balance: net deck size -1 and a rarity step up is a lot, which is why it costs HP. Offered
  only if two eligible cards of one rarity exist.
* Needs: a two-card pick and a rarity ladder helper. **Size: L** (the only bargain that needs a
  new screen state). Can be shipped last or cut.

### B4. Quick Mending (broad upgrade)

* Rules text: "Upgrade 4 random cards in your deck. Lose 60 gold."
* Cost: `Cost::Gold(60)`. Power: strong.
* Why fun: the one upgrade bargain. Four sewn cards at once, no screen.
* Balance: matches the Mason's Chisel style of upgrade; gold cost keeps HP out of it so the
  three kinds of price are spread across the pool.
* Needs: `Gain::UpgradeRandom(u8)` calling `Run::upgrade_random_cards(None, 4, None)` (exists,
  pub(crate)). **Size: S.** Gate `available()` on `run.has_upgradable_card()`, and on enough
  gold through `Cost::affordable`.

### B5. Hand-Me-Down (relic for a curse)

* Rules text: "Gain a random relic. Gain Gnaw (a curse) in your deck."
* Cost: new `Cost::Curse(CardId::Gnaw)`. Power: strong.
* Why fun: a relic on the cheap end of the board, paid for in a card slot. Introduces the
  curse cost the other ancients can use too.
* Balance: which curse (Gnaw, Haze, Brand, Torpor, Ache, Doubt) is a tuning choice; I have not
  read each curse's text. Pick the mildest for a random relic, the nastiest for B6. Curses can
  be removed later (shop, Unpick), so the price is real but not fatal.
* Needs: `Cost::Curse(CardId)`. **Size: S** (below).

### B6. Pattern Book (rare for a curse)

* Rules text: "Choose 1 of 3 Rare cards. Gain Doubt (a curse) in your deck."
* Cost: `Cost::Curse(CardId::Doubt)`. Power: strong.
* Why fun: the other curse deal; adds a rare instead of changing a card.
* Balance: it adds a card and a curse, so it grows the deck by two. It is weaker than B1 on
  purpose.
* Needs: `Gain::CardChoice(Some(CardRarity::Rare))` already exists (used in
  run/tests.rs) plus `Cost::Curse`. **Size: free after B5.**

Considered and left out:

* **Split a card in two.** Needs a rule for what the halves are; no "lesser card" data exists.
  I could not make one that was both fair and not a random roll. Revisit if a card ever gets a
  `split_into` hook.
* **Sew an upgrade from one card onto another.** `upgraded` is a bool, not a payload: there is
  nothing to move. Needs upgrade types first.
* **Pay a curse for HP back.** Duplicates Ashweather.

## 6. New code, by size

Everything below is *not written*; this is the plan that the table in section 8 totals up.

* **`Cost::Curse(CardId)`** (S): add to `Cost` in ancient/mod.rs (`amount` 0, `description`,
  `affordable` always true). The two matches that pay costs, `apply_boon` (run.rs) and
  `resolve_event` (event_room/mod.rs), must push the curse card; the compiler finds both.
* **`Gain::UpgradeRandom(u8)`** (S): `Gain`, `Boon::name`, `description`, `available`, and
  `apply_boon` calling `upgrade_random_cards`.
* **Pending boon pick, the foundation** (M): `Run.boon_pick: Option<BoonPick>` with
  `#[serde(default)]` like `innate`; blocks the same four spots as `innate_pending`; a new
  `RunError`; `Pick::Boon` in middle/session.rs, opened next to the Locket check; a
  `Command::Pick` branch in session/pick.rs; error text in middle/text.rs;
  `Run::choose_boon_pick` plus a recorded command in record.rs; the loop in replay_tests.rs.
* **`Gain::Unpick(u8)`** (S, on the foundation): remove the card, `stats.pruned += 1`.
* **`Gain::CopyCard { max_rarity }`** (S, on the foundation): filter by rarity, `deck.push`.
* **`Gain::Recut { rarity }`** (M-L): the foundation plus a result screen of 2 or 3 cards.
  Reuse `Rewards.cards` with a "must take one" flag, and remove the source card when the
  screen opens, so it cannot be skipped for a free removal. The screen remembers the source's
  `upgraded` flag and shows (and adds) every offered card with that flag set; test: an
  upgraded source gives upgraded results, a plain one plain results, and a curse source
  (never upgraded) gives plain ones.
* **`Gain::Merge`** (L): a two-card pick state, a rarity ladder helper, then a result screen
  as for Recut.
* **Wiring for every new `Gain`** (S): `Boon::name`, `description`, `available` in
  ancient/mod.rs; the preview in middle/entry.rs; the matches in library_screen.rs and
  play_text.rs (compile-driven); the TUI view; tests.
* **New ancient** (S): `ancient/seamstress.rs`, a variant in `Ancient`, `ALL`, `spec`,
  `short`, `place`. `ALL` has 3 entries and `for_act` indexes it by act (question 1).

`Boon::tier()` needs no change: it already treats any cost as a bargain.

Suggested build order, each step shippable on its own:

1. `Cost::Curse`, `UpgradeRandom`: gives B4, B5, B6 and a usable Tamsin with no new screen.
2. Pending boon pick + `Unpick` + `CopyCard`: gives G2, G3, B2.
3. `Recut` + result screen: gives G1, B1.
4. `Merge`: gives B3 (cut it if the screen cost is too high).

## 7. Open questions

1. **Where does she live?** **Decided** by [the biome doc][biomes]: act 2, in the Hollow
   Orchard with Marrow (the Beekeeper), drawn by seed from act 2's three Ancients (Sethe,
   Marrow, Tamsin). Her `place()` is the biome's name; "The Hemline" is the mill inside it.
2. **Can the card reward screen show 2 cards and refuse to skip?** I did not open the reward UI.
   If skipping is allowed, Re-Cut needs the "must take" flag in section 6; if the screen is
   hard-wired to 3, G1/B3 need a small change there.
3. **Should a transformed card keep its upgrade?** **Decided: yes.** The result is upgraded
   iff the source was (G1 and B1, both offered cards shown that way).
4. **Which curse for B5 and B6?** I named Gnaw and Doubt without reading their rules.
5. **Is a copy of an Innate-flagged card also Innate?** Default no.
6. **Should the old random transform (Mirror Pool) also be improved** to two results? Same
   code would serve, but it is an event and out of scope here.
7. **Does the GUI need the pick screens too?** (crates/gui was not touched or read.)

## 8. Summary

| Boon           | Tier    | Gain                        | Cost         | Power       | Size   |
| -------------- | ------- | --------------------------- | ------------ | ----------- | ------ |
| Re-Cut         | Gift    | Transform (keeps upgrade)   | none         | strong      | M-L    |
| Doubled Thread | Gift    | Copy a Common or Uncommon   | none         | strong      | S (+F) |
| Unpick         | Gift    | Remove 2 chosen cards       | none         | modest      | S (+F) |
| Master Re-Cut  | Bargain | Transform (keeps upgrade)   | 25% HP       | very strong | M-L    |
| Master's Copy  | Bargain | Copy any card               | 8% max HP    | very strong | S (+F) |
| The Join       | Bargain | Merge two cards one tier up | 15% HP       | strong      | L      |
| Quick Mending  | Bargain | Upgrade 4 random cards      | 60 gold      | strong      | S      |
| Hand-Me-Down   | Bargain | A random relic              | curse: Gnaw  | strong      | S      |
| Pattern Book   | Bargain | Choose 1 of 3 Rare cards    | curse: Doubt | strong      | S      |

`(+F)` = small once the pending boon pick foundation (M) exists. Costs cover HP, max HP, gold
and the new curse cost, so every kind of price appears.

## 9. Art (rough drafts, nothing final)

Size reference: the other ancients' `idle` is about 26 rows by 100 columns
([ashweather.toml][ash-art]) with a 5 row by 10 column `emblem` (every emblem row exactly 10
cells wide). These drafts are smaller (about 20 rows by 60 columns) so they can be judged at a
glance; the final would be scaled up. Glyph vocabulary is the same: box drawing, half and full
blocks, shades. Spectacle lenses and button eyes use the same `◉` the others use for eyes.

Colour roles (palette names in the existing style):

| Role        | Used for                                        |
| ----------- | ----------------------------------------------- |
| `hood`      | the hood / hair mass (dark cloth)               |
| `hood_line` | the lens frames and face outline                |
| `eye`       | the eyes behind the lenses, button eyes         |
| `shawl`     | the patchwork shawl base                        |
| `patch`     | the mismatched squares (`▒ ░ ▓`), a second tone |
| `thread`    | the dashed thread `╌`, the stitches `╪`         |
| `iron`      | needle, shears, pins                            |
| `cushion`   | the pin cushion and spool                       |
| `glow`      | a lit lens, a spark off the needle              |
| `mote`      | loose lint, floating pins, thread ends          |

### A. The Fitting (front, my pick for `idle`)

Tamsin faces us, pins in her mouth, shears raised, a spool hanging at her side.

```
                           ▄▄▄▄▄▄▄▄▄▄▄▄▄▄
                       ▄▄██▀▀▀▀▀▀▀▀▀▀▀▀▀▀██▄▄
                      ▄██▀▀ ╭────╮    ╭────╮ ▀▀██▄
                      ██▀   │ ◉◉ │════│ ◉◉ │   ▀██
                      ██    ╰────╯    ╰────╯    ██
                      ▀█▄       ╶╪╪╪╪╴         ▄█▀      ╲     ╱
                       ▀██▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄██▀        ╲   ╱
                    ▄▄▄▄▄██████████████████████▄▄▄▄▄      ╲ ╱
                 ▄▄██▀▒▒░░▓▓▒▒░░▓▓▒▒░░▓▓▒▒░░▓▓▒▒▀██▄▄     ╳
               ▄██▀▒▒░░▓▓▓▒▒▒░░▓▓▓▒▒▒░░▓▓▓▒▒▒░░▓▓▒▒▀██▄   ╱ ╲
     ╭─────╮  ██▒▒░░▓▓▓▒▒▒░░░▓▓▓▒▒▒░░░▓▓▓▒▒▒░░░▓▓▓▒▒▒██  ○   ○
     ╞═════╡  █░░▒▒▓▓▓░░▒▒▒▓▓▓░░▒▒▒▓▓▓░░▒▒▒▓▓▓░░▒▒▒▓▓█  ▐█▌ ▐█▌
     │▒▒▒▒▒│  █▒▒░░▓▓▒▒▒░░╌╌╌╌╌╌╌╌╌╌╌╌╌╌░░▓▓▒▒▒░░▓▓▒█  ▐█▌▄█▌
     ╞═════╡  █▓▓▒▒░░▓▓▓▒▒╌╪╌╪╌╪╌╪╌╪╌╪╌╪▒▒░░▓▓▓▒▒░░▓█   ▀▀▀
     ╰──┬──╯  █░░▓▓▒▒░░▓▓▓▒▒▒░░▓▓▓▒▒▒░░▓▓▓▒▒▒░░▓▓▒▒░█
        ╎      █▒▒░░▓▓▒▒░░▓▓▒▒░░▓▓▒▒░░▓▓▒▒░░▓▓▒▒░░▓█
        ╎      ██▒░░▓▓▒▒░░▓▓▒▒░░▓▓▒▒░░▓▓▒▒░░▓▓▒▒░░██
        ╰╌╌╌╌╌╌╌╌╌╯    ▀██▒▒░░▓▓▒▒░░▓▓▒▒░░▓▓▒▒██▀
  ·  ╿  ·       ╿     ·    ▀▀██████████████████▀▀   ·    ╿
```

Colours: row 0 to 6 `hood` with `hood_line` on the lens boxes, `eye` on `◉`, `thread` on
`╪`; rows 7 to 17 `shawl` with `patch` on every `▒ ░ ▓` band; `thread` on the `╌` and `╪`
run across the front; shears and pins `iron`; the spool `cushion` with the `┬ ╎ ╰╌╌` thread
`thread`; `·` and `╿` `mote`.

### B. The Needle (side-on, working)

She is bent over her work, a huge needle drawing thread through a card that is half stitched.

```
                  ▄▄▄▄▄▄▄▄▄
              ▄▄██▀▀▀▀▀▀▀▀██▄▄
            ▄██▀▀  ╭───╮     ▀██▄
           ██▀     │◉◉◉│        ▀██▄
           ██      ╰───╯ ═╪╪╪═   ▀██▄
           ▀█▄                    ▀██
            ▀██▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄██▀       ╭────────────╮
         ▄▄███▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀██▄       │ ▒▒▒▒▒▒▒▒▒▒ │
       ▄██▀▒▒░░▓▓▒▒░░▓▓▒▒░░▓▓▒▒░░▓▓▒▒▀██▄     │ ▒▒▒▒▒▒▒▒▒▒ │
      ██▒▒░░▓▓▓▒▒▒░░▓▓▓▒▒▒░░▓▓▓▒▒▒░░▓▓▒▒██  ╱ │ ▒▒▒╎      │
     ██░░▒▒▓▓▓░░▒▒▒▓▓▓░░▒▒▒▓▓▓░░▒▒▒▓▓▓░░▒█▀╱╌╌╪╌╌╪╌╌╪      │
     █▒▒░░▓▓▒▒▒░░▓▓▒▒▒░░▓▓▒▒▒░░▓▓▒▒▒░░▓▓▒▒██╱   │ ▒▒▒╎      │
     █▓▓▒▒░░▓▓▓▒▒░░▓▓▓▒▒░░▓▓▓▒▒░░▓▓▓▒▒░░▓▓█▀    │ ▒▒▒╎ ▒▒▒▒ │
     ██░░▓▓▒▒░░▓▓▒▒░░▓▓▒▒░░▓▓▒▒░░▓▓▒▒░░▓▓▒█     ╰────────────╯
      ██▒░░▓▓▒▒░░▓▓▒▒░░▓▓▒▒░░▓▓▒▒░░▓▓▒▒░██          ╌╌╌╌╮
       ▀██▒▒░░▓▓▒▒░░▓▓▒▒░░▓▓▒▒░░▓▓▒▒░░██▀               ╰╌╌╌╌ ·
         ▀▀████████████████████████▀▀                        ·
```

Colours: as A; the card (`╭╮╰╯` box) is `hood_line`, its stitched half `thread` along the `╎`,
its unstitched half `patch`; the needle `iron` with a `glow` spark at the eye.

### C. The Many Hands (spooky variant)

A patchwork figure with button eyes and four arms, each holding a tool of the trade. Leans
toward the Barrow's spookiness; probably too dark for a friendly mender, kept as an option.

```
                      ▄▄▄▄▄▄▄▄▄▄
                   ▄▄██▀▀▀▀▀▀▀▀██▄▄
                  ▄██▀ ◉   ╱╲   ◉ ▀██▄
                  ██▀   ╲╱ ╲╱ ╲╱   ▀██
                  ██   ╪╪╪╪╪╪╪╪╪   ██
                  ▀█▄     ╌╌╌╌      ▄█▀
                   ▀██▄▄▄▄▄▄▄▄▄▄▄▄██▀
         ╲  ╱        ▄██▀▀▒░▓▒░▀▀██▄        ╲  ╱
          ╲╱      ╱▒▒██▒░▓▓▒░▓▒░▒██▒▒╲      ╲╱
          ╱╲   ╱▒▒░░██▓▒░▒▓▒░▓▒▒▓██░░▒▒╲    ╱╲
         ○  ○ ╱▒░▓▒░▒█▒░▓▒▒░▒▓▒░▒▒█▒░▓▒░╲  ○  ○
         ▐█▌ ▐█▌░▒▓▒░▓▒░▒▓▒░▓▒░▓▒░▒▓▒░▓▒▐█▌ ▐█▌
          ▀▀  ▀▀ █░▓▒▒░▓▒░▒▓▒▒░▓▒░▒▓▒▒░█  ▀▀  ▀▀
                  █▒░▓▒░▒▓▒░▒▓▒░▒▓▒░▒▓▒█
                  ██▒░▓▒░▒▓▒░▒▓▒░▒▓▒░▒██
                   ▀██▒░▓▒░▒▓▒░▒▓▒░▒██▀
                     ▀▀████████████▀▀
```

Colours: as A; the four shears are `iron`, `eye` on the two `◉` button eyes.

### D. Emblem (the map row, 5 rows by 10 cells)

```
   ╲  ╱   
  ▄▄██▄▄  
 ▐█◉╪╪◉█▌ 
  ▀▓▒▒▓▀  
 · ╌╌╯╰╌╌ 
```

Colours: `iron` on the shears, `hood` on the head block, `eye` on `◉`, `thread` on `╪ ╌ ╯ ╰`,
`patch` on `▓ ▒`, `mote` on `·`. Every row is padded to 10 cells.

[biomes]: ../biomes.md
[ancient-mod]: ../../crates/core/src/ancient/mod.rs
[lamplighter]: ../../crates/core/src/ancient/lamplighter.rs
[run]: ../../crates/core/src/run.rs
[event-mod]: ../../crates/core/src/event_room/mod.rs
[rewards]: ../../crates/core/src/rewards.rs
[card-mod]: ../../crates/core/src/card/mod.rs
[pick]: ../../crates/middle/src/session/pick.rs
[ash-art]: ../../crates/art/data/ancients/ashweather.toml
