use canvas.nu paint
use check.nu verify
use lib.nu [fills vline]

# The Candle Wraith (act 1, normal): a candle that has burned itself a face. A tall flame for
# hair, brows and teeth in the soft wax, one hooked arm, and wax dripping into a pool.
verify "Candle Wraith" (paint 11 20 (
    (fills [[3 5 10] [4 5 10] [5 5 10] [6 5 10] [7 5 10] [8 5 10]] "░░░▒░░")
    ++ (vline 3 8 4) ++ (vline 3 8 11)
    ++ [
        [0 6 "╱╲"] [1 5 "╱▒▒╲"]
        [1 7 "╷"] [2 4 "╭──┴───╮"]
        [3 5 "╲░░╱▒▒"] [4 5 "◉░◉▒░▒"] [5 5 "▼▲▼▲░▒"]
        [5 11 "├──╮"] [6 14 "│"] [7 14 "╵"]
        [9 4 "╰┬─┬─┬─╯"]
        [10 2 "░▒░░▒░░▒░░▒░░"]
        [10 5 "╵"] [10 7 "╵"] [10 9 "╵"]
    ]
))
