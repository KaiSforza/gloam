use canvas.nu paint
use check.nu verify
use lib.nu [fills vline]

# The Charred Zealot (act 3, normal): a fanatic burnt to a cinder, arms raised in prayer with a
# spark in each hand, a hood over a blackened face, the robe scorched to rags.
verify "Charred Zealot" (paint 10 16 (
    (fills [[2 5 8] [3 5 8] [5 4 9] [6 4 9] [7 4 9] [8 4 9]] "▓▒░▓▒▓░▒")
    ++ (vline 2 3 4 "┃") ++ (vline 2 3 9 "┃") ++ (vline 5 8 3 "┃") ++ (vline 5 8 10 "┃")
    ++ [
        [1 4 "┏━━━━┓"] [2 5 "◉░◉░"] [3 5 "▓▒░▓"]
        [4 3 "┳┻━━━━┻┳"] [4 0 "┗━━"] [4 11 "━━┛"] [1 0 "╻"] [2 0 "┃"] [3 0 "┃"] [1 13 "╻"] [2 13 "┃"] [3 13 "┃"]
        [0 0 "✦"] [0 13 "✦"]
        [9 3 "┗━╸ ╺━━┛"]
        [6 6 "╲"] [7 7 "╱"] [5 8 "✦"]
        [0 6 "⠒"] [0 8 "⠔"]
    ]
))
