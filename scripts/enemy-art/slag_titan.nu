use canvas.nu paint
use check.nu verify
use lib.nu [fills]

# The Slag Titan (boss, act 3, the Ashfall): a smith's golem of iron and cooled slag, a furnace for
# a chest and an anvil of a head turned to the left, one fist raised high to the right to bring down.
# Heavy lines (iron), slag-dark fill, a furnace of flames, smoke off the head, sparks where he cracks.
verify "The Slag Titan" (paint 18 28 (
    (fills [[3 7 14] [4 7 14] [5 7 14]] "▓▓█▓▓▒▓█▓")
    ++ (fills [[9 3 19] [10 3 6] [10 16 19] [11 3 6] [11 16 19] [12 3 6] [12 16 19] [13 3 6] [13 16 19] [14 3 19]] "▓▒▓▓█▓▒▓▓▒▓█▓▒▓")
    ++ (fills [[16 5 8] [16 14 17]] "▓▒█▓▒")
    ++ [
        # smoke off the head
        [0 8 "⠒"] [0 13 "⠔"] [1 10 "⠢"] [1 15 "⠒"]
        # the head: top, heavy brows, two eyes close together on the left, teeth, chin with two rods
        [2 6 "┏━━━━━━━━┓"]
        [3 6 "┃"] [4 6 "┃"] [5 6 "┃"] [3 15 "┃"] [4 15 "┃"] [5 15 "┃"]
        [3 8 "╲"] [3 10 "╲"] [4 8 "◉"] [4 10 "◉"] [5 7 "▼▲▼▲▼▲▼▲"]
        [6 6 "┗━━┳━━┳━━┛"]
        [7 9 "┃"] [7 12 "┃"]
        # shoulders and the chest, with the furnace
        [8 2 "┏━━━━━━┻━━┻━━━━━━━┓"]
        [9 2 "┃"] [10 2 "┃"] [11 2 "┃"] [12 2 "┃"] [13 2 "┃"] [14 2 "┃"]
        [9 20 "┃"] [10 20 "┃"] [11 20 "┃"] [12 20 "┃"] [13 20 "┃"] [14 20 "┃"]
        [10 7 "┏━━┳━┳━━┓"] [11 7 "┃▲▲┃▲┃▲▲┃"] [12 7 "┃▲▲┃▲┃▲▲┃"] [13 7 "┗━━┻━┻━━┛"]
        # the belt and two legs
        [15 2 "┗━┳━━━━┳━━━┳━━━━┳━┛"]
        [16 4 "┃"] [16 9 "┃"] [16 13 "┃"] [16 18 "┃"]
        [17 4 "┗━━━━┛"] [17 13 "┗━━━━┛"]
        # the raised arm and its fist
        [7 21 "╱"] [6 22 "╱"] [5 23 "╱"] [4 24 "╱"]
        [8 22 "╱"] [7 23 "╱"] [6 24 "╱"] [5 25 "╱"]
        [0 22 "┏━━━┓"] [1 22 "┃▓█▓┃"] [2 22 "┃█▓█┃"] [3 22 "┗━━━┛"]
        # cracks in the iron, with sparks
        [11 4 "╱"] [12 5 "╲"] [10 17 "╲"] [11 18 "╱"] [14 8 "╲"] [14 15 "╱"]
        [16 6 "✦"] [16 11 "✦"] [9 23 "✦"]
    ]
))
