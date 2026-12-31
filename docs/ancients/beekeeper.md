# The Beekeeper, "Marrow-Marrow" (design draft)

Status: draft only. No Rust, no TOML sprites. Everything here is a proposal for the user to cut,
rename or rebalance. Counter display is specified in agent 17's `docs/relic-counters.md` once it
exists; this doc only marks which relics **need a counter**.

## 1. How Ancients work today (what this draft must fit)

* An Ancient is a unit struct implementing [`AncientSpec`][ancient-mod] (`name`, `greeting(who)`,
  `prompt(who)`, `gifts()`, `bargains()`). Each act offers `GIFTS = 1` gift and `BARGAINS = 2`
  bargains, drawn at random from the pools.
* A [`Boon`][ancient-mod] is a `Gain` (`Gold`, `MaxHpPercent`, `HealFull`, `GainCard`,
  `RemoveCards`, `CardChoice`, `RandomRelic`, `Relic`) plus an optional `Cost` (`Gold`,
  `HpPercent`, `MaxHpPercent`). A relic with a `Drawback` is a bargain by itself
  (`Boon::intrinsic`), like Overfull Satchel.
* Ancient relics have `Rarity::Ancient`, `character() == None`, and implement hooks from the
  [`Relic`][relic-mod] trait: `on_combat_won`, `on_elite_won`, `on_rest`, `on_turn_start`,
  `bonus_draw`, `energy_bonus`, `extra_card_reward_every`, `gold_for_skipped_card_reward`,
  `script(Trigger, Script)`.
* **There is no per-relic state.** `Run` has only `fights` (fights *started*) and `stats`.
  `Relic` hooks take `&self` on unit structs. Every relic with growth below therefore needs one
  shared piece of new plumbing (section 6).
* Combat hooks get a `Combat`, not a `Run`. A relic that scales with fights won in a fight
  needs a snapshot of its counter copied into `Combat` at the start (section 6).

Rules checked and what they allow:

| Idea                              | Supported today?                               |
| :-------------------------------- | :--------------------------------------------- |
| Every N fights won, gain max HP   | Yes, via `on_combat_won` plus a counter        |
| Rest-site healing bonus           | Needs a `rest_heal_bonus` hook (`rest_heal_raw`) |
| Flat Block at turn start          | Yes (`on_turn_start`), needs counter in Combat |
| Interest on gold                  | Yes, `on_combat_won` (reads `run.gold`)        |
| Banking skipped card rewards      | Needs a hook in `skip_cards_raw`, bigger offer |
| Carrying unspent Energy           | **No.** Energy is reset each turn: new rule    |
| Banking overflow Block            | **No.** New rule; left out of this draft       |
| Delayed relic that hatches        | Yes, `on_combat_won` plus `gain_relic`         |

## 2. Theme and voice

Marrow-Marrow keeps hives in a drowned orchard where nothing is ever picked early. They are slow,
soft-spoken and old, wear a veiled hat and a coat the colour of old wax, and speak with the bees
more than with the guest. They **say things twice** ("Slow, slow." "Sweet, sweet."): the
double-name is the habit, and every line below uses it at most once or twice so it stays a
flavour and not a tic. The bees answer by humming and settling on whoever has been honest.

The theme in one line: *what you leave alone grows.* Gifts are comb already capped; bargains are
cells you must wait on, or pay into today for a return later. Nothing here is built on one
character's mechanic: every effect is max HP, cards, Block, gold, rest, Energy or draw.

Voice rules: no exclamation marks, no hurry, gentle, a little sly about prices. ASCII only
(use `--` not an em dash, plain quotes).

## 3. Greeting and prompt, per character

Matches the style of the other three: a greeting of one or two short sentences that addresses the
character as who they are, and a prompt that says a gift is free and a bargain is not.

| Who     | Greeting                                                                       |
| :------ | :----------------------------------------------------------------------------- |
| Haunter | "A cold one, drifting in. Hush, hush. The bees do not mind a shade; stay."     |
| Keeper  | "Mind the flame, little keeper. Smoke is kind to bees, but a spark is not."    |
| Witch   | "A cap full of spores, and no hurry in you. Good. Sit, sit. Mind the combs."   |

Prompts (all say a gift is capped comb and free, a bargain an open cell you pay into now):

* Haunter: "Take one, friend. A gift is capped comb, free.
  A bargain is an open cell: you pay now, it fills later."
