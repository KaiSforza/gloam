# Map, energy, ancient and combat-feel plan

**Goal:** Better map generation and visuals, energy carry-over as a status,
revisited card upgrades and livelier combat.

**Context:** Findings come from [ancients][ancients] and the code in
`crates/core/src/map.rs`, `crates/tui/src/view/map.rs` and `crates/tui/src/anim.rs`.

## Decisions

- Room counts are map-wide **minimums**: 4 shops, 6 rests, 8 events. Elites are 4 to 6.
- "Spread" means each kind has a minimum in each third of the map.
- Whatever starting node the player picks, at least one shop is reachable before the
  boss. The player can still route around it.
- Energy carry-over becomes one signed status (plus is Energized, minus is Drained).
- Characters get motion effects first. Enemy art frames are out of scope for now.
- Upgrades: audit all cards, then veto per card before changing.

## Work order

Steps 1, 3 and 4 come first. Each step is its own `jj` commit with AI attribution.
Debug builds only.

| Step | What                                   | Where                                    |
| ---- | -------------------------------------- | ---------------------------------------- |
| 1    | Map minimums, 4 to 6 elites, shop path | `crates/core/src/map.rs`                 |
| 3    | Bigger boss token, ancient emblem      | `crates/tui/src/view/map.rs`, `icons.rs` |
| 4    | Slower enemy phase, richer animation   | `crates/tui/src/anim.rs`, `view/`        |
| 2    | Energy as a signed status              | `combat.rs`, `status`, relics, TUI       |
| 5    | Card upgrade audit and changes         | `crates/core/src/card/`                  |
| 6    | Ancient and shop rules (below)         | `ancient/`, `shop.rs`                    |

### 1. Map minimums

- `MIN_ELITES` 4 and `MAX_ELITES` 6; `MIN_SHOPS` 4, `MIN_RESTS` 6, `MIN_EVENTS` 8.
- A repair pass converts fights, or kinds above their minimum, keeping the existing
  rules: elites from floor 6, shops from floor 3, no same kind back to back.
- A second pass checks every start node has a path with a shop before the boss, and
  moves or adds one if not.
- Property test over many seeds: counts, spread, elite range, shop path, old rules.
- Seeds produce new maps. Saves keep their stored map; old harness logs may not replay.

### 3. Map visuals

- Boss token 3 wide and 2 or 3 tall, whichever fits at 150x40. Layout shifts down.
- An ancient emblem of 2 or 3 rows below floor 1, in the ancient's colors.
- Glyphs use FA4 escapes in source, with a distinctness test like the relics have.
- The overlay map and legend get the same changes. Hit regions grow with the boss.

### 4. Combat feel

- The enemy phase runs about 1.25 times slower, with a pause between enemy actions.
- Attack: wind-up, lunge, impact flash and shake on the player.
- New effects: cast glow, brace, hit recoil, player swing and pulse.
- A subtle idle bob on a separate clock, so `busy()` and the `settle` tests end.
- `Off` stays instant; `Fast` keeps its scale.

### 2. Energy status

- A signed status consumed at turn start; total energy is never below 0.
- Relics (Blood Ledger, Opening Spark, Wick Clippings, Banked Flame) and
  `Effect::EnergyNext` add the status. Status row, tooltip and harness show it.
- Check whether combat state is saved before deciding on a `SAVE_VERSION` bump.

### 5. Card upgrades

- Dump base and upgraded text for every card into one table.
- Flag upgrades that change half the card, and cards where dropping Exhaust would be
  good but not broken. Check every energy gain.
- Propose changes; the user vetoes per card.

### 6. Later rules

- The first ancient never offers relics that change base energy per turn. Single-turn
  energy such as Opening Spark is fine. Those appear only after act 1.
- The shop never sells a relic that returns less gold than the relic costs.

[ancients]: ../../ancients.md
