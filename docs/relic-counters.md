# Relic counters: showing "3 of 5" beside a relic

Status: design only, nothing built. Research done against the tree at `b245ddb`.

Goal: a relic that counts (Chime of Chance: every 5th card) shows how far along it is, in the
top bar, tooltips and the run overview, without `tui` knowing any game rule and without `middle`
holding a glyph ([`no_glyphs.rs`][no-glyphs]).

## 1. Relics with state today

There is no `RelicState`. A relic is a unit struct; everything it remembers is a field on
`Combat` (gone when the fight ends) or on `Run`. Relic hooks read those fields. Almost all are
`pub(crate)` or private, so `middle` and `tui` cannot read them yet.

Relics that count, or remember "already used":

| Relic            | Rule                        | State                  | Scope | Read  |
|------------------|-----------------------------|------------------------|-------|-------|
| Chime of Chance  | every 5th card played       | `Combat::plays`        | fight | crate |
| Tally Stick      | every 3rd exhaust: +1 Dex   | `Combat::exhausts_turn`| turn  | crate |
| Wide Loom        | every 2nd fight: extra pick | `Run::fights`          | run   | pub   |
| Banked Ember     | 1st exhaust each fight kept | `Combat::ember_spent`  | fight | priv  |
| Pressed Posy     | 1st gray card each fight    | `Combat::gray_played`  | fight | priv  |
| Cutpurse's Glove | 1st 0-cost card a turn      | `Combat::glove_used`   | turn  | crate |
| Keeper's Lantern | 1st card each turn, -1 cost | `Combat::cards_played` | turn  | pub   |
| Beacon Lantern   | 1st card each turn, -2 cost | `Combat::cards_played` | turn  | pub   |

`Read` is whether `middle` or `tui` can read the field today (pub, crate-only or private).

Sources: [`chime_of_chance.rs`][chime], [`tally_stick.rs`][tally], [`wide_loom.rs`][loom] and
the reward code in [`run.rs`][run] (`(fight + 1).is_multiple_of(n)`), the fields in
[`combat.rs`][combat] (`plays` l.233, `ember_spent` l.235, `gray_played` l.237, `glove_used`
l.188, `exhausts_turn` l.226, `cards_played` l.208).

Not counters, so no badge:

- First-turn relics (Pale Wick, Waxen Wick, Grave Wax, Tin Candle, Opening Spark) test
  `c.turn == 1` and have already fired when you can look at them.
- Whetstone Chip is a `Status::Power` on the player. Cards can grant Power too, so "used"
  cannot be read from it without a new flag. Left out (the Power status is shown already).
- Pickup-time relics (Smith's Anvil, Mason's Chisel, Heirloom Locket, Tithe Chest, ...) and
  every constant passive.
- Reaper's Tally counts kills but its number is the Strength you already see.

How a front end reads state today: `app.session.combat` is `Option<..>` with `.combat:
Combat` inside (used for "Turn N" in the top bar, `view/mod.rs:338`), and `app.session.run`
is the `Run`. Both exist in `tui`, but the counters above are not public.

## 2. Where relics are drawn, and the room there

Minimum layout is 150x40; the browser build draws the same grid with the same `view` code.

| Place              | Code                               | Room                           |
|--------------------|------------------------------------|--------------------------------|
| Top bar            | `view/mod.rs` `draw_top_bar` l.356 | 1 row; icon + space = 2 cells  |
| Hover popup        | `view/mod.rs` l.585, `widgets.rs`  | popup, free height, ~40 wide   |
| Shop tiles         | `view/shop.rs` l.230               | tile 16x5, name+price below    |
| Library list       | `view/library.rs` l.445            | one row: `icon name`, rarity   |
| Library detail     | `view/library.rs` l.470            | boxed panel, free height       |
| Run overview (map) | `view/map.rs` l.477                | one line per relic             |
| Rewards, ancients  | `view/menu.rs` l.459, `ancient.rs` | preview popup, same as hover   |

Top-bar budget, counted from the spans: `" GLOAM"`, three separators, incense (6), `Act/Floor`
(about 18), room icon, `Turn N`, `HP`, `Gold` and the `Relics ` label come to about 90 cells;
`Map`, `Deck` and the gear take about 25 at the right. That leaves roughly 34 cells, so about
17 relics at 2 cells each. Nothing in `draw_top_bar` wraps or clips a long row today, so any
design must not make a relic wider than 2 cells. The hit rectangle is `Rect::new(x, y, 2, 1)`.

Only the top bar and the popups show a relic you own. The shop tiles are relics for sale, the
library lists every relic. Neither has state to show.

