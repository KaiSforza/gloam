# Playing Gloam

## Running

Needs a terminal of at least 150x40 with mouse support.

```sh
nix develop --command cargo run -p gloam -- --seed K7QM-X2PA
```

Or build it with the flake (a release build, via naersk) and run that:

```sh
nix run . -- --seed K7QM-X2PA
nix build               # the binary lands in ./result/bin/gloam
nix flake check         # builds it; runs fmt, deny, clippy, tests, browser tests
```

The game opens on the main menu. `--seed` only fills in the start-run dialog's seed;
leave it out for a random one. The seed is always shown in the top bar and printed
when you quit, so you can replay the same run. A seed is 8 characters (`K7QM-X2PA`);
case and the dash don't matter.

### Releases

A tag `vX.Y.Z` (it must equal the version in `Cargo.toml`) makes the release workflow publish a
[GitHub release][releases] with one archive per platform, and `SHA256SUMS`. None needs Nix:

| Archive                                         | For              |
| ----------------------------------------------- | ---------------- |
| `gloam-X.Y.Z-x86_64-unknown-linux-musl.tar.gz`  | Linux on x86_64  |
| `gloam-X.Y.Z-aarch64-unknown-linux-musl.tar.gz` | Linux on aarch64 |

Unpack it and run `gloam`; it needs a Nerd Font in the terminal, like any build. Every push to
`main` keeps the same archives as workflow artifacts too.

- **Built:** `nix build .#gloam-release` (`nix/release.nix`), linked statically with musl.
- **macOS:** not published for now. `nix build .#gloam-release` still builds it on a Mac (its
  store dylibs pointed at the same Apple libraries in `/usr/lib`, then signed again).
- **Checked:** `.github/scripts/package.nu` fails the job if a binary mentions `/nix/store`, is
  not static (Linux) or links outside the system (macOS), or does not run `gloam --version`.

[releases]: https://github.com/KaiSforza/gloam/releases

### Without colour

Set `NO_COLOR` to any non-empty value (see [no-color.org][no-color]) and the terminal game
uses no colours at all: every colour is the terminal's default. Bold, dim, italic and
reversed text carry the meaning instead: the selection and the cost badges are reversed,
grayed-out things are dim, higher numbers are bold and lower ones italic, and the rarity
letter tells common from uncommon and rare. It is read once, at start. The browser version
ignores it. The game still needs a font with its icon glyphs.

[no-color]: https://no-color.org

## Main menu

| Entry        | What it does                                                         |
| ------------ | -------------------------------------------------------------------- |
| Continue run | Picks up the saved run. Only shown when there is one.                |
| Start run    | Opens the start-run dialog (below). With a saved run it reads        |
|              | Start new run and first asks whether you are sure, since it replaces |
|              | that run. The question starts on No; Esc and `n` also keep the run.  |
| Quick Play   | A short run: the same start-run dialog, then pick cards and play     |
|              | three short acts, each with a free shop. Replaces a saved run like   |
|              | Start run.                                                           |
| Library      | Browse every card, relic and enemy (below).                          |
| Run history  | Every finished run kept in the database (below).                     |
| Settings     | Animations (Off, Fast or Normal) and how long explanations take.     |
| Quit         | Leaves at once. The menu never asks, since there is nothing to lose. |

The start-run dialog shows each character as a portrait. Left and right (or a click)
choose one; below are their health, energy, starting relic and starting deck. The seed
can be typed or rolled there too (e, r), Enter or Begin starts the run, Esc goes back.

The run is saved after every move, so closing the game (or the terminal) loses nothing.
Only one run is kept. A fight in progress is saved as it was when it began: Continue
starts that fight again, with the same draws. Dying, winning or abandoning a run
clears the save, and Start new run replaces it.

Quitting a run (`q`) offers **Yes** (save and leave the game), **Menu** (leave the run
saved and go back to the main menu; Continue picks it up again) and **No**. The run's seed
stays in the seed field, so Start replays it. Only Start new run, a death or a win
replaces or clears the save. The game-over screen also leads back to the menu.

