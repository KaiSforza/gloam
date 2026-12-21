use canvas.nu paint
use check.nu verify
use lib.nu [fills vline]

# The Mire Leech (act 1, normal): a fat leech rearing its head, a lure-lamp dangling in front of its
# face. One outline for head and body: angry brows, close-set eyes and teeth on the left, three body
# segments trailing right, on little suckers.
verify "Mire Leech" (paint 8 26 (
    (fills [[3 5 23] [4 5 23] [5 5 23]])
    ++ (vline 3 5 16) ++ (vline 3 5 20) ++ (vline 3 5 4) ++ (vline 3 5 24)
    ++ [
        [0 1 "◌╲"] [1 3 "╲"]
        [2 4 "╭───────────┬───┬───╮"]
        [3 5 "╲"] [3 10 "╱"] [4 6 "◉"] [4 9 "◉"] [5 5 "▼▲▼▲▼▲"]
        [6 4 "╰─┬──┬────┬─┴─┬─┴─┬─╯"]
        [7 6 "╵"] [7 9 "╵"] [7 14 "╵"] [7 18 "╵"] [7 22 "╵"]
    ]
))
