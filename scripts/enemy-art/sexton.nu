use canvas.nu paint
use check.nu verify
use lib.nu [fills]

# The Sexton (boss, act 2, the Barrow): the keeper of the graveyard, in a hood with nothing in it but
# two eyes and bared teeth, a funeral bell at his belt and a great scythe held out to the right.
# Double lines (stone and mourning cloth), dark fill, no round corners: the Barrow is angular.
verify "The Sexton" (paint 18 24 (
    (fills [[3 6 11] [4 6 11] [5 6 11] [6 6 11] [7 6 11] [8 6 11]] "▓▓▒▓▓▒▓▓▓▒▓")
    ++ (fills [[10 4 17] [11 4 17] [12 4 17] [13 4 17] [14 4 17] [15 4 17]] "░▒░░▒░▒▒░░▒▒░░▒░▒░▒")
    ++ [
        # the scythe: a long blade, and a pole down the right
        [0 14 "╔══════╗"] [1 14 "╵"]
        [1 21 "║"] [2 21 "║"] [3 21 "║"] [4 21 "║"] [5 21 "║"] [6 21 "║"] [7 21 "║"] [8 21 "║"] [9 21 "║"] [10 21 "║"]
        [12 21 "║"] [13 21 "║"] [14 21 "║"] [15 21 "║"] [16 21 "║"] [17 21 "╵"]
        # the hood: a dark opening with two eyes close together on the left, and teeth
        [2 5 "╔══════╗"]
        [3 5 "║"] [4 5 "║"] [5 5 "║"] [6 5 "║"] [7 5 "║"] [8 5 "║"]
        [3 12 "║"] [4 12 "║"] [5 12 "║"] [6 12 "║"] [7 12 "║"] [8 12 "║"]
        [4 6 "╲"] [4 9 "╱"] [5 7 "◉"] [5 9 "◉"] [7 7 "▼▲▼▲▼"]
        # the robe: shoulders, a long sleeve out to the pole, the sides, a ragged hem
        [9 3 "╔═╩══════╩═════╗"]
        [10 3 "║"] [11 3 "║"] [12 3 "║"] [13 3 "║"] [14 3 "║"] [15 3 "║"]
        [10 18 "║"] [11 18 "╠══╣"] [12 18 "║"] [13 18 "║"] [14 18 "║"] [15 18 "║"]
        [16 3 "╚═╦══╦═══╦══╦══╝"]
        [17 5 "╵"] [17 8 "╵"] [17 12 "╵"] [17 15 "╵"]
        # the funeral bell at his belt, and a lamp
        [10 9 "╷"] [11 8 "╔╧╗"] [12 8 "╱▒╲"] [13 8 "╚═╝"]
        [13 14 "◇"]
    ]
))
