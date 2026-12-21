use canvas.nu paint
use check.nu verify
use lib.nu [fills vline skull]

# The Hollow Penitent (act 2, normal): a penitent in a pointed hood with two holes for eyes and
# nothing behind them, a rope belt, a stub of candle in one hand.
verify "Hollow Penitent" (paint 10 16 (
    (fills [[1 8 9] [2 7 10] [3 6 11] [4 6 11] [5 6 11] [6 6 11] [7 6 11] [8 6 11]] "▒░▓▒▒░▓░")
    ++ (vline 4 8 5 "║") ++ (vline 4 8 12 "║")
    ++ [
        [0 8 "╱╲"] [1 7 "╱"] [2 6 "╱"] [3 5 "╱"] [1 10 "╲"] [2 11 "╲"] [3 12 "╲"]
        [2 7 "◉░◉░"] [3 6 "▓▓▓▓▓▓"]
        [6 6 "╌╌╌╌╌╌"] [5 8 "⌬"]
        [9 5 "╚═╴ ╶══╝"]
        [5 14 "◌"] [6 14 "╷"] [7 12 "╠═╝"]
    ]
))
