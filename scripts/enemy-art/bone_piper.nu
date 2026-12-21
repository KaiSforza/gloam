use canvas.nu paint
use check.nu verify
use lib.nu [fills vline skull]

# The Bone Piper (act 2, normal): a skeleton in a ragged cloak playing a long pipe made from a
# thigh bone, the notes drifting off as pale lights.
verify "Bone Piper" (paint 11 18 (
    (fills [[6 5 14] [7 5 14] [8 5 14]] "░▓▒▓░▓▒▒")
    ++ (vline 6 8 4 "║") ++ (vline 6 8 15 "║")
    ++ (skull 0 5)
    ++ [
        [3 0 "▀·▀▀▀"]
        [5 4 "╔═╩╩╩╩═════╗"]
        [9 4 "╚═╦══╴ ╶══╦╝"]
        [10 6 "╵"] [10 14 "╵"]
        [0 1 "◦"] [1 0 "·"] [2 2 "◌"] [7 9 "⌬"]
    ]
))
