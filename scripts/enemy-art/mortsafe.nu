use canvas.nu paint
use check.nu verify
use lib.nu [fills vline skull]

# The Mortsafe (act 2, elite): an iron cage over a grave, built to keep body-snatchers out and
# whatever is inside in. A hoop to lift it by, bars, a skull sitting in the middle with its ribs
# below, hexes on the side panels. Double lines for the iron, no teeth and no scowl.
verify "The Mortsafe" (paint 15 24 (
    (fills [[3 3 7] [4 3 7] [5 3 7] [6 3 7] [7 3 7] [8 3 7] [9 3 7] [10 3 7] [11 3 7] [9 9 14] [10 9 14] [11 9 14] [3 16 20] [4 16 20] [5 16 20] [6 16 20] [7 16 20] [8 16 20] [9 16 20] [10 16 20] [11 16 20]] "░▒░░▒▒░▒▒░")
    ++ (vline 3 11 2 "║") ++ (vline 3 11 21 "║") ++ (vline 3 11 8 "║") ++ (vline 3 11 15 "║") ++ (vline 1 1 7 "║") ++ (vline 1 1 16 "║")
    ++ (skull 4 9)
    ++ [
        [0 7 "╔════════╗"]
        [2 2 "╔════╩╦══════╦╩════╗"]
        [8 10 "╵╵╵╵"]
        [6 5 "⌬"] [6 18 "⌬"] [4 3 "·"] [10 19 "·"]
        [12 2 "╚╦════╩══════╩════╦╝"]
        [13 3 "║"] [13 20 "║"] [14 3 "╵"] [14 20 "╵"]
    ]
))