## 3. Glyph options

Icons are Nerd Font private-use glyphs, one cell wide in a *Mono* font
([`docs/art.md`][art], [`docs/playing.md`][playing]). The terminal uses the user's font; the
browser embeds MonaspiceAr Nerd Font Mono as `GloamMono` (`flake.nix` l.128-180), fallbacks
DejaVu Sans Mono, Menlo, Consolas.

| Option                           | Width        | Fits the 2-cell slot?   | Verdict         |
|----------------------------------|--------------|-------------------------|-----------------|
| Subscript digit U+2080..2089     | 1 (neutral)  | yes, replaces the space | recommended     |
| Superscript U+00B9 U+00B2 U+00B3 | 1            | yes                     | same, higher up |
| Superscript U+2074..2079         | 1            | yes                     | same            |
| Pips under the icon              | 1 per pip    | no, needs a second row  | no room         |
| Bottom-right overlay digit       | n/a          | not possible in a grid  | not possible    |
| Plain ASCII digit                | 1            | yes                     | the fallback    |
| Colour change only               | 0            | yes                     | add on top      |

Why subscripts: the icon takes cell 1 and the current trailing space is cell 2, so
`icon + digit` is still 2 cells and nothing in the bar moves. A terminal grid has no overlay,
so "bottom-right digit" is the subscript in the next cell. Pips need a second row the bar does
not have, and the filled/empty circles U+25CF/U+25CB are East Asian *Ambiguous*, so some
terminals draw them two cells wide.

Checks still to do (not possible from the repo, the font comes from nix):

- U+2080..2089 in MonaspiceAr Nerd Font Mono: Monaspace covers the Superscripts and
  Subscripts block as far as known, but verify with `otfinfo -u` or `fc-query` on the file
  from `pkgs.nerd-fonts.monaspace` (use `comma otfinfo`).
- `unicode-width` (already a dependency of `art`) must report 1 for each of the ten
  characters; add a test (section 7).
- Browser: the WebGL atlas is dynamic, so a missing glyph falls back to the next font in the
  list, and DejaVu Sans Mono has the subscripts. The DOM backend relies on the browser's own
  fallback and can draw a wider glyph; see risks.

## 4. Recommended design

One mechanism for every relic with a count: the **subscript digit in the cell after the icon**,
coloured by how close it is to firing. One mechanism for "used" relics: the **icon dims**. No
extra cell anywhere.

| State                        | Look                                   | Colour          |
|------------------------------|----------------------------------------|-----------------|
| counting, far from firing    | icon + subscript of `current`          | ACCENT          |
| one step from firing         | same                                   | GOLD, bold      |
| just fired (`RelicTriggered`)| existing glow animation; digit is 0    | existing glow   |
| used this fight/turn         | icon only, trailing cell blank         | DIM             |
| ready, nothing counting      | icon only, as today                    | ACCENT          |
| out of its scope (no fight)  | icon only, as today                    | ACCENT          |

Counter text is the number of steps done: Chime at 4 shows `4` and the next card fires it
(GOLD). At the fifth card it fires, the glow plays and it shows `0` again.

### Top bar (the only place a count appears)

`@` stands for any relic icon; real icons are single Nerd Font cells.

```text
 GLOAM  |  o o o  |  Act 1  Floor 7/16  X  Turn 3  |  HP 61/80  |  Gold 213  |  Relics @ @4 @2 @
                                                                                   |  |  |  |
                                                                       Pale Wick --+  |  |  |
                                       Chime of Chance, 4 of 5 played ----------------+  |  |
                                     Tally Stick, 2 of 3 exhausts this turn -------------+  |
                                     Banked Ember used (icon dimmed) -----------------------+
```

In a fight where Chime is at 4 the bar reads `@4` with the `4` gold and bold. Each relic is
still 2 cells, so `Hit::Relic(i)` rects and the hover anchor are unchanged.

### Hover tooltip (and the rewards/ancient preview)

One extra line from `middle`, under the description, in the Good tone when about to fire and
Dim otherwise:

```text
+------------------------------------------+
| @ Chime of Chance                        |
| Rare relic                               |
| Every 5th card you play in a combat      |
| returns a random card from your discard  |
| pile to your hand.                       |
|                                          |
| Now: 4 of 5 cards played this fight.     |
| The next card brings one back.           |
+------------------------------------------+
```

For a used relic: `Now: used this fight.`; for Wide Loom: `Now: 1 of 2 fights, the next win
adds a card reward.`

### Run overview (map overlay, `map.rs:478`)

The relic list already prints `Name: text`; append the same `Now:` words, short:

