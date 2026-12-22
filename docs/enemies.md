


# Gloam: Enemies

Act 1 is the Mire, act 2 the Barrow and act 3 the Ashfall (see Acts below). The tables up
to the end of the Mother Mire section are act 1. All enemies and groups are built in
`gloam-core`; names and numbers are still placeholders and can change.

## Normal enemies

| Enemy          | HP    | Moves                               | What it tests           |
| -------------- | ----- | ----------------------------------- | ----------------------- |
| Mire Leech     | 11-15 | Bite, Latch (hit + Weak)            | Intent, debuffs         |
| Bog Wisp       | 8-11  | Flicker (block), Zap (hit)          | Block + intent          |
| Rot Hound      | 28-32 | Lunge x2, Howl (Vuln + Str)         | Multi-hit, buffs        |
| Lantern Toad   | 22-26 | Croak (Block, allies +1 Str), Slam  | Buffs on allies         |
| Cinder Moth    | 14-18 | Dust (adds a Burn card), Swoop      | Status cards            |
| Hollow Pilgrim | 36-42 | Chant (Ritual 1), Strike            | Scaling                 |
| Spore Cluster  | 9-12  | Puff (Weak), Burst (hit)            | Spawn on death          |
| Sporeling      | 4-6   | Nibble                              | What the cluster leaves |
| Gutter Rat     | 6-9   | Nibble, Steal (hit + takes a card)  | Card theft              |
| Marsh Crawler  | 24-28 | Gnaw (7), Spit (2 + Vulnerable)     | Vulnerable on you       |
| Candle Wraith  | 18-22 | Hex (4 Block + Frail), Rake (3 x2)  | Frail, multi-hit        |
| Tallow Brute   | 38-44 | Cleave (11), Roar (8 Block, +1 Str) | A big hitter            |
| Mire Midge     | 6-9   | Sting (3), Drone (Weak)             | Crowds of four          |
| Reed Shade     | 13-17 | Lash (6), Snare (3 + Weak)          | Ward 1 from the start   |

- **Lantern Toad:** Croak gives every *other* living enemy 1 Strength and the toad 6
  Block. It never croaks twice in a row.
- **Cinder Moth:** Dust shuffles a Burn into your discard pile. Burn is unplayable and
  costs 2 HP if it is still in your hand when your turn ends. Discarding it in time
  (Fade, Shuffle Step, ...) is the answer.
- **Hollow Pilgrim:** Chant gives it **Ritual 1**: at the end of each of its turns it
  gains 1 Strength. Its Strikes go 5, 6, 7, ... so kill it early.
- **Spore Cluster:** when it dies, **two** Sporelings appear: one where it stood and one
  in another empty place, or in a new place at the end of the line if the field has room
  (at most 4 enemies at once). The fight isn't won until they are gone too. They appear
  after the attack that killed the cluster is finished, so a multi-hit card doesn't
  spill onto them.
