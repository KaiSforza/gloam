use canvas.nu paint
use check.nu verify
use lib.nu [fills vline]

# The Static Wisp (act 3, normal): a charge of lightning held in a ring of ash, two pale eyes, arcs
# crackling off it and a tail of sparks.
verify "Static Wisp" (paint 8 17 (
    (fills [[2 6 9] [3 6 9] [4 6 9]] "░▒░▓▒░")
    ++ (vline 2 4 5 "┃") ++ (vline 2 4 10 "┃")
    ++ [
        [1 5 "┏━━━━┓"] [2 6 "◉░░◉"]
        [5 5 "┗━╸ ╺┛"]
        [0 3 "✦"] [1 4 "╲"] [0 12 "✦"] [1 11 "╱"] [3 12 "╲"] [4 13 "╱"] [5 12 "╲"] [3 3 "╱"] [4 2 "╱"] [5 3 "╲"]
        [6 8 "╱"] [7 7 "╱"]
    ]
))
