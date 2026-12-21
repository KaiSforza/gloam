# Helpers for drawing enemy art at exact coordinates. A piece is [row col text]; the pieces are
# painted in order onto a blank canvas (canvas.nu), and verify (check.nu) then checks that every
# line piece meets its partner.

# Shading for a stretch of cells: a repeating pattern, so the same call always gives the same fill.
export def fill [row: int, from: int, to: int, pattern: string = "░▒▒░▒░░▒▒░▒░▒▒░░▒"] {
    let chars = ($pattern | split chars)
    let n = ($chars | length)
    let text = (0..($to - $from) | each {|i| $chars | get (($i + $row * 5) mod $n) } | str join)
    [$row $from $text]
}

# Several rows of fill: [[row from to] ...].
export def fills [spans: list, pattern: string = "░▒▒░▒░░▒▒░▒░▒▒░░▒"] {
    $spans | each {|s| fill $s.0 $s.1 $s.2 $pattern }
}

# A line of n cells from (row, col): up-right "ur" (╱), up-left "ul" (╲) or straight up (│).
export def beam [row: int, col: int, dir: string, n: int] {
    0..<$n | each {|i|
        match $dir {
            "ur" => [($row - $i) ($col + $i) "╱"]
            "ul" => [($row - $i) ($col - $i) "╲"]
            _ => [($row - $i) $col "│"]
        }
    }
}

# A stair of rounded corners going down to the right ("dr": ╰╮ pairs) or down to the left
# ("dl": ╭╯ pairs), n steps starting at (row, col), the outline of a shape that narrows.
export def stairs [row: int, col: int, dir: string, n: int] {
    0..<$n | each {|i|
        if $dir == "dr" { [($row + $i) ($col + $i) "╰╮"] } else { [($row + $i) ($col - $i - 1) "╭╯"] }
    }
}

# A vertical run of one character in a column, from row to row (inclusive).
export def vline [from: int, to: int, col: int, ch: string = "│"] {
    $from..$to | each {|r| [$r $col $ch] }
}

# A skull, 6 wide and 5 tall: hollow sockets, a nose, a jaw of square teeth hanging as bars. The
# Barrow's enemies are drawn around these, not with the pointed teeth of the Mire.
export def skull [row: int, col: int] {
    [
        [$row $col "╔════╗"]
        [($row + 1) $col "║◉░░◉║"]
        [($row + 2) $col "║░▼▼░║"]
        [($row + 3) $col "╚╦╦╦╦╝"]
        [($row + 4) ($col + 1) "║║║║"]
    ]
}

# Move every piece of a figure right by dc columns, so something can be added on its left.
export def shift [dc: int] {
    each {|p| [$p.0 ($p.1 + $dc) $p.2] }
}
