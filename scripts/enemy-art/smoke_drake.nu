use canvas.nu paint
use check.nu verify
use lib.nu [fills vline]

# The Smoke Drake (act 3, normal): a drake of black smoke more than flesh: a long head with an
# ember eye on the left, wings of drifting smoke on its back, a trailing tail of vapour.
verify "Smoke Drake" (paint 10 27 (
    (fills [[5 2 6] [6 2 6] [7 2 6] [4 8 22] [5 8 22] [6 8 22] [7 8 22]] "░▒░▓▒░▒▓")
    ++ (vline 5 7 1 "┃") ++ (vline 5 7 7 "┃") ++ (vline 4 7 23 "┃")
    ++ [
        [3 7 "┏━━━━━━━━━━━━━━━┓"] [4 1 "┏━━━━━┫"]
        [5 2 "◉░◉░░"] [6 2 "▒▓▒░▒"]
        [8 1 "┗━━━━━┻━━━━┳━━━━━━┳━━━┛"]
        [9 12 "╹"] [9 19 "╹"]
        [0 9 "⠔▓╲     ╱▓⠢"] [1 11 "╲▓▒╲ ╱▒▓╱"] [2 12 "╲▓▒▓█╱"]
        [1 2 "⠒⠔⠢"] [0 4 "⠢"] [4 24 "⠒⠔"] [5 25 "⠢"] [6 26 "⠒"]
        [7 12 "╱"] [6 16 "╲"] [5 19 "✦"]
    ]
))
