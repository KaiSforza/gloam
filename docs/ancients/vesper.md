# Vesper, the Last Watch (design draft)

Status: **draft, nothing is built.** No Rust, no sprite file. This is a proposal for an extra
[ancient][ancients] (act 3, the Tidewrack): the theme and voice, every boon with exact numbers,
what code would change, questions for the owner, and rough ASCII portraits.

Vesper is generic: all three characters (Haunter, Keeper, Witch) can take every boon. Nothing
here names a character's card or relic.

## Theme and voice

Vesper keeps the last watch of the night: the hour after the lamps go out and before anything
wakes. They are tired, kind and a little dry. They do not fight. They stand at a gate, count
the hours and make sure nobody walks into the dark blind.

Their style is **early defence and useful foresight**: Block as a fight opens, the first blow
turned aside, the draw pile a little less of a secret, one mistake taken back. It is the
opposite of the Lamplighter's greed and the Gravewarden's blood: Vesper sells *not getting
hurt* and *not being surprised*.

Voice: short, quiet sentences, doors and lamps and hours. Gifts are "a lamp left on";
bargains are "a bolted door": the lock costs something. ASCII only.

### Greetings and prompts

| Who     | Greeting                                                                      |
| ------- | ----------------------------------------------------------------------------- |
| Haunter | "A shade abroad at lamp-out. Come in, ghost. I keep watch for those who can't |
|         | sleep. Neither can you."                                                      |
| Keeper  | "A lamp-bearer, at the hour of candles. Sit, Keeper. I have kept this watch   |
|         | since the last wick went out."                                                |
| Witch   | "Witch. The mushrooms are closing for the night, and so should you. Sit. I    |
|         | will keep the watch."                                                         |

| Who     | Prompt                                                                       |
| ------- | ---------------------------------------------------------------------------- |
| Haunter | "Choose, shade. A gift is a lamp left on, and costs nothing. A bargain is a  |
|         | bolted door, and the lock costs."                                            |
| Keeper  | "Choose, Keeper. A gift is a lamp left on, and costs nothing. A bargain is a |
|         | bolted door, and the lock costs."                                            |
| Witch   | "Choose, Witch. A gift is a lamp left on, and costs nothing. A bargain is a  |
|         | bolted door, and the lock costs."                                            |

(The prompt must make clear that a gift is free and a bargain is not; it does.)

## What the engine already shows

Checked before choosing the boons.

* **Intents are already visible** for the coming enemy turn, and `Combat::enemy_turn_preview`
  already forecasts the real damage after your Block. Nothing about the *current* turn is
  hidden, so an "alarm that reveals hidden effects" has nothing to reveal. Not used.
