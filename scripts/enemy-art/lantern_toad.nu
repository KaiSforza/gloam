use canvas.nu paint
use check.nu verify
use lib.nu [fills vline]

# The Lantern Toad (act 1, normal): a squat marsh toad with eyes on top of its head, a wide mouth of
# teeth and warts, and a lantern hung from a pole on its back to lure things in.
verify "Lantern Toad" (paint 11 24 (
    (fills [[5 3 18] [6 3 18] [7 3 18] [8 3 18]])
    ++ (vline 5 8 2) ++ (vline 5 8 19)
    ++ [
        [0 14 "╭─╮"] [1 14 "│◌│"] [2 14 "╰┬╯"] [3 15 "│"]
        [2 3 "╭─╮"] [2 7 "╭─╮"] [3 3 "│◉│"] [3 7 "│◉│"]
        [4 2 "╭┴─┴─┴─┴─────┬───╮"] [4 15 "┴"]
        [6 3 "▼▲▼▲▼▲▼▲▼▲"] [7 3 "╌╌╌╌╌╌╌╌╌╌"] [5 5 "▒"] [5 8 "▒"]
        [6 14 "·"] [7 17 "◦"] [5 17 "·"]
        [9 2 "╰─┬─┬──────┬─┬───╯"]
        [10 4 "╵"] [10 6 "╵"] [10 13 "╵"] [10 15 "╵"]
        [0 20 "◦"] [2 19 "◌"]
    ]
))
