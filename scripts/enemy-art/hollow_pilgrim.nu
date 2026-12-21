use canvas.nu paint
use check.nu verify
use lib.nu [fills vline]

# The Hollow Pilgrim (act 1, normal): a robed walker with a staff, a hood with nothing in it but
# two eyes and teeth, a hollow ring on its chest. It chants, and it grows stronger as it walks.
verify "Hollow Pilgrim" (paint 11 17 (
    (fills [[1 6 9] [2 6 9] [3 6 9] [5 4 11] [6 4 11] [7 4 11] [8 4 11]] "░▒░░▒▒░")
    ++ (vline 1 3 5) ++ (vline 1 3 10) ++ (vline 5 8 3) ++ (vline 5 8 12) ++ (vline 2 9 1)
    ++ [
        [0 1 "◇"] [1 1 "╷"] [10 1 "╵"]
        [0 5 "╭────╮"] [1 6 "╲"] [1 9 "╱"] [2 7 "◉◉"] [3 6 "▼▲▼▲"]
        [4 3 "╭─┴────┴─╮"]
        [6 7 "◌"]
        [6 1 "├─┤"] [9 3 "╰─┬────┬─╯"]
        [10 4 "╶╯"] [10 9 "╶╯"]
        [2 14 "◦"] [4 15 "·"] [6 14 "◦"]
    ]
))
