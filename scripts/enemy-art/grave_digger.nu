use canvas.nu paint
use check.nu verify
use lib.nu [fills vline skull]

# The Grave Digger (act 2, normal): a gaunt skull on a hunched body of rotted cloth, a spade over
# its shoulder with the blade still full of earth. Double lines, no pointed teeth.
verify "Grave Digger" (paint 11 22 (
    (fills [[6 2 13] [7 2 13] [8 2 13]] "░▓▒▓░▓▓▒")
    ++ (vline 6 8 1 "║") ++ (vline 6 8 14 "║") ++ (vline 1 5 18 "║")
    ++ (skull 0 2)
    ++ [
        [2 6 "╲"] [0 18 "╷"]
        [5 1 "╔═╩╩╩╩═══════╗"]
        [6 14 "╠═══╣"]
        [7 16 "╔═╩═╗"] [8 16 "║▒▒▒║"] [9 16 "║▒░▒║"] [10 16 "╚═══╝"]
        [9 1 "╚═╦═══════╦══╝"]
        [10 3 "╵"] [10 11 "╵"] [10 5 "▒░▒░▒"]
        [7 6 "╱"] [8 9 "╱"]
    ]
))