* The **next-next** enemy move could be peeked (clone `rng_ai`, call `next_move`), but it
  is rarely worth a relic slot: it only changes a decision when you can pre-pay for a
  turn-after-next. Rejected as a standalone boon; see [rejected ideas](#rejected-ideas).
* The **draw pile is a `Vec`**, top at the end, shuffled with `rng_shuffle` only when it runs
  out. Reading the top cards uses no RNG, so showing them is free and safe.
* **Retaining** exists (`CardDef::retain`; Still Water keeps the whole hand at a cost of
  drawing fewer).
* **Last Stand** exists as a status: an enemy hit that would kill you leaves you at 1 HP, once.
* **`Combat` is `Clone`** and a fight is deterministic from its RNG state, so a snapshot undo
  would be feasible; it was dropped as too strong (see [rejected ideas](#rejected-ideas)).
* Block gained before turn 1 is kept (`start_player_turn`: "there is no old Block to lose yet").

## Gifts

Free. One of these three is offered. All have the rarity **Ancient** (only Vesper offers them).

### Evening Star

* **Rules text:** "The top 2 cards of your draw pile are shown to you."
* **Cost:** none. **Tier:** gift.
* **Why it is fun:** a free, always-on piece of knowledge. You plan the turn around what is
  coming: hold the Block card because the attack is next, or play the big card now.
* **Balance:** information only; strongest for decks with draw and scry-like effects, weak
  for simple decks. Showing 2 (not 3) leaves the next turn partly open. If it is too
  weak, 3 is the first dial.
* **Implementation:**
  * `Relic::foresight(&self) -> usize` (default 0) in `crates/core/src/relic/mod.rs`.
  * `Combat::draw_top(n) -> Vec<Card>` in `crates/core/src/combat.rs` (the last `n` of `draw`,
    top first; fewer if the pile is short, never touches the discard pile).
  * New file `crates/core/src/relic/evening_star.rs`; `RelicId::EveningStar`.
  * Draw a two-card strip near the draw pile in `crates/tui/src/view/combat.rs`.
  * A shuffle changes what is on top: the strip updates after `Event::Shuffled`.

### Dusk Mantle

* **Rules text:** "At the start of each combat, gain 6 Block."
* **Cost:** none. **Tier:** gift.
* **Why it is fun:** the opening turn is where a deck is most exposed; this lets you set up a
  Power or draw first. It is the "starting-fight Block" the owner liked, as a plain gift.
* **Balance:** 6 is under half of Grave Wax's 14 (a 15% HP bargain), so the bargain still
  beats it. The Block is kept through turn 1 because it is gained before it.
* **Implementation:** `Relic::script` on `Trigger::CombatStart` with `s.block(6)` (see
  `crates/core/src/relic/grave_wax.rs` for the shape; that one uses `Status::Bracing`, this
  one is plain Block). New file `dusk_mantle.rs`.

### Watchman's Shroud

* **Rules text:** "The first hit each combat that gets past your Block deals 6 less."
* **Cost:** none. **Tier:** gift.
* **Why it is fun:** a built-in safety at the worst moment, and it rewards leaving a small
  gap on purpose when the first hit is a big one.
* **Balance:** saves up to 6 HP a fight (about 70 HP over an act). That is a lot for a gift,
  so it is deliberately small and once; 4 is the fallback. It stacks with Pewter Rod (which
  is per hit); fine.
* **Implementation:** `Relic::first_hit_reduction(&self) -> i32` (default 0) and a
  `first_hit_spent: bool` on `Combat` (like `ember_spent`), consumed in
  `Combat::shave_hit` (`crates/core/src/combat/relic_fx.rs`) after the per-hit reductions.
  Only hits that reach HP count (the `reducible` flag in `player_hp_loss`). New file
  `watchmans_shroud.rs`.

## Bargains

Each has a price. Six are proposed; two are offered per visit.
Percentages are of max HP (70 at the start): 10% is 7 HP.

### Banked Vigil

* **Rules text:** "At the end of your turn, gain 2 Block for each card still in your hand
  (up to 10)."
* **Cost:** 10% max HP (7 at start), permanently. **Tier:** bargain.
* **Why it is fun:** a card you could not or would not play still does something. It rewards
  holding back, and it is the natural partner of Pinned Ribbon and Sleepless Hook, which keep
  cards in hand on purpose.
* **Balance:** it counts the hand *before* it is discarded. A normal turn ends with 0 to 2
  cards in hand, so it is 0 to 4 Block: a small bonus. The cap and the cost keep the
  keep-your-hand combinations from becoming a wall: with the Hook, 5 cards is 10 Block a turn,
  at the price of the Hook's draw penalty.
* **Implementation:** `Relic::on_turn_end` override: read `c.hand.len()` (before the discard),
  call `Combat::gain_block(Combatant::Player, (2 * hand).min(10))`, then `relic_triggered`.
  Same slot as Mourning Veil. New file `banked_vigil.rs`.

### Sleepless Hook (a risk relic)

* **Rules text:** "Gain 1 Energy at the start of each turn. At the end of your turn, keep your
  whole hand. Draw 2 fewer cards each turn (at least 1)."
* **Cost:** none up front: the risk is the relic. **Tier:** bargain, marked as a risk.
* **Why it is fun:** an engine for planning decks: you build a hand over several turns and spend
  it in one big turn, with the extra Energy to pay for it. It can win a fight on turn 4 or lose
  it by turn 3.
* **Balance:** the danger is real, so the upside is too. A kept hand also keeps every Curse and
  Burn, and the hand limit is 10, so a bad deck clogs and then discards good cards when it
  overflows. Ethereal cards still go. Strong with Powers and expensive cards, bad with Curses
  and with decks that need many cheap plays a turn. If it plays too well, drop the Energy
  first; if it is a trap, make it draw 1 fewer.
* **Implementation:** `Trigger::CombatStart` script `s.apply_self(Status::StillWater, 1)` keeps
  the hand and draws one fewer (`end_turn` and `start_player_turn`). The second fewer card and
  the Energy need a new status or relic hooks: add `Relic::draw_penalty(&self) -> i32` and an
  `on_turn_start` energy gain. New file `sleepless_hook.rs`. A test that it does not stack
  oddly with Stillwater Pearl, and one for the hand limit.

### Pinned Ribbon

* **Rules text:** "At the start of each combat, gain Pin 1. (Pin N: at the end of your turn,
  you choose up to N cards in your hand to keep. They stay in your hand. You may choose
  none.)" The player **chooses** the card to keep, every turn; nothing is picked for them.
* **Cost:** 6% max HP (4 at start), permanently. **Tier:** bargain.
* **Why it is fun:** every turn ends with one decision that carries forward: the card you
  could not afford this turn, the Block you want next turn, the setup card you are saving.
  It is asked every turn, so it is a habit, not a one-off trick.
* **Balance:** one card is mild; the low price reflects that. Compare Sleepless Hook (all
  cards, -2 draw, +1 Energy). The prompt is skipped when the hand is empty.
* **Implementation (updated):** Pin is implemented as a status, **`Status::Pin N`** (choose up
  to N cards to keep at turn end), which agent 19 is building (the files are `status/pin.rs`
  and the icon `status_pin.toml` in the working tree; check the code for the phase and
  action names before relying on them). The relic no longer needs its own phase or actions:
  * `pinned_ribbon.rs`: a `Trigger::CombatStart` script `s.apply_self(Status::Pin, 1)`, like
    Grave Wax's script. So the Ribbon applies **Pin 1 at combat start**; a card or another
    relic that adds Pin N makes it keep more.
  * The end-of-turn choice, the kept cards (the retain mechanism) and the pin mark in the hand
    belong to the Pin status. The prompt is skipped when the hand is empty.
  * The tui reuses the card-choice overlay the status already opens.

### Alarm Bell

* **Rules text:** "The first time each combat an enemy hit takes your HP, gain 8 Block."
* **Cost:** 8% max HP (6 at start), permanently. **Tier:** bargain.
* **Why it is fun:** the first scare buys the rest of the fight breathing room, and it makes a
  small deliberate gap in your Block cheap. It pairs with Watchman's Shroud (the same hit is
  made smaller first).
* **Balance:** 8 Block lands after the damage, so it protects the second hit onward, not the
  first. It is not insurance against a big opening hit (that is the Shroud's job).
* **Implementation:** a `Trigger::PlayerHpLost` style hook (check the relic triggers in
  `crates/core/src/relic/mod.rs` for the nearest one) with a `bell_spent: bool` on `Combat`
  (like `ember_spent`). New file `alarm_bell.rs`.

### Watchman's Cloak

* **Rules text:** "For each card you keep in your hand at the end of your turn, gain 2 Block at
  the start of your next turn."
* **Cost:** 8% max HP (6 at start), permanently. **Tier:** bargain.
* **Why it is fun:** keeping cards (Ribbon, Hook, a retain card) becomes protection as well as
  planning, so the pieces of Vesper's lane work together. Alone it rewards retain cards.
* **Balance:** small on its own (few decks keep cards); strong only in combination, which is
  the point. Compare Banked Vigil, which pays at the end of this turn for every card left.
* **Implementation:** at turn end, count `retained` cards and store `cloak_block: i32` on
  `Combat`; `start_player_turn` grants it after Block would have been cleared. New file
  `watchmans_cloak.rs`.

### Moved out: Scry as a card mechanic (decided)

**Decided by the owner: Scry is a card keyword for all three characters** (Haunter, Keeper,
Witch). Watchfire Glass (look at the top 3 each turn, discard 1) is no longer a relic. The
owner would rather have **Scry** as a keyword on cards: "Scry 2" on a card means look at the
top 2 cards of the draw pile and discard any of them. It would be the thing a Vesper-style
deck is built from, not a free relic on top of every deck.

* **Shape:** `Effect::Scry(n)`. Shows up to `n` cards (fewer if the pile is short; no shuffle
  is forced). The player chooses which to discard, zero to all.
* **Engine:** the phase and actions this draft proposed for the Glass are reused:
  `Phase::Scrying { cards }`, `Action::ScryDiscard { index }`, `Action::ScrySkip`, and the
  card-choice overlay in the tui. The relic form is dropped; the card form is a new keyword.
* **Interactions to check:** a discarded card goes to the discard pile (not exhaust), so
  "discard" synergies trigger; Evening Star shows the same top cards, so a scry after it is
  informed; an empty draw pile with a non-empty discard is not shuffled by the scry.
* **Cards:** a few Common and Uncommon cards per character, left to a card design pass; this
  document does not design them. Vesper's gifts (Evening Star) are the knowledge relic that
  makes them better.

## Summary

All are relics of the rarity **Ancient**.

| Boon              | Tier    | Effect                                     | Cost       |
| ----------------- | ------- | ------------------------------------------ | ---------- |
| Evening Star      | Gift    | See the top 2 draw cards                   | free       |
| Dusk Mantle       | Gift    | Combat start: 6 Block                      | free       |
| Watchman's Shroud | Gift    | First hit through Block: -6                | free       |
| Banked Vigil      | Bargain | Turn end: 2 Block per card in hand         | 10% max HP |
| Sleepless Hook    | Bargain | Risk: +1 Energy, keep hand, draw 2 fewer   | the risk   |
| Pinned Ribbon     | Bargain | Pin 1: you choose a card to keep each turn | 6% max HP  |
| Alarm Bell        | Bargain | First HP loss each combat: 8 Block         | 8% max HP  |
| Watchman's Cloak  | Bargain | Kept cards: 2 Block each next turn         | 8% max HP  |

Removed after review: Second Thoughts (undo) and Lastlight Candle (survive at 1 HP), both too
strong; Watchfire Glass became the Scry card mechanic (see above).

Build order by cost: Dusk Mantle is a script that exists; Evening Star, Watchman's Shroud,
Banked Vigil, Alarm Bell and Watchman's Cloak need one small hook each; Sleepless Hook needs a
status or hooks; Pinned Ribbon is one `CombatStart` script once `Status::Pin` lands (the Pin
status carries the phase and actions); Scry on cards needs the phase, the actions and card
design.

Numbers are unchanged by the owner's review: Evening Star shows 2 cards, Sleepless Hook is
+1 Energy and draw 2 fewer, Pinned Ribbon costs 6% max HP.

## Rejected ideas

* **See the boss's moves:** useless, dropped (owner feedback).
* **Second Thoughts (undo the last card):** too strong, and the largest change (new action,
  run log, every front end). Dropped.
* **Lastlight Candle (survive a lethal hit at 1 HP):** too strong. Dropped.
* **Intents one turn further ahead:** feasible, small value; folded into nothing.
* **Alarm that reveals hidden effects:** there are none; intents are fully visible.
* **A flat "first turn 14 Block":** already Grave Wax.
* **Start-of-fight Strength or Dexterity:** the Lamplighter's and Ashweather's lane.

## Open questions

1. **Where does Vesper go?** **Decided** ([the biome doc][biomes]): act 3, in the Tidewrack
   with the Ferryman, drawn by seed from act 3's four Ancients (no weights). Its enemies are in
   the biome doc, not in this draft (see [enemies][enemies]).
2. **Scry cards:** should Scry be a general keyword for all three characters? **Decided:
   yes**, for all three characters. Which rarities is left to the card design pass (a few
   Common and Uncommon cards each).
3. **Sleepless Hook:** +1 Energy and draw 2 fewer: is that the right risk, or should it also
   cost HP? Should the hand limit discard the oldest or a chosen card?
4. **Pinned Ribbon:** the player chooses the card to keep (Pin 1). Should the choice be skipped
   automatically when only one card is left?
5. **Evening Star: 2 or 3 cards?** And should the strip also show the next shuffle's size?
6. **Should Watchman's Shroud count Burn and Thorns hits?** The draft says only hits that reach
   HP through `player_hp_loss(.., reducible)`.
7. **Quick Play:** should any of these be left out of the pool (as Pedlar's Coin is)?

## Portraits (rough drafts)

The real files are `crates/art/data/ancients/vesper.toml` (`idle`, about 130 x 30, and the
`emblem`, 5 rows of exactly 10 cells). These are smaller sketches to agree the look first.
The look: a tall hooded figure, face a dark opening with two small lit eyes, a lantern on a
pole in one hand with a bell below it, a crescent moon behind. Cool blue-grey, one warm light.

### A. The watch at the gate (idle)

```
   ✦             ·                          ·               ✦
                          ▄▄▄▄▄▄▄                       ▄▄██▄▄
        ╷               ▄██▀▀▀▀▀▀▀██▄                 ▄██▀▀  ▀▀
       ╭┴╮            ▄██▀╲───────╱▀██▄              ██▀
       │▒│            ██▌   ◉     ◉   ▐██            ▐█▌
       ╰┬╯            ██▌  ╲───────╱  ▐██            ▐█▌
        │              ▀██▄  ╞═╪╪═╡  ▄██▀             ▝██▄    ▄▄
        │            ▄▄▄▄████▄▄▄▄▄▄████▄▄▄▄             ▀▀████▀▀
        │          ▄██▀▀▀▀▀▀▀██████▀▀▀▀▀▀▀██▄
        │         ██▀  ▄▄▄▄▄  ██████  ▄▄▄▄▄  ▀██
       ╭┤╮        ▀██▄▄▀▀▀▀▀▄▄██████▄▄▀▀▀▀▀▄▄██▀
       ╰╯│           ▒▒│▒▒▒▒█▓▓▓▓║▓▓▓▓█▒▒▒│▒▒
        ╭┴╮         ▒▒│▒▒▒▒│█▓▓▓▓║▓▓▓▓█│▒▒▒▒│▒▒
        │▒│        ▒▒│▒▒▒▒│▒█▓▓▓▓║▓▓▓▓█▒│▒▒▒▒│▒▒
        ╰─╯        ▒│░░░░│░░█▓▓▓▓║▓▓▓▓█░░│░░░░│▒
                  ▒░│░░░░│░░░█▓▓▓▓║▓▓▓▓█░░░│░░░░▒
   ▲ ▲ ▲ ▲       ▒░│░░░░│░░░░█══════║══════█░░░│░░░▒        ▲ ▲ ▲ ▲
   │ │ │ │      ▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄▄      │ │ │ │
   ╞═╪═╪═╡      ▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀▀      ╞═╪═╪═╡
```

| Glyphs            | Role                  | Notes                                             |
| ----------------- | --------------------- | ------------------------------------------------- |
| `▄ ▀ █ ▌ ▐` hood  | `hood`                | cool slate; shaded darker lower down              |
| `╲ ╱ ─` face rim  | `hood_line`           | the opening; near black                           |
| `◉`               | `eye`                 | bold, pale gold                                   |
| `╞═╪╪═╡`          | `fold`                | scarf at the throat                               |
| `▒ ░ │ ▓ ║ █ ═`   | `cloak`, `cloak_line` | body of the cloak; `║` the seam is `fold`         |
| `╭┴╮ │▒│ ╰┬╯ ╷`   | `lantern`, `pole`     | lantern is `glow`, warm amber; the pole is `pole` |
| `╭┤╮ ╰╯│ ╭┴╮ ...` | `bell`                | dull brass                                        |
| `▄██▄` right      | `moon`                | pale; dimmer tint at the edge                     |
| `✦ ·`             | `mote`                | stars; drift and twinkle in the idle loop         |
| `▲ │ ╞═╪╡`        | `fence`               | the gate rails left and right                     |
| bottom `▄▀`       | `stone`               | the threshold                                     |

### B. The lit window (talking / greeting frame)

```
    ✦        ·                ✦            ·
 ·                 ▄▄▄▄▄▄▄▄▄▄▄▄                  ✦
                ▄▄██▀▀▀▀▀▀▀▀▀▀██▄▄
    ▄▄▄  ▄▄▄▄██▀  ▄▄▄▄▄▄▄▄▄▄▄▄  ▀██▄▄▄▄  ▄▄▄
    █▀█▀▀█▀▀█▌   ▐█▓▓▓▓▓▓▓▓▓▓▓▓█▌   ▐█▀▀█▀▀█▀█
    █ █  █  █▌   ▐█▓▓▒▒▒▒▒▒▒▒▓▓█▌   ▐█  █  █ █
    █ █  █  █▌   ▐█▓▒▒░░◉░░◉░▒▒▓█▌   ▐█  █  █ █
    █▄█▄▄█▄▄█▌   ▐█▓▒░░╲────╱░░▒▓█▌   ▐█▄▄█▄▄█▄█
     ██████▌     ▐█▓▒░░░▐▌▌▌░░░▒▓█▌     ▐██████
     ██████▌     ▐█▓▒▒░░▐▌▌▌░░▒▒▓█▌     ▐██████
     ██████▌     ▐█▓▓▒▒▒▐▌▌▌▒▒▒▓▓█▌     ▐██████
     ██████▌     ▐█▓▓▓▓▓▓▓▓▓▓▓▓▓▓█▌     ▐██████
     ██████▌     ▐████▀▀▀▀▀▀▀▀████▌     ▐██████
    ▄██████▙▄▄▄▄▄██▀            ▀██▄▄▄▄▄▟██████▄
```

The watchtower with one window lit. Vesper is the silhouette in it, a lantern held up to the
glass. Two ▐▌▌▌ rows are the lantern's frame.

| Glyphs      | Role            | Notes                                           |
| ----------- | --------------- | ----------------------------------------------- |
| `█ ▌ ▐ ▄ ▀` | `stone`         | towers; colder at the top                       |
| `▓ ▒ ░`     | `glow` (fading) | the lit window, warm; `░` the edge of the light |
| `◉`         | `eye`           | as in A                                         |
| `╲────╱`    | `hood_line`     | the figure's hood edge                          |
| `▐▌▌▌`      | `lantern`       | brightest in the picture                        |
| `✦ ·`       | `mote`          | stars                                           |

### C. The emblem (map, 5 rows of exactly 10 cells)

```
  ▄████▄  
 ▐█◉██◉█▌ 
 ▐█▀╲╱▀█▌ 
  ▀█▓▓█▀  
   ▐╞╡▌   
```

| Glyphs    | Role (capitals, as the other emblems) | Notes                     |
| --------- | ------------------------------------- | ------------------------- |
| `▄ █ ▀`   | `B` body                              | the hood                  |
| `◉`       | `G` glow                              | the two lit eyes          |
| `╲ ╱ ╞ ╡` | `F` fold                              | the opening and the scarf |
| `▓`       | `M` mote                              | the shadowed chest        |

Colour roles for the full sprite (`ancient_look` in the tui would map them): `hood`,
`hood_line`, `body` (the cloak), `fold`, `glow` (lantern, window), `eye`, `pole`, `bell`,
`moon`, `mote`, `fence`, `stone`. All are new except `body`, `fold`, `glow`, `eye` and `mote`,
which every ancient already has.

[ancients]: ../ancients.md
[enemies]:  ../enemies.md
[biomes]:   ../biomes.md
