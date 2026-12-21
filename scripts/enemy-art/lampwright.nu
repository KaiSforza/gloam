use canvas.nu paint
use check.nu verify
use lib.nu [fills]

# The Lampwright (boss, act 1, the Mire): a tall stooped figure whose head is a lantern cage, its flame
# turned to a grin and two glaring eyes. A thin left side and a cloak blown out to the right, ragged
# at the hem, with will-o'-wisp lamps floating beside it. Rounded light lines, moss for fill.
verify "The Lampwright" (paint 18 26 (
    (fills [[3 8 12] [4 8 12] [9 5 15] [10 5 16] [11 5 17] [12 5 18] [13 5 19] [14 5 20] [15 5 21]])
    ++ [
        # the lantern: hook, cap, bars, flame-eyes and a grin, the base with two rods down
        [0 10 "╷"] [1 10 "│"]
        [2 7 "╭──┴──╮"]
        [3 7 "│"] [3 13 "│"] [4 7 "│"] [4 13 "│"] [5 7 "│"] [5 13 "│"]
        [3 10 "▲"] [4 9 "◉"] [4 11 "◉"] [5 8 "▼▲▼▲▼"]
        [6 7 "╰─┬─┬─╯"]
        [7 9 "│"] [7 11 "│"]
        # shoulders, a thin left side, the cloak blown out to the right
        [8 4 "╭────┴─┴───╮"]
        [9 4 "│"] [10 4 "│"] [11 4 "│"] [12 4 "│"] [13 4 "│"] [14 4 "│"] [15 4 "│"]
        [9 16 "╲"] [10 17 "╲"] [11 18 "╲"] [12 19 "╲"] [13 20 "╲"] [14 21 "╲"] [15 22 "╲"]
        # a belt of hooks and a clasp
        [11 8 "╌╌◇╌╌"]
        # the ragged hem, with the cloth hanging in strips
        [16 4 "╰─┬──┬──┬───┬─────╯"]
        [17 6 "╵"] [17 9 "╵"] [17 12 "╵"] [17 16 "╵"]
        # lamps floating beside it
        [2 18 "╭─╮"] [3 18 "│◌│"] [4 18 "╰─╯"]
        [12 0 "╭─╮"] [13 0 "│◌│"] [14 0 "╰─╯"]
    ]
))
