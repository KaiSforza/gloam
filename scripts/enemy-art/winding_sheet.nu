use canvas.nu paint
use check.nu verify
use lib.nu [fills vline skull]

# The Winding Sheet (act 2, normal): a burial sheet that stands up with nobody in it, bandage
# strips wound round it, two dark holes and a stitched mouth, loose ends trailing.
verify "Winding Sheet" (paint 11 15 (
    (fills [[1 3 9] [2 3 9] [3 3 9] [5 2 11] [6 2 11] [7 2 11] [8 2 11]] "▒░▒▒░▓░▒")
    ++ (vline 1 3 2 "║") ++ (vline 1 3 10 "║") ++ (vline 5 8 1 "║") ++ (vline 5 8 12 "║")
    ++ [
        [0 2 "╔═══════╗"] [2 3 "◉░◉"] [3 3 "▪▪▪"]
        [4 1 "╔╩═══════╩═╗"]
        [5 3 "╲"] [5 7 "╲"] [5 11 "╲"] [6 4 "╲"] [6 8 "╲"] [7 5 "╲"] [7 9 "╲"] [8 6 "╲"] [8 10 "╲"]
        [9 1 "╚═╴ ╶══╴ ╶═╝"]
        [10 3 "╲"] [10 8 "╱"] [10 10 "·"]
    ]
))
