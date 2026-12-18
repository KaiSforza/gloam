# The Keeper: Engine Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development
> (recommended) or superpowers:executing-plans to implement this plan task-by-task.
> Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add the combat mechanics the Keeper needs: per-character base energy, energy
next turn, X-cost cards, and a cost layer for cheaper cards. No Keeper content.

**Architecture:** `Combat` gets a base energy, a queued-energy field and a table of cost
cuts keyed by card uid. One function, `Combat::cost_of`, answers what a card costs now,
and every cost read goes through it. Relics and statuses get defaulted hooks. New
`Effect` variants carry the new card effects. Test cards exist only under `cfg(test)`.

**Tech Stack:** Rust 2024, ratatui. Crates `gloam-core` (`crates/core`) and `gloam`
(`crates/tui`).

**Spec:** `docs/superpowers/specs/2026-12-18-keeper-engine-design.md`

## Global Constraints

- Run only Nushell, never bash. Run cargo as `nix develop -c cargo ...` with
  `$env.XDG_CACHE_HOME = '/tmp/claude-1000/opencode/cache'` and
  `$env.NU_MCP_PROMOTE_AFTER = 10min`.
- The Haunter plays exactly as before. Every existing test passes unchanged, except a
  test that asserts the old Energy keyword text.
- Everything is deterministic from the seed. Combat is not saved: no `SAVE_VERSION`
  bump.
- A card's cost never drops below 0. Reductions only.
- UI assumes a 150x40 terminal. Icons are Nerd Font glyphs.
- Markdown: lines of at most 90 columns, reference-style links, aligned tables. Check
  with `nu scripts/mdtable.nu docs/*.md` (no output means OK).
- Before each commit: `cargo fmt`,
  `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`,
  `mdtable`.
- Commit with `jj describe -m (open --raw <msgfile>); jj new`. Every message ends with
  `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`.
- Leave `sts2ext/` alone.
- Test-only items (probe cards, a probe relic, a probe status) are variants under
  `#[cfg(test)]` and stay out of `ALL`, `REWARD_POOL` and every list the UI shows.

## Review Focus

Behaviours the spec implies that a user would expect, each pinned by a test in the task
that owns the code:

- A card cut for this turn, then discarded and drawn again the same turn, is still cut
  (Task 3).
- An unused "next card" discount is gone at the start of the next turn (Task 3).
- Playing a 3-cost card at 2 energy fails with `NotEnoughEnergy` and changes nothing
  (Task 3).
- A repeating X card played at 0 energy does nothing, but still goes to the discard
  pile, or to exhaust if it exhausts (Task 5).
- A repeating X card aimed at a one-HP enemy ends the fight without a panic (Task 5).

## File Structure

- `crates/core/src/character.rs`: `Keeper` variant, `base_energy()`.
- `crates/core/src/combat.rs`: base energy, queued energy, cost table, `cost_of`, X play.
- `crates/core/src/card/mod.rs`: `Effect` variants, `CardDef` flags, text, `cost_label`.
- `crates/core/src/card/probe.rs` (new, `cfg(test)`): throwaway test cards.
- `crates/core/src/relic/mod.rs`, `status/mod.rs`: new defaulted hooks.
- `crates/core/src/keyword.rs`: the X keyword, Energy text.
- `crates/tui/src/widgets.rs`, `view/combat.rs`: cost badge, next-turn marker.
- `docs/cards.md`, `docs/playing.md`, the spec: documentation.

---

### Task 1: Base energy per character

**Files:**
- Modify: `crates/core/src/character.rs`, `crates/core/src/combat.rs`,
  `crates/core/src/run.rs` (`start_combat`), `crates/core/src/keyword.rs`

**Interfaces:**
- Produces: `Character::Keeper`; `Character::base_energy(self) -> i32` (Haunter 3,
  Keeper 2); `Combat::with_base_energy(seed, fight_index, deck, hp, max_hp, enemies,
  relics, base_energy: i32) -> Combat`; `pub base_energy: i32` on `Combat`.
  `Combat::with_relics` keeps its signature and passes `ENERGY_PER_TURN`.
  `Combat::energy_per_turn()` returns `base_energy` plus the relics' `energy_bonus()`.