### Library

Nine tabs: Cards (all of them, drawn as real cards with their rarity), Relics (icon,
rarity, text, and where they come from: elites and shops, a boss, or which ancient offers
them), Enemies (art, HP, every move, which act and place they belong to, and which fights
they appear in), Ancients (their emblem, act, bosses, and every gift and bargain they
can offer) and Characters (each one drawn whole, with their health, energy, starting relic
and starting deck), Incense (what each does, who it reaches, and whose it is) and Effects
(every status and card word, such as Poison or Exhaust, with what it does and what kind it
is), Encounters (every group of enemies of every act, normal, elite and boss: each enemy
with its art, HP range, starting statuses and every move, and which rooms it appears in)
and How to play (a short tutorial, then the game's rules: room kinds, the map, the
numbers of a turn, each character, shops and rests, card words, the main statuses and the
score breakdown). Every number in those two pages comes from the game's own constants.
Everything is visible from the start; nothing has to be discovered first. Shop prices
are not shown. How an enemy picks its next move is code, not data, so it is not listed.

On the Ancients tab, Enter (or the "See the whole picture" button, or a second click on
the selected ancient) shows that ancient's whole picture full screen, with its weather and
idle motion, as on the offer screen but without the offers. Esc, Enter, Backspace, `q`,
Space or any mouse click goes back to the list; other keys do nothing. A second click
only counts on the same ancient you clicked, so pointing at one is not the first click.

Tab or `1`-`9` switch tabs, arrows move, the wheel scrolls the list, Esc or right-click
goes back. The cards are five across. On Encounters and How to play, PgUp and PgDn scroll
the long text beside the list; picking another entry starts it at the top.

On the Enemies tab the picture is alive: it shows the enemy at rest (`idle`) first, and `a`
plays the next of that enemy's animations (attack, hurt, death and so on), wrapping back to
`idle` after the last. The name sits under the picture with an `(a: next)` hint. A looping
animation repeats; the others play once, hold their last step for a moment and start over.
Picking another enemy, another tab or a filter that puts a different enemy under the
cursor goes back to `idle`. With animations off in Settings the picture stays at rest. A
frame is clipped to the picture box, so a wide frame or a lunge never covers the text.

Cards, Relics, Enemies, Encounters, Incense and Effects have a filter column on the left.
Every item in it is a box with three states: off (it does nothing), in (keep only things with it;
several ins mean any of them) and out (drop things with it). Click a box, or press space
or Enter on it, to step through off, in and out. Groups combine, so "Attack in, Rare out"
is the attacks that are not rare. The Sort group is radio buttons instead: one is always
chosen. `f` moves the keys into the column and back, or press Left from the first card of
any row of cards (or from any list that has a column); up and down move, Right goes back
to the list. Pointing at a box only lights it; click it to press it. "Neutral" in the
character group is the cards that belong to no character. `c` puts every box back to off,
and a sort stays. On the Cards tab, the count under the cards follows what is shown.

| Tab        | Sort                              | Boxes                            |
| ---------- | --------------------------------- | -------------------------------- |
| Cards      | Default, name, cost, type, rarity | Type, rarity, character, neutral |
| Relics     |                                   | Rarity, belongs to, offered by   |
| Enemies    | Default, name, HP                 | Place, tier                      |
| Encounters |                                   | Place, tier                      |
| Incense    |                                   | Who it reaches, belongs to       |
| Effects    |                                   | Kind: buff, debuff, power, word  |

### Run history

Every run in `gloam.db`, newest first: date (UTC), result, score, time, act, rooms and
seed. The run under the cursor is explained beside the list: its stats, the score
breakdown (the base rows, then a row for each bonus it earned: see `docs/scoring.md`),
the relics, the final deck and a short run log (fights, turns, cards played, and whether the
run can be replayed from its seed). Arrows, PgUp/PgDn, Home/End or the wheel scroll;
hovering or clicking a row selects it. A Quick Play run has a "Quick" tag after its seed.

