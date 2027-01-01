# Gloam playtests: start here

This file gets a playtest agent (a "runner") and the agent that launches it (the
"controller") going quickly. The rules a runner plays by are in [CORE.md][core]; the harness
commands are in [the harness doc][harness]. This file says what to read, in what order, and
how a round is run. Everything in [AGENTS.md][agents] still applies.

## For the runner

### What you are doing

You play Gloam, a text deck-building roguelike, through the `gloam-play` harness, and you
play to win. You play several games in a row in one long session. The people running the
test want to know how winnable each character is, where runs die and why, and what is
confusing, broken, boring or unfair. You do not edit code.

### Read first, in this order

1. [CORE.md][core], the whole file. It is your rule book: the harness, the index traps, the
   game in one page, the characters, fight and run discipline, questions and bugs, and the
   debrief format.
2. [The harness doc][harness], the command tables. It is newer than CORE.md: where the two
   disagree, the harness doc and the harness's own output win.
3. Only what your character needs: [witch.md][witch] if you play the Witch. Look things up
   in [cards.md][cards], [enemies.md][enemies], [relics.md][relics], [events.md][events]
   and [ancients.md][ancients] when you need them, not up front.

Do not read `crates/` or anything under `docs/balance/` except CORE.md. The text the
harness prints is the truth; if a doc disagrees, trust the harness and say so.

### Your launch prompt gives you

- your **load line**, such as `overlay use -p /tmp/.../keeper-1/playtest`;
- your character and your list of seeds, one per game, to play in order;
- your scratch folder, for your debriefs and your notebook.

### The `playtest` commands

Your load line loads a module made for you alone. It knows your harness, your character
and your game files, so you never type a path. Every shell call starts fresh, so **begin
every call with your load line**; loading prints nothing:

```nu
overlay use -p /tmp/.../keeper-1/playtest
playtest send 'play 3 1' 'end'
```

| Command                 | Does                                                           |
| ----------------------- | -------------------------------------------------------------- |
| `playtest`              | list these commands                                            |
| `playtest new SEED`     | start your next game (add `--quick` for Quick Play) and show it |
| `playtest send CMD ...` | send harness commands (quote each one), then show the game     |
| `playtest show`         | show the current game                                          |
| `playtest result`       | print the current game's `RESULT` line                         |
| `playtest games`        | list your games and which one is current                       |
| `playtest rules`        | the harness's own help                                         |
| `playtest info`         | your runner name, character and folders                        |

The commands inside `send` are the harness's: see CORE.md and the harness doc. Where they
write `GP do FILE 'cmd'`, you write `playtest send 'cmd'`; `GP show FILE` is
`playtest show` and `GP result FILE` is `playtest result`. Never run two calls at once.

- **One `playtest` command per shell call.** A call prints only its last pipeline, so in
  `playtest rules; playtest new SEED` the rules are lost. To run two, `print` the first.
- **`end anyway` is the normal way to end a turn.** `end` refuses while you can still play
  a card, which, with junk cards in hand, is almost every turn.
- **A stopped or paused batch is not an error.** `send` then reports
  `gloam-play exited with 1` after the `!` line. Read the screen and resend the rest.

### Your first game, step by step

1. `playtest rules` in one call, then `playtest new SEED` with your first seed in the next.
2. Read the Ancient screen. Send the controller your `PLAN:` message with your one free
   question (CORE.md section 6), then pick.
3. On the map: `map`, then `node N`. In a fight: read every intent, add up the damage
   coming, then play. Send one or two commands per call until the index traps (CORE.md
   "INDEX TRAPS") are second nature.
4. After every call, read the whole output, and look for lines that start with `!` (a
   stopped or paused batch).
5. When the run ends, `playtest result`, write the debrief, update your notebook (below),
   and start the next seed with `playtest new`.

### The mistakes runners make most

- **A batched `choose N` after the screen changed.** Reward lines renumber when one is
  taken. Shop lines keep their numbers (a sold line stays), but the harness still pauses a
  numbered `choose` after any change. Use the words (`choose gold`, `choose card`,
  `choose leave`, `buy gray N`) or send one `choose` per call. On a card list, `Back` is
  the way out; `choose leave` exists only on the reward list.
- **Playing hand cards low to high in one batch.** The hand renumbers after every play.
  Play from the highest number down, or one card per call.
- **Arriving at an act 2 elite or boss low on HP.** Most losses are in act 2, after
  back-to-back fights with no rest. Plan the path with `map` and rest before the floor 6 to
  10 fights when you are under about 60 percent.
