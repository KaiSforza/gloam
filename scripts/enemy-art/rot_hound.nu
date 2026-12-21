use canvas.nu paint
use check.nu verify
use lib.nu [fills vline]

# The Rot Hound (act 1, normal): a dog gone to the mire. Ears torn to points, a snarl of teeth
# on the left, a back of spines, ribs showing through rotten fur, and a swarm of flies.
verify "Rot Hound" (paint 11 25 (
    (fills [[2 3 20] [3 3 20] [4 3 20] [5 3 20] [6 3 20] [7 3 20]])
    ++ (vline 2 7 2) ++ (vline 2 7 21)
    ++ [
        [0 3 "╷"] [0 7 "╷"] [0 11 "╱╲"] [0 15 "╱╲"] [0 19 "╱╲"]
        [1 2 "╭┴───┴─────────────╮"]
        [2 3 "╲"] [2 7 "╱"] [3 4 "◉"] [3 6 "◉"] [4 3 "▼▲▼▲▼▲▼"] [5 3 "▲▼▲▼▲▼▲"]
        [4 11 "╌╌╌╌╌╌╌╌"] [5 11 "╌╌╌╌╌╌╌╌╌"] [6 11 "╌╌╌╌╌╌╌╌"]
        [6 15 "·"] [3 17 "·"] [7 8 "◦"]
        [8 2 "╰─┬─┬────────┬─┬───╯"]
        [9 4 "│"] [9 6 "│"] [9 15 "│"] [9 17 "│"]
        [10 4 "╵"] [10 6 "╵"] [10 15 "╵"] [10 17 "╵"]
        [0 23 "◦"] [2 23 "◌"] [1 0 "◦"]
    ]
))
