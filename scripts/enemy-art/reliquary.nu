use canvas.nu paint
use check.nu verify
use lib.nu [fills vline skull]

# The Reliquary, second try: the great skull in the left door, turned towards you, and a smaller
# face in each of the other two, a hand with fingers reaching out of the left.
verify "The Reliquary" (paint 15 26 (
    (fills [[2 7 12] [3 7 12] [4 7 12] [5 7 12] [6 7 12] [7 7 12] [8 7 12] [9 7 12] [10 7 12] [11 7 12] [2 14 17] [3 14 17] [4 14 17] [5 14 17] [6 14 17] [7 14 17] [8 14 17] [9 14 17] [10 14 17] [11 14 17] [2 19 23] [3 19 23] [4 19 23] [5 19 23] [6 19 23] [7 19 23] [8 19 23] [9 19 23] [10 19 23] [11 19 23]] "▒░▓▒░▒▓░")
    ++ (vline 2 11 6 "║") ++ (vline 2 11 24 "║") ++ (vline 2 11 13 "║") ++ (vline 2 11 18 "║") ++ (vline 13 13 8 "║") ++ (vline 13 13 22 "║")
    ++ (skull 3 7)
    ++ [
        [1 6 "╔══════╦════╦═════╗"]
        [7 8 "╵╵╵╵"]
        [4 14 "◉░◉"] [5 14 "▓▓▓"] [4 20 "◉░◉"] [5 20 "▓▓▓"]
        [2 8 "◌"] [2 11 "◌"] [9 15 "⌬"] [9 20 "▒▒▒"] [10 14 "▒▒▒"]
        [12 6 "╚═╦════╩════╩═══╦═╝"]
        [14 8 "╵"] [14 22 "╵"]
        [9 2 "╶═══╣"] [8 2 "▪▪"] [10 2 "▪▪"]
        [0 8 "◌"] [0 15 "◆"] [0 22 "◌"]
    ]
))
