# Biomes: five of them, chosen by the Ancient (design draft)

Status: **draft, nothing is built.** No Rust, no sprite files. Every claim about the code was
read in the repo on 2026-12-31; "unchecked" marks the places I did not open. The numbers are a
first pass against the existing enemies and need a simulation pass (section 8).

The ancient drafts [`beekeeper`][beekeeper], [`seamstress`][seamstress], [`vesper`][vesper],
[`ferryman`][ferryman] and [`almoner`][almoner] all exist. The first version of this draft guessed
the Almoner's and Ferryman's places from their names; the owner's review settled both (see 3.2
and open question 1).

## 1. Summary

* **5 biomes**: Act 1 has one (the Mire), Act 2 has two (Barrow, **Hollow Orchard**), Act 3 has
  two (Ashfall, **Tidewrack**). The 8 Ancients split 1 / 3 / 4 over the acts; act 3's biomes are
  50/50 and act 2's are 33/67 (Barrow/Orchard), see 3.2.
* **Every new biome has two bosses**, like the Barrow and the Ashfall (the Mire keeps its one
  group, as Orrin's act is unchanged).
* An **Ancient belongs to exactly one biome**. At the start of act 2 and act 3 the Ancient is
  drawn (seeded) from that act's pool; the biome follows from the Ancient. Biomes are shared:
  two Ancients can lead to the same biome.
* The map, the enemies, the backdrop, the death animation and the library all key off the
  **biome**, not off the act number or the Ancient. Today they key off `Ancient` (which is
  secretly "the act").
* Old runs stay valid: a **rules generation** on the run (and in the stored summary) keeps the
  old fixed order for every save and log made before the change.
* The new roster is 23 commons, 6 elites, 4 bosses and 1 summoned minion: **34 new enemies**
  and as many sprites. This is the expensive part. A lean cut (28) is in section 9.

## 2. How acts, biomes, ancients and enemies are tied today

* `Ancient::ALL` (3 entries, `ancient/mod.rs`): the position in `ALL` is the act, so
  `Ancient::act()` is `ALL.position + 1` and `Ancient::for_act(act)` is `ALL[(act-1) % 3]`.
* `Ancient::place()` is "The Mire/Barrow/Ashfall", one per Ancient.
* `Run.ancient` is set in `begin_act` from `for_act(self.act)` and saved with the run.
* `EncounterId::normals/easy/elites/bosses` are keyed by `Ancient`; `EncounterId::ancient()`
  is the first Ancient whose pools hold it; `EnemyKind::home()` is the Ancient of the first
  encounter that holds the kind; `EnemyKind::tier()` reads the middle of a boss group.
* `tui/view/backdrop.rs` `draw(.., act, ..)` matches on 1/2/3 for palette and landscape;
  `tui/anim/death.rs` matches on `kind.home()` over the three Ancients; `tui/art/ancients.rs`
  has one picture file per Ancient.
* The library (`middle/library.rs`, `middle/session/library_screen.rs`, `tui/view/library.rs`)
  builds its place filters and labels from `Ancient::ALL` and `place`, and shows the act as
  the position in `ALL`.
* `gui/src/enemy_art.rs` reads `kind.home().act()` (not touched by this draft).
* "The Mire" is hard-wired in `middle/text.rs`, `heading.rs`, `new_run.rs` and three events.

Facts that matter for the design:

* **RNG.** Every stream is `seed.stream_n(Stream, key)` with explicit ids in
  `seed.rs` ("never reorder or reuse"). `begin_act` uses `Events`/`act` for the boon offers and
  `Map`/`act` for the map. A new `Stream::Ancient` (id 8) draws the Ancient without touching any
  other stream.
* **Replay.** A run's log is `LogEntry` values plus the seed, character and mode.
  `Replayer::new(seed, character, mode, log)` builds `Run::with_mode`, so the Ancient of act 2 is
  whatever `for_act` says. The codec header is a version byte (`CODEC_VERSION = 1`) and the
  decoder checks ids by name, so renaming or adding variants is safe. Nothing in the log says
  which Ancient was met: it is implied by the rules.
* **Saves.** A mid-run `SavedRun` holds the whole `Run` (`SAVE_VERSION`, 7 when this was written,
  now 8; any other is left behind). `Run.ancient` is saved by variant name, so extra variants load. New `Run` fields
  with `#[serde(default)]` do not need a version bump.
* **History.** `HistoryEntry` stores the act number and the Ancient's *name* as a string note, so
  finished runs need no migration. `RunRecord.act` stays a number.
* **Quick Play** also has three acts and draws pools "like a normal run" (`quick.rs`), so it gets
  the same rule.
* `BOSSES_TO_WIN = 3`: the run ends after act 3's boss. `for_act` wraps with `% len`, but nothing
  plays an act 4.

## 3. Biomes, Ancients, act pools and the draw

### 3.1 The five biomes

| Biome              | Act | Ancient(s)          | Setting                           |
| :----------------- | :-: | :------------------ | :-------------------------------- |
| The Mire           | 1   | Orrin               | existing: swamp and its lights    |
| The Barrow         | 2   | Sethe               | existing: graveyard, wake, rubble |
| The Hollow Orchard | 2   | Marrow, Tamsin      | **new**: drowned orchard, hives   |
| The Ashfall        | 3   | Ashweather, Almoner | existing: ash, storm, slag        |
| The Tidewrack      | 3   | Ferryman, Vesper    | **new**: tidal flats, wrecks      |

### 3.2 The act pools (an Ancient is in one act and one biome)

| Act | Ancient (short)     | Biome              | Why                              |
| :-: | :------------------ | :----------------- | :------------------------------- |
| 1   | Orrin               | The Mire           | stays act 1, as asked            |
| 2   | Sethe               | The Barrow         | death and blood: the barrow      |
| 2   | Marrow (Beekeeper)  | The Hollow Orchard | the drowned orchard is theirs    |
| 2   | Tamsin (Seamstress) | The Hollow Orchard | the orchard grew round a mill    |
| 3   | Ashweather          | The Ashfall        | weather and mending              |
| 3   | Almoner (Hollow)    | The Ashfall        | a burnt almshouse: slag for coin |
| 3   | Ferryman (Quill)    | The Tidewrack      | the last crossing                |
| 3   | Vesper              | The Tidewrack      | "the last watch": a lamp         |

Every Ancient in an act is equally likely (decided by the owner: no weights; the pool is a
plain list of Ancients per act and the draw is a uniform pick). The resulting odds:

| Act | Pool | Biome split                                                         |
| :-: | :--: | :------------------------------------------------------------------ |
| 1   | 1    | Mire 100%                                                           |
| 2   | 3    | Barrow 33% (Sethe), Hollow Orchard 67% (Marrow, Tamsin)             |
| 3   | 4    | Ashfall 50% (Ashweather, Almoner), Tidewrack 50% (Ferryman, Vesper) |

**Why the Almoner goes to the Ashfall** (decided). Act 3 needs a second Ashfall Ancient, and
with 8 Ancients (1 + 3 + 4) one act-2 Ancient has to move. The Almoner fits better than the
Beekeeper: his place is a burnt almshouse, the coins rattling in his chest are slag, and his
combat-scoped Debt suits the late act where gold piles up. Ashweather's warmth also sits well
next to a kind clerk. The Beekeeper belongs to the Orchard: hives and blossom have no home in
ash, and moving them would leave the Orchard with Tamsin alone.

**Remaining unevenness.** Act 2 is 33/67 (Barrow/Orchard): the Barrow has one Ancient (Sethe)
against two. This is the one thing a **9th Ancient in the Barrow** would fix (act 2 would be
2 + 2 = 50/50). Nothing else needs to change for that: the pool is just a list. Every Ancient
is reachable and appears in exactly one act, so a run never meets the same one twice. Act 1
stays Orrin alone: it keeps the first run exactly as it is, and act 1 has to be drawn at
`Run::with_mode`, which makes the legacy rule harder (section 3.5). Putting a second Ancient
in act 1 is an open question.

### 3.3 When the player learns it

The Ancient is met at the **start** of the act (today's flow: `begin_act` heals, then offers),
so the biome is decided at that moment and never changes mid-act. The reveal is the Ancient's
screen, which gains a second line with the place ("Tamsin the Seamstress, the Hollow Orchard"),
then the map header and backdrop. No preview at the end of the previous act: the boss reward
screen is unchanged. The library's Ancients tab says "Act 2, The Hollow Orchard" for each, so
the player can learn the table.

### 3.4 Code changes (core, `Ancient` and friends)

* `ancient/biome.rs` (new): `enum Biome { Mire, Barrow, Ashfall, Orchard, Tidewrack }`
  (serde, `ALL`, `name()` "The Hollow Orchard", `short()` "Orchard", `act()`,
  `defeat_line()`, `boss_line()`). `Ancient::biome()`; `place()` becomes `self.biome().name()`.
* `Ancient::ALL` has 8 entries; the first three stay in today's order so indexes in the library
  and old tests do not move. **`act()` can no longer be `ALL.position + 1`**: it becomes a lookup
  in the pool table (`Ancient::act()` stays, `Biome::act()` is new).
* `Ancient::for_act(act)` is renamed `legacy_for_act` (the fixed order, kept for rules V1).
  New `Ancient::pool(act) -> &'static [Ancient]` and
  `Ancient::draw(act, rules, &mut Rng) -> Ancient` (V1: legacy, V2: uniform pick). The draw
  uses `seed.stream_n(Stream::Ancient, act)`.
* `Run::begin_act` calls `draw`; `Run::with_mode` calls it for act 1 too (always Orrin).
  New `Run::biome()` = `ancient.biome()`. `Run::act_boss` and the room rolls pass the biome.
* `encounter/mod.rs`: `normals/easy/elites/bosses/roll_*` take a `Biome`; `EncounterId::ancient()`
  becomes `biome()` (the "every encounter belongs to a pool" `expect` stays and the pool test
  covers the new ones). The comment "every act belongs to an ancient" changes.
* `enemy/mod.rs`: `home()` returns `Biome` (Sporeling and the new Waxling go with their
  parent). `tier()` is unchanged.
* `seed.rs`: `Stream::Ancient`, id 8.
* Quick Play: same draw, no other change (`Map::quick()` is act-agnostic).

### 3.5 Old saves, logs and history

* **Rules generation.** `enum RunRules { V1, V2 }` (serde, default `V1`). `Run.rules` is
  `#[serde(default)]` and so reads as V1 in any save made before the change; new runs get V2 in
  `with_mode`. V1 means `legacy_for_act`: act 2 is Sethe and act 3 is Ashweather, the same boon
  offers and the same pools as today (the three old biomes are untouched, so their encounter
  pools only move from `Ancient` keys to `Biome` keys). A save in progress carries on exactly
  as before. No `SAVE_VERSION` bump.
* **Replay.** `RunSummary` and `RunLog` (in `middle/save.rs`) get `rules` with
  `#[serde(default)]` = V1. `Replayer::new` takes the rules (a new `with_rules`; plain `new`
  uses the current rules, and the storage code passes the stored one). The log entries are
  unchanged: `Boon(i)` and `NextAct` still mean what they meant, because the draw uses its own
  stream and does not consume the others.
  Option for later: write the rules into the codec header (`CODEC_VERSION = 2`, v1 still
  decoded) so an exported log is self-describing. I did not pick it: more churn and nothing
  needs it yet (open question 7).
* **A fixture first.** Before any change, the first agent must save one real V1 log of a full
  three-act run under `crates/core/tests/` and keep a test that replays it. This is the only
  proof that old logs survive, and it cannot be made after the rules change.
* **History** (finished runs) needs no rewrite. Optional: `RunSummary.ancients: Vec<Ancient>`
  with `#[serde(default)]`, so the history screen can show the road a run took; empty for old
  runs.
* **Seeds** shared between players now play differently from act 2 on in new runs. That is
  expected; say so in `docs/playing.md`.
* Tests that assume "act 2 is the Barrow" (`run/tests.rs`, `library/tests.rs`,
  `ancient/tests.rs`, `quick/tests.rs`, `harness` goldens) need either V1 or a test helper that
  forces the Ancient (`Run::force_ancient`, `cfg(test)`-or-`#[doc(hidden)]`).

## 4. Yardstick: the numbers of the existing acts

Read from `enemy/*.rs`.

| Act (biome) | Commons: HP, hits         | Elites: HP, top hit | Boss: HP, top hit |
| :---------- | :------------------------ | :------------------ | :---------------- |
| 1 Mire      | 6-44, hits 3-11           | 62-92, 15           | 100-112, 16-20    |
| 2 Barrow    | 26-54, hits 6-14, 4x2     | 96-115, 18-20       | 190-215, 22-24    |
| 3 Ashfall   | 20-64, hits 9-16, 4-6x2-3 | 130-160, 20-28      | 260-285, 29-32    |

Counts: Mire has 13 commons (Reed Shade included) and a Sporeling minion; Barrow has 11 commons,
4 elites, 2 bosses; Ashfall has 12 commons (Glass Golem included), 3 elites, 2 bosses. Each act
also has 3 or 4 "easy" groups for floors 1 to 3. So the new biomes get **11 commons** (Orchard,
like Barrow) and **12 commons** (Tidewrack, like Ashfall), **3 elites** each and **two bosses**
each, like the Barrow and the Ashfall (decided, open question 5). The second bosses are
calibrated to the act's existing pair: Barrow 190-215 HP / top hit 22-24, Ashfall 260-285 HP /
top hit 29-32.

Tools the moves use are those already in `Script`: `damage(n, hits)`, `block`, `apply`,
`apply_self`, `apply_allies`, `add_to_discard(Burn/Haze/Gnaw/Doubt, n)` and `custom(&X, 0)` for
a summon. Statuses used: Weak, Frail, Vulnerable, Strength, Ritual, Thorns, Ward. No new status
and no new card.

Sprite classes (from the 54 existing idles, rows x columns): **small** 7-9 x 12-26,
**medium** 9-11 x 13-27 (tall ones are 11 x 13-16), **elite** 14-15 x 19-27, **boss** 18 x 22-27
(plus the one-row, 7-cell map icon in `bosses/`).

## 5. The Hollow Orchard (act 2, with Marrow or Tamsin; 2 of the act's 3 Ancients)

**Setting.** An orchard that the river took, still in rows. Hives on every other trunk,
blossom on trees that never fruit, wax-dipped fruit, and in the middle the ruin of a drapers'
mill (Tamsin's "Hemline") whose pins, shears and dummies have wandered into the rows.
**Mood.** Sweet, humming, warm and wrong: everything is a little too patient. It should feel
like an afternoon that has gone on too long, the reverse of the Barrow's cold.
**Backdrop** (see 7.3): palette `[70, 60, 30]` (honey amber; the Barrow is a violet
`[52, 47, 68]`, the Ashfall a red-brown `[72, 49, 45]`, so it keeps the same low brightness and
sits between them). Landscape: rows of trunks as soft vertical bands in perspective, a slow
sway, drifting pollen motes, a faint hex pattern in the upper sky.
**Death animation:** `Melt`, new: the picture sags and runs down like wax, bottom rows last.

### 5.1 Commons (11)

Format: name. Look. HP. Moves. Size class (rows x cols).

1. **Hive Drone.** A fat bee with a human-hand sting, hovering. HP 22-26.
   Sting 3x3; Swarm Song: block 6 and allies +1 Strength. Opens Sting, then loops
   Sting, Sting, Song. Small 8 x 15.
2. **Pollen Moth.** A moth the size of a plate, wings dusted yellow. HP 24-28.
   Sneeze: add 1 Gnaw to discard and 1 Weak; Flutter 5x2. Small 9 x 22.
3. **Wax Effigy.** A dripping candle-person made of old comb. HP 40-46, starts with Ward 1.
   Slump 12; Reshape: block 8 and Ward 1. Alternates, Reshape first. Medium 11 x 17.
4. **Draper's Dummy.** A tailor's dummy stuck with pins and wearing a funeral coat. HP 36-42.
   Pinprick 3x4; Stitch Up: block 10 and Thorns 1. Medium 11 x 14.
5. **Scarecrow.** A coat on a pole, arms drooping, a lantern for a head. HP 38-44.
   Rustle: Frail 1 and Vulnerable 1; Jab 11. Medium 11 x 16.
6. **Rot Apple.** A bruised windfall with a mouth, rolling. HP 24-28.
   Thud 7; Ferment: block 6 and +1 Strength (it grows). Small 8 x 14.
7. **Honey Slug.** A glistening slug the colour of old amber, trailing glue. HP 48-54.
   Glob 14; Gum Up: block 8 and Vulnerable 1. Medium 8 x 24.
8. **Hornet Matron.** A tall hornet-woman in a veil, her robe one big hive. HP 34-40.
   Rally: block 6 and allies +1 Strength; Stab 9. Medium 11 x 21.
9. **Pruning Shears.** A pair of garden shears walking on its own handles. HP 30-34.
   Snip 5x3; Whet: +2 Strength. Small 8 x 22.
10. **Loom Husk.** A hollow loom with a face of warp threads. HP 50-56.
    Clack 14; Warp: Vulnerable 2 and add 1 Gnaw. Medium 11 x 22.
11. **Grafted Stump.** Two trees grown into one, walking on roots. HP 46-52.
    Root Down: block 12 and Thorns 2; Bough Swing 15. Medium 10 x 20.

### 5.2 Elites (3)

* **Hive Hulk.** A trunk-shaped hive on two legs; bees pour from its seams. HP 100-108.
  Seal the Cells: block 14 and Thorns 2; Stinging Cloud 5x4 and Weak 1; Slam 18.
  Cycle in that order. Elite 15 x 24.
* **The Shearmaster.** A tall figure of coat and cloth, a pair of shears for hands. HP 96-104.
  Measure: Vulnerable 2 and block 10; Snip 7x3; Cut to Size 20. Cycle in that order. Elite 15 x 22.
* **The Reaping Man.** A scarecrow with a scythe, grain spilling from his sleeves.
  HP 90-98, starts with Ritual 1 (it grows every turn: the sim must check this).
  Whet: block 12; Sweep 5x3; Reap 16. Order: Whet, Sweep, Reap, Sweep. Elite 15 x 25.

### 5.3 Bosses and minion

* **The Waxen Queen.** An enormous hive-queen seated in a throne of comb, a crown of candles.
  HP 200-210. Three phases like [Mother Mire][mother-mire] (a third of HP each; `phase_for`).
  Moves: Hatch: block 8 and summon a Waxling (a custom like `SUMMON_LEECH`); Sting 9 and
  Weak 1; Swarm 5x4; Royal Jelly: block 14 and +2 Strength; Honeyed Crush 22 and add 2 Gnaw,
  **every fourth turn** (`ctx.turns % 4 == 3`).
  Phase 1: Hatch (when a slot is free), else Sting. Phase 2: Sting, Swarm, Royal Jelly.
  Phase 3: Swarm and Sting, Royal Jelly one turn in three. Boss 18 x 25, boss icon 1 x 7.
  Flanked by two Hive Drones, like Mother Mire and her Leeches.
* **The Great Loom.** The drowned mill's loom grown to the size of a house, warp threads
  strung up into the dark like a harp and a shuttle the size of a coffin. Nothing sits at it:
  it weaves on its own. HP 205-215 (the Queen is 200-210; the Barrow's pair is 190-215), starts
  with Ward 1. **Two phases** (`phase_for`, change at half HP); no summons of its own.
  Moves: Cast the Shuttle 6x3; Tighten: Vulnerable 2 and Weak 1; Pull the Threads: block 12 and
  +2 Strength; Cut the Cloth 24 and add 2 Gnaw, **every fourth turn** (`ctx.turns % 4 == 3`).
  Phase 1: Shuttle, Tighten, Pull the Threads, repeating. Phase 2 (it speeds up): Shuttle,
  Shuttle, Tighten, with Cut the Cloth taking every fourth turn and Pull the Threads one turn
  in four otherwise. The top hit is 24 (Barrow range 22-24), against the Queen's 22: the Loom
  trades her minions for steady Vulnerable and Strength, so it is the *tankier*, more plodding
  fight. Boss 18 x 26, boss icon 1 x 7. Flanked by two Pruning Shears (30-34 HP each: its own
  shears), so the group is about 270 HP (the Queen's with two Drones is about 250).
* **Waxling** (minion). A candle-stub with a sting. HP 7-9. Sting 4. Small 5 x 12.
  Runs away when the Queen falls (the existing minion rule). Home biome: Orchard.

## 6. The Tidewrack (act 3, with Ferryman or Vesper; half of the act's 4 Ancients)

**Setting.** The flats at the far end of the road when the sea is out: black mud, ribs of
wrecked ferries, a drowned lighthouse with one lamp still burning, fog and gulls. The tide
comes in during a fight. **Mood.** Cold, wide, lonely and a little holy: the last crossing, and
the quiet before something large.
**Backdrop** (7.3): palette `[34, 58, 72]` (cold slate-teal, peak 72 like the Ashfall).
Landscape: low horizontal bands for water and sand with a slow tide line moving, a dim
vertical lamp column with a fading beam, ground fog.
**Death animation:** `Wash`, new: the picture is shoved sideways row by row and dissolves into
foam (`~` and `.`).

### 6.1 Commons (12)

1. **Brine Gull.** A gull with a long, hooked beak and an old man's eye. HP 24-28.
   Dive 4x3; Squall Cry: Frail 1 and block 5. Small 8 x 22.
2. **Salt Crab.** A crab the size of a door, encrusted with salt. HP 50-56.
   Pincer 8x2; Brace: block 12 and +1 Strength. Medium 8 x 24.
3. **Wrack Eel.** A long, black eel with a lantern on a stalk, coiled in kelp. HP 36-42.
   Slither: block 8 and Weak 2; Bite 14. Small 7 x 26.
4. **Drowned Lamp.** A ship's lamp drifting at head height, a pale light inside. HP 22-26.
   Lure: Vulnerable 1 and add 1 Haze; Flicker 7. Small 9 x 14.
5. **Drowned Sailor.** A sailor in a streaming coat, rope in both hands. HP 46-52.
   Rope Lash 10; Heave Ho: block 6 and +2 Strength. Medium 11 x 15.
6. **Barnacle Idol.** A stone idol wearing a shell, worshipped by nothing. HP 40-46.
   Whisper: Weak 1 and Frail 1; Crush 13. Medium 10 x 16.
7. **Fog Widow.** A tall woman made of mist and veils, hands too long. HP 42-48.
   Veil: block 10 and Weak 2; Embrace 17. Medium 11 x 14.
8. **Anchor Brute.** A hulking figure dragging an anchor on a chain. HP 58-64.
   Haul 17; Wind Chain: block 14 and +1 Strength. Medium 11 x 22.
9. **Glim Jelly.** A glassy jellyfish stranded on the sand, still glowing. HP 28-34.
   Sting 5x2; Glow: add 2 Haze. Small 8 x 16.
10. **Mud Skipper.** A fish with legs, hopping from pool to pool. HP 20-24.
    Skitter 5x2; Splash: block 4 and Vulnerable 1. Small 7 x 14.
11. **Drowned Pilot.** A pilot in a cap, a boathook for an arm, a chart in his chest.
    HP 44-50. Chart a Course: Vulnerable 2 and Frail 1; Boathook 14. Medium 11 x 14.
12. **Shell Priest.** A hooded figure in a nautilus shell, chanting. HP 46-52, starts with
    Ward 1. Tide Prayer: +1 Ritual; Smite 10. Medium 10 x 14.

### 6.2 Elites (3)

* **Wreckmaw.** The hull of a whale-boat, jaws of ribs, kelp for a beard. HP 140-150.
  Close Hull: block 16 and Thorns 2; Brine Spray 6x3 and Weak 1; Keel Haul 21 and Frail 1.
  Order: Close Hull, Spray, Keel Haul. Elite 15 x 27.
* **The Drowned Beacon.** A lighthouse lantern on legs, a cold beam from its single eye.
  HP 134-144. Dim: block 14 and Frail 2; Sweep 6x4; Beam 26 and add 2 Haze.
  Order: Dim, Sweep, Beam. Elite 15 x 21.
* **The Salt Wife.** A bride of salt, tall, cracking, a long veil trailing in the water.
  HP 128-138. Rime: block 12 and Thorns 3; Salt the Earth: Vulnerable 2 and Weak 1; Lash 22.
  Order: Rime, Salt the Earth, Lash. Elite 15 x 20.

### 6.3 Bosses

* **The Black Tide.** A wall of black water rising out of the flats, ship timbers and drowned
  faces turning in it. HP 270-280, three phases, no summons (the gull flank is the group's).
  Wash 8x3; Riptide 5x4 and Frail 1; Undertow: block 18 and +2 Strength; Drown 31 and add 3
  Haze, **every fourth turn**. Phase 1: Wash and Undertow, Riptide now and then. Phase 2: Wash,
  Riptide, Undertow. Phase 3: Riptide and Wash, Undertow one turn in three. Boss 18 x 27, boss
  icon 1 x 7. Flanked by two Brine Gulls.
* **The Drowned Admiral.** A towering corpse in a barnacled admiral's coat, standing at the
  tilted wheel of a half-sunk flagship that is also his lower body; a ghost-lamp burns in his
  chest and the rigging hangs off him like hair. HP 275-285 (the Black Tide is 270-280; the
  Ashfall's pair is 260-285). **Two phases** (`phase_for`, change at half HP, "the flagship
  founders"); no summons. Moves: Broadside 7x4; Boarding Hook 20 and Vulnerable 2; Hoist the
  Colours: block 16 and +2 Strength; Scuttle 32 and add 3 Haze, **every fourth turn**.
  Phase 1: Broadside, Boarding Hook, Hoist the Colours, repeating. Phase 2: Broadside and
  Boarding Hook alternate, Hoist the Colours one turn in three, Scuttle every fourth. Top hit
  32 (Ashfall range 29-32; the Tide's Drown is 31). Where the Tide is a wall of damage, the
  Admiral is the *attrition* fight: the Hook's Vulnerable makes the Broadside hurt. Boss 18 x 25,
  boss icon 1 x 7. Flanked by two Drowned Lamps (22-26 HP each), so the group is about 330 HP
  (the Tide with two Gulls is about 325).

## 7. Encounters and flavour

### 7.1 The Hollow Orchard

* **Easy** (floors 1 to 3): Drone Pair (Drone, Drone); Windfall (Rot Apple x3);
  Moth and Dummy (Pollen Moth, Draper's Dummy).
* **Normal** (8): Honey Trap (Slug, Drone, Drone); Matron's Court (Drone, Matron, Drone);
  Scarecrow Row (Scarecrow, Pollen Moth, Scarecrow); Mill Floor (Loom Husk, Draper's Dummy);
  Effigy Rite (Effigy, Effigy, Pollen Moth); Pruning Time (Shears, Shears, Stump);
  Bad Harvest (Rot Apple, Stump, Rot Apple); Pinned (Dummy, Dummy, Scarecrow).
* **Elite** (3): The Hive Hulk; The Shearmaster; The Reaping Man.
* **Boss** (2): The Waxen Queen: Drone, Queen, Drone; The Great Loom: Shears, Loom, Shears.

All 11 commons appear in at least one normal group. Sums are about the same as the Barrow's
(roughly 110 to 150 HP a group).

### 7.2 The Tidewrack

* **Easy** (3): Gull Pair (Gull, Gull); Skipper Run (Skipper x3); Lamp and Skipper
  (Drowned Lamp, Skipper).
* **Normal** (9): Gull Flock (Gull, Gull, Lamp); Crab Wall (Crab, Jelly, Crab);
  Eel Pit (Eel, Eel, Skipper); Press Gang (Sailor, Brute, Sailor); Idol Shrine
  (Priest, Idol, Priest); Fog Bank (Widow, Pilot, Jelly); Wrecker's Dock (Brute, Lamp, Skipper);
  Salt Choir (Priest, Widow); Low Tide (Idol, Skipper, Skipper).
* **Elite** (3): Wreckmaw; The Drowned Beacon; The Salt Wife.
* **Boss** (2): The Black Tide: Gull, Tide, Gull; The Drowned Admiral: Lamp, Admiral, Lamp.

All 12 commons appear. Sums stay near the Ashfall's (roughly 100 to 150 HP a group; Press Gang is
the heaviest at about 155 and may need a trim).

### 7.3 Backdrop, death animation and texts

* `backdrop.rs`: `draw(f, body, biome, clock)` instead of `act`. Two new functions
  `orchard(x, y, time)` and `tidewrack(x, y, time)` returning 0..1 brightness like `mire`,
  `barrow` and `ashfall`, plus the two palettes above. The caller passes `run.biome()`.
* `anim/death.rs`: `match kind.home()` becomes a match on the biome; add `Melt` and `Wash`.
* `middle/text.rs`: `defeat_line` ("The Mire claims another.") and the boss line become
  `Biome` methods: Barrow "The Barrow keeps another.", Ashfall "The Ashfall takes another.",
  Orchard "The Orchard was patient with you.", Tidewrack "The tide comes in on another.".
  `heading.rs` ("the Mire loosens its grip for good") reads the last act's biome. The title
  and `new_run.rs` text ("who walks the Mire") stay: they name the whole game.
* **Events.** Three event texts name the Mire (Mirror Pool, Pale Tithe, Lost and Found). Events
  are not tied to an act today and I would keep them that way: replace the word by the biome's
  short name through one `{place}` field (S). No biome-only events in this draft.
* **Shop and rest.** Today neither has any biome flavour, so nothing has to match. Optional,
  one line each per biome for the heading (Orchard: "The shop is a beekeeper's stall";
  Tidewrack: "A fire in a hull, the tide turned back for one night"), after the rest is done.

## 8. Work breakdown

Effort: S under an hour, M a few hours, L most of a day (one agent).

### 8.1 Phases and who owns which files

**Phase 0 (one agent, S): the fixture and the stubs.**
Owns `crates/core/tests/data/` only. Saves a real V1 three-act log and writes the test that
replays it (section 3.5). Must land first.

**Phase 1 (one agent, L, blocking): the skeleton.** Owns every *shared registry* so that nobody
else edits them: `ancient/mod.rs`, `ancient/biome.rs`, `seed.rs`, `run.rs`, `run/record.rs`,
`enemy/mod.rs`, `encounter/mod.rs`, `tui/art/enemies.rs`, `tui/widgets.rs` (`enemy_palette`) and
`middle/save.rs`.
* `Biome`, `RunRules`, `Stream::Ancient`, `Ancient::pool/draw/biome`, `Run.rules`, biome-keyed
  encounter pools, `home()` -> `Biome`. The three old biomes behave exactly as now (V1 and the
  old pools: the new ones are not reachable yet).
* Pre-registers all 34 new `EnemyKind`s and 33 new `EncounterId`s with **stub files** (a placeholder
  that compiles and passes the pool tests), the `enemies.rs` name map and a placeholder palette
  per kind. Then phase 2 agents only edit their own new files and never the registries.
* Fixes the tests that assume act 2 = Barrow (`run/tests.rs`, `ancient/tests.rs`,
  `quick/tests.rs`, harness goldens) with V1 or `force_ancient`.
* Does not touch the GUI: `crates/gui/src/enemy_art.rs` reads `kind.home().act()`. `Biome` keeps
  an `act()` method on purpose, so that call may compile unchanged; check it, tell the owner.

**Phase 2 (parallel, after phase 1):**

* **A**, Orchard enemy and encounter code (L): 11 commons, 3 elites, 2 bosses (Queen, Loom),
  Waxling, the Queen's summon custom, the Loom's two phases, 16 encounters. Owns only its new
  files in `core/src/enemy/` and `core/src/encounter/`.
* **B**, Tidewrack enemy and encounter code (L): 12 commons, 3 elites, 2 bosses (Tide, Admiral),
  17 encounters. Same ownership rule, its own new files.
* **C**, Orchard sprites (L): 17 enemy files and the two boss map icons, with animations. Owns
  the new `art/data/enemies/*.toml` and `art/data/bosses/waxen_queen.toml` and
  `great_loom.toml`.
* **D**, Tidewrack sprites (L): 17 enemy files and the two boss icons; commons first, bosses
  last. Owns its new files in the same directories.
* **E**, backdrop (`orchard`, `tidewrack`), the `Melt` and `Wash` death animations and their
  tests (M). Owns `tui/view/backdrop.rs` and `tui/anim/death.rs`.
* **F**, library (M): biome labels and filters in the Enemies and Encounters tabs, `found_in`,
  the Ancients tab "Act N, Biome", tests. Owns `middle/library.rs`,
  `middle/session/library_screen.rs`, `tui/view/library.rs` and their tests.
* **G**, text (S): the `Biome` lines, `{place}` in three events, the heading, shop and rest
  flavour. Owns `middle/text.rs`, `middle/session/heading.rs` and the three event files.

Sprite agents can be split further (commons / elites and the two bosses) at 2 per biome: they
need only the name, look, size and move list in sections 5 and 6, and they follow [art.md][art] (frames
`idle`, `hit`, `sway`, `attack`, generated animations from `scripts/enemy-art`, the colour
layer, `sprite_preview --moves`). Because the sprites are standalone TOML files nothing
collides. Agents A and B work in their own files and hand the final numbers to C and D if a
move changes.

**Phase 3 (serial, after the ancient agents land, M):**
* Phase 1 agent again: fill the real palettes in `widgets.rs`, point `enemies.rs` at the real
  sprites, delete stubs, and **turn the pools on** (add the Ancients as they exist). Until a new
  Ancient exists the new biomes can be reached only by a dev override: a hidden
  `GLOAM_ANCIENT=<short>` read by the draw in debug builds (S; open question 8).
* Simulation pass with the harness bots: win rate by biome and Ancient, check the Reaping Man's
  Ritual, Press Gang, the Queen's Crush, the Loom's Gnaw load and the Admiral's Haze. Update
  `docs/balance/` after (not in this draft).
* Docs: `docs/enemies.md` (two new sections), `docs/ancients.md` ("each act has its own ancient,
  in a fixed order" becomes the pool table), `docs/map.md` ("the next ancient"),
  `docs/playing.md`, `docs/art.md` (nothing new except the new ids), `docs/architecture.md`
  (Biome).

### 8.2 Tests to add

* Every `EncounterId` is in exactly one biome pool, every pool is non-empty, easy groups are
  not in the normal pools (the existing pool test, per biome).
* Every `EnemyKind` has a home biome, and every enemy has a sprite file (extend the existing
  check; the stubs must be gone at the end).
* The draw is deterministic: same seed, same Ancient; different seeds reach all three Ancients of
  act 2 and all four of act 3 in a few hundred seeds; each is drawn about equally (a tolerance
  on 1/3 and 1/4); the Ashfall and Tidewrack come out about 50/50 over many seeds.
* V1 rules give Orrin, Sethe, Ashweather for acts 1 to 3, and the stored V1 log replays.
* A V2 run's log replays (`replay_tests.rs`), including a run that goes to the Orchard and to
  the Tidewrack (`force_ancient` for the two).
* Library: every biome appears in the filters, the Ancients tab shows 8 rows with their act and
  place, `found_in` names the right biome. `library/tests.rs` currently counts elites with
  `if a == Gravewarden { 4 } else { 3 }`: it keys on biome now.
* `Biome::act()` agrees with the pool table for every Ancient.

## 9. Lean cut (if 34 new enemies is too many)

* Orchard to 8 commons (drop Rot Apple, Grafted Stump and Honey Slug) and the Tidewrack to 9
  (drop Mud Skipper, Glim Jelly, Barnacle Idol), 3 elites each, two bosses each: 28 enemies
  (Orchard 8 + 3 + 2 + Waxling = 14, Tidewrack 9 + 3 + 2 = 14). The encounter tables shrink to
  6 normal and 2 easy groups each. Pruning Shears and Drowned Lamp must stay: they flank the
  second bosses. Rewrite the groups that named a dropped enemy.
* Ship the Orchard first (Marrow and Tamsin exist as drafts), the Tidewrack second.

## 10. Open questions

1. **Almoner and Ferryman placement.** **Decided.** The Almoner moves to the **Ashfall** (act 3),
   the Ferryman stays in the **Tidewrack** (act 3); see 3.2 for why. Act 2 becomes Sethe (Barrow)
   against Marrow and Tamsin (Orchard).
2. **Act-3 pool weights:** **Decided.** Equal per Ancient, no weights. With the Almoner in the
   Ashfall, act 3 is 50/50 (Ashweather, Almoner / Ferryman, Vesper). Act 2 is now 33/67
   (Barrow/Orchard): a 9th Ancient in the Barrow would make it 50/50 and is the one remaining
   fix.
3. **A second Ancient in act 1**, also leading to the Mire (Vesper or Almoner would fit)? It adds
   variety but the first act would stop being identical for every new run.
4. **Should the player ever choose?** Draw one Ancient, or show two at the act's door ("two
   roads") and let the player pick? Drawing is what I designed; picking is a bigger UI change.
5. **One boss per new biome or two?** **Decided: two**, like the old biomes (`bosses()` is a
   list). The Orchard has the Waxen Queen and the Great Loom, the Tidewrack the Black Tide and
   the Drowned Admiral (sections 5.3 and 6.3). The Mire is unchanged.
6. **Ancient names and places.** "The Hollow Orchard" and "The Tidewrack" are working names (the
   Beekeeper draft suggested "The Hollow Apiary", the Seamstress "The Hemline"; here those become
   a corner of the orchard). Keep, or rename?
7. **Rules in the log codec header** (self-describing exports, `CODEC_VERSION = 2`) or only on
   the stored summary (my pick)?
8. **A dev override** (`GLOAM_ANCIENT` in debug builds) so the biomes can be played before the
   new Ancients are built: allowed?
9. **`crates/gui`** reads `kind.home().act()`. I did not touch it. Who owns the fix?
10. **Reaping Man's Ritual** and Press Gang are my two likely balance outliers; accept them for
    the first pass and tune in the simulation?

[beekeeper]:  ancients/beekeeper.md
[seamstress]: ancients/seamstress.md
[vesper]:     ancients/vesper.md
[ferryman]:   ancients/ferryman.md
[almoner]:    ancients/almoner.md
[art]:        art.md
[mother-mire]: ../crates/core/src/enemy/mother_mire.rs
