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
| Lantern Toad   | 22-26 | Croak (Block, allies +2 Str), Slam  | Buffs on allies         |
| Cinder Moth    | 14-18 | Dust (adds a Burn card), Swoop      | Status cards            |
| Hollow Pilgrim | 36-42 | Chant (Ritual 2), Strike            | Scaling                 |
| Spore Cluster  | 9-12  | Puff (Weak), Burst (hit)            | Spawn on death          |
| Sporeling      | 4-6   | Nibble                              | What the cluster leaves |
| Gutter Rat     | 6-9   | Nibble, Steal (hit + takes a card)  | Card theft              |
| Marsh Crawler  | 24-28 | Gnaw (7), Spit (2 + 3 Poison)       | Poison on you           |
| Candle Wraith  | 18-22 | Hex (6 Block + Frail), Rake (4 x2)  | Frail, multi-hit        |
| Tallow Brute   | 38-44 | Cleave (11), Roar (8 Block, +2 Str) | A big hitter            |
| Mire Midge     | 6-9   | Sting (3), Drone (Weak)             | Crowds of four          |

- **Lantern Toad:** Croak gives every *other* living enemy 2 Strength and the toad 6
  Block. It never croaks twice in a row.
- **Cinder Moth:** Dust shuffles a Burn into your discard pile. Burn is unplayable and
  costs 2 HP if it is still in your hand when your turn ends. Discarding it in time
  (Fade, Shuffle Step, ...) is the answer.
- **Hollow Pilgrim:** Chant gives it **Ritual 2**: at the end of each of its turns it
  gains 2 Strength. Its Strikes go 6, 8, 10, ... so kill it early.
- **Spore Cluster:** when it dies, **two** Sporelings appear: one where it stood and one
  in another empty place, or in a new place at the end of the line if the field has room
  (at most 4 enemies at once). The fight isn't won until they are gone too. They appear
  after the attack that killed the cluster is finished, so a multi-hit card doesn't
  spill onto them.
