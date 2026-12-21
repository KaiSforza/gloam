use canvas.nu paint
use check.nu verify

# A line of n cells from (row, col): up-right, up-left or straight up.
def beam [row: int, col: int, dir: string, n: int] {
    0..<$n | each {|i|
        match $dir {
            "ur" => [($row - $i) ($col + $i) "╱"]
            "ul" => [($row - $i) ($col - $i) "╲"]
            _ => [($row - $i) $col "│"]
        }
    }
}

# Hexed Stag: an evil deer, seen three-quarters on and facing you. The antlers are a crown of spears
# that runs off the top of the picture; its breath and its back steam.
verify "Hexed Stag" (paint 15 28 (
    [
        # insides
        [9 12 "▒▒░░▒▒░░▒▒░░"] [10 12 "░▒▒░░▒▒▒░░▒▒"]
        # head: forehead (the spears stand on it), slanted brows, two eyes in dark sockets, a long
        # muzzle with the teeth bared
        [5 9 "╭┴┴┴╮"]
        [6 8 "╱▓╱▓╱"] [6 13 "│"]
        [7 6 "╱░▓▓◉▓◉"] [7 13 "│"]
        [8 4 "╱"] [8 3 "▼"] [8 5 "░▼▲▼▲▼▒░"] [8 13 "╰──────────╮"]
        [9 4 "╶──────╮"]
        # neck front and the body, with claw marks and the hex
        [10 11 "│"]
        [11 11 "╰────────────╯"]
        [9 24 "│"] [10 24 "│"]
        [9 18 "⌬"] [9 20 "╲╲"] [10 21 "╲╲"]
        # legs: near pair full length, far pair shorter, hooves
        [11 13 "┬"] [12 13 "│"] [13 13 "│"] [14 13 "╵"]
        [11 16 "┬"] [12 16 "│"] [13 16 "╵"]
        [11 20 "┬"] [12 20 "│"] [13 20 "╵"]
        [11 23 "┬"] [12 23 "│"] [13 23 "│"] [14 23 "╵"]
        # a tip or two left standing
        [0 10 "╷"] [1 8 "╷"] [1 16 "╷"] [2 12 "╷"]
        # steam: breath at the nostrils, rising off the back, mist at the hooves
        [7 1 "⠐"] [8 0 "⠒"] [8 1 "⠔"] [9 0 "⠢"]
        [7 16 "⠒"] [7 20 "⠔"] [7 24 "⠢"] [6 18 "⠢"] [6 22 "⠒"] [6 26 "⠔"] [5 20 "⎔"] [5 24 "⠒"] [4 22 "⠢"] [3 24 "⌬"] [7 22 "⎔"]
        [9 26 "⠒"] [10 26 "⠢"] [12 25 "⠔"]
        [14 10 "⠒⠔"] [14 15 "⠢⠒"] [14 18 "⠔"] [14 25 "⠒⠢"] [13 11 "⠢"] [13 22 "⠔"]
    ]
    # the crown of spears
    ++ (beam 4 8 "ul" 3) ++ (beam 4 9 "ul" 5) ++ (beam 4 10 "up" 4) ++ (beam 4 11 "up" 5)
    ++ (beam 4 12 "up" 3) ++ (beam 4 13 "ur" 5) ++ (beam 4 14 "ur" 4) ++ (beam 4 11 "ur" 2) ++ [[2 12 "╷"]]
))
