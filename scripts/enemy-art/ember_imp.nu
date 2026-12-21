use canvas.nu paint
use check.nu verify
use lib.nu [fills vline]

# The Ember Imp (act 3, normal): a small imp made of cinder, ears broken to stubs, two ember
# eyes, thin arms, a tail that ends in a spark.
verify "Ember Imp" (paint 9 18 (
    (fills [[2 4 7] [3 4 7] [5 3 9] [6 3 9]] "░▒░▓▒░")
    ++ (vline 2 3 3 "┃") ++ (vline 2 3 8 "┃") ++ (vline 5 6 2 "┃") ++ (vline 5 6 10 "┃")
    ++ [
        [0 4 "╻"] [0 7 "╻"]
        [1 3 "┏┻━━┻┓"] [2 4 "◉░░◉"] [3 4 "░▒░▒"]
        [4 2 "┏┻━━━━┻━┓"]
        [5 0 "╺━┫"] [6 10 "┣━━━╸"] [6 15 "✦"]
        [7 2 "┗━┳━━━┳━┛"]
        [8 4 "╹"] [8 8 "╹"]
        [0 1 "⠒"] [1 11 "⠔"]
    ]
))
