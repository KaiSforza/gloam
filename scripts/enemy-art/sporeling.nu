use canvas.nu paint
use check.nu verify
use lib.nu [fills vline]

# The Sporeling (act 1, normal): what a Spore Cluster leaves behind, a puffball the size of a fist
# that still has a face.
verify "Sporeling" (paint 5 13 (
    (fills [[1 4 7] [2 4 7]])
    ++ (vline 1 2 3) ++ (vline 1 2 8)
    ++ [
        [0 3 "╭────╮"] [1 4 "◉◉"] [2 4 "▼▲▼▲"]
        [3 3 "╰┬──┬╯"] [4 4 "╵"] [4 7 "╵"]
        [0 0 "◦"] [1 10 "◌"] [3 11 "·"]
    ]
))
