use canvas.nu paint
use check.nu verify
use lib.nu [fills stairs vline]

# The Bog Wisp (act 1, normal): a marsh flame with a face. A teardrop of moss-light that narrows to
# a point, glaring brows, close-set eyes and a mouth of teeth, with cold sparks drifting off it.
verify "Bog Wisp" (paint 9 18 (
    (fills [[4 8 9] [5 8 9] [6 7 10]])
    ++ (stairs 2 8 "dl" 3) ++ (stairs 2 9 "dr" 3)
    ++ (vline 5 6 5) ++ (vline 5 6 12)
    ++ [
        [1 8 "╭╮"]
        [4 7 "╲░╱▒"] [5 6 "◉▒◉░▒░"] [6 6 "▼▲▼▲▒░"]
        [7 5 "╰─┬──┬─╯"]
        [8 7 "╵"] [8 10 "╵"]
        [0 14 "◦"] [2 15 "◌"] [5 15 "◦"] [7 14 "◌"]
    ]
))