Three chips above the list do the same as keys: `s` sorts (newest, oldest, score,
fastest), `f` narrows by result (all, won, died) and `/` searches seeds (type part of
one, Enter keeps it, Esc clears it). `x` clears every filter. Esc, Back or right-click
goes back.

In the sandbox, set `XDG_CACHE_HOME` and `CARGO_HOME` to a writable temp dir first.

## Controls

Keyboard and mouse both work nearly everywhere. The details of an enemy, a relic or a
status show when the mouse rests on it, or in a fight when you press `i` (see below).

| Where     | Keyboard                               | Mouse                           |
| --------- | -------------------------------------- | ------------------------------- |
| Anywhere  | `d` deck, `m` map, `q` or Ctrl-C quit  | Click empty space to close it   |
|           | `R` your relics                        | Click or tap a relic, top bar   |
| Options   | `o` or `?`, then arrows and Enter      | Click the gear, top right       |
| Map view  | `m` shows the map (to look at)         | Click Map, top right            |
| Combat    | `p` draw, discard and exhaust piles    | Click a pile, or the deck count |
|           | `c` the full combat log (scrolls)      | Click Log, top right            |
|           | `u` (in a viewer) show all upgraded    |                                 |
| Menus     | Arrows or hjkl move, `1`-`9` jump      | Hover highlights, click chooses |
|           | Enter or Space choose, Esc go back     | Right-click goes back           |
| Map       | Left/Right pick a path, Enter go       | Click or tap an open room       |
|           | PgUp/PgDn scroll the map               | Wheel or swipe scrolls it       |
|           | `r` go back for skipped rewards        | Click "[r] go back for them"    |
|           | `r` go back into a room you left       | Click "[r] go back in"          |
| Combat    | Left/Right or `1`-`9` select a card    | Hover selects, click plays      |
|           | Enter, Space or Up play it             | Wheel changes the selection     |
|           | `e` end turn                           | Click the End Turn button       |
|           | `i` inspect, Tab/arrows step, Esc ends | Rest the pointer on a thing     |
| Targeting | Left/Right pick enemy, Enter confirm   | Hover or click an enemy         |
|           | Esc cancel                             | Right-click, or Cancel, cancels |
| Confirm   | Enter or Space plays, Esc cancels      | Click the card or the bar again |
| Card tips | Appear after resting on a card ~0.6 s  | Only while the pointer is on it |
| Quit?     | `y` yes, `n` or Esc no, arrows + Enter | Click Yes or No                 |
| Upgrades  | Any key next card, Esc skips them all  | Click next card                 |

`d` shows your whole deck, and `m` (or the Map button, top right) lays the act map over
whatever you are doing, even in a fight: it is only for looking. Point at any room with
the mouse, clickable or not, and the way to it from where you stand lights up.
The map is taller than the screen: it keeps the room you stand in (or, before you set out,
the first floor) near the foot, so the floors ahead show, and PgUp/PgDn, the wheel or a
swipe scroll it, there and in the map view. Each room is a box of 7 by 3 cells, lit for the one you choose, and a click
or tap anywhere in it takes that room.
`p` shows what is in
this fight's draw, discard and exhaust piles. They are different things, so they have
different keys. `c` (or the Log button, top right) opens the combat log, which is hidden
otherwise: everything said this fight (the last 1000 lines), newest at the bottom.
Up/Down, PgUp/PgDn or the wheel scroll back, Home goes to the oldest line and End to the
newest. Esc, `c` or a click closes it.

`i` in a fight inspects without the mouse: it shows what the pointer would show, at once,
for you, then each living enemy (name, HP, Block, intent in words, what each status means),
your relics and your incense. Tab, Right, Down, `l` and `j` go to the next; BackTab, Left,
Up, `h` and `k` to the previous; both wrap. While inspecting every key is taken, so no card
is played; Esc or `i` leaves, and so does a click. `i` does nothing while aiming, confirming
a card or choosing from an incense offer, or outside a fight.

