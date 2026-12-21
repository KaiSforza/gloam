use canvas.nu paint
use check.nu verify
use lib.nu [fills vline]

# The Tallow Brute (act 1, normal): a hulking figure of rendered fat and wax, a small angry head
# sunk between its shoulders, a candle for a club over one shoulder, wax running down its body.
verify "Tallow Brute" (paint 11 22 (
    (fills [[1 5 7] [2 5 7] [3 5 7] [5 3 19] [6 3 19] [7 3 19] [8 3 19]] "░▒░░▒▒░░▒")
    ++ (vline 1 3 4) ++ (vline 1 3 8) ++ (vline 5 8 2) ++ (vline 5 8 20) ++ (vline 1 2 17) ++ (vline 1 2 19)
    ++ [
        [0 18 "▲"] [0 4 "╭───╮"]
        [1 5 "╲"] [1 7 "╱"] [2 5 "◉"] [2 7 "◉"] [3 5 "▼▲▼"]
        [1 17 "╭─╮"] [2 17 "│▒│"] [3 17 "╰┬╯"]
        [4 2 "╭─┴───┴─────────┴─╮"]
        [6 6 "╌╌╌╌╌╌╌╌"] [9 2 "╰──┬──────────┬───╯"]
        [10 5 "╵"] [10 16 "╵"]
        [6 14 "·"] [7 10 "◦"]
    ]
))
