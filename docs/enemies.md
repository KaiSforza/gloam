# Gloam: Enemies

Act 1 is "The Mire". Later acts repeat the same content for now. All enemies and groups
are built in `gloam-core`; names and numbers are still placeholders and can change.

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

125-135 HP, flanked by two Leeches.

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

## Engine features these cover

Single and multi-hit attacks, block, buffs and debuffs, buffs on allies, status cards,
card theft and return, scaling (Ritual), Thorns, spawning into empty slots, splitting on
death, linked enemies (enrage), phases, and a periodic telegraphed attack.
