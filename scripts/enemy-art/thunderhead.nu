use canvas.nu paint
use check.nu verify
use lib.nu [fills vline]

# The Thunderhead (act 3, elite): an anvil of storm cloud burnt to ash, a flat dark slab with a
# stalk under it, a hollow face on the stalk and a bolt that never quite strikes. Rain falls
# either side.
verify "Thunderhead" (paint 14 26 (
    (fills [[1 3 22] [2 3 22] [4 9 17] [5 9 17] [6 9 17] [7 9 17] [8 9 17] [9 9 17] [10 8 18] [11 7 19]] "▓▒░▓▒▓░▒")
    ++ (vline 1 2 2 "┃") ++ (vline 1 2 23 "┃") ++ (vline 4 8 8 "┃") ++ (vline 4 8 18 "┃")
    ++ [
        [0 2 "┏━━━━━━━━━━━━━━━━━━━━┓"]
        [3 2 "┗━━━━━┓"] [3 18 "┏━━━━┛"]
        [3 9 "▓▒▓░▓▒▓░▓"] [9 8 "╱"] [10 7 "╱"] [11 6 "╱"] [9 18 "╲"] [10 19 "╲"] [11 20 "╲"]
        [5 10 "◉░◉"] [6 10 "▒▒▒"]
        [4 15 "╲"] [5 16 "╲"] [6 15 "╱"] [7 14 "╱"] [8 15 "╲"] [8 16 "✦"]
        [4 3 "╱"] [5 5 "╱"] [6 2 "╱"] [7 4 "╱"] [5 21 "╱"] [7 23 "╱"] [6 24 "╱"]
        [12 3 "░▒░░▒░░▒░░▒░░▒░░▒░░"] [13 6 "▒░▒░▒░▒░▒░▒░▒░"]
    ]
))