- [ ] **Step 1: Write the failing tests** in `combat.rs` tests (use the existing
  `fight_relics` helper style and `EnemyMove::WispFlicker` to keep enemies harmless):
  `the_keeper_gets_2_energy_every_turn` (build with `Character::Keeper.base_energy()`;
  assert `player.energy == 2` and `energy_per_turn() == 2`, end the turn, assert 2 again),
  `relic_bonuses_add_to_the_characters_base` (Obsidian Crown with base 2 gives 3),
  `the_haunter_still_gets_3` (`Combat::new` gives 3). In `character.rs`:
  `characters_have_their_own_energy` asserts 3 and 2.
- [ ] **Step 2: Run** `cargo test -p gloam-core energy` and see the tests fail to compile.
- [ ] **Step 3: Implement** the signatures above. Keep `Combat::new` and `with_relics`
  working; `Run::start_combat` calls `with_base_energy` with
  `Character::Haunter.base_energy()` (the run has no character yet). Change the Energy
  keyword text to say you get your energy back at the start of each turn (3 for the
  Haunter, 2 for the Keeper) instead of "3".
- [ ] **Step 4: Run** `cargo test --workspace`. Expected: all pass.
- [ ] **Step 5: Commit** `feat(core): base energy belongs to the character`.

---

### Task 2: Energy next turn

**Files:**
- Create: `crates/core/src/card/probe.rs` (`#[cfg(test)] mod probe;` in `card/mod.rs`)
- Modify: `crates/core/src/card/mod.rs`, `crates/core/src/combat.rs`,
  `crates/tui/src/view/combat.rs`

**Interfaces:**
- Produces: `Effect::EnergyNext(i32)`; `pub next_turn_energy: i32` on `Combat`;
  `#[cfg(test)] CardId::ProbeEnergyNext` (cost 1, `EnergyNext(2)`, rarity Special,
  character `None`, blank art, listed only in `CardId::spec`). Later tasks add more
  probes to the same file; give the probe structs a small shared constructor so each
  stays a few lines.
- Text: `Effect::EnergyNext(n)` reads "Gain {n} Energy next turn."

- [ ] **Step 1: Write the failing tests.** Core (`combat.rs`): 
  `energy_next_turn_arrives_once` (Keeper base 2; hand `[ProbeEnergyNext]`, energy 2;
  play it, end turn, assert `player.energy == 4`, end turn again, assert 2 and
  `next_turn_energy == 0`) and `queued_energy_stacks` (two plays queue 4). In
  `card/mod.rs`:
  `energy_next_turn_text` asserts the description of `ProbeEnergyNext` contains
  "Energy next turn". TUI (`crates/tui/tests/ui.rs`):
  `a_marker_shows_energy_on_its_way` sets `combat.next_turn_energy = 2` on a fight in
  progress and asserts the rendered text contains "+2 next turn".
- [ ] **Step 2: Run** them and see them fail.
- [ ] **Step 3: Implement.** `resolve_effect` adds to the field. `start_player_turn`
  sets `player.energy = energy_per_turn() + mem::take(&mut next_turn_energy)` before the
  existing `EnergyChanged` event. `draw_player` appends a dim "+{n} next turn" span to
  the Energy line when `next_turn_energy > 0`.
- [ ] **Step 4: Run** `cargo test --workspace`. Expected: all pass.
- [ ] **Step 5: Commit** `feat(core): energy next turn`.

---

### Task 3: The cost layer

**Files:**
- Modify: `crates/core/src/combat.rs`, `crates/core/src/card/mod.rs`,
  `crates/core/src/card/probe.rs`, `crates/core/src/relic/mod.rs`,
  `crates/core/src/relic/cutpurses_glove.rs`, `crates/core/src/status/mod.rs`

**Interfaces:**
- Consumes: Task 2's probe file.
- Produces, in `combat.rs`:
  `pub enum CostUntil { EndOfTurn, EndOfCombat }`;
  `pub struct CostCut { pub uid: u32, pub amount: i32, pub until: CostUntil }`;
  `pub cost_cuts: Vec<CostCut>`; `pub next_card_cut: i32`;
  `pub fn cost_of(&self, card: &Card) -> i32` =
  `max(0, printed cost + Σ relic cost_modifier + Σ status cost_modifier - Σ cuts for the
  uid - next_card_cut)`; `pub fn cut_cost(&mut self, uid: u32, amount: i32, until:
  CostUntil)`; `pub(crate) cost_paid: i32` (what the last played card cost).
- Produces hooks: `Relic::cost_modifier(&self, c: &Combat, card: &CardDef) -> i32` and
  `StatusSpec::cost_modifier(&self, stacks: i32, card: &CardDef) -> i32`, both default
  0, negative to discount.
