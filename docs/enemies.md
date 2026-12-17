# Gloam: Enemies

Names and numbers are placeholders and can change. Act 1 is "The Mire". "Done" shows
what exists in `gloam-core` today.

## Normal enemies

| Enemy          | HP    | Moves                           | Tests            | Done |
| -------------- | ----- | ------------------------------- | ---------------- | ---- |
| Mire Leech     | 11-15 | Bite, Latch (hit + Weak)        | Intent, debuffs  | yes  |
| Bog Wisp       | 8-11  | Flicker (block), Zap (hit)      | Block + intent   | yes  |
| Rot Hound      | 28-32 | Lunge x2, Howl (Vuln + Str)     | Multi-hit, buffs | yes  |
| Lantern Toad   | 22-26 | Croak (allies +Str), Slam       | Buffs on allies  | no   |
| Cinder Moth    | 14-18 | Dust (adds Burn card), Swoop    | Status cards     | no   |
| Hollow Pilgrim | 40-46 | Chant (grows each turn), Strike | Scaling          | no   |
| Spore Cluster  | 9-12  | Burst (splits on death)         | Spawn on death   | no   |
| Gutter Rat     | 6-9   | Nibble, Steal (takes a card)    | Card removal     | no   |

## Groups

One encounter is one group, fought together.

| Group                | Enemies                        | Done |
| -------------------- | ------------------------------ | ---- |
| Leech Pair           | 2 Mire Leeches                 | yes  |
| Wisp Swarm           | 3 Bog Wisps                    | yes  |
| Hound and Wisp       | Rot Hound + Bog Wisp           | yes  |
| Toad and Hounds      | Lantern Toad + Rot Hound       | no   |
| Spore Garden         | 2 Spore Clusters + Cinder Moth | no   |
| Pilgrims' Procession | Hollow Pilgrim + 2 Gutter Rats | no   |

## Elites

- **The Drowned Warden:** big HP, alternates Guard and Heavy Blow, gains Thorns.
- **Twin Bells:** two linked enemies. If one dies, the other enrages.

## Boss

- **Mother Mire:** three phases. She summons Leeches, drains Strength, and has a big
  telegraphed attack every 4th turn.

## Engine features these cover

Single and multi-hit attacks, block, buffs and debuffs, summons and splitting, status
cards, scaling, linked enemies, and phase changes.
