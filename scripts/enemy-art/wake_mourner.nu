use canvas.nu paint
use check.nu verify
use lib.nu [fills vline skull]

# The Wake Mourner (act 2, normal): a bowed figure in black, a skull face wet with tears, holding
# a funeral wreath in front of it as if it were a picture of someone.
verify "Wake Mourner" (paint 11 24 (
    (fills [[6 6 19] [7 6 19] [8 6 19] [9 6 19]] "░▓▒▓░▒▓▓")
    ++ (vline 6 9 5 "║") ++ (vline 6 9 20 "║") ++ (vline 7 7 0 "║")
    ++ (skull 0 6)
    ++ [
        [5 5 "╔═╩╩╩╩═════════╗"]
        [6 0 "╔════╣"] [7 1 "▒◯░▒"] [8 0 "╚════╣"]
        [10 5 "╚══╴ ╶══╴ ╶════╝"]
        [2 7 "·"] [2 10 "·"]
        [6 22 "◌"] [8 22 "◦"]
    ]
))
