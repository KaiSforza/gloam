use canvas.nu paint
use check.nu verify
use lib.nu [fills vline skull]

# The Reliquary (act 2, elite): a shrine in the shape of a house, a great skull behind the middle
# door and a small one in each side door. The doors do not stay shut. One bony hand reaches out.
verify "The Reliquary" (paint 15 26 (
    (fills [[2 12 18] [3 12 18] [4 12 18] [5 12 18] [6 12 18] [7 12 18] [8 12 18] [9 12 18] [10 12 18] [11 12 18] [2 7 10] [3 7 10] [4 7 10] [5 7 10] [6 7 10] [7 7 10] [8 7 10] [9 7 10] [10 7 10] [11 7 10] [2 20 23] [3 20 23] [4 20 23] [5 20 23] [6 20 23] [7 20 23] [8 20 23] [9 20 23] [10 20 23] [11 20 23]] "▒░▓▒░▒▓░")
    ++ (vline 2 11 6 "║") ++ (vline 2 11 24 "║") ++ (vline 2 11 11 "║") ++ (vline 2 11 19 "║") ++ (vline 13 13 8 "║") ++ (vline 13 13 22 "║")
    ++ (skull 3 12)
    ++ [
        [1 6 "╔════╦═══════╦════╗"]
        [4 8 "◉░◉"] [4 21 "◉░◉"] [5 8 "▓▓▓"] [5 21 "▓▓▓"]
        [2 13 "◌"] [2 17 "◌"] [9 15 "⌬"] [9 8 "▒▒▒"] [10 21 "▒▒▒"]
        [12 6 "╚═╦══╩═══════╩══╦═╝"]
        [14 8 "╵"] [14 22 "╵"]
        [9 2 "╶═══╣"]
        [7 13 "╵╵╵╵"] [0 8 "◌"] [0 15 "◆"] [0 22 "◌"]
    ]
))
