use canvas.nu paint
use check.nu verify
use lib.nu [fills vline stairs]

# The Reed Shade (act 1, normal): a bundle of reeds standing up as a pale shape, a hollow face on
# the left, narrowing to a point where it hovers over the water. It starts with a Ward, so a
# few reeds fan out round it like a screen. Rounded light lines, moss for fill.
verify "Reed Shade" (paint 9 15 (
    (fills [[2 3 9] [3 3 9] [4 3 9] [5 4 8] [6 5 7]] "░▒░░▒▒░▒")
    ++ (vline 2 4 2) ++ (vline 2 4 10)
    ++ (stairs 5 2 "dr" 3) ++ (stairs 5 10 "dl" 3)
    ++ [
        [0 2 "╲"] [0 4 "╷"] [0 6 "╷"] [0 8 "╷"] [0 10 "╱"]
        [1 2 "╭─┴─┴─┴─╮"]
        [2 4 "◉░◉░░"] [3 4 "▒░░▒▒"] [4 5 "░▒░"]
        [8 5 "╰─╯"]
        [1 0 "◦"] [5 12 "·"] [3 12 "◌"] [8 2 "·"]
    ]
))
