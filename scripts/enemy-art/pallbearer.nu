use canvas.nu paint
use check.nu verify
use lib.nu [fills vline skull]

# The Pallbearer (act 2, elite): a veiled bearer bent under a coffin carried on one shoulder. The
# Pallbearers fight has two of them, so the coffin is on the right of each.
verify "Pallbearer" (paint 15 20 (
    (fills [[9 1 12] [10 1 12] [11 1 12] [12 1 12]] "░▓▒▓░▒▓▓")
    ++ (vline 9 12 0 "║") ++ (vline 9 12 13 "║") ++ (vline 3 8 14 "║") ++ (vline 3 8 19 "║")
    ++ (skull 3 1)
    ++ [
        [8 0 "╔═╩╩╩╩═══════╗"]
        [1 15 "╔══╗"] [2 14 "╔╝▒▒╚╗"] [9 13 "╠╩╗▒▒╔╝"] [10 15 "╚══╝"]
        [4 15 "▒▒▒▒"] [5 15 "▒⌬▒▒"] [6 15 "▒▒▒▒"] [3 15 "▒▒▒▒"] [7 15 "▒▒▒▒"] [8 15 "▒▒▒▒"]
        [13 0 "╚═╦══╦═══════╝"]
        [14 2 "╵"] [14 5 "╵"]
        [10 6 "╱"] [11 9 "╱"]
    ]
))
