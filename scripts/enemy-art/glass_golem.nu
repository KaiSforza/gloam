use canvas.nu paint
use check.nu verify
use lib.nu [fills vline stairs]

# The Glass Golem (act 3, normal): a hunched golem of black glass with a plain head turned left,
# hollow ember eyes and no mouth, cracks that still glow, shards drifting off it. It starts with
# a Ward. Heavy lines (the Ashfall), obsidian fill.
verify "Glass Golem" (paint 11 20 (
    (fills [[1 3 7] [2 3 7] [4 2 16] [5 2 16] [6 2 16] [7 2 16] [8 2 16]] "▓█▒▓█▓▒█")
    ++ (vline 1 2 2 "┃") ++ (vline 1 2 8 "┃") ++ (vline 4 8 1 "┃") ++ (vline 4 8 17 "┃")
    ++ [
        [0 2 "┏━━━━━┓"] [1 3 "◉░◉░░"] [2 3 "▒░▒░▒"]
        [3 1 "┏┻━━━━━┻━━━━━━━━┓"]
        [9 1 "┗━━┳━━━━━━━━━┳━━┛"]
        [10 4 "╹"] [10 14 "╹"]
        [5 6 "╲"] [6 7 "╲"] [6 11 "╱"] [7 12 "╱"] [5 13 "✦"] [7 4 "◇"]
        [2 18 "✦"] [0 12 "⠒"] [1 15 "⠔"] [6 19 "·"]
    ]
))
