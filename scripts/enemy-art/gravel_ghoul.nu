use canvas.nu paint
use check.nu verify
use lib.nu [fills vline skull]

# The Gravel Ghoul (act 2, normal): a hunched heap of gravel and grave-dirt with a hollow face
# and a gaping dark mouth, one long arm dragging along the ground, holes where the stones fell out.
verify "Gravel Ghoul" (paint 10 24 (
    (fills [[4 2 6] [5 2 6] [6 2 6] [1 8 16] [2 8 16] [3 8 16] [4 8 16] [5 8 16] [6 8 16]] "▓▒░▓▓▒░▒")
    ++ (vline 1 2 7 "║") ++ (vline 4 6 7 "║") ++ (vline 1 6 17 "║") ++ (vline 4 6 1 "║")
    ++ [
        [0 7 "╔═════════╗"] [3 1 "╔═════╣"]
        [4 2 "◉░◉░░"] [5 2 "▓▓▓▓▓"] [6 2 "▒▓▒▓▒"]
        [7 1 "╚═╦═══╩═══╦══╦══╝"]
        [8 3 "║"] [8 11 "║"] [8 14 "║"] [9 3 "╵"] [9 11 "╵"] [9 14 "╵"]
        [2 12 "○"] [1 10 "╱"] [5 13 "╲"] [3 15 "○"]
        [4 18 "╲"] [5 19 "╲"] [6 20 "╲"] [7 21 "╲"] [8 22 "╲"] [9 21 "▒▒"]
    ]
))
