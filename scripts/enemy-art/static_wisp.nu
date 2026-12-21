use canvas.nu paint
use check.nu verify
use lib.nu [fills vline]

# The Static Wisp, second try: a ring of ash cut like a hexagon so it is not the Soot Sprite's box.
verify "Static Wisp" (paint 8 17 (
    (fills [[2 7 8] [3 6 9] [4 7 8]] "░▒░▓▒░")
    ++ (vline 3 3 5 "┃") ++ (vline 3 3 10 "┃")
    ++ [
        [1 6 "┏━━┓"] [2 5 "┏┛"] [2 9 "┗┓"] [3 6 "◉░░◉"]
        [4 5 "┗┓"] [4 9 "┏┛"] [5 6 "┗╸╺┛"]
        [0 3 "✦"] [1 4 "╲"] [0 12 "✦"] [1 11 "╱"] [3 12 "╲"] [4 13 "╱"] [5 12 "╲"] [3 3 "╱"] [4 2 "╱"] [5 3 "╲"]
        [6 8 "╱"] [7 7 "╱"] [7 6 "✦"]
    ]
))
