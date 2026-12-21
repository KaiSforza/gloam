use canvas.nu paint
use check.nu verify
use lib.nu [fills vline]

# The Spore Cluster (act 1, normal): three puffballs grown together, the big one with a snarl,
# a small domed one on top and a small one joined on the right, spores drifting off them.
verify "Spore Cluster" (paint 9 20 (
    (fills [[3 4 11] [4 4 11] [5 4 11] [6 4 11] [5 13 17] [6 13 17]])
    ++ (vline 3 6 3) ++ (vline 3 6 12) ++ (vline 5 6 18)
    ++ [
        [0 6 "╭─╮"] [1 5 "╭╯◉╰╮"]
        [2 3 "╭─┴───┴──╮"]
        [3 5 "╲"] [3 10 "╱"] [4 6 "◉"] [4 9 "◉"] [5 5 "▼▲▼▲▼▲"]
        [4 12 "├─────╮"] [5 15 "◉◉"] [6 14 "▼▲▼▲"]
        [7 3 "╰─┬────┬─┴─────╯"]
        [8 5 "╵"] [8 10 "╵"]
        [0 13 "◦"] [1 16 "◌"] [2 18 "◦"] [3 15 "·"]
    ]
))