Both are grids of cards, like the library: arrows or the mouse move, the highlighted
card is explained beside the grid, every card is shown (five Cuts are five cards), `u`
shows every card upgraded, and the piles have a tab each (`Tab` or `1`-`3`). Esc, the
Close button or a click on empty space closes them. A pile is listed by name, not in the
order you will draw.

Your deck can be sorted and filtered: `s` steps the sort (default, name, cost, type,
rarity), `f` the type (all, attack, skill, power, status) and `r` the rarity. The three
buttons above the cards do the same when clicked, and light up when they change what you
see. The piles have no filters. (The library has its own filter column, above.)

Choosing a card from your deck (to upgrade or remove) is the same grid. For an upgrade,
Enter on a card shows it centered beside what it becomes, with an arrow between them and
each card's explanation outside; Enter again upgrades, Esc goes back to the grid. To remove
a card, a click or Enter only marks it (red frame, "Remove <card>?"); the Confirm button, or
Enter on the marked card, removes it. Another click moves the mark, and Esc or Back unmarks
it, then leaves.

## Layout and hovers

Icons are Nerd Font glyphs and assume a patched *Mono* font.

- **The hand** hangs from the bottom edge of the window, so you see only the top of
  each card: its name and the top of its picture. The card you point at (or pick with a
  key) is lifted out whole, in front of the others; its neighbours show most of the
  card, then the picture and a line of text, then less. Move the mouse off the cards
  and the whole hand rests again; a key brings the selected card back up. While you
  aim, the hand lowers a level so the enemies stay in view. Rest the mouse on a card and
  its explanation appears beside it. A hand of four or fewer cards does not overlap; more
  cards overlap more, to three columns at ten, and the cards open up around the one you
  point at so they overlap least there.
- **The controls row** is the row above the hand: Draw and Energy at the left, Exhaust,
  Discard and End Turn at the right. They are small boxes with round corners and no
  words, just an icon and a count (energy is `2/3`, and dims when none is left); rest
  the mouse on one to read what it is. Exhaust only appears once a card has been
  exhausted this fight. The aiming and discarding message is a small window above the
  enemies, clear of the hand and the controls. A lifted card covers the controls under
  it while you point at it. The deck count is top right next to the options gear, and
  the turn is in the top bar during a fight. Cards fly between them.
- **Keys** are not written on the combat screen. The options menu (`o`, `?` or the
  gear) lists them.
- **Relics:** the top bar shows one icon per relic. Rest the mouse on one to read it.
  `R`, or a click or tap on an icon or the word Relics, opens the relics window: every
  relic you carry with its icon, name and text. It scrolls when long; Esc closes it.
- **Version:** the game's version and the short hash of the commit it was built from
  (`v0.6.2 1952aed`) sit in the top right corner of every screen, just under the top
  bar buttons. Include it when you report a problem. A build made with `cargo` and no
  `GLOAM_REV` set shows `dev` in place of the hash; `gloam --version` prints the same.
- **Characters** have no frame; only cards do. Above each is its intent as solid colored
  badges: the damage of an attack (`3x2` for two hits), a shield if it will block, an up
  arrow if it will buff itself or its friends, a down arrow if it will debuff you.
  Nothing more is shown. An attack that will get past your Block glows and pulses; one
  your Block soaks up completely is dimmed. Below the portrait: a health bar with the HP
  under it, then status icons. Block turns the whole bar blue and puts the amount inside
  it.
- **Enemies:** rest the mouse on one for its name, HP and Block, what it intends
  to do in words ("deal 8 damage 2 times and apply a weak debuff"; a buff or
  debuff of 3 or more is strong) and what each of its statuses means. Not shown while
  you are aiming a card.
- **Status icons:** statuses show as icons with a count, wrapping onto more lines
  when there are many. Gavel: Strength (grey with a red cross: Weak). Shield:
  Dexterity (Frail). Crosshairs: Vulnerable. Green drop: Poison. Cloud: Miasma.
  Moon: Murk. Paw: Fangs.
  Bolt: Spite. Asterisk: Thorns. Wand: Ritual. Hover to read each one. When you have
  Thorns, every attack hit on you deals your Thorns to the attacker, even when Block
  stops the hit; Poison and other non-attack damage do not trigger it.
