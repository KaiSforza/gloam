# Animations

Animations are purely visual. The game state is always already final when something is
drawn moving; the animator replays the combat events as short movements on top of it.
That means they can never change an outcome, and turning them off changes nothing but
the picture.

## Setting

| Where                   | What                                      |
| ----------------------- | ----------------------------------------- |
| Main menu, "Animations" | Enter steps through Off, Fast and Normal. |
| `--animations SPEED`    | `off`, `fast` or `normal` (the default).  |
| `--no-animations`       | Same as `--animations off`.               |

Fast plays everything at half the duration. The setting is not saved between runs.

## Never in the way

- **Any key press or click skips ahead.** Everything that is playing jumps to its end, and
  then the key does what it normally does. Moving the mouse doesn't skip.
- New actions queue after whatever is still playing, unless you skip.
- The victory and defeat banner waits until the fight has finished playing out.

## What moves

| Thing                 | How it looks                                                 |
| --------------------- | ------------------------------------------------------------ |
| Drawing cards         | Fly from the Draw counter into the hand, one by one.         |
| Playing a card        | Flies to its target (an enemy, you, or the middle of the     |
|                       | stage for area cards), then to the discard pile.             |
| Exhaust, Power        | Exhausted cards fly, tinted, to the Exhaust pile; Powers     |
|                       | vanish into you.                                             |
| Discarding            | Cards fly to the discard pile, one after another.            |
| Cards in the hand     | A card flying into or out of the lowered hand is cut by the  |
|                       | bottom edge of the window, not squashed.                     |
| Created cards         | Shown first in the middle of the screen, tinted, for a       |
|                       | moment. Several made together are side by side. A card for   |
|                       | your hand then flies into it; one for the draw pile is shown |
|                       | a bit left and goes there; one for the discard pile, a bit   |
|                       | right. The rest of the turn waits while they are shown.      |
|                       | Cards a played card makes (Sliver Storm) skip this and fly   |
|                       | straight into your hand. Enemies' and relics' do not.        |
| Exhausted, unplayed   | A card exhausted without being played (Ethereal at the end   |
|                       | of the turn, or exhausted by another card) is shown in the   |
|                       | middle for the same moment, side by side if several, then    |
|                       | goes to the Exhaust pile.                                    |
| Stolen / returned     | A stolen card flies to the thief, and back when it dies.     |
| The rest of your hand | Slides sideways to close the gap when a card leaves.         |
| Damage                | A floating number, a flash and a shake on whoever was hit.   |
| HP bars               | Drain smoothly instead of jumping.                           |
| Block, statuses       | Floating labels (`+5`, `+2` icon); Block flashes blue.       |
| Wearing off           | Poison, Weak, Vulnerable and Frail ticking down say nothing; |
|                       | "Poison wore off" shows when one reaches 0.                  |
| Energy orbs           | Change when the card that spent them lands.                  |
| Enemy turn            | One enemy at a time, with a breath between them: it steps    |
|                       | back and rises, lunges, its move is named, the hit lands     |
|                       | mid-lunge. An enemy's intent hides once it has acted, until  |
|                       | your next turn begins (never hidden with animations off).    |
| Enemy non-attack move | No lunge: it rises in place and glows (blue Block, gold      |
|                       | buff, purple debuff, which also glows on you).               |
| Your attacks          | You swing toward the enemy as the card flies, and rise.      |
| Your skills, powers   | A Skill does nothing to you. A Power makes you glow briefly  |
|                       | as it reaches you.                                           |
| Being hit             | You shudder. An enemy is knocked back a few cells and        |
|                       | settles.                                                     |
| Idling                | Everyone blinks (eyes only) every few seconds, each out of   |
|                       | step. Nothing else moves.                                    |
| Death                 | The enemy crumbles away. A split or summon fades in after.   |
| Phases, enrage        | A banner over the boss, with a shake and a flash.            |
| Relics and powers     | A label over you when they trigger.                          |
| Turn start            | "Turn N" in the middle of the stage.                         |
| Screens               | A diagonal wipe from the old picture to the new one.         |
| Into a run            | Start or Continue plays the bog (about 8 seconds at Normal): |
|                       | the GLOAM logo crumbles while the camera zooms in on the     |
|                       | reeds (parallax layers), a Lantern Toad rises and peeks, and |
|                       | the camera pans down through the water, mud and deep dirt,   |
|                       | darkening to black, and the first screen fades in out of it. |
|                       | Any key skips it, and that                                   |
|                       | key does nothing else. Off skips it. See `view/intro.rs`.    |
| Menus                 | The entry the cursor lands on flashes bright for a moment.   |
| Rewards               | A claimed card flies to the Deck count in the top bar; gold  |
|                       | and relics float a label.                                    |
| Upgrades              | Cards upgraded outside a fight (a rest, an event, a Quick    |
|                       | Play offer, Smith's Anvil, Mason's Chisel, Hearth Tongs) pop |
|                       | up one at a time in the middle: the plain card, with the     |
|                       | relic's name over it if one did it, sparkles, then the +     |
|                       | card with the changed words marked. About 1.4 s a card at    |
|                       | Normal (0.45 plain, 0.4 sparkle, 0.55 held), half at Fast.   |
|                       | Any key or click moves to the next card, Esc skips them all; |
|                       | nothing else gets the key. Ctrl-C still asks to quit. A      |
|                       | claim's float plays underneath at the same time. Off shows   |
|                       | none. See `upgrade.rs` and `view/upgrade.rs`.                |

The top bar now shows the deck size (`Deck 12`) because that is where reward cards fly.

## How it works

Everything lives in `crates/tui/src/anim.rs`.

- **Events become scripts.** After each action, the fight's events are placed on a
  timeline (`Anim::schedule_combat`): each one starts when the previous one's main beat
  ends, so a turn reads in order. Durations scale with the speed setting.
- **Anchors, not coordinates.** Movements go between named places ("hand card 7",
  "enemy 1", "the discard pile"). Drawing records where each one is every frame
  (`Anchors`), so a card follows its target even when the layout changes under it.
- **Shown values.** HP, energy and enemy intents are replayed from the events, so the bar
  and the orbs lag behind the real numbers until the hit lands. When nothing is playing,
  the real values are shown.
- **Hidden cards.** A card still flying in from the draw pile isn't drawn in the hand
  yet.
- **Time is explicit.** `App::tick(ms)` advances the clock, so tests step time by hand.
  The main loop redraws every 16 ms while something moves and every 100 ms otherwise.
- **Idle motion has its own clock.** The blinking runs on a counter that keeps going
  when nothing else plays, so it never counts as an animation to wait for.
- **Enemy pacing** is a few constants at the top of the file: wind-up, lunge, the hit's
  timing and the pause between enemies. All of them scale with the speed setting.
- **Hit markers.** A move that deals several hits has one damage event per hit. When the
  enemy plays an `attack` or `move_<name>` animation whose steps carry `hit = true`, the
  i-th damage event to you is shown (number, shake, flash, HP drop, Block use) when the
  i-th marked step begins. Hits with no marker left come 130 ms apart after the last one,
  markers with no hit left are ignored, and an animation with no marker keeps the old
  timing (the hit lands 120 ms into the attack). The order and number of hits, and the HP
  they end at, never change; only when each is shown. See "Hit markers" in `art.md`.
- **Off is really off.** Nothing is scheduled, so screens behave exactly as they did
  before animations existed. Tests run with animations off unless they ask otherwise.