- **Ignoring Thorns and debuff stacks.** Thorns punish many small hits, and the Witch's
  Mush takes Thorns damage. Two Weak or Frail sources on turn 1 cut your plan by a third.
- **Guessing a rule.** Ask (CORE.md section 6). A wrong guess costs a run.

### You are long-running: keep a notebook

You play many games in one session so that you get better at the game. Keep a notebook
file in your scratch folder, `notebook-<character>.md`, and:

- after every game, add what you learned: rules you got wrong, fights that are dangerous
  and how to handle them, cards and relics that worked or did not, path choices;
- before every game, re-read it;
- keep it short: rewrite entries instead of piling them up.

Your debriefs are for the controller; the notebook is for you. Say in each debrief what you
did differently because of the notebook.

### When you are done

After the last seed, end your final message with one `DONE` line per game, as CORE.md
section 7 says. Then wait: the controller may send new seeds or a new harness path in the
same session. Keep your notebook and carry on from it.

## For the controller

### Before a round

1. Commit the build you want tested, then `nix build .#gloam-play`. Note the store path of
   `result/bin/gloam-play` and the jj change id.
2. Make the round folder `docs/balance/round-NN/` with `debriefs/` and `games/`.
3. Pick fresh seeds (Crockford base 32, `XXXX-XXXX`), the same number per runner. Seeds
   from before 0.5.0 roll differently (the 0.5.0 reseed), and older rounds' game files
   replay only on the build named in their summary.
4. One runner per character is the usual shape: Haunter, Keeper and Witch.
5. Check the playtest module against this build. It loads the module in fresh shells and
   plays a few commands; every line must say `ok`:

   ```nu
   nu scripts/playtest/test.nu result/bin/gloam-play
   ```

6. Make one module per runner, and keep the load line each command prints:

   ```nu
   overlay use -p ./scripts/playtest
   playtest runner keeper-1 keeper result/bin/gloam-play --dir /tmp/claude-1000/opencode/rNN
   ```

   The module is a copy of `scripts/playtest/mod.nu` with the runner's settings in front,
   and the runner's games go in its own `games/` folder next to it. Load one yourself once
   (`overlay use -p ...`, then `playtest info`) before you hand it out.

### Launching runners

- Runners are Claude Sonnet sub-agents, unless the owner asks for another model.
- Keep each runner's session and send it later rounds as follow-ups. A persistent runner
  remembers the game and its notebook; a fresh one starts from zero. Record the session ids
  in the round summary.
- Each runner's launch prompt names: this file and CORE.md to read first, its load line,
  its character, its seed list, its scratch folder, and how many games to play. Every
  runner plays the exact number of games it is given.
- Runners play at the same time, each with its own module and game files.

A launch prompt can be this short:

```text
You are the Keeper runner for playtest round NN of Gloam. Read PLAYTEST.md (the runner
part), then docs/balance/CORE.md, then docs/harness.md. Begin every shell call with your
load line: overlay use -p /tmp/claude-1000/opencode/rNN/keeper-1/playtest
Play 4 games, in order, seeds: AAAA-AAAA, BBBB-BBBB, CCCC-CCCC, DDDD-DDDD. Scratch folder:
<scratch>. Keep your notebook there. Debrief each game as CORE.md section 7 says.
```

### During a round

- Answer `QUESTION:` and `PLAN:` messages promptly; runners wait for you.
- On a `BUG:` message, fix the harness if you can, rebuild, and run `playtest runner` again
  with the same name and `--dir` and the new harness. That rewrites the module and keeps
  the runner's games, which replay on the new build; the load line stays the same.

### After a round

1. Copy the debriefs and the game files (each runner's `games/` folder, or
   `playtest games` to see them) into `docs/balance/round-NN/`.
2. Write `summary.md` in the round folder: the build (store path and change id), the
   runners and their sessions, a results table, what the runs say, and bugs and confusing
   things, as [round 20's summary][r20] does.
3. Add the round to the table in [docs/balance/README.md][balance] and log the balance
   changes you make in [balance-log.md][log], one cause at a time. The aim is about one win
   in two for a careful player, for every character.
4. Tell the runners the round is over, or give them the next round's seeds and build.

[agents]: AGENTS.md
[ancients]: docs/ancients.md
[balance]: docs/balance/README.md
[cards]: docs/cards.md
[core]: docs/balance/CORE.md
[enemies]: docs/enemies.md
[events]: docs/events.md
[harness]: docs/harness.md
[log]: docs/balance/balance-log.md
[r20]: docs/balance/round-20/summary.md
[relics]: docs/relics.md
[witch]: docs/witch.md