- **Minions:** an enemy brought in by a *Summon* move (Mother Mire's Leeches) is a minion.
  When the last enemy that isn't a minion falls, the minions run away and you win the
  fight. They don't count as kills. The Leeches she starts with, and the Sporelings a
  cluster leaves, are not minions. A minion carries a **Minion** label on its status row
  (hover it for the rules); it can't be removed. Killing one gives nothing to Reaper's
  Tally.
- **Sizes:** normal enemies are six lines tall, elites seven, and the boss eight. They
  all stand on the same ground line.
- **Stunned:** anything that spawns (Sporelings, Mother Mire's Leeches) is **Stunned** and
  skips its first turn; the icon shows it, and it is gone by your next turn.
- **Marsh Crawler:** Spit hits for 2 and leaves you Vulnerable for a turn, so the Gnaw
  that follows hits for half again as much.
- **Candle Wraith:** Hex gives it Block and makes you Frail (25% less Block from you).
- **Tallow Brute:** Cleave, Cleave, Roar, repeating. Each Roar adds 1 Strength.
- **Mire Midges:** frail and everywhere. Area attacks shine; Weak from Drone blunts you.
- **Gutter Rat:** Steal takes a random card out of your draw pile (your hand is already
  gone when enemies act). It holds the card and steals only once. **Kill the rat and the
  card goes to your discard pile.**

## Groups

One encounter is one group, fought together. At most 4 enemies on the field.

The first three floors of every act only have **easy** groups (the Kind column). They
are small, and they are not in the pool for the rest of the act, so a fight on floor 4 or
later is never one of them. The Lantern Toad and the Rot Hound are never in the same
group: the Toad's Strength on a multi-hit Hound was too dangerous.

| Group                | Kind   | Enemies                                     |
| -------------------- | ------ | ------------------------------------------- |
| Leech Pair           | easy   | 2 Mire Leeches                              |
| Wisp Swarm           | easy   | 3 Bog Wisps                                 |
| Hound and Wisp       | easy   | Rot Hound + Bog Wisp                        |
| Toad and Wisp        | normal | Lantern Toad + Bog Wisp                     |
| Hound and Leeches    | normal | Mire Leech, Rot Hound, Mire Leech           |
| Spore Garden         | normal | Spore Cluster, Cinder Moth, Spore Cluster   |
| Pilgrims' Procession | normal | Gutter Rat, Hollow Pilgrim, Gutter Rat      |
| Crawler and Wraith   | normal | Marsh Crawler + Candle Wraith               |
| Midge Cloud          | easy   | 4 Mire Midges                               |
| Brute and Midges     | normal | Mire Midge, Tallow Brute, Mire Midge        |
| Wraith Vigil         | normal | Candle Wraith, Marsh Crawler, Candle Wraith |
| Shade and Wisp       | normal | Reed Shade + Bog Wisp                       |
| The Drowned Warden   | elite  | The Drowned Warden, alone                   |
| Twin Bells           | elite  | 2 Twin Bells                                |
| The Hexed Stag       | elite  | The Hexed Stag, alone                       |
| Mother Mire          | boss   | Mire Leech, Mother Mire, Mire Leech         |

## Elites

| Elite          | HP    | Moves                                                   |
| -------------- | ----- | ------------------------------------------------------- |
| Drowned Warden | 84-92 | Guard (10 Block, +1 Thorns), Smash (15)                 |
| Twin Bell      | 34-38 | Toll (hit), Clang (Block + Frail)                       |
| Hexed Stag     | 62-68 | Bellow (+2 Str, Vuln), Gore (15), Charge (8 x2 + Block) |

- **Drowned Warden:** alternates Guard and Smash, starting with Guard. Every Guard adds
  1 **Thorns**: whenever you attack it, you take that much damage per hit (Block
  soaks it up first). Poison doesn't set Thorns off. Many small hits are a bad idea here.
- **Hexed Stag:** a fixed cycle: Bellow (+2 Strength, you become Vulnerable), Gore,
  Charge, and again. The intent shows each step a turn early.
- **Twin Bells:** two of the same enemy. When one dies the other **enrages** and gains
  2 Strength, so killing one first isn't free. Killing both at once is ideal.

## Boss: Mother Mire

100-108 HP, flanked by two Leeches.

| Move   | What it does                                            |
| ------ | ------------------------------------------------------- |
| Lash   | 7 damage                                                |
| Summon | 6 Block, and a Mire Leech takes an empty slot           |
| Frenzy | 5 damage 3 times                                        |
| Crush  | 20 damage and drain 1 of your Strength (can go below 0) |

- **Crush every fourth move**, always, so the intent shows it a turn early. It is the
  only way she drains Strength, so negative Strength stays rare.
- **Three phases**, by HP: above two thirds, above one third, then below. Each time she
  enters a new phase she gains 2 Strength and the log announces it.
  - Phase 1: Lash, and Summon whenever a slot is empty.
  - Phase 2: Lash and Frenzy.
  - Phase 3: mostly Frenzy.
- A summoned Leech can't act in the phase it appears in.


## Acts

Each act belongs to one ancient, and the order is fixed. Each ancient has its own
enemies, and each act is harder than the one before. Fights are picked from the pool of
the act you are in, and the boss at the end of the act is one of that ancient's two. The
Library says which fights an enemy turns up in.

| Act | Ancient               | Place       | Bosses                            |
| --- | --------------------- | ----------- | --------------------------------- |
| 1   | Orrin the Lamplighter | The Mire    | Mother Mire, The Lampwright       |
| 2   | Sethe, Gravewarden    | The Barrow  | The Sexton, The Cairn King        |
| 3   | Mother Ashweather     | The Ashfall | The Ashen Tempest, The Slag Titan |

## Act 2: The Barrow

| Enemy          | HP      | Moves                                                       |
| -------------- | ------- | ----------------------------------------------------------- |
| Grave Digger   | 40-46   | Chop (9), Bury (8 Block + Gnaw), Heave (14)                 |
| Shroud Widow   | 32-36   | Spin Web (Weak 2 + Frail 1), Bite (6 x2)                    |
| Cairn Crawler  | 44-50   | Harden (10 Block, +1 Thorns), Heave (13)                    |
| Wake Mourner   | 28-32   | Wail (allies +1 Str, you Weak), Strike (8)                  |
| Ossuary Knight | 100-110 | Raise Shield (16 Block, +2 Str), Cleave (18), Flurry (6 x3) |
| The Mortsafe   | 96-104  | Lock (10 Block, +2 Ward), Rattle (6 x3), Crush (20)         |
| Pallbearer     | 52-58   | Dirge (8 Block, allies +1 Str), Heave (14)                  |
| The Sexton     | 190-200 | Tithe (7), Knell, Dig, Scythe (4 x3), Interment (24)        |

- **Grave Digger:** Chop, Bury, Heave, repeating. Gnaw is unplayable junk that deals 3
  damage (Block soaks it) if it is still in your hand when your turn ends.
- **Cairn Crawler:** every Harden adds 1 Thorns that stays for the fight. With the Cairn
  King, the second Crawler opens with Heave, so only one Crawler heaves on Entomb turn.
- **Wake Mourner:** Wail strengthens its allies. It is the one to kill first.
- **Pallbearers:** two of them. Each Dirge hardens and strengthens the other.
- **Reed Shade and Glass Golem:** these two begin the fight with a **Ward** (1 and 2): the
  first hits from your cards or Mush do 1 damage each, so open with cheap hits. The Glass
  Golem mends one Ward back on every third move. Both come in small groups (two).
- **Ossuary Knight:** a fixed cycle: Raise Shield, Cleave, Flurry.
- **The Mortsafe:** a fixed cycle: Lock, Rattle, Crush. Lock gives it **Ward 2**: the
  next two hits from your cards or Mush do only 1 damage each, and each hit uses up one
  Ward. So a big hit into a Ward is wasted: pop it with cheap hits first (Cut, Stem, Mush
  Jab) and then hit hard. Every hit of a multi-hit card uses a Ward up. Poison, Thorns and
  relic damage are not hits and ignore it. It comes back every third move.
- **Resting elites:** for now the Pallbearers are left out of the draw for the Barrow's
  elite fights (they are still in the library), so that the Mortsafe turns up one fight
  in three while it is being tried.
- **The Sexton** (boss, flanked by two Wake Mourners): every cycle of four moves has
  Interment (24, no Frail) fourth, and Dig (14 Block, +2 Strength) third, except in the
  second cycle of every sixteen turns, which has no Dig (3 Digs in 4 cycles, so +4
  Strength by turn 12 instead of +6). He has three
  phases like Mother Mire (+2 Strength each time). Tithe adds a Gnaw; Knell is 14 Block
  and Weak 1.
  - Phase 1: Tithe and Knell, then Dig and Interment.
  - Phase 2: Tithe and Scythe, then Dig and Interment.
  - Phase 3: mostly Scythe, with Dig and Interment on the same beat.

| Group              | Kind   | Enemies                                   |
| ------------------ | ------ | ----------------------------------------- |
| Sheet and Penitent | easy   | Winding Sheet + Hollow Penitent           |
| Graveside          | easy   | Grave Digger + Wake Mourner               |
| Widows' Web        | normal | Shroud Widow, Shroud Widow, Grave Digger  |
| Cairn Garden       | normal | Cairn Crawler + Shroud Widow              |
| Funeral Procession | normal | Wake Mourner, Cairn Crawler, Wake Mourner |
| Barrow Watch       | normal | Grave Digger, Cairn Crawler, Grave Digger |
| Ossuary Knight     | elite  | Ossuary Knight, alone                     |
| The Mortsafe       | elite  | The Mortsafe, alone                       |
| Pallbearers        | elite  | 2 Pallbearers                             |
| The Sexton's Wake  | boss   | Wake Mourner, The Sexton, Wake Mourner    |

## Act 3: The Ashfall

| Enemy             | HP      | Moves                                                  |
| ----------------- | ------- | ------------------------------------------------------ |
| Soot Sprite       | 20-24   | Flit (5 x2), Smudge (adds Haze)                        |
| Hail Wisp         | 30-36   | Chill (8 Block + Frail 2), Pelt (4 x3)                 |
| Cinder Hound      | 46-52   | Howl (+2 Str, adds Burn), Bite (9 x2)                  |
| Ash Wretch        | 52-58   | Cough (Frail 2), Lash (16), Smother (Block + Haze)     |
| Thunderhead       | 130-140 | Gather Storm (+2 Str), Downpour (5 x4), Lightning (28) |
| Cinder Colossus   | 150-160 | Stoke (+3 Thorns), Embers (8 + Burn), Stomp (20)       |
| The Ashen Tempest | 260-270 | Gust (7 x3), Hail (5 x4), Surge (18 Block), Eye (32)   |

- **Soot Sprite:** small, but they come four at a time. Smudge adds a Haze (Ethereal
  junk).
- **Ash Wretch:** a fixed cycle: Cough (Frail 2), Lash, Smother.
- **Cinder Colossus:** every Stoke adds 3 Thorns that stay for the fight.
- **The Ashen Tempest** (boss, flanked by two Soot Sprites): the Eye lands every
  fourth move, and she has three phases (+3 Strength each time).
  - Phase 1: Gust and Surge.
  - Phase 2: Gust and Hail.
  - Phase 3: mostly Hail.

| Group             | Kind   | Enemies                                     |
| ----------------- | ------ | ------------------------------------------- |
| Sprite Pair       | easy   | 2 Soot Sprites                              |
| Imp and Wisp      | easy   | Ember Imp + Hail Wisp                       |
| Sprites and Imp   | easy   | Soot Sprite, Ember Imp, Soot Sprite         |
| Ashfall           | normal | 4 Soot Sprites                              |
| Hailstorm         | normal | Hail Wisp, Hail Wisp, Cinder Hound          |
| Cinder Pack       | normal | Cinder Hound, Cinder Hound, Soot Sprite     |
| Wretched Drift    | normal | Ash Wretch, Soot Sprite, Ash Wretch         |
| Storm Front       | normal | Hail Wisp, Cinder Hound, Ash Wretch         |
| Thunderhead       | elite  | Thunderhead, alone                          |
| Cinder Colossus   | elite  | Cinder Colossus, alone                      |
| The Ashen Tempest | boss   | Soot Sprite, The Ashen Tempest, Soot Sprite |

## More of each place

Every place has 10 or more normal enemies, 3 or 4 elites (4 in the Barrow) and 2
bosses. Which of the two bosses
ends the act is decided by the seed. The first cast is above; these are the rest.

- **The Lampwright** (act 1 boss, 104-112 HP, flanked by two Bog Wisps): Snuff (8 + Weak),
  Oil Slick (8 Block + Frail), Flare (6 x3) and, every fourth move, Blaze (16 and 2
  Burn). Three phases, +2 Strength each.

The Barrow's new enemies:

| Enemy           | HP      | Moves                                                                         |
| --------------- | ------- | ----------------------------------------------------------------------------- |
| Barrow Crow     | 24-28   | Peck (4 x2), Caw (allies +1 Str, you Weak)                                    |
| Gravel Ghoul    | 42-48   | Claw (10), Gorge (+1 Str, 6 Block)                                            |
| Tomb Wight      | 36-42   | Drain (7, you lose 1 Str), Grave Chill (Vuln 2)                               |
| Coffin Mimic    | 48-54   | Snap (14), Lid Shut (12 Block, +2 Thorns)                                     |
| Bone Piper      | 30-34   | Tune (allies +1 Str, 6 Block), Shriek (5 + Frail)                             |
| Winding Sheet   | 26-30   | Wrap (Frail 2 + Weak), Smother (9)                                            |
| Hollow Penitent | 34-40   | Vow (Ritual 1), Strike (8)                                                    |
| The Reliquary   | 105-115 | Open (18 Block), Spectral Blast (8 x2), Curse (2 Doubt)                       |
| The Cairn King  | 205-215 | Crown Guard (20 Block, +1 Thorns), Decree (14), Landslide (8 x3), Entomb (22) |

The Ashfall's new enemies:

| Enemy             | HP      | Moves                                                  |
| ----------------- | ------- | ------------------------------------------------------ |
| Ember Imp         | 24-28   | Spark (6), Cackle (+1 Str, adds Burn)                  |
| Slag Beetle       | 54-60   | Armor (14 Block, +2 Thorns), Ram (16)                  |
| Gale Harrier      | 38-44   | Screech (Frail 2 + Vuln), Dive (6 x3)                  |
| Soot Hag          | 44-50   | Hex (Frail 1 + Weak 1), Claw (12)                      |
| Charred Zealot    | 48-54   | Fervor (Ritual 2), Smite (9)                           |
| Static Wisp       | 22-26   | Charge (6 Block, allies +2 Str), Zap (5 x2)            |
| Smoke Drake       | 58-64   | Smog (Weak + 2 Haze), Tail (14), Breath (9 x2)         |
| Glass Golem       | 44-50   | Splinter (5 x3), Shatter (14), Mend (8 Block, +1 Ward) |
| Obsidian Sentinel | 140-150 | Guard (+4 Thorns), Slash (22), Shatter (10 x2)         |
| The Slag Titan    | 275-285 | Molten Fist, Forge Armor, Quake (9 x3), Meltdown (29)  |

The new groups:

| Group             | Kind   | Enemies                                      |
| ----------------- | ------ | -------------------------------------------- |
| Crow Flock        | easy   | Barrow Crow, Barrow Crow, Winding Sheet      |
| Mimic Den         | normal | Coffin Mimic + Bone Piper                    |
| Ghoul Feast       | normal | Gravel Ghoul, Hollow Penitent, Gravel Ghoul  |
| Wight Hollow      | normal | Tomb Wight, Tomb Wight, Barrow Crow          |
| Burial Rites      | normal | Bone Piper, Gravel Ghoul, Winding Sheet      |
| The Reliquary     | elite  | The Reliquary, alone                         |
| The Cairn King    | boss   | Cairn Crawler, The Cairn King, Cairn Crawler |
| Imp Pack          | normal | Ember Imp, Ember Imp, Static Wisp            |
| Beetle Wall       | normal | Slag Beetle, Static Wisp, Slag Beetle        |
| Gale Flight       | normal | Gale Harrier, Gale Harrier, Ember Imp        |
| Hag's Circle      | normal | Soot Hag, Charred Zealot, Soot Hag           |
| Smokestack        | normal | Smoke Drake + Charred Zealot                 |
| Golem and Imp     | normal | Glass Golem + Ember Imp                      |
| Obsidian Sentinel | elite  | Obsidian Sentinel, alone                     |
| The Slag Titan    | boss   | Cinder Hound, The Slag Titan, Cinder Hound   |
| The Lampwright    | boss   | Bog Wisp, The Lampwright, Bog Wisp           |

The Cairn King and The Slag Titan have three phases like the other bosses (+2 Strength
each). Their big blow lands every fourth move.

The Slag Titan's Forge Armor gives 22 Block and a Surge: +3 Strength for its next move
only. The Surge shows on its status row, the intent for that move already counts it, it
is taken off again once that move is over, and a second Forge Armor renews it instead of
stacking. The +2 Strength from phases stays for the rest of the fight.

## Engine features these cover

Single and multi-hit attacks, block, buffs and debuffs, buffs on allies, status cards,
card theft and return, scaling (Ritual), Thorns, spawning into empty slots, splitting on
death, linked enemies (enrage), phases, and a periodic telegraphed attack.

## How enemies leave the stage

Each act has its own way for an enemy to die (`crates/tui/src/anim/death.rs`), chosen by
the act the enemy belongs to. Bosses get a longer, more detailed version of their act's
way.
Nothing takes more than a second and a half.

| Act | Ancient           | Way               | Enemy  | Boss    | A boss also                         |
| --- | ----------------- | ----------------- | ------ | ------- | ----------------------------------- |
| 1   | The Lamplighter   | flickers and goes | 700 ms | 1100 ms | flares up, then leaves a few embers |
| 2   | The Gravewarden   | falls to pieces   | 900 ms | 1300 ms | shakes and cracks, throws up dust   |
| 3   | Mother Ashweather | burns to ash      | 800 ms | 1200 ms | glows with embers, which rise after |

- **Flicker:** the picture gutters between whole, low and lower, and is dark between
  flickers.
- **Pieces:** the picture breaks into chunks (3 by 2 cells) that fall at their own times,
  drift sideways a little and land on the ground line as rubble, which then fades.
- **Ash:** each cell burns down on its own timer (`█ ▓ ▒ ░ ·`) and the ash drifts up and
  to the right.
- **Running away:** an enemy that flees (`EnemyFled`) does not die. It hops off to the
  right across the stage in half a second. A minion that runs when its summoner falls
  does the same.

The same enemy always dies the same way: the frames are made from the art and the
progress, with a fixed scatter. `scripts/enemy-art/death.nu` draws them as a mock-up.
