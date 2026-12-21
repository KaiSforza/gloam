use canvas.nu paint
use check.nu verify

# Gutter Rat, picasso style: a sewer rat that has seen things. Eyes at different heights, a chewed
# ear, a jaw full of the wrong teeth, bumps down its back, three and a half legs and a kinked tail.
verify "Gutter Rat" (paint 10 26 [
    # insides first
    [3 3 "░▒▒▒░░▒"] [4 3 "▒▒░░▒▒▒"] [5 3 "░▒▒▒▒░░"]
    [4 11 "▒▒░░▒▒░░"] [5 11 "░▒▒▒▒▒▒░"] [6 11 "▒░░▒▒▒░░"]
    # ears: one whole, one chewed
    [0 3 "╭─╮"] [1 3 "│▒│"] [0 8 "╭─╴"] [1 8 "│▒╲"]
    # a taller bump on the back
    [2 12 "╭╮"] [1 16 "╭╮"] [2 16 "││"]
    # head and back
    [2 2 "╭┴─┴──┴─╮"]
    [3 2 "│"] [4 2 "│"] [5 2 "│"] [6 2 "│"]
    [3 10 "├─┴┴──┴┴─╮"]
    [4 10 "│"] [5 10 "│"] [6 10 "│"]
    [4 19 "│"] [5 19 "├─╮"] [6 19 "│"] [6 21 "╰╮"] [7 22 "│"] [8 22 "╰─╴"]
    [7 2 "╰─┬──┬──┴───┬────╯"]
    # the face: one big eye high, one lower, a nose off to one side, bad teeth
    [3 4 "◉"] [5 8 "◉"] [4 3 "▼"] [6 3 "▼▒▼▼░▒▼"]
    [4 0 "╌╌"] [5 0 "╌"] [6 0 "╌╌"]
    # scars and a bald patch
    [4 12 "╱╱╱"] [5 15 "·  ·"]
    # legs: one long, one stub, none where the third should be
    [8 4 "│"] [9 4 "╵"] [8 7 "╵"] [8 14 "╵"]
])
