# Gloam: Relics

Target: 15 relics. 1 starter, 5 common, 3 uncommon, 2 rare, 4 boss. "Built" shows
what exists in `gloam-core` today; the rest is a sketch for review.

| Relic            | Rarity   | Effect                                         | Built |
| ---------------- | -------- | ---------------------------------------------- | ----- |
| Pale Wick        | starter  | First turn of each combat: draw 2 extra cards  | yes   |
| Marrow Bead      | common   | Heal 4 HP after winning a fight                | yes   |
| Mourning Veil    | common   | Start of your turn: gain 2 Block               | yes   |
| Heartwood        | common   | On pickup: gain 7 max HP                       | yes   |
| Quiet Bell       | common   | When your discard is reshuffled: gain 4 Block  | no    |
| Whetstone Chip   | common   | First Attack each combat deals 4 extra damage  | no    |
| Rusted Spur      | uncommon | Start of combat: gain 1 Strength               | yes   |
| Adder Fang       | uncommon | Applying Poison to an enemy applies 1 more     | yes   |
| Cutpurse's Glove | uncommon | First 0-cost card each turn: draw 1 card       | no    |
| Widow's Comb     | rare     | When a poisoned enemy dies, its Poison spreads | no    |
| Stillwater Pearl | rare     | Your Block no longer expires on your turn      | no    |
| Obsidian Crown   | boss     | Gain 1 Energy each turn. Draw 1 fewer card     | no    |
| Bloodied Banner  | boss     | Start of combat: gain 3 Strength. Max HP -12   | no    |
| Overfull Satchel | boss     | Draw 2 extra each turn. Lose 3 HP each turn    | no    |
| Chalice of Rot   | boss     | Enemies start with 4 Poison. No fight healing  | no    |

## Notes

- **Boss relics** come from boss rewards, not ancients. Each has a drawback.
- **Ancients** offer only common, uncommon and rare relics.
- **New engine hooks** the unbuilt relics need:
  - on reshuffle (Quiet Bell)
  - first Attack played in a combat (Whetstone Chip)
  - card played, with cost (Cutpurse's Glove)
  - enemy death, with its statuses (Widow's Comb)
  - skip block reset (Stillwater Pearl)
  - energy and draw modifiers (Obsidian Crown, Overfull Satchel)
  - turn-start HP loss (Overfull Satchel)
  - combat-start effects on enemies (Chalice of Rot)
  - run-level "no healing" flag (Chalice of Rot)
- **Rarity** is in the code (`RelicId::rarity`). Elites drop a random relic that is
  not starter, boss or owned: common 50, uncommon 33, rare 17. Until the rare relics
  are built, elites can only drop common and uncommon ones.

## Open questions

- Should Whetstone Chip's extra damage count Strength and Vulnerable? (Proposed: yes,
  it is added to the base damage.)
- Widow's Comb spreads to a random living enemy, or to all? (Proposed: all.)
- Should Chalice of Rot's "never heal" also block ancient heals? (Proposed: no, only
  post-fight and rest-site healing.)
