use canvas.nu paint
use check.nu verify
use lib.nu [fills vline skull]

# The Barrow Crow (act 2, normal): a carrion crow on a flat grave-slab, its head turned to look at
# you with one empty eye, ragged wings and tail, a heavy beak.
verify "Barrow Crow" (paint 9 22 (
    (fills [[3 4 15] [4 4 15] [5 4 15]] "▓▒▓▓░▒▓▓")
    ++ (vline 2 5 3 "║") ++ (vline 3 5 16 "║")
    ++ [
        [1 3 "╔═══╗"] [2 4 "░◉░"] [2 7 "╚════════╗"]
        [2 0 "◂▓▓"]
        [3 9 "╲╲╲╲"] [4 10 "╲╲╲╲"] [3 17 "▓╲"] [4 17 "╲▓╲"] [5 18 "╲▓"] [6 19 "╲╲"]
        [6 3 "╚═══╦═══╦════╝"]
        [7 3 "╔═══╩═══╩════╗"] [8 3 "╚════════════╝"]
        [0 9 "◦"] [4 5 "·"]
    ]
))