```text
Relics
Chime of Chance: Every 5th card you play ...  (4/5)
Tally Stick: Every 3 cards you exhaust ...    (2/3)
```

### Shop and library: unchanged

The shop screen still has the top bar, so owned counters show there exactly as above (only Wide
Loom is live outside a fight). The tiles are goods for sale, with no state. The library list
and detail panel describe a relic in general and take no state; they get no digit.

```text
Shop tile (unchanged)        Library row (unchanged)
+--------------+             @ Chime of Chance       Rare
|      @       |
|              |
+--------------+
 Chime of Chance
     o 120
```

## 5. Layering: where the numbers come from

`tui` gets a number and a state, never a rule. `middle` has no glyphs (ASCII wording only), so
it returns data and English; `tui` turns the number into a subscript.

1. **`core`, the relic owns its own rule.** Add one defaulted method to the `Relic` trait in
   [`relic/mod.rs`][relic-mod]:

   ```rust
   /// What the relic is counting, if anything, as it stands now.
   fn progress(&self, _run: &Run, _combat: Option<&Combat>) -> Option<Progress> { None }

   pub enum Progress {
       /// `done` of `of` steps; the relic fires when `done` reaches `of`.
       Count { done: u32, of: u32 },
       /// A once-per-fight or once-per-turn relic has been spent.
       Used,
   }
   ```

   Chime returns `Count { done: c.plays % EVERY, of: EVERY }` using its own `EVERY`, so the
   cadence lives in one place. Tally Stick the same with `exhausts_turn % EVERY`. The
   once-relics return `Used` from `ember_spent`, `gray_played`, `glove_used`; Keeper's and
   Beacon Lantern return `Used` when `cards_played > 0`. `Combat` itself needs no new public
   field: the relic file is inside `core`, where `pub(crate)` and private-to-`combat` access
   is solved by small `pub fn plays()`, `exhausts_turn()`, `ember_spent()`, `gray_played()`,
   `glove_used()` accessors on `Combat`. Wide Loom reads `run.fights`, with the in-fight
   versus between-fights difference (the counter in `run.rs` runs after `fights` is already
   incremented): outside a fight `done = fights % 2`, in one `done = (fights + 1) % 2`, so
   `done` is 1 (urgent) exactly when the coming win adds the reward. Test both sides
   (section 7).
2. **`middle`, the same value as data and words.** A new `relic_view` function (next to
   [`text/tooltip.rs`][tooltip]):

   ```rust
   pub struct RelicBadge { pub done: u32, pub of: u32, pub urgent: bool, pub used: bool }
   pub fn relic_badge(session: &Session, index: usize) -> Option<RelicBadge>;
   pub fn relic_now_line(session: &Session, index: usize) -> Option<Line>; // "Now: 4 of 5 ..."
   ```

   `urgent` is `done + 1 == of`. `relic_tooltip` gets the extra line when the caller has an
   owned relic (`relic_tooltip(relic)` stays for the library and the shop). The words live in
   a table by `RelicId`, the only per-relic text that is not in the relic's own file; keep it
   to one `now_words(id, done, of)` match, ASCII only, so `no_glyphs.rs` stays green.
3. **`tui`, the glyph.** In `icons.rs` add `pub fn subscript(n: u32) -> char` (digits 0 to 9; 10 and
   over show `9`, no relic gets there). In `draw_top_bar`
   replace the `format!("{} ", icon)` span with `format!("{}{}", icon, tail)` where `tail` is
   the subscript, or a space. Colour from `urgent`/`used`. The tooltip call sites
   (`view/mod.rs:585`, `menu.rs:459`, `map.rs:478`) pass the badge-aware line.

A relic with no counter is untouched: `progress` returns `None`, `relic_badge` returns `None`,
the span is the old `"icon "`.

## 6. Relics that get what

| Relic            | Badge                            | Range    | Urgent at | Reset            |
|------------------|----------------------------------|----------|-----------|------------------|
| Chime of Chance  | subscript count                  | 0 to 4   | 4         | each fight       |
| Tally Stick      | subscript count                  | 0 to 2   | 2         | each turn        |
| Wide Loom        | subscript count (0 or 1)         | 0 to 1   | 1         | every 2nd fight  |
| Banked Ember     | dim when used                    | -        | -         | each fight       |
| Pressed Posy     | dim when used                    | -        | -         | each fight       |
| Cutpurse's Glove | dim when used                    | -        | -         | each turn        |
| Keeper's Lantern | dim when used                    | -        | -         | each turn        |
| Beacon Lantern   | dim when used                    | -        | -         | each turn        |

