use canvas.nu paint
use check.nu verify

# Twin Bell: two bells on one chain, the near one turned towards you with a frown and a few teeth,
# a hex on its crown; the far one half behind it.
verify "Twin Bell" (paint 15 22 [
    [0 11 "╷"]
    [1 6 "╭────┴────╮"]
    [2 6 "│"] [2 16 "│"]
    [3 4 "╭─┴─╮"] [3 15 "╭┴╮"]
    # the near bell: its edge widens a column a row, then goes straight
    [4 3 "╱▒▒◇▒▒╲"] [5 2 "╱░▒▒▒▒▒░╲"]
    # a frown (one slanted brow over each eye), the eyes, a few teeth over a dark mouth
    [6 1 "╱░░╲▒▒▒╱░░╲"]
    [7 0 "╱░░▒◉▒░▒◉▒░░╲"]
    [8 0 "│░░▼░▼░▼░░░░│"]
    [9 0 "│▒▒▓▓▓▓▓▒▒▒▒├"]
    [10 0 "│░▒▒░░▒▒░░▒▒│"]
    [11 0 "│▒░▒▒░░▒▒░░▒│"]
    [12 0 "╰─────┬─────╯"] [13 6 "╵"] [14 6 "◆"]
    # the far bell, behind it
    [4 14 "╱▒▒▒╲"] [5 13 "╱░░▒▒▒▒╲"] [6 12 "╱░◉▒▒▒▒▒░╲"]
    [7 13 "░▒▒▒▒▒░░╲"]
    [8 13 "░░▒▒▒▒░░│"]
    [9 13 "────────╯"]
])
