use canvas.nu paint
use check.nu verify
use lib.nu [fill fills stairs]

# Mother Mire (boss, act 1, the Mire): the mother of the leeches. A drowned shape crowned with reeds
# and lamp-moss, turned towards you: three eyes and a bared mouth on the left, the body swelling to a
# hunch on the right and narrowing into a skirt of roots. Rounded light lines, moss for fill.
verify "Mother Mire" (paint 18 27 (
    (fills [[3 2 19] [4 1 21] [5 1 22] [6 1 23] [7 1 23] [8 1 23] [9 1 23] [10 2 23] [11 3 22] [12 4 21] [13 5 20] [14 6 19]])
    ++ [
        # reed crown
        [0 2 "╲╷╱"] [0 9 "╲╷╱"] [0 16 "╲╷╱"]
        [1 3 "│"] [1 10 "│"] [1 17 "│"]
        [2 1 "╭─┴──────┴──────┴──╮"]
        # the head: dome, left edge, the right edge swelling out
        [3 0 "╭╯"] [3 20 "╰╮"]
        [4 0 "│"] [5 0 "│"] [6 0 "│"] [7 0 "│"] [8 0 "│"] [9 0 "│"]
        [4 22 "╲"] [5 23 "╲"] [6 24 "╲"] [7 24 "│"] [8 24 "│"] [9 24 "│"] [10 24 "│"]
        # three eyes close together under angry brows, a bared mouth
        [4 3 "╲"] [4 9 "╲"] [5 3 "◉"] [5 6 "◉"] [5 9 "◉"]
        [7 3 "▼▼▼▼▼▼▼▼▼▼"] [8 3 "▓▓▓▓▓▓▓▓▓▓"] [9 3 "▲▲▲▲▲▲▲▲▲▲"]
        # the body narrowing on both sides into a skirt of roots
        [10 0 "╰╮"] [11 1 "╰╮"] [12 2 "╰╮"] [13 3 "╰╮"] [14 4 "╰╮"]
        [11 23 "╭╯"] [12 22 "╭╯"] [13 21 "╭╯"] [14 20 "╭╯"]
        [15 5 "╰┬──┬──┬────┬──╯"]
        [16 6 "│"] [16 9 "│"] [16 12 "│"] [16 17 "│"]
        [17 6 "╵"] [17 9 "╵"] [17 12 "╵"] [17 17 "╵"]
        # bubbles and drips
        [10 6 "◦"] [10 14 "·"] [12 11 "◦"] [13 15 "·"] [11 18 "◦"]
    ]
))
