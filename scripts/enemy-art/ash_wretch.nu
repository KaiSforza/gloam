use canvas.nu paint
use check.nu verify
use lib.nu [fills vline]

# The Ash Wretch (act 3, normal): a hunched thing of ash and cinder, a hollow face, one long arm
# reaching for you, the hem and the edges crumbling away.
verify "Ash Wretch" (paint 9 24 (
    (fills [[1 6 9] [2 6 9] [4 5 17] [5 5 17] [6 5 17] [7 5 17]] "░▒░▓▒░▒▓")
    ++ (vline 1 2 5 "┃") ++ (vline 1 2 10 "┃") ++ (vline 4 7 4 "┃") ++ (vline 4 7 18 "┃")
    ++ [
        [0 5 "┏━━━━┓"] [1 6 "◉░░◉"] [2 6 "░▒░░"]
        [3 4 "┏┻━━━━┻━━━━━━━┓"]
        [8 4 "┗━╸ ╺━━╸ ╺━━━━┛"]
        [1 13 "┏━━━━┓"] [2 13 "┃░▒✦▓┃"] [3 13 "┻"] [3 18 "┫"] [6 1 "┏━━┫"] [7 1 "┃"] [8 0 "╺┛"] [5 19 "▒░"] [4 21 "░"] [6 20 "░▒"] [7 20 "·"]
    ]
))
