use canvas.nu paint
use check.nu verify
use lib.nu [fills vline skull]

# The Coffin Mimic (act 2, normal): a coffin on four legs with the lid lifted: eyes and a row of
# square teeth in the dark, a tongue hanging out, a hex on the side.
verify "Coffin Mimic" (paint 10 24 (
    (fills [[1 12 20] [2 12 20] [3 12 20] [5 4 20] [6 4 20] [7 4 20]] "▓▒▓▓░▒▓▒")
    ++ [[2 3 "▓▓▓▓▓▓"] [3 3 "▓▓▓▓▓▓"]]
    ++ (vline 1 3 21 "║") ++ (vline 5 7 3 "║") ++ (vline 5 7 21 "║")
    ++ [
        [0 11 "╔═════════╗"] [1 11 "╱"] [2 10 "╱"] [3 9 "╱"]
        [2 5 "◉"] [2 8 "◉"] [3 4 "▄▀▄▀▄"]
        [4 3 "╔═════════════════╣"]
        [8 3 "╚══╦═══╦═════╦══╦═╝"]
        [9 6 "╵"] [9 10 "╵"] [9 16 "╵"] [9 19 "╵"]
        [5 0 "▒▒▒"] [6 12 "⌬"] [6 7 "·"] [5 17 "╲"]
    ]
))
