use canvas.nu paint
use check.nu verify
use lib.nu [fills vline skull]

# The Ossuary Knight (act 2, elite): a knight made of the bones of a crypt: a skull helm with a
# jaw of bars, a ribcage for a breastplate, one hand on the broken stump of a sword.
verify "Ossuary Knight" (paint 15 26 (
    (fills [[2 5 10] [3 5 10]] "░▓░▒░▓")
    ++ [[6 3 "░░░░░░░░░░░░░░░"] [7 3 "▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓"] [8 3 "░░░░░░░░░░░░░░░"] [9 3 "▓▓▓▓▓▓▓▓▓▓▓▓▓▓▓"] [10 3 "░░░░░░░░░░░░░░░"]]
    ++ (vline 2 3 4 "║") ++ (vline 2 3 11 "║") ++ (vline 6 10 2 "║") ++ (vline 6 10 18 "║") ++ (vline 1 7 22 "║") ++ (vline 12 13 5 "║") ++ (vline 12 13 15 "║")
    ++ [
        [1 4 "╔══════╗"] [2 5 "◉░░◉░░"] [3 5 "░▼▼░░░"]
        [4 4 "╚╦╦╦╦╦╦╝"]
        [5 2 "╔══╩╩╩╩╩╩═══════╗"]
        [8 18 "╠═══╣"] [9 22 "║"]
        [0 21 "╱╲"] [10 20 "╔═╩═╗"] [11 20 "╵"] [11 24 "╵"]
        [11 2 "╚══╦═════════╦══╝"]
        [6 3 "╔═══╗"] [7 3 "║▒⌬▒║"] [8 3 "║▓▒▓║"] [9 3 "╚═══╝"] [0 21 "╱▓╲"] [1 21 "║▓║"] [2 21 "║▓║"] [3 21 "║▓║"] [4 21 "║▓║"] [5 21 "║▓║"] [6 21 "║▓║"] [7 21 "╚╦╝"] [8 14 "⌬"] [7 8 "╱"] [9 11 "╲"]
        [13 5 "║"] [14 5 "╵"] [14 15 "╵"]
    ]
))
