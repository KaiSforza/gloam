use canvas.nu paint
use check.nu verify
use lib.nu [fills vline skull]

# The Shroud Widow (act 2, normal): a mourner under a veil, a skull face with tear tracks on the
# left, a torn gown with folds, a candle drifting at her side.
verify "Shroud Widow" (paint 11 18 (
    (fills [[1 3 9] [2 3 9] [3 3 9] [5 2 15] [6 2 15] [7 2 15] [8 2 15] [9 2 15]] "▒▓░▒▒▓░▓")
    ++ (vline 1 3 2 "║") ++ (vline 1 3 10 "║") ++ (vline 5 9 1 "║") ++ (vline 5 9 16 "║")
    ++ [
        [0 2 "╔═══════╗"] [1 3 "◉░◉"] [2 4 "▼"] [3 3 "·░·"]
        [4 1 "╔╩═══════╩═════╗"]
        [7 8 "⌬"] [5 4 "╱"] [6 7 "╱"] [7 12 "╱"] [8 5 "╱"] [8 13 "╱"]
        [10 1 "╚═══╴ ╶══╴ ╶═══╝"]
        [1 0 "◦"] [2 0 "◌"]
    ]
))
