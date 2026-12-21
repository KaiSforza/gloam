use canvas.nu paint
use check.nu verify
use lib.nu [fills vline]

# The Cinder Moth (act 1, normal): a moth with a scowling face, burnt-edged wings spread to the right,
# antennae, and embers where the wings have charred through.
verify "Cinder Moth" (paint 9 24 (
    (fills [[1 11 18] [2 11 18] [5 11 20] [6 11 20] [7 11 20]] "░▒░░▓░▒░░▒▓░")
    ++ (vline 1 2 10) ++ (vline 1 2 19) ++ (vline 5 7 10) ++ (vline 5 7 21) ++ (vline 3 5 3) ++ (vline 3 5 8)
    ++ [
        [0 2 "◦"] [1 3 "╲"] [1 8 "╱"] [0 9 "◦"]
        [0 10 "╭────────╮"]
        [3 10 "╰────────╯"]
        [4 10 "╭──────────╮"]
        [8 10 "╰──────────╯"]
        [2 3 "╭────┬─┤"] [3 4 "╲"] [3 7 "╱"] [4 5 "◉◉"] [5 4 "▼▲▼▲"]
        [5 8 "├─┤"] [6 3 "╰┬──┬╯"] [7 4 "╵"] [7 7 "╵"]
        [6 14 "·"] [2 15 "◦"] [7 17 "·"] [3 22 "◦"] [8 23 "·"]
    ]
))