* Keeper: "Choose, lamp-minder. A gift is capped comb, free.
  A bargain is an open cell: you pay now, it fills later."
* Witch: "Pick what you will tend. A gift is capped comb, free.
  A bargain is an open cell: you pay now, it fills later."

Candidate `short()`: "Marrow". Candidate `place()`: "The Hollow Apiary"; the biome doc's
name for the place is **The Hollow Orchard** (see open questions). Marrow's act follows
[the biome doc][biomes]: act 2, in the Hollow Orchard.
Full name for `name()`: "Marrow-Marrow the Beekeeper".

## 4. Gifts (3, offer 1)

All three are `Rarity::Ancient`, `character() == None`, free.

### 4.1 Honey Crock

* **Tier / cost:** Gift, free
* **Rarity:** Ancient
* **Rules text:** "Every 4th combat you win, gain 2 max HP and heal 2 HP."
* **Counter:** **Needs counter** (`0/4`, wins since the last honey)
* **Haunter:** More max HP is more room to spend HP on its HP-costing cards.
* **Keeper:** A longer buffer before a bad run of hits; slow, safe growth.
* **Witch:** Mush and spores need turns to pay off; extra HP buys those turns.
* **Balance:** ~10 fights an act (assumption): about +5 max HP per act. Weaker than
  Heartwood-sized flat boosts, strong over three acts. Raise to 3 if too slow.
* **Implementation:** New relic `honey_crock.rs`; `on_combat_won` bumps the counter in `Run`, and
  at 4 does `max_hp += 2; hp += 2`. Pool: `gifts()`.

### 4.2 Smoker's Bellows

* **Tier / cost:** Gift, free
* **Rarity:** Ancient
* **Rules text:** "Resting heals 3 more HP than your last rest did (first rest: 3 more), up to 12
  more."
* **Counter:** **Needs counter** (shows the next bonus, `+3`, `+6`, `+9`, `+12`)
* **Haunter:** Gets back the HP its own cards spend, with interest.
* **Keeper:** Rests become a real reason to route to a fire.
* **Witch:** Safer to run the deck greedy for a few fights, then rest.
* **Balance:** Rest heals 30% by default (`REST_HEAL_PERCENT`); at ~80 max HP the fourth rest
  heals 24 + 12 = 36. A route that skips rests gets nothing, so it is patience, not free power.
* **Implementation:** New relic `smokers_bellows.rs`; new hook `fn rest_heal_bonus(&self, run:
  &Run) -> i32` called in [`Run::rest_heal_raw`][run-rs]; counter bumped in `on_rest`.

### 4.3 Drone's Hum

* **Tier / cost:** Gift, free
* **Rarity:** Ancient
* **Rules text:** "At the start of each turn, gain Block equal to 1 plus 1 for every 4 combats you
  have won (up to 4)."
* **Counter:** **Needs counter** (shows the current Block, `1` to `4`)
* **Haunter:** Small steady Block lets a glass-cannon turn go a little further.
* **Keeper:** Pairs with any Block plan without relying on one card.
* **Witch:** Covers the early turns while spores and Mush are still growing.
* **Balance:** Block resets before `TurnStart`, so the Block is real. 4 Block a turn is ~ a free
  Defend by the end; the cap keeps it from overtaking real Block cards.
* **Implementation:** New relic `drones_hum.rs`; override `on_turn_start(&self, c: &mut Combat)`
  (a `script` cannot read a value), reading the won-fights snapshot in `Combat`; call
  `c.relic_triggered`.

## 5. Bargains (6, offer 2)

### 5.1 Patient Skep (reward interest)

* **Tier / cost:** Bargain, `Cost::MaxHpPercent(6)`
* **Rarity:** Ancient
* **Rules text:** "Each time you skip a card reward, store 1 Nectar (up to 3). Your next card
  reward shows 1 more card per Nectar, then the Nectar is spent. Lose 6% max HP."
* **Counter:** **Needs counter** (Nectar, `0/3`)
* **Haunter:** A bigger pick for its few key cards; skipping weak rewards keeps the deck lean.
* **Keeper:** Same: thin deck, then a fat choice when it matters.
* **Witch:** Finds the exact spore or Mush piece without bloating the deck.
* **Balance:** Turns a free decision (skip) into a real trade. 5 cards is not 5x as good as 3; the
  cost is small but permanent. Never worse than a normal reward.