- **Choices:** an option that gives a card (a shop card, a card to upgrade or
  remove) or a relic (every offer from an ancient is one) shows it beside the option
  after a short pause: a card with its explanation, a relic with its text.
- **You:** rest the mouse on your own panel to see your HP, Block and every buff,
  debuff and power, with what each one does.
- **Options (`o`, `?` or the gear):** animation speed, tooltip delay (Short 0.3 s,
  Normal 0.6 s, Long 1 s), Confirm choices (Off or On), Scrolling (Smooth or Rows), Top bar
  (Normal or Large), and
  shortcuts to the main menu (the run stays saved) or to quit (both ask first). In a
  fight it also lists the keys.
  Not saved yet.
- **Scrolling:** Smooth (the default) scrolls card grids (deck, piles, deck picks, the
  library's cards) by text rows, three a wheel tick, cutting cards off at the edges; Rows
  scrolls a whole row of cards at a time.
- **Top bar:** Large makes the top bar two rows tall (the spare row above its words), its
  buttons filled in and its icons a cell further apart, for a finger. It needs a row more than the 40-row minimum, and on a
  screen without one the bar stays one row. The browser starts on Large on a touch screen.
- **Confirm choices:** with it On, a card that needs no target waits like an aimed one: the
  first click or Enter lifts it, and a second click on it (or on the bar above the enemies),
  Enter or Space plays it. Esc, a right click or Cancel puts it back. Off by default.
  A card that works on you (block, a power) lights you up in green: click yourself to play
  it. An attack on every enemy waits too: each living enemy lights up with the damage it
  will take, and a click on any of them plays it. On the map, the first click or tap on a
  room chooses it and lights its box, and a second on it (or on "[Enter] go in" beside the
  map) goes in; the keys are unchanged.
- **Cancel:** a button in the top bar, shown only while something can be backed out of (an
  aim, a waiting card, a viewer, the options, the quit question, a deck pick). It does what
  Esc and a right click do, for screens that have neither.

Quitting always asks first. The dialog starts on No, so a stray Enter is safe. A second
Ctrl-C while it is open quits straight away. The browser build has no Quit: `q` there opens
the same dialog with only Menu and No.

## Combat details

- **Attacks always ask for a target**, even with one enemy. While you choose, the
  enemy you are pointing at shows how much damage the card will really do ("Takes 9"),
  and the card's own text changes to match. The part of its health bar that the attack
  would remove flashes.
- **Numbers change with statuses.** Damage and Block on a card use your Strength, Weak,
  Dexterity and Frail, and the enemy's Vulnerable while you aim. A number higher than
  the printed one is green and bold; a lower one is red and italic. The text itself does not
  change, so the difference reads without colour too.
- **Rarity** is a diamond and a letter on the bottom edge of a card: `◆ C` common, `◆ U`
  uncommon, `◆ R` rare (colours: grey, blue, gold). Starter, special, status and curse cards
  have none.
- **Debt** is gold you owe, shown as a gold coin with the amount. It does nothing while
  the fight lasts. When you win, it is paid first from the gold the fight gives, then from
  your purse (never below 0 gold); what is left is forgiven. It never costs HP, is not
  paid if you lose, and does not carry into another fight. The spoils screen says what
  was paid. Nothing gives Debt yet.
- Cards that hit every enemy say "to ALL enemies".
- **Game words are highlighted** in card text, and the selected card pops up an
  explanation of each one (Weak, Poison, Exhaust, ...) and of its upgrade. The popup
  hides while you are aiming, so the enemies stay in view.
- Cards that make you discard (like Fade) ask you to choose the card to discard. A red
  DISCARD window appears above the enemies and your hand gets red frames, so a click
  there can't be mistaken for playing a card. While aiming, a yellow AIMING window shows,
  the hand lowers and the cards you are not aiming are dimmed.
- **Incense outside a fight.** The incense in the top bar can be clicked (or F1-F3) on any
  screen of a run: Life Incense can be burned there to heal, the others are dimmed and can
  only be discarded.
- **Pick screens.** Some [gray cards][cards] stop the fight until you choose: Etching
  Needle (click or Enter on a card in your hand; a PICK banner shows), Second Breath
  (pick one of your incense slots with its key or a click) and Borrowed Hand (the usual
  choose-1-of-3 cards). While one is open you can't end the turn, and Esc does nothing.
  Outside a fight, Heirloom Locket opens the deck picker by itself when you take it, and
  has no Back button: you must pick a card.
- **Pin.** With Pin N (a status that lasts the whole fight, stacks add up), ending your turn
  first asks which cards to keep: a KEEP banner shows, your hand gets frames, and Enter or a
  click marks a card (a pin sits on it) or takes the mark off again, up to N cards. The
  button that said End Turn says Done (so does `e`): the marked cards stay in your hand
  through the discard (Ethereal cards still exhaust, and Block and the enemies come after
  the choice), you may mark fewer or none, and with an empty hand nothing is asked. The
  pins stay on the kept cards for the next turn. Still Water keeps the whole hand as before.
  Nothing gives Pin yet.

## A run

1. Meet the act's ancient and take one relic. They heal you to full first (a setting
   that later ascensions can lower). The ancient fills the screen as a big
   picture (Orrin the Lamplighter, Sethe the Gravewarden or Mother Ashweather), with the
   three offers laid over its bottom: a gift, then two bargains. Left and right (or a
   click) choose; rest on one to see what it gives. With animations on, the ancient
   blinks, their lamps and cauldron glow and smoke, and when you choose they plant their
   staff before the offer is taken (any key skips that).
