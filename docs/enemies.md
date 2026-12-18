# Gloam: Enemies

Act 1 is "The Mire". Later acts repeat the same content for now. All enemies and groups
are built in `gloam-core`; names and numbers are still placeholders and can change.

## Normal enemies

| Enemy          | HP    | Moves                              | What it tests           |
| -------------- | ----- | ---------------------------------- | ----------------------- |
| Mire Leech     | 11-15 | Bite, Latch (hit + Weak)           | Intent, debuffs         |
| Bog Wisp       | 8-11  | Flicker (block), Zap (hit)         | Block + intent          |
| Rot Hound      | 28-32 | Lunge x2, Howl (Vuln + Str)        | Multi-hit, buffs        |
| Lantern Toad   | 22-26 | Croak (Block, allies +2 Str), Slam | Buffs on allies         |
| Cinder Moth    | 14-18 | Dust (adds a Burn card), Swoop     | Status cards            |
| Hollow Pilgrim | 40-46 | Chant (Ritual 2), Strike           | Scaling                 |
| Spore Cluster  | 9-12  | Puff (Weak), Burst (hit)           | Spawn on death          |
| Sporeling      | 4-6   | Nibble                             | What the cluster leaves |
| Gutter Rat     | 6-9   | Nibble, Steal (hit + takes a card) | Card theft              |

- **Lantern Toad:** Croak gives every *other* living enemy 2 Strength and the toad 6
  Block. It never croaks twice in a row.
- **Cinder Moth:** Dust shuffles a Burn into your discard pile. Burn is unplayable and
  costs 2 HP if it is still in your hand when your turn ends. Discarding it in time
  (Fade, Shuffle Step, ...) is the answer.
- **Hollow Pilgrim:** Chant gives it **Ritual 2**: at the end of each of its turns it
  gains 2 Strength. Its Strikes go 8, 10, 12, ... so kill it early.
- **Spore Cluster:** when it dies, a Sporeling takes its place (a new enemy in the same
  slot). The fight isn't won until the Sporeling is gone too. It appears after the
  attack that killed the cluster is finished, so a multi-hit card doesn't spill onto it.
- **Gutter Rat:** Steal takes a random card out of your draw pile (your hand is already
  gone when enemies act). It holds the card and steals only once. **Kill the rat and the
  card goes to your discard pile.**

## Groups

One encounter is one group, fought together. At most 3 enemies, so they fit the stage.

| Group                | Kind   | Enemies                                   |
| -------------------- | ------ | ----------------------------------------- |
| Leech Pair           | normal | 2 Mire Leeches                            |
| Wisp Swarm           | normal | 3 Bog Wisps                               |
| Hound and Wisp       | normal | Rot Hound + Bog Wisp                      |
| Toad and Hound       | normal | Lantern Toad + Rot Hound                  |
| Spore Garden         | normal | Spore Cluster, Cinder Moth, Spore Cluster |
| Pilgrims' Procession | normal | Gutter Rat, Hollow Pilgrim, Gutter Rat    |
| The Drowned Warden   | elite  | The Drowned Warden, alone                 |
| Twin Bells           | elite  | 2 Twin Bells                              |
| Mother Mire          | boss   | Mire Leech, Mother Mire, Mire Leech       |

## Elites

| Elite          | HP     | Moves                                   |
| -------------- | ------ | --------------------------------------- |
| Drowned Warden | 92-100 | Guard (14 Block, +2 Thorns), Smash (17) |
| Twin Bell      | 34-38  | Toll (hit), Clang (Block + Frail)       |

- **Drowned Warden:** alternates Guard and Smash, starting with Guard. Every Guard adds
  2 **Thorns**: whenever you attack it, you take that much damage per hit, and Block
  doesn't help. Poison doesn't set Thorns off. Many small hits are a bad idea here.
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