* **Implementation:** New relic `patient_skep.rs`; `skip_cards_raw` calls a new
  `on_cards_skipped(&self, run)` hook; [`Rewards::roll`][run-rs] / `roll_cards_boosted` take a
  card-count bonus from relics (today `CARD_CHOICES` is a constant). **UI check:** does the reward
  screen fit 4 to 6 cards (`crates/tui`)?

### 5.2 Drone's Dividend (gold interest)

* **Tier / cost:** Bargain, `Cost::HpPercent(15)`
* **Rarity:** Ancient
* **Rules text:** "After each combat you win, gain gold equal to 10% of the gold you hold (at
  least 3, at most 15). Lose 15% HP."
* **Counter:** No counter (optional: show the next payout)
* **Haunter:** Rewards holding gold for a shop with the right remove or card.
* **Keeper:** Same; makes the shop a long-term plan.
* **Witch:** Same.
* **Balance:** At 150 gold the payout is 15, almost twice Oil Purse's 8; at 30 gold it is the 3
  minimum, so it only beats Oil Purse if you hoard. HP cost is one-off and heals back at rests.
  **Dead in Quick Play (no gold):** exclude via `offered_in_quick_play`.
* **Implementation:** New relic `drones_dividend.rs`; `on_combat_won(&self, run)` does `run.gold
  += (run.gold / 10).clamp(3, 15)`.

### 5.3 Brood Cell (delayed relic)

* **Tier / cost:** Bargain, `Cost::HpPercent(20)`
* **Rarity:** Ancient
* **Rules text:** "After 5 combats you win, this hatches into a random relic. Lose 20% HP."
* **Counter:** **Needs counter** (`0/5`)
* **Haunter:** A relic that is never about the wrong character: rolled with
  `roll_elite_relic(run.character, ..)`.
* **Keeper:** Same.
* **Witch:** Same.
* **Balance:** A random elite relic late is weaker than one now, so the delay is the price, plus
  20% HP. 5 fights is about half an act. If it feels too good, raise to 6 or cost to
  `MaxHpPercent(6)`.
* **Implementation:** New relic `brood_cell.rs`; `on_combat_won` bumps the counter; at 5 it
  removes itself from `run.relics`, picks a relic with `roll_elite_relic` on a dedicated RNG
  stream (`Stream::Rewards` with a new offset, as Wide Loom does with `40_000 + fight`) and calls
  `run.gain_relic`. A history entry should say what hatched.

### 5.4 Drowsy Hive (a second-turn surge)

* **Tier / cost:** Bargain, `Cost::MaxHpPercent(4)`
* **Rarity:** Ancient
* **Rules text:** "On the first turn of each combat, gain 2 Energized: you have 2 more Energy on
  turn 2. Lose 4% max HP."
* **Counter:** No counter (the Energized status already shows on the player)
* **Haunter:** Turn 1 sets up, turn 2 spends: a Power on turn 1, then the big hand.
* **Keeper:** Same; a cheap opening turn pays for an expensive second one.
* **Witch:** Same; ramp decks plant on turn 1 and cash in on turn 2.
* **Balance:** Two extra Energy once a fight, on a turn you can see coming, is a delayed
  Lantern, not a carry rule. The cost is lower than the old version (4%, not 8%) because the
  effect is smaller and fixed: it is never more than 2 Energy a fight. It uses the existing
  Energized status, so there is no new combat rule.
* **Implementation:** New relic `drowsy_hive.rs`. In `Relic::on_turn_start`, when
  `c.turn == 1`, `c.apply_status(Combatant::Player, Status::Energized, 2)`. This runs after
  the turn-1 Energized charge is spent (`start_player_turn`, `combat.rs`), so the status waits
  for turn 2. (A `Trigger::CombatStart` script would be spent on turn 1 instead: wrong.) One
  combat test: turn 1 Energy is normal, turn 2 Energy is base + 2.

### 5.5 Growing Colony (starts weak, grows)

* **Tier / cost:** Bargain, intrinsic (`Drawback::Ongoing`)
* **Rarity:** Ancient
* **Rules text:** "Draw 1 fewer card each turn. After every 4 combats you win, draw 1 more, up to
  2 more than normal."
