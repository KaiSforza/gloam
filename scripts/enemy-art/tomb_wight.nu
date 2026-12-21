use canvas.nu paint
use check.nu verify
use lib.nu [fills vline skull]

# The Tomb Wight (act 2, normal): a crowned skull rising out of its tomb, the crown rusted to a
# band, a shroud that wears away to threads at the hem, one hand reaching for you.
verify "Tomb Wight" (paint 11 17 (
    (fills [[7 4 11] [8 4 11] [9 4 11]] "░▒▓▒░▓▒▒")
    ++ (vline 7 9 3 "║") ++ (vline 7 9 12 "║")
    ++ (skull 1 4)
    ++ [
        [0 4 "▄▀▄▀▄▀"]
        [6 3 "╔═╩╩╩╩═══╗"]
        [8 0 "╶══╣"]
        [10 3 "╚═╴ ╶═╴ ╶╝"]
        [4 14 "◌"] [7 14 "◦"] [2 12 "·"] [9 8 "⌬"]
    ]
))