2. Pick a path on the map: fights, elites, rest sites, shops, then the boss. One floor
   is all treasure chests, each with a common or uncommon relic.
3. After a win, the spoils are a short list: the gold, "Add a card to your deck" and,
   from elites, a relic, with "Continue to the map" always at the bottom. The card item
   opens a picker with the 3 cards (Esc or Back closes it); not taking a card is just
   continuing to the map.
4. Rest sites heal 35% of max HP or **upgrade a card** (once per card, see [cards]).
   Every path has a rest site halfway up, and one before the boss. Shops sell cards,
   a row of gray cards, relics and card removal.

**The score** ends a run, won or lost: rooms, kills, bosses, and for a win the victory,
HP left and speed. Nine small bonuses reward how you played: fights won unhurt or by turn
3, close shaves, incense burned, relics found, cards removed, gold spent, your biggest
turn of damage and your longest string of cards. A bonus has a row on the end screen and
in the run history only once it paid something. The library's How to play page lists them
all with their numbers; `docs/scoring.md` has the table.

**Leaving a shop or rest site isn't final either.** Once you leave one without using
it up, the map offers "[r] go back in" and you find it as you left it (a shop keeps what
you bought). It closes when you enter the next room. A rest site you have used is spent.

**Leaving rewards isn't final.** Choose "Continue to the map" (or press Esc) and the
rewards stay on offer: the map shows "Unclaimed rewards" and `r` (or a click) takes you
back. They are only lost when you enter the next room.

## Placeholders and known gaps

- **Animations** move cards, numbers and enemies; see [animations]. Any key skips them.
- **All art is drawn**, with box-drawing and block characters (`crates/art/data`).
- **110 cards exist** (see [cards]), including 11 gray cards that only shops, some
  relics and events give.
- Bosses offer 90–110 gold and a choice of three rare cards. Enter the next act to
  heal fully and choose one of the ancient's [relics].
- Gold is spent at shops and in some events. There are 13 random events (see [events]).
  There are no potions.
- The run is won after the third boss, which drops no rewards; see [scoring]. There
  is no way to go on past it (yet).
- Fonts differ: if the map icons or art look uneven, it is likely your font's
  box-drawing glyphs rather than the layout.

[cards]: cards.md
[relics]: relics.md
[scoring]: scoring.md
[animations]: animations.md
[events]: events.md
