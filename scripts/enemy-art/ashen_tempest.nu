use canvas.nu paint
use check.nu verify
use lib.nu [fills]

# The Ashen Tempest (boss, act 3, the Ashfall): a storm that burned down to ash. A cloud with three
# heavy bumps on top, one huge eye on the left under an angry brow, a mouth of jagged teeth, and a
# funnel hanging from it with a bolt beside it. Heavy lines (the Ashfall is all slag and iron), ash
# for fill, soot-dark where the storm is thickest.
verify "The Ashen Tempest" (paint 18 26 (
    (fills [[2 1 23] [3 1 23] [4 1 23] [5 1 23] [6 1 23] [7 1 23] [8 6 18]] "░▒▒░▒░▓▒▒░▒▓░▒▒░░▒▒")
    ++ (fills [[9 7 17] [10 8 16] [11 9 15] [12 10 14] [13 11 13]] "▓▒▓▓▒▓▓▒▓")
    ++ [
        # the three bumps on top of the cloud
        [0 3 "┏━━┓"] [0 9 "┏━━━━┓"] [0 17 "┏━━━┓"]
        [1 0 "┏━━┛░░┗━━┛░░░░┗━━┛░░░┗━━┓"]
        [2 0 "┃"] [3 0 "┃"] [4 0 "┃"] [5 0 "┃"] [6 0 "┃"] [7 0 "┃"]
        [2 24 "┃"] [3 24 "┃"] [4 24 "┃"] [5 24 "┃"] [6 24 "┃"] [7 24 "┃"]
        # the big eye, with its brow, and the mouth of jagged teeth
        [2 3 "╲╲╲"] [3 3 "┏━━━━━┓"] [4 3 "┃▓▓◉▓▓┃"] [5 3 "┗━━━━━┛"]
        [6 5 "▼▼▼▼▼▼▼▼▼▼▼▼"] [7 5 "▓▓▓▓▓▓▓▓▓▓▓▓"]
        # the underside, open where the funnel hangs
        [8 0 "┗━━━━┓"] [8 19 "┏━━━━┛"]
        # the funnel
        [9 6 "╲"] [10 7 "╲"] [11 8 "╲"] [12 9 "╲"] [13 10 "╲"] [14 11 "╲"]
        [9 18 "╱"] [10 17 "╱"] [11 16 "╱"] [12 15 "╱"] [13 14 "╱"] [14 13 "╱"] [14 12 "▓"] [15 12 "▼"]
        # a bolt beside it, rain, and ash blowing along the ground
        [9 20 "╲"] [10 21 "╲"] [11 22 "◆"] [12 21 "╱"] [13 20 "◆"] [14 21 "╲"] [15 22 "◆"] [16 21 "✦"]
        [10 2 "╱"] [11 4 "╱"] [12 1 "╱"] [13 3 "╱"] [14 5 "╱"] [15 2 "╱"]
        [16 5 "░▒░░▒░░▒░▒░░▒"] [17 3 "░▒░░▒▒░░▒░▒▒░░▒░░▒░"]
    ]
))
