use canvas.nu paint
use check.nu verify
use lib.nu [fills vline]

# The Mire Midge (act 1, normal): a bloodsucking midge, a small round body with a long stinger
# pointing at you, two thin wings and a scowl. They come four at a time, so it stays small.
verify "Mire Midge" (paint 7 16 (
    (fills [[3 3 6] [4 3 6]])
    ++ (vline 3 4 2) ++ (vline 3 4 7)
    ++ [
        [0 8 "╱░╲ ╱╲"] [1 6 "╱▒░╱░▒╲"]
        [2 2 "╭────╮"] [3 3 "◉◉▒▒"] [4 3 "▼▲▼▲"]
        [5 2 "╰┬┬──╯"] [6 3 "╵"] [6 4 "╵"]
        [3 0 "◂╶┤"] [0 2 "◦"] [5 11 "·"] [3 13 "◦"]
    ]
))
