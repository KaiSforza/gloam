use canvas.nu paint
use check.nu verify
use lib.nu [fills vline]

# The Gale Harrier (act 3, normal): a hawk of the ash wind, a hooked beak and one dull eye on
# the left, wings swept up and burnt to rags, tail feathers trailing.
verify "Gale Harrier" (paint 9 24 (
    (fills [[5 3 6] [6 3 6] [4 8 17] [5 8 17] [6 8 17]] "░▒▓░▒▓▒░")
    ++ (vline 5 6 2 "┃") ++ (vline 5 6 7 "┃") ++ (vline 4 6 18 "┃")
    ++ [
        [3 7 "┏━━━━━━━━━━┓"] [4 2 "┏━━━━┫"]
        [5 0 "◂▓"] [5 3 "◉░░░"]
        [7 2 "┗━━━━┻━━━┳━━┳━━━┛"]
        [8 11 "╹"] [8 14 "╹"]
        [0 10 "╱▒▒▒▒╲"] [1 9 "╱▒▒▒▒▒▒╲"] [2 8 "╱▒▒▒▒▒▒▒▒╲"]
        [4 19 "╲"] [5 20 "╲▒"] [6 21 "╲▒"] [7 22 "╲▒"]
        [1 1 "⠒⠔"] [8 5 "⠒⠢"] [3 3 "·"]
    ]
))
