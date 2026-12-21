use canvas.nu paint
use check.nu verify
use lib.nu [fills vline]

# The Slag Beetle (act 3, normal): a beetle with a domed shell of cooled slag in three plates,
# cracked, a small head on the left with two ember eyes and feelers, six short legs.
verify "Slag Beetle" (paint 8 24 (
    (fills [[3 3 7] [4 3 7] [2 9 21] [3 9 21] [4 9 21]] "▓█▓▒▓▒█▓")
    ++ (vline 3 4 2 "┃") ++ (vline 3 4 8 "┃") ++ (vline 2 4 14 "┃") ++ (vline 2 4 18 "┃") ++ (vline 2 4 22 "┃")
    ++ (vline 6 6 3 "┃") ++ (vline 6 6 7 "┃") ++ (vline 6 6 11 "┃") ++ (vline 6 6 16 "┃") ++ (vline 6 6 21 "┃")
    ++ [
        [1 8 "┏━━━━━┳━━━┳━━━┓"] [2 2 "┏━━━━━┫"]
        [0 2 "◦"] [1 3 "╲"] [1 6 "╱"] [0 7 "◦"]
        [3 3 "░◉░◉░"]
        [5 2 "┗┳━┳━┳┻━━┳━━┻━┳━┻━━┳┛"]
        [6 5 "┃"] [7 5 "╹"] [7 3 "╹"] [7 7 "╹"] [7 11 "╹"] [7 16 "╹"] [7 21 "╹"]
        [3 10 "╲"] [4 11 "╲"] [3 16 "✦"] [2 19 "╲"]
    ]
))
