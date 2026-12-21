use canvas.nu paint
use check.nu verify
use lib.nu [fills vline beam]

# The Twin Bell (act 1, elite): one bell, hung from a rotten beam, turned three-quarters to the
# player. The face is on its left, a broad flank with a hex to the right, a frown in the rim and a
# clapper like a tongue. The Twin Bells fight has two of these.
verify "Twin Bell" (paint 15 20 (
    (fills [[3 8 10] [4 7 11] [5 6 12] [6 5 13] [7 4 14] [8 3 15] [9 3 16] [10 3 16] [11 3 16]])
    ++ [
        [0 9 "╷"] [1 9 "│"]
        [2 7 "╭─┴─╮"]
        [3 7 "╱"] [4 6 "╱"] [5 5 "╱"] [6 4 "╱"] [7 3 "╱"] [8 2 "╱"]
        [3 11 "╲"] [4 12 "╲"] [5 13 "╲"] [6 14 "╲"] [7 15 "╲"] [8 16 "╲"] [9 17 "╲"]
        [9 2 "│"] [10 2 "│"] [11 2 "│"] [10 17 "│"] [11 17 "│"]
        [6 6 "╲"] [6 10 "╱"] [7 7 "◉"] [7 9 "◉"]
        [9 4 "▼▲▼▲▼▲▼"] [10 4 "╌╌╌╌╌"] [8 13 "⌬"]
        [11 1 "╭╯"] [11 17 "╰╮"] [12 1 "╰───────┬────────╯"]
        [13 9 "│"] [14 8 "╶╯"]
    ]
))