- **Minions:** an enemy brought in by a *Summon* move (Mother Mire's Leeches) is a minion.
  When the last enemy that isn't a minion falls, the minions run away and you win the
  fight. They don't count as kills. The Leeches she starts with, and the Sporelings a
  cluster leaves, are not minions. Hovering a minion says so.
- **Sizes:** normal enemies are six lines tall, elites seven, and the boss eight. They
  all stand on the same ground line.
- **Stunned:** anything that spawns (Sporelings, Mother Mire's Leeches) is **Stunned** and
  skips its first turn; the icon shows it, and it is gone by your next turn.
- **Marsh Crawler:** Spit puts 3 Poison on *you*. Poison hurts at the start of your turn
  and counts down by 1, so it is worth more the sooner you can cleanse or outlast it.
- **Candle Wraith:** Hex gives it Block and makes you Frail (25% less Block from you).
- **Tallow Brute:** Cleave, Cleave, Roar, repeating. Each Roar adds 2 Strength.
- **Mire Midges:** frail and everywhere. Area attacks shine; Weak from Drone blunts you.
- **Gutter Rat:** Steal takes a random card out of your draw pile (your hand is already
  gone when enemies act). It holds the card and steals only once. **Kill the rat and the
  card goes to your discard pile.**

## Groups

One encounter is one group, fought together. At most 4 enemies on the field.

| Group                | Kind   | Enemies                                     |
| -------------------- | ------ | ------------------------------------------- |
| Leech Pair           | normal | 2 Mire Leeches                              |
| Wisp Swarm           | normal | 3 Bog Wisps                                 |
| Hound and Wisp       | normal | Rot Hound + Bog Wisp                        |
| Toad and Hound       | normal | Lantern Toad + Rot Hound                    |
| Spore Garden         | normal | Spore Cluster, Cinder Moth, Spore Cluster   |
| Pilgrims' Procession | normal | Gutter Rat, Hollow Pilgrim, Gutter Rat      |
| Crawler and Wraith   | normal | Marsh Crawler + Candle Wraith               |
| Midge Cloud          | normal | 4 Mire Midges                               |
| Brute and Midges     | normal | Mire Midge, Tallow Brute, Mire Midge        |
| Wraith Vigil         | normal | Candle Wraith, Marsh Crawler, Candle Wraith |
| The Drowned Warden   | elite  | The Drowned Warden, alone                   |
| Twin Bells           | elite  | 2 Twin Bells                                |
| The Hexed Stag       | elite  | The Hexed Stag, alone                       |
| Mother Mire          | boss   | Mire Leech, Mother Mire, Mire Leech         |

## Elites

| Elite          | HP     | Moves                                                   |
| -------------- | ------ | ------------------------------------------------------- |
| Drowned Warden | 92-100 | Guard (14 Block, +2 Thorns), Smash (17)                 |
| Twin Bell      | 34-38  | Toll (hit), Clang (Block + Frail)                       |
| Hexed Stag     | 78-86  | Bellow (+3 Str, Vuln), Gore (15), Charge (8 x2 + Block) |

- **Drowned Warden:** alternates Guard and Smash, starting with Guard. Every Guard adds
  2 **Thorns**: whenever you attack it, you take that much damage per hit (Block
  soaks it up first). Poison doesn't set Thorns off. Many small hits are a bad idea here.
- **Hexed Stag:** a fixed cycle: Bellow (+3 Strength, you become Vulnerable), Gore,
  Charge, and again. The intent shows each step a turn early.
- **Twin Bells:** two of the same enemy. When one dies the other **enrages** and gains
  4 Strength, so killing one first isn't free. Killing both at once is ideal.

## Boss: Mother Mire

100-108 HP, flanked by two Leeches.

| Move   | What it does                                            |
| ------ | ------------------------------------------------------- |
| Lash   | 7 damage                                                |
| Summon | 12 Block, and a Mire Leech takes an empty slot          |
| Frenzy | 5 damage 3 times                                        |
| Crush  | 24 damage and drain 1 of your Strength (can go below 0) |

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
the act you are in, and the boss at the end of the act is that ancient's boss. The
Library says which fights an enemy turns up in.

| Act | Ancient               | Place       | Boss              |
| --- | --------------------- | ----------- | ----------------- |
| 1   | Orrin the Lamplighter | The Mire    | Mother Mire       |
| 2   | Sethe, Gravewarden    | The Barrow  | The Sexton        |
| 3   | Mother Ashweather     | The Ashfall | The Ashen Tempest |

Past act 3 (endless mode) the order starts again.

## Act 2: The Barrow

| Enemy          | HP      | Moves                                                       |
| -------------- | ------- | ----------------------------------------------------------- |
| Grave Digger   | 40-46   | Chop (9), Bury (8 Block + Gnaw), Heave (16)                 |
| Shroud Widow   | 32-36   | Spin Web (Weak 2 + Frail 1), Bite (6 x2)                    |
| Cairn Crawler  | 44-50   | Harden (10 Block, +1 Thorns), Heave (13)                    |
| Wake Mourner   | 28-32   | Wail (allies +2 Str, you Weak), Strike (8)                  |
| Ossuary Knight | 100-110 | Raise Shield (16 Block, +2 Str), Cleave (18), Flurry (6 x3) |
| Pallbearer     | 52-58   | Dirge (8 Block, allies +1 Str), Heave (14)                  |
| The Sexton     | 190-200 | Tithe, Knell, Scythe (6 x3), Interment (26)                 |

- **Grave Digger:** Chop, Bury, Heave, repeating. Gnaw is unplayable junk that costs HP if
  it is still in your hand when your turn ends.
- **Cairn Crawler:** every Harden adds 1 Thorns that stays for the fight.
- **Wake Mourner:** Wail strengthens its allies. It is the one to kill first.
- **Pallbearers:** two of them. Each Dirge hardens and strengthens the other.
- **Ossuary Knight:** a fixed cycle: Raise Shield, Cleave, Flurry.
- **The Sexton** (boss, flanked by two Wake Mourners): Interment lands every fourth
  move, and he has three phases like Mother Mire (+2 Strength each time).
  - Phase 1: Tithe and Knell.
  - Phase 2: Tithe and Scythe.
  - Phase 3: mostly Scythe.

| Group              | Kind   | Enemies                                   |
| ------------------ | ------ | ----------------------------------------- |
| Graveside          | normal | Grave Digger + Wake Mourner               |
| Widows' Web        | normal | Shroud Widow, Shroud Widow, Grave Digger  |
| Cairn Garden       | normal | Cairn Crawler + Shroud Widow              |
| Funeral Procession | normal | Wake Mourner, Cairn Crawler, Wake Mourner |
| Barrow Watch       | normal | Grave Digger, Cairn Crawler, Grave Digger |
| Ossuary Knight     | elite  | Ossuary Knight, alone                     |
| Pallbearers        | elite  | 2 Pallbearers                             |
| The Sexton's Wake  | boss   | Wake Mourner, The Sexton, Wake Mourner    |

## Act 3: The Ashfall

| Enemy             | HP      | Moves                                                  |
| ----------------- | ------- | ------------------------------------------------------ |
| Soot Sprite       | 20-24   | Flit (5 x2), Smudge (adds Haze)                        |
| Hail Wisp         | 30-36   | Chill (8 Block + Frail 2), Pelt (4 x3)                 |
| Cinder Hound      | 46-52   | Howl (+3 Str, adds Burn), Bite (9 x2)                  |
| Ash Wretch        | 52-58   | Cough (5 Poison), Lash (16), Smother (Block + Haze)    |
| Thunderhead       | 130-140 | Gather Storm (+2 Str), Downpour (5 x4), Lightning (28) |
| Cinder Colossus   | 150-160 | Stoke (+3 Thorns), Embers (8 + Burn), Stomp (20)       |
| The Ashen Tempest | 260-270 | Gust (7 x3), Hail (5 x4), Surge (18 Block), Eye (32)   |

- **Soot Sprite:** small, but they come four at a time. Smudge adds a Haze (Ethereal
  junk).
- **Ash Wretch:** a fixed cycle: Cough, Lash, Smother.
- **Cinder Colossus:** every Stoke adds 3 Thorns that stay for the fight.
- **The Ashen Tempest** (boss, flanked by two Soot Sprites): the Eye lands every
  fourth move, and she has three phases (+3 Strength each time).
  - Phase 1: Gust and Surge.
  - Phase 2: Gust and Hail.
  - Phase 3: mostly Hail.

| Group             | Kind   | Enemies                                     |
| ----------------- | ------ | ------------------------------------------- |
| Ashfall           | normal | 4 Soot Sprites                              |
| Hailstorm         | normal | Hail Wisp, Hail Wisp, Cinder Hound          |
| Cinder Pack       | normal | Cinder Hound, Cinder Hound, Soot Sprite     |
| Wretched Drift    | normal | Ash Wretch, Soot Sprite, Ash Wretch         |
| Storm Front       | normal | Hail Wisp, Cinder Hound, Ash Wretch         |
| Thunderhead       | elite  | Thunderhead, alone                          |
| Cinder Colossus   | elite  | Cinder Colossus, alone                      |
| The Ashen Tempest | boss   | Soot Sprite, The Ashen Tempest, Soot Sprite |

## Engine features these cover

Single and multi-hit attacks, block, buffs and debuffs, buffs on allies, status cards,
card theft and return, scaling (Ritual), Thorns, spawning into empty slots, splitting on
death, linked enemies (enrage), phases, and a periodic telegraphed attack.
