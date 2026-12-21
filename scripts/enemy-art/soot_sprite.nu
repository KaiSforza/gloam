use canvas.nu paint
use check.nu verify
use lib.nu [fills vline]

# The Soot Sprite (act 3, normal): a puff of soot with two ember eyes, its bottom edge burnt
# away to threads, smoke curling off it, a tail of ash.
verify "Soot Sprite" (paint 7 16 (
    (fills [[1 5 8] [2 5 8] [3 5 8]] "░▒░▓▒░")
    ++ (vline 1 3 4 "┃") ++ (vline 1 3 9 "┃")
    ++ [
        [0 4 "┏━━━━┓"] [2 5 "◉░◉░"]
        [4 4 "┗━╸ ╺┛"]
        [3 10 "░▒"] [4 11 "░▒░"] [5 13 "▒"] [0 1 "⠒"] [1 10 "⠔"] [2 12 "✦"] [6 6 "·"]
    ]
))