- Produces effects: `Effect::CutCostRandom { amount: i32 }`,
  `Effect::CutCostHand { amount: i32 }`, `Effect::CutNextCard { amount: i32 }`. Texts:
  "A random card in your hand costs {n} less this turn.", "Cards in your hand cost {n}
  less this turn.", "Your next card costs {n} less."
- Test-only: `CardId::ProbeHeavy` (cost 3, `Damage 20`), `ProbeCutRandom`,
  `ProbeCutHand`, `ProbeCutNext` (cost 0, amounts 1, 1, 2), `ProbeFree` (cost 0,
  `Block 1`),
  `RelicId::ProbeLantern` (`cost_modifier` -1 for Attacks), `Status::ProbeHush`
  (`cost_modifier` is `-stacks` for Attacks).

- [ ] **Step 1: Write the failing tests** in `combat.rs`:
  `a_heavy_card_needs_a_cut_at_2_energy` (Keeper base; `can_play` false and
  `apply(PlayCard)` is `Err(NotEnoughEnergy)` with hand, energy and enemies unchanged;
  after `cut_cost(uid, 1, EndOfTurn)` it is playable, `cost_of == 2`, and playing leaves
  0 energy); `a_turn_cut_ends_with_the_turn` (cost back to 3 next turn);
  `a_turn_cut_survives_a_discard_and_redraw_the_same_turn` (move the card hand → discard →
  hand within the turn; still cut);
  `a_combat_cut_follows_the_card_between_piles_and_turns`;
  `costs_never_go_below_zero`; `cut_next_card_is_used_by_any_card_played`
  (`ProbeFree` uses it up); `an_unused_next_card_cut_is_gone_next_turn`;
  `cut_hand_cuts_every_card_in_hand_only` (a card drawn afterwards is not cut);
  `cut_random_picks_a_playable_costly_card_and_is_seeded` (two combats from the same
  seed pick the same card; with only a 0-cost card in hand nothing is cut);
  `a_relic_and_a_status_discount_attacks` (ProbeLantern and ProbeHush together take a
  1-cost Attack to 0, a Skill is unchanged); `the_glove_counts_a_card_cut_to_free`.
- [ ] **Step 2: Run** them and see them fail.
- [ ] **Step 3: Implement** the interfaces above. Route `can_play`, `play_card` (the
  `NotEnoughEnergy` check and the spend) and the Glove (`c.cost_paid == 0` replaces
  `card.cost == 0`) through `cost_of`. `CutCostRandom` collects hand cards that are not
  unplayable and have `cost_of > 0`; if any, picks one with a single
  `rng_shuffle.below` draw, otherwise draws nothing. `CutCostHand` cuts every card in
  hand. Entries and `next_card_cut` for the turn clear when the player ends the turn.
  Any played card sets `next_card_cut = 0` after it is paid for.
- [ ] **Step 4: Run** `cargo test --workspace`. Expected: all pass.
- [ ] **Step 5: Commit** `feat(core): cost layer, cost cuts and cost hooks`.

---

### Task 4: Show what a card costs now

**Files:**
- Modify: `crates/tui/src/widgets.rs`, `crates/tui/src/view/combat.rs`

**Interfaces:**
- Consumes: `Combat::cost_of`, `Combat::cut_cost`, `CostUntil`.
- Produces: `widgets::draw_card_with_cost(f, area, card: CardRef, look: CardLook, desc:
  &[Segment], cost: Option<i32>)`; `draw_card` calls it with `None`. A cost below the
  printed one shows on a green (`theme::GOOD`) badge.

