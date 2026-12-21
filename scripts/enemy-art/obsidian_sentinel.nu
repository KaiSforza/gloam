use canvas.nu paint
use check.nu verify
use lib.nu [fills vline]

# The Obsidian Sentinel (act 3, elite): a guard cut from black glass, a plain helm with two
# horn stubs and two dim eyes, a great slab of a shield held out to the right with shards along
# its edge, nothing in its face to read.
verify "Obsidian Sentinel" (paint 15 26 (
    (fills [[2 5 10] [3 5 10] [4 5 10] [6 3 12] [7 3 12] [8 3 12] [9 3 12] [10 3 12] [4 16 23] [5 16 23] [6 16 23] [7 16 23] [8 16 23] [9 16 23] [10 16 23]] "▓█▓▒▓█▒▓")
    ++ (vline 2 4 4 "┃") ++ (vline 2 4 11 "┃") ++ (vline 6 10 2 "┃") ++ (vline 6 10 13 "┃") ++ (vline 12 13 5 "┃") ++ (vline 12 13 11 "┃")
    ++ (vline 4 10 15 "┃") ++ (vline 4 10 24 "┃")
    ++ [
        [0 6 "╻"] [0 9 "╻"] [1 4 "┏━┻━━┻━┓"] [3 6 "◉░◉"]
        [5 2 "┏━┻━━━━━━┻━┓"]
        [11 2 "┗━━┳━━━━━┳━┛"]
        [14 5 "╹"] [14 11 "╹"]
        [7 13 "┣━┫"] [3 19 "╸✦╺"] [14 3 "░▓╹▓░"] [14 9 "░▓╹▓░"]
        [3 15 "┏━━━━━━━━┓"] [11 15 "┗━━━━━━━━┛"]
        [2 17 "╱╲"] [2 21 "╱╲"]
        [5 20 "╱"] [6 19 "╱"] [7 18 "╱"] [8 21 "⌬"]
        [8 7 "◌"] [7 5 "╱"] [9 10 "╲"]
    ]
))