* **Counter:** **Needs counter** (shows the current draw change: `-1`, `0`, `+1`, `+2`)
* **Haunter:** Early rough, late strong: more cards means more of its tricks.
* **Keeper:** Same; becomes a draw engine without new cards.
* **Witch:** Same.
* **Balance:** -1 for 4 fights, 0 for 4, +1 for 4, then +2 forever (about the same as Overfull
  Satchel's +2 without the 3 HP per fight, but only after ~12 fights). The `drawback_text` is
  "Draw 1 fewer card each turn."
* **Implementation:** New relic `growing_colony.rs`; `bonus_draw(&self, c)` reads the won-fights
  snapshot (`-1 + wins / 4`, capped at 2). `drawback()` returns `Some(Drawback::Ongoing)`; list
  with `Boon::intrinsic`.

### 5.6 Waxen Comb (a card is sealed in wax, then mended)

* **Tier / cost:** Bargain, `Cost::MaxHpPercent(10)`
* **Rarity:** Ancient
* **Rules text:** "After every 3 combats you win, upgrade a random card in your deck that can
  be upgraded. Lose 10% max HP."
* **Counter:** **Needs counter** (`0/3`)
* **Haunter:** A deck that improves by itself; patience pays in card quality.
* **Keeper:** Same.
* **Witch:** Same.
* **Balance:** About 3 upgrades an act (about 10 fights), randomly chosen, so weaker than
  picking at a rest site. The 10% max HP is permanent. It replaces the plain Honey Flask
  (gold for max HP), which was too simple.
* **Implementation:** New relic `waxen_comb.rs`; `on_combat_won` bumps its counter, and at 3
  picks a random upgradable card with a dedicated RNG stream (as Brood Cell does) and calls the
  run's upgrade function. A history line says which card was mended. If no card can be
  upgraded, the counter holds at 3.

## 6. Shared new plumbing

* **A counter store.** `Run` gets `#[serde(default)] pub relic_counters: BTreeMap<RelicId, u32>`
  (or a small struct), plus a `Run::wins` count (fights *won*, not started: `fights` counts
  every fight begun). Honey Crock, Smoker's Bellows, Drone's Hum, Brood Cell, Growing Colony and
  Patient Skep all read it. Old saves default to empty.
* **A `counter` hook on `Relic`.** `fn counter(&self, run: &Run) -> Option<Counter>` (shown under
  the relic; matches agent 17's design when it lands). Marked **needs counter** above.
* **Won-fights in `Combat`.** A copy of the counters is taken when a fight starts so
  `on_turn_start` and `bonus_draw` can read it without a `Run`.
* **New hooks:** `rest_heal_bonus`, `on_cards_skipped`, plus a card-count bonus in reward
  rolls. Drowsy Hive needs none: it uses `on_turn_start` and the existing Energized status.
* **Registration.** Add `Ancient::Beekeeper` to the enum and `Ancient::ALL`, a `beekeeper.rs`
  with `Beekeeper`, nine `RelicId` variants (in `RelicId`, `ALL` and `def()`), art sprites
  `crates/art/data/ancients/beekeeper.toml` and the TUI's `ancient_look`.

## 7. Summary

| Boon             | Tier    | Cost             | Counter  | New rule / hook                |
| :--------------- | :------ | :--------------- | :------- | :----------------------------- |
| Honey Crock      | Gift    | free             | yes 0/4  | counter store                  |
| Smoker's Bellows | Gift    | free             | yes +N   | `rest_heal_bonus`              |
| Drone's Hum      | Gift    | free             | yes      | counter in `Combat`            |
| Patient Skep     | Bargain | 6% max HP        | yes      | `on_cards_skipped`, card bonus |
| Drone's Dividend | Bargain | 15% HP           | optional | none                           |
| Brood Cell       | Bargain | 20% HP           | yes 0/5  | self-removal, relic roll       |
| Drowsy Hive      | Bargain | 4% max HP        | no       | Energized 2 on turn 1          |
| Growing Colony   | Bargain | -1 draw, ongoing | yes      | counter in `Combat`            |
| Waxen Comb       | Bargain | 10% max HP       | yes 0/3  | random upgrade, RNG stream     |

## 8. Open questions

1. **Which act?** **Decided** ([the biome doc][biomes]): act 2, in **The Hollow Orchard** with
   Tamsin (the Seamstress), drawn by seed from act 2's three Ancients (Sethe, Marrow, Tamsin;
   no weights). The Beekeeper stays in the Orchard: hives and blossom have no home in ash,
   so the Almoner (not Marrow) moved to the Ashfall to even out act 3.
2. **Counter storage:** is a `BTreeMap<RelicId, u32>` on `Run` what agent 17's doc proposes? One
   shared design is better than six private fields.
3. **Quick Play:** it has no gold. Should Drone's Dividend be excluded, or changed to a
   non-gold reward there?
4. **Drowsy Hive:** is 2 Energy on turn 2 (once a fight, for 4% max HP) the right size, or
   should it be 3 for 6%? (Answered: no Energy carry rule; it uses Energized.)
5. **Card reward width:** can the reward screen show more than 3 cards (Patient Skep)?
6. **Rarity ceiling:** are Honey Crock (+2 max HP per 4 wins) and Brood Cell too strong next to
   Lamplighter's Oil Purse? Fights per act is only an assumption (10) in the balance notes.
7. **Voice:** is the "say it twice" habit welcome, or too cute for every greeting and prompt?

## 9. Draft portraits

Rough drafts, same glyph vocabulary as the other Ancients (blocks, shades, box drawing). They
are not final art: sizes are smaller than `lamplighter.toml`'s 90+ columns and meant to be
scaled up. Colour roles refer to `ancient_look` and `docs/art.md`.

Colour-role legend (letters are what a `[palette]` would use):

| Letter | Role         | Used for                                       |
| :----- | :----------- | :--------------------------------------------- |
| `a`    | `hat`        | wide-brimmed hat                               |
| `b`    | `veil`       | veil mesh                                      |
| `c`    | `eye`        | eyes seen through the veil                     |
| `d`    | `coat`       | coat and body (wax-coloured)                   |
| `e`    | `coat_line`  | thin lines on the coat                         |
| `f`    | `hive`       | skep and comb                                  |
| `g`    | `hive_line`  | rows of straw coil                             |
| `h`    | `smoker`     | the smoker can                                 |
| `i`    | `glow`       | doorway and ember glow                         |
| `B`    | `body`       | emblem body                                    |
| `F`    | `fold`       | emblem cloth                                   |
| `G`    | `glow`       | emblem glow                                    |
| `M`    | `mote`       | bees and motes                                 |

### 9.1 Portrait A: the veil (close bust, like Lamplighter's hood)

```
                         ·              ˚
                  ▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄
             ▄▄▄██▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀██▄▄▄
        ▄▄▄██▀▀▀                            ▀▀▀██▄▄▄
     ▄██▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀██▄
     ▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀
              ▐▒╲╱╲╱╲╱╲╱╲╱╲╱╲╱╲╱╲╱╲╱▒▌
              ▐▒╱╲╱╲╱╲╱╲╱╲╱╲╱╲╱╲╱╲╱╲▒▌      ‹◉›
              ▐▒╲╱ ▄▄▄▄▄   ▄▄▄▄▄ ╱╲╱▒▌
       ‹◉›    ▐▒╱╲ ▐─◉◉─▌   ▐─◉◉─▌ ╲╱╲▒▌
              ▐▒╲╱ ▐◉◉◉▌    ▐◉◉◉▌ ╱╲╱▒▌          ‹◉›
              ▐▒╱╲╱ ▀▀▀▀▀    ▀▀▀▀▀ ╲╱╲▒▌
              ▐▒╲╱╲╱╲╱╲╱╲╱╲╱╲╱╲╱╲╱╲╱▒▌
               ▀▒╱╲╱╲╱╲╱╲╱╲╱╲╱╲╱╲╱╲▒▀
           ▄▄▄▄▄▄▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▄▄▄▄▄▄
        ▄██▀▀▀▓▓▓│▓▓▓▓▓▓▓│▓▓▓▓▓▓▓│▓▓▓▓▓▓▀▀▀██▄
      ▄██▓▓▓▓│▓▓▓▓▓│▓▓▓▓▓▓▓│▓▓▓▓▓▓▓│▓▓▓▓▓│▓▓▓▓██▄
     ██▓▓▓▓│▓▓▓▓▓│▓▓▓▓▓▓▓│▓▓▓▓▓▓▓│▓▓▓▓▓│▓▓▓▓▓▓▓▓██
    ██▒▒▒│▒▒▒▒▒│▒▒▒▒▒▒▒▒▒│▒▒▒▒▒▒▒▒│▒▒▒▒▒│▒▒▒▒▒▒▒▒▒▒██
    █▒▒▒│▒▒▒▒▒│▒▒▒▒▒▒▒▒▒▒│▒▒▒▒▒▒▒▒▒│▒▒▒▒▒│▒▒▒▒▒▒▒▒▒▒▒█
    █░░░│░░░░░│░░░░░░░░░░│░░░░░░░░░░│░░░░░│░░░░░░░░░░░█
```

Roles: hat rows `a`; veil mesh `╲╱` and `▒` `b`; the eyes `◉` `c`; coat `▓▒░` `d` with `│` `e`;
bees `‹◉›` `M`.

### 9.2 Portrait B: the skep (the hive is the face)

A straw skep with a lit doorway, one pair of eyes in the dark, and Marrow standing beside it.

```
                       ·                          ˚
                        ▄▄▄▄▄▄
                    ▄▄▄██▀▀▀▀██▄▄▄
                 ▄▄██▀▀▒▒▒▒▒▒▒▒▀▀██▄▄
              ▄▄██▀▀╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌▀▀██▄▄
            ▄██▀▀════════════════════════▀▀██▄
          ▄██▀╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌▀██▄
        ▄██▀════════╭──────────╮═══════════════▀██▄
       ██▀╌╌╌╌╌╌╌╌╌╌│ ░░░░░░░░ │╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌▀██
      ██▀═══════════│░░◉░░░◉░░░│═════════════════▀██
     ██▀╌╌╌╌╌╌╌╌╌╌╌╌│░░▒▒▒▒▒▒░░│╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌▀██
    ██▀═════════════╰───▒▒▒▒───╯═══════════════════▀██
    █▀╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌▀█
    ▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀
       ▐█▌     ‹◉›                           ‹◉›      ▐█▌
       ▐█▌                  ‹◉›                       ▐█▌
       ▐█▌  ‹◉›                       ‹◉›             ▐█▌
     ▄▄███▄▄                                        ▄▄███▄▄
```

Roles: skep coil `═` `g` and `╌` rows `f`; doorway frame `╭─╮` `i`/`g`, doorway shade `░▒`
as `glow`, eyes `◉` `c`; posts `▐█▌` `d`; bees `‹◉›` `M`.

### 9.3 Portrait C: the keeper with her smoker (full figure, small)

```
                 ▄▄▄▄▄▄▄▄▄
            ▄▄▄▄██▀▀▀▀▀▀▀██▄▄▄▄
        ▄▄██▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀██▄▄
        ▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀
            ▐▒╲╱╲╱╲╱╲╱╲╱╲╱▒▌
            ▐▒╱ ◉◉ ╲╱ ◉◉ ╲▒▌          ‹◉›
            ▐▒╲╱╲╱╲╱╲╱╲╱╲╱▒▌   ‹◉›
             ▀▀▀▒▒▒▒▒▒▒▀▀▀
          ▄▄██▀▀▓▓▓▓▓▓▓▓▀▀██▄▄                 ╭──╮
       ▄██▀▓▓▓▓│▓▓▓▓▓▓▓│▓▓▓▓▀██▄           ˚    │░░│
      ██▓▓▓▓▓▓▓│▓▓▓▓▓▓▓│▓▓▓▓▓▓▓██     ˚        ╭╯░░╰╮
     ██▓▓▓▓▓▓▓▓│▓▓▓▓▓▓▓│▓▓▓▓▓▓▓▓██  ˚          │ ▓▓ │═══╗
     █▒▒▒▒▒▒▒▒▒│▒▒▒▒▒▒▒│▒▒▒▒▒▒▒▒▒█▬▬▬▬▬▬▬▬▬▬▬▬│ ▓▓ │   ◉
     █▒▒▒▒▒▒▒▒▒│▒▒▒▒▒▒▒│▒▒▒▒▒▒▒▒▒█            ╰────╯
      █░░░░░░░░│░░░░░░░│░░░░░░░░█
       █░░░░░░░│░░░░░░░│░░░░░░░█
        ▀▀▀██▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀██▀▀▀
```

Roles: hat `a`; veil `b`; eyes `c`; coat `▓▒░` `d`, folds `│` `e`; smoker can `▓` and
`░` `h`; the smoke `˚` and bees `M`; the ember `◉` `i`.

### 9.4 Emblem draft (the five map rows, 10 columns wide)

```
 ▗████▖ ‹◉›
 ▐╲╱╲╱▌
 ▐▒◉◉▒▌  ˚
  ▀███▀▀
  ▟████▙
```

Roles: hat and body `B`, veil `F`, eyes `G`, bee and smoke `M`.

[biomes]:      ../biomes.md
[ancient-mod]: ../../crates/core/src/ancient/mod.rs
[relic-mod]:   ../../crates/core/src/relic/mod.rs
[run-rs]:      ../../crates/core/src/run.rs
