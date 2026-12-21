use canvas.nu paint
use check.nu verify
use lib.nu [fills vline skull]

# The Cairn Crawler (act 2, normal): three grave-stones that learned to crawl, a sunken skull
# face on the front stone, cracks, a hex on the last. Stones share their walls.
verify "Cairn Crawler" (paint 9 26 (
    (fills [[3 1 6] [4 1 6] [5 1 6] [2 8 16] [3 8 16] [4 8 16] [5 8 16] [3 18 24] [4 18 24] [5 18 24]] "▓▒▓▓░▒▓▓")
    ++ (vline 3 5 0 "║") ++ (vline 3 5 7 "║") ++ (vline 3 5 17 "║") ++ (vline 3 5 25 "║")
    ++ [
        [1 7 "╔═════════╗"] [2 0 "╔══════╣"] [2 17 "╠═══════╗"]
        [6 0 "╚╦════╦╩═══╦═════╩═══╦═══╝"]
        [3 2 "◉"] [3 5 "◉"] [4 2 "░▪▪░"] [5 2 "▄▀▄▀"] [3 11 "╲"] [4 12 "╲"] [4 21 "⌬"] [5 10 "▒▒░"]
        [7 1 "║"] [7 6 "║"] [7 11 "║"] [7 21 "║"]
        [8 1 "╵"] [8 6 "╵"] [8 11 "╵"] [8 21 "╵"]
        [0 12 "◦"] [0 20 "·"]
    ]
))
