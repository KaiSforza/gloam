use canvas.nu paint
use check.nu verify
use lib.nu [fills vline]

# The Hail Wisp (act 3, normal): a wisp of cold ash drawn to a point, two pale eyes, a burnt edge
# along the bottom, hailstones drifting round it.
verify "Hail Wisp" (paint 8 17 (
    (fills [[1 8 9] [2 7 10] [3 6 11] [4 6 11] [5 6 11] [6 6 11]] "░▒░▓░▒")
    ++ (vline 4 6 5 "┃") ++ (vline 4 6 12 "┃")
    ++ [
        [0 8 "╱╲"] [1 7 "╱"] [2 6 "╱"] [3 5 "╱"] [1 10 "╲"] [2 11 "╲"] [3 12 "╲"]
        [3 7 "◉░◉"] [5 7 "▓▓▒░"]
        [7 5 "┗━╸ ╺━━┛"]
        [1 1 "◦"] [4 14 "◌"] [6 15 "◦"] [0 13 "·"] [3 0 "◦ ◌"]
    ]
))
