# Incense

One-use items carried from fight to fight. You hold up to **3**, and the slots start
empty. Each one is gone for the rest of the run once it is used.

## Using them

- **Burned**: the incense works on everything it reaches (you, all enemies, your side,
  everyone). Only in a fight, on your turn.
- **Thrown**: aimed at one enemy, or at your ally Mush. Same timing.
- **Discarded**: thrown away unused. Any time but the enemies' turn: in a fight, on the
  map, in a shop, over the rewards.

Using an incense costs no energy and no card.

## The roster

| Incense          | Does                                                         | Price |
| ---------------- | ------------------------------------------------------------ | ----- |
| Stone Incense    | Burn: gain 14 Block.                                         | 40    |
| Fervor Incense   | Burn: gain 3 Strength for this combat.                       | 60    |
| Life Incense     | Burn: heal 20% of your max HP.                               | 50    |
| Bloody Incense   | Burn: deal 10 damage to ALL enemies.                         | 55    |
| Crate Incense    | Burn: add one random common, uncommon and rare card to hand. | 70    |
| Kindred Incense  | Burn: you and Mush each heal 8.                              | 45    |
| Wildfire Incense | Burn: 14 damage to ALL enemies, and 6 to you and Mush.       | 60    |
| Needle Incense   | Throw: deal 20 damage to an enemy.                           | 55    |
| Venom Incense    | Throw: apply 10 Poison to an enemy (Adder Fang applies).     | 55    |
| Hex Incense      | Throw: apply 3 Weak and 3 Vulnerable to an enemy.            | 50    |
| Seedling Incense | Throw: Grow Mush 8. He has to be out. The Witch's only.      | 45    |

Their damage is not an attack: Strength and Weak don't change it, Block does. Venom
Incense counts as Poison from a card for relics that change Poison. Crate Incense cards
are for that combat only.

## Where they come from

- **Rewards**: a normal fight drops one 35% of the time, an elite or a boss 50%. It is
  rolled after everything else on the screen, so it changes none of the other rolls. On
  the rewards screen the icon has its own color for each incense and the name is the
  same warm color for all of them, so it doesn't read as a relic.
- **Shops**: two different ones for sale, at their price give or take 20%.
- **Events**: none yet.

A full belt does not take a reward or a purchase: it says to discard one first, and the
reward stays on the screen until you do. Rolls are by weight and skip other characters'
incense.

## In the TUI

- The top bar shows the three slots where the seed used to be: an icon for what you hold,
  a dim dashed circle for an empty slot. The seed sits dim under the version.
- Click a slot or press `F1` to `F3` to open its menu: Burn or Throw, Discard, Back. The
  first letter of each is its key. Hover a slot for what it does.
- Throwing at an enemy asks for a target, like a card does; `Esc` keeps the incense.
- On the rewards screen an incense is an entry like a card.

The harness has `burn S`, `throw S [T]`, `drop S` and `incense`; see [harness].

## Code

Incense follow the same pattern as cards and relics. Each one is a unit struct in its own
file under `crates/core/src/incense/`, implementing `Incense`: its name, text, icon,
reach, weight, price and what it does. `IncenseId` is the small key a run saves, and
`IncenseId::def` turns it into the struct. To add one, write the file and list it in
`IncenseId::ALL` and `IncenseId::def`.

## Assumptions

Nobody has weighed in on these yet: drop rates, the three slots' keys, the shop stock,
Seedling being the Witch's only, and the full-belt rule.

[harness]: harness.md