- [ ] **Step 1: Write the failing tests** in `widgets.rs` tests:
  `a_cut_cost_shows_on_a_green_badge` (draw `Cut` with `Some(0)` into a test buffer, find
  the badge cell on the top row, assert text "0" and its background is `theme::GOOD`) and
  `an_uncut_cost_keeps_the_energy_badge` (`None` shows "1" on `theme::ENERGY`). In
  `ui.rs`: `the_hand_shows_cut_costs` (cut the first hand card by 1 with `cut_cost`,
  render,
  assert the card's rect on the anchors shows its reduced cost).
- [ ] **Step 2: Run** them and see them fail.
- [ ] **Step 3: Implement.** The hand (`draw_hand`) passes
  `Some(c.cost_of(card))`. Everything else is unchanged.
- [ ] **Step 4: Run** `cargo test --workspace`. Expected: all pass.
- [ ] **Step 5: Commit** `feat(tui): cards show their current cost`.

---

### Task 5: X-cost cards

**Files:**
- Modify: `crates/core/src/card/mod.rs`, `crates/core/src/card/probe.rs`,
  `crates/core/src/combat.rs`, `crates/core/src/relic/mod.rs`,
  `crates/core/src/keyword.rs`

**Interfaces:**
- Produces: `CardDef.x_cost: bool` and `CardDef.x_repeats: bool` (both default false) with
  builder `fn x_cost(self, repeats: bool) -> Self`; `CardDef::cost_label(&self) ->
  String` ("X", "-" for unplayable, else the number); `Effect::needs_choice(&self) ->
  bool` (true for `Discard`); `Relic::x_bonus(&self) -> i32` (default 0); `Keyword::X`.
- Behaviour: an X card is playable whenever it is not unplayable. Playing it spends all
  energy; `X = energy spent + Σ relic x_bonus`. With `x_repeats` the effect list resolves
  X times, flat; without it, once. `cost_of` returns 0 for X cards, they never use up
  `next_card_cut`, and `CutCostRandom` skips them. Text: a repeating card reads
  "X times: " then its sentences; a non-repeating one just its sentences. The X keyword
  is always among `keywords()` of an X card, explained as: spends all your Energy; X is
  the Energy spent; a repeating card does its effects X times.
- Test-only: `CardId::ProbeX` (x repeats, `Damage 3`), `ProbeXFlat` (no repeat,
  `Block 5`), `RelicId::ProbeCandle` (`x_bonus` 1).

- [ ] **Step 1: Write the failing tests** in `combat.rs`:
  `an_x_card_spends_everything_and_repeats`
  (energy 2: 6 damage, energy 0), `an_x_card_at_zero_energy_does_nothing_but_is_played`
  (playable; no damage; ends in the discard pile, or the exhaust pile for an exhausting
  probe), `a_flat_x_card_resolves_once` (energy 2: 5 Block once, energy 0),
  `x_bonus_adds_to_x` (ProbeCandle, energy 1 gives X 2; at energy 0 gives X 1),
  `an_x_card_leaves_the_next_card_cut_alone`, `a_repeating_x_card_can_kill_mid_loop`
  (one-HP enemy, energy 3: fight is won, no panic). In `card/mod.rs`:
  `repeating_x_cards_never_ask_for_a_choice` (over `CardId::ALL` plus the probes),
  `x_card_text_and_label` (`ProbeX` description is "X times: Deal 3 damage.", label "X";
  `ProbeXFlat` description is "Gain 5 Block."; both list `Keyword::X`).
- [ ] **Step 2: Run** them and see them fail.
- [ ] **Step 3: Implement** per the behaviour above. In `play_card`, X is computed before
  the energy is spent, and the effect loop becomes `for _ in 0..repeats`.
- [ ] **Step 4: Run** `cargo test --workspace`. Expected: all pass.
- [ ] **Step 5: Commit** `feat(core): X-cost cards`.

---

### Task 6: Show X, document, finish

**Files:**
- Modify: `crates/tui/src/widgets.rs` (cost badge and tooltip use `cost_label`),
  `docs/cards.md`, `docs/playing.md`, `docs/design.md`,
  `docs/superpowers/specs/2026-12-18-keeper-engine-design.md`

- [ ] **Step 1: Write the failing test** in `widgets.rs` tests:
  `the_badge_and_tooltip_use_the_cost_label` builds a `CardDef` through `cost_label`
  (test the helper the badge uses with an X def, not a card id): the badge text for an
  X card is "X" and for an unplayable card "-".
- [ ] **Step 2: Run** it and see it fail.
- [ ] **Step 3: Implement** the badge and the tooltip line ("Cost X") from `cost_label`.
  In the docs: add the X keyword and the new effect texts to `docs/cards.md`, say energy
  is per character in `docs/playing.md` and `docs/design.md` (find the "3 energy" text
  with `rg -n "energy" docs`), and change the spec's status line to "Implemented".
- [ ] **Step 4: Run** the full check: fmt, clippy `-D warnings`, `cargo test --workspace`,
  `nu scripts/mdtable.nu docs/*.md docs/superpowers/specs/*.md`. Expected: clean.
- [ ] **Step 5: Commit** `feat: show X costs and document the Keeper engine`.
