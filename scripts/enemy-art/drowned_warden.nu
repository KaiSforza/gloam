use canvas.nu paint
use check.nu verify
use lib.nu [fills vline]

# The Drowned Warden (act 1, elite): a jailer pulled out of the marsh in his armour. Water runs
# out of the helm, his eyes burn in the slit, and a spiked shield is held out to the right.
verify "The Drowned Warden" (paint 15 26 (
    (fills [[2 4 10] [3 4 10] [4 4 10] [6 2 13] [7 2 13] [8 2 13] [9 2 13] [10 2 13] [11 2 13] [4 17 23] [5 17 23] [6 17 23] [7 17 23] [8 17 23] [9 17 23]] "░▒▓▒░░▒▓░▒")
    ++ (vline 2 4 3) ++ (vline 2 4 11) ++ (vline 6 11 1) ++ (vline 6 11 14) ++ (vline 5 9 16) ++ (vline 5 9 24) ++ (vline 13 13 3) ++ (vline 13 13 12)
    ++ [
        [0 2 "╱"] [0 12 "╲"] [0 7 "◦"]
        [1 3 "╭───────╮"]
        [2 4 "╲"] [2 10 "╱"] [3 6 "◉"] [3 8 "◉"] [4 5 "▼▲▼▲▼"]
        [5 1 "╭─┴───────┴──╮"]
        [8 5 "╌╌╌╌╌╌╌╌"]
        [12 1 "╰─┬────────┬─╯"]
        [14 3 "╵"] [14 12 "╵"]
        [3 18 "▲"] [3 20 "▲"] [3 22 "▲"]
        [4 16 "╭───────╮"] [9 16 "╰╮▒░▒░▒╭╯"] [10 17 "╰─────╯"] [7 20 "⌬"]
        [7 14 "├─"] [7 16 "┤"]
        [6 0 "◦"] [9 0 "◦"] [13 17 "◦"] [14 20 "░▒░░▒░"]
    ]
))
