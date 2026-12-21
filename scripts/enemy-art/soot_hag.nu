use canvas.nu paint
use check.nu verify
use lib.nu [fills vline]

# The Soot Hag (act 3, normal): a bent old woman sooted black, a hood over a hollow face with two
# dim eyes, a shawl on a hunched back, a crooked staff in one hand.
verify "Soot Hag" (paint 8 20 (
    (fills [[3 3 7] [4 3 7] [5 3 7] [1 9 17] [2 9 17] [3 9 17] [4 9 17] [5 9 17]] "▓░▒▓▒░▓▒")
    ++ (vline 1 1 8 "┃") ++ (vline 3 5 8 "┃") ++ (vline 3 4 2 "┃") ++ (vline 1 5 18 "┃")
    ++ (vline 3 5 0 "┃") ++ (vline 7 7 4 "┃") ++ (vline 7 7 12 "┃")
    ++ [
        [0 8 "┏━━━━━━━━━┓"] [2 2 "┏━━━━━┫"]
        [1 0 "┏┓"] [2 0 "┃"] [2 1 "╹"] [3 3 "░◉░◉░"] [5 0 "┣━┫"] [6 0 "╹"]
        [6 2 "┗━┳━━━┻━━━┳━━━┳━┛"]
        [7 4 "╹"] [7 12 "╹"] [7 16 "╹"]
        [1 12 "◌"] [3 12 "╲"] [4 13 "╲"] [2 19 "·"]
    ]
))
