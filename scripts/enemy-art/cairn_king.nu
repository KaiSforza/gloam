use canvas.nu paint
use check.nu verify
use lib.nu [fills]

# The Cairn King (boss, act 2, the Barrow): a heap of grave-stones that has stood up, with a crown of
# spikes. His face is turned left (two eyes, a bared mouth) and the rest of his head is dark; the
# stack of tiers is heavier on the right, and a boulder floats above that shoulder, ready to fall.
# Double lines for the stones, no round corners.
verify "The Cairn King" (paint 18 26 (
    (fills [[2 4 15] [3 4 15] [4 4 15] [5 4 15]] "▓▓▓▒▓▓▓▓▒▓")
    ++ (fills [[7 1 19] [8 1 19] [9 1 19]] "▒▓▒▒▓▒▒▒▓▒▓▒")
    ++ (fills [[11 1 19] [12 1 19] [13 1 19]] "▓▒▒▓▒▒▓▒▓▒▒▓")
    ++ (fills [[15 1 19] [16 1 19]] "▒▒▓▒▓▒▒▓▒▒▓▒")
    ++ [
        # the crown
        [0 5 "╷"] [0 8 "╷"] [0 11 "╷"] [0 14 "╷"]
        [1 3 "╔═╧══╧══╧══╧═╗"]
        # the head: eyes close together on the left, brows, a bared mouth, the right side dark
        [2 3 "║"] [3 3 "║"] [4 3 "║"] [5 3 "║"]
        [2 16 "║"] [3 16 "║"] [4 16 "║"] [5 16 "║"]
        [2 6 "╲"] [2 9 "╲"] [3 6 "◉"] [3 9 "◉"] [5 5 "▼▲▼▲▼▲"]
        # shoulders, then two more tiers of stones
        [6 0 "╔══╩════════════╩═══╗"]
        [7 0 "║"] [8 0 "║"] [9 0 "║"] [7 20 "║"] [8 20 "║"] [9 20 "║"]
        [6 7 "╤"] [7 7 "│"] [8 7 "│"] [9 7 "│"] [6 13 "╤"] [7 13 "│"] [8 13 "│"] [9 13 "│"]
        [10 0 "╠═══╤══╧══╤══╧══╤═══╣"]
        [11 0 "║"] [12 0 "║"] [13 0 "║"] [11 20 "║"] [12 20 "║"] [13 20 "║"]
        [11 4 "│"] [12 4 "│"] [13 4 "│"] [11 10 "│"] [12 10 "│"] [13 10 "│"] [11 16 "│"] [12 16 "│"] [13 16 "│"]
        [14 0 "╠═══╧══╤══╧══╤══╧═══╣"]
        [15 0 "║"] [16 0 "║"] [15 20 "║"] [16 20 "║"]
        [15 7 "│"] [16 7 "│"] [15 13 "│"] [16 13 "│"]
        [17 0 "╚══════╧═════╧══════╝"]
        # a boulder over the right shoulder, and a hex on the chest
        [2 21 "╔═══╗"] [3 21 "║▓▓▓║"] [4 21 "║▒▓▒║"] [5 21 "╚═══╝"]
        [8 10 "⌬"]
    ]
))
