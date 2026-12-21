use canvas.nu paint
use check.nu verify
use lib.nu [fills vline]

# The Marsh Crawler (act 1, normal): a many-legged crawler, its snarling head on the left with
# feelers joined to a ridged shell of three plates with spines, and a row of legs.
verify "Marsh Crawler" (paint 9 26 (
    (fills [[3 4 7] [4 4 7] [5 4 7] [2 9 12] [3 9 12] [4 9 12] [5 9 12] [2 14 18] [3 14 18] [4 14 18] [5 14 18] [2 20 23] [3 20 23] [4 20 23] [5 20 23]])
    ++ (vline 2 5 13) ++ (vline 2 5 19) ++ (vline 3 5 8) ++ (vline 2 5 24) ++ (vline 3 5 3)
    ++ [
        [0 2 "◦"] [1 3 "╲"] [1 7 "╱"] [0 8 "◦"]
        [2 3 "╭────┤"] [3 4 "╲"] [3 7 "╱"] [4 4 "░◉◉▒"] [5 4 "▼▲▼▲"]
        [6 3 "╰┬──┬┴"] [7 4 "│"] [7 7 "│"] [8 4 "╵"] [8 7 "╵"]
        [0 11 "▲"] [0 16 "▲"] [0 21 "▲"]
        [1 8 "╭────┬─────┬────╮"]
        [6 9 "──┬─┴─┬─┬─┴─┬─┬╯"]
        [7 11 "│"] [7 15 "│"] [7 17 "│"] [7 21 "│"] [7 23 "│"]
        [8 11 "╵"] [8 15 "╵"] [8 17 "╵"] [8 21 "╵"] [8 23 "╵"]
    ]
))