Shown outside a fight: only Wide Loom. The others return `None` when `combat` is `None`, so
nothing stale shows on the map. The per-turn dims (Glove, both Lanterns) flicker every turn;
if that looks noisy in play, drop those three and keep only the per-fight ones. Their `Used`
state is cheap to keep in `progress` either way.

## 7. Tests to add

- `core`, per relic, in [`relic/tests.rs`][relic-tests] style: play 4 cards, `progress` is
  `Count { done: 4, of: 5 }`; the 5th card fires it and gives `done: 0`; a new `Combat`
  starts at 0; `None` with no combat. Tally Stick: resets at turn start. Wide Loom: both sides
  of a fight against the reward actually arriving. `Used` flips exactly when the flag does.
- `core`: a trait-level test that every relic with `progress` documents it, by listing the
  ids that return `Some` in a fight (so a new counting relic needs a deliberate edit).
- `middle`: `relic_badge` and `relic_now_line` against a played session; `urgent` only on the
  step before; the `Now:` line is ASCII; `relic_tooltip(relic)` for the library is unchanged
  (a `screen_rules.rs`-style snapshot). `no_glyphs.rs` needs no change; it is the guard.
- `tui` (`tests/ui.rs`): render the top bar in a fight with Chime at 4 and check the cell
  after the icon holds `U+2084` in the GOLD style, that the bar's total width and the hit
  rects are as before, and that a relic with no count still renders `"icon "`.
- `tui` (`icons/tests.rs`): `subscript(0..=9)` are `U+2080..2089` and each has
  `UnicodeWidthChar::width == Some(1)`.
- Browser (`scripts/browser_tests.py`): one case in `dom` and one in `webgl` that the digit
  cell is drawn (the DOM test reads the text of the bar; the canvas test is a screenshot
  region compare, or is skipped with a note if the existing harness cannot do it).

## 8. Effort and risks

Effort, one person: `core` trait method, accessors and eight relic impls plus tests about half
a day; `middle` badge, words and tooltip line plus tests about half a day; `tui` glyph table,
top-bar change and colours about two hours; the font check and browser tests about two hours.
About one and a half days in all, and each layer lands separately (core first, with nothing
changing on screen).

Risks:

- **Font coverage.** If MonaspiceAr lacks a subscript, a terminal falls back per glyph and the
  digit may be wider or blurry. Mitigation: verify the ten code points once; keep
  `icons::subscript` as the one place to switch to plain ASCII digits (also 1 cell, no font
  risk, only less pretty). This is the single decision to make before building.
- **Width.** Neutral-width characters are one cell in `unicode-width` and in Ratatui, but a
  user's terminal set to CJK ambiguous width can still widen some symbols. Subscript digits
  are not in the Ambiguous class, which is why they are preferred to the circles U+25CF/25CB.
  A test asserts width 1.
- **DOM fallback in the browser.** The `?dom` backend puts runs of cells in elements and lets
  the browser pick a font for any glyph the page font lacks. A fallback font is not monospaced
  to the cell, so the row can shift by a fraction of a cell. The WebGL path draws each glyph
  into a fixed cell and does not shift. The embedded font is the guard here too; a browser
  test under `?dom` catches a regression.
- **Readability.** A subscript is small. If it is hard to read in play, switch to the
  superscript (U+00B9, U+00B2, U+00B3, U+2074..2079) which sits higher and reads closer to
  the icon, or the plain digit; only the `subscript` function changes.
- **Top-bar crowding.** None added: the digit takes the existing spacer cell. The 17-relic
  limit (section 2) is the same as before.
- **Wide Loom off-by-one.** `Run::fights` is incremented when a fight starts, so in-fight and
  between-fight readings differ by one. Decide the meaning of the number once (steps done
  towards the next extra reward) and test it on both sides.
- **Hidden state drift.** The relic rule and its progress must share the constant (`EVERY`);
  duplicating `5` in `middle` would drift. That is why `progress` lives on the `Relic` trait.

[no-glyphs]:   ../crates/middle/tests/no_glyphs.rs
[chime]:       ../crates/core/src/relic/chime_of_chance.rs
[tally]:       ../crates/core/src/relic/tally_stick.rs
[loom]:        ../crates/core/src/relic/wide_loom.rs
[run]:         ../crates/core/src/run.rs
[combat]:      ../crates/core/src/combat.rs
[relic-mod]:   ../crates/core/src/relic/mod.rs
[relic-tests]: ../crates/core/src/relic/tests.rs
[tooltip]:     ../crates/middle/src/text/tooltip.rs
[art]:         art.md
[playing]:     playing.md
