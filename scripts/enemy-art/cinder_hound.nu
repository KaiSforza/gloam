use canvas.nu paint
use check.nu verify
use lib.nu [fills vline shift]

# The Cinder Hound (act 3, normal): a lean hound burnt to its ribs, ears broken to stubs, a long
# snout with nothing in the mouth, cracks that still glow, smoke rising off its back.
verify "Cinder Hound" (paint 11 28 (
    ((
    (fills [[4 2 7] [5 2 7] [6 2 7] [2 9 20] [3 9 20] [4 9 20] [5 9 20] [6 9 20]] "░▒▓░▒░▓▒")
    ++ (vline 2 2 8 "┃") ++ (vline 4 6 8 "┃") ++ (vline 4 6 1 "┃") ++ (vline 2 6 21 "┃")
    ++ (vline 8 9 3 "┃") ++ (vline 8 9 6 "┃") ++ (vline 8 9 15 "┃") ++ (vline 8 9 19 "┃")
    ++ [
        [1 8 "┏━━━━━━━━━━━━┓"] [3 1 "┏┻━━┻━━┫"]
        [2 2 "╻"] [2 5 "╻"] [4 3 "◉░◉░░"] [5 2 "░░░░░░"] [6 2 "▒░▒░▒░"]
        [7 1 "┗━┳━━┳━┻━━━━━━┳━━━┳━┛"]
        [10 3 "╹"] [10 6 "╹"] [10 15 "╹"] [10 19 "╹"]
        [3 12 "╲"] [4 13 "╲"] [5 14 "╲"] [3 16 "╲"] [4 17 "╲"] [5 18 "╲"] [6 12 "✦"]
        [0 11 "⠔"] [0 15 "⠒"] [0 18 "⠢"] [2 22 "⠒"] [3 23 "⠔"]
    ]
    ) | shift 3) ++ [
        [4 0 "┏━━━┫"] [5 0 "┃▒░▒"] [6 0 "┃░▓░"] [7 0 "┗━━━┻"] [5 1 "▪"]
        [6 24 "┣┓"] [7 25 "┗╸"]
    ]
))
