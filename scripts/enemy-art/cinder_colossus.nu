use canvas.nu paint
use check.nu verify
use lib.nu [fills vline]

# The Cinder Colossus (act 3, elite): a giant burnt out to a shell, a small hollow head on huge
# shoulders, arms hanging like logs, a crack of embers down the chest, sparks off its back.
verify "Cinder Colossus" (paint 14 25 (
    (fills [[1 7 11] [2 7 11] [4 5 19] [5 5 19] [6 5 19] [7 5 19] [8 5 19] [9 5 19] [5 1 2] [6 1 2] [7 1 2] [8 1 2] [5 22 23] [6 22 23] [7 22 23] [8 22 23] [9 1 2] [9 22 23]] "▓▒▓█▓░▒▓")
    ++ (vline 1 2 6 "┃") ++ (vline 1 2 12 "┃") ++ (vline 4 9 4 "┃") ++ (vline 4 9 20 "┃")
    ++ (vline 5 9 0 "┃") ++ (vline 5 9 3 "┃") ++ (vline 5 9 21 "┃") ++ (vline 5 9 24 "┃")
    ++ (vline 11 12 8 "┃") ++ (vline 11 12 16 "┃")
    ++ [
        [0 6 "┏━━━━━┓"] [1 8 "◉░◉"] [2 7 "░▒░▒░"]
        [3 4 "┏━┻━━━━━┻━━━━━━━┓"]
        [4 0 "┏━━┓"] [10 0 "┗━━┛"] [4 21 "┏━━┓"] [10 21 "┗━━┛"]
        [10 4 "┗━━━┳━━━━━━━┳━━━┛"]
        [13 6 "▓▓╹▓▓"] [13 14 "▓▓╹▓▓"]
        [5 9 "╲"] [6 10 "╲"] [7 11 "╱"] [8 12 "╱"] [7 15 "✦"]
        [1 15 "✦"] [2 18 "✦"] [1 19 "·"] [0 22 "⠒"]
    ]
))
