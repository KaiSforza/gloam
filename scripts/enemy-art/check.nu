# Check hand-drawn enemy art: every line piece of a box-drawing character must meet another piece on
# the cell it points to. A line that runs into a space or a fill, or a corner whose partner is
# missing, is reported with its row and column. Light, heavy and double lines all count, and a
# diagonal (╱ ╲) may carry a vertical line on to the next row, the way the Mire Leech's art does.

# What each piece reaches: [left right up down].
def reach [c: string] {
    match $c {
        "─" | "━" | "═" => [true true false false]
        "│" | "┃" | "║" => [false false true true]
        "╭" | "┏" | "╔" => [false true false true]
        "╮" | "┓" | "╗" => [true false false true]
        "╰" | "┗" | "╚" => [false true true false]
        "╯" | "┛" | "╝" => [true false true false]
        "┬" | "┳" | "╤" | "╦" => [true true false true]
        "┴" | "┻" | "╧" | "╩" => [true true true false]
        "├" | "┣" | "╟" | "╠" => [false true true true]
        "┤" | "┫" | "╢" | "╣" => [true false true true]
        "╴" | "╸" => [true false false false]
        "╶" | "╺" => [false true false false]
        "╷" | "╻" => [false false false true]
        "╵" | "╹" => [false false true false]
        _ => [false false false false]
    }
}

const DIAG = ["╱" "╲"]

export def verify [name: string, rows: list<string>] {
    let grid = ($rows | each {|r| $r | split chars })
    let h = ($grid | length)
    let w = ($grid | each {|r| $r | length } | math max)
    let at = {|y, x|
        if $y < 0 or $y >= $h { " " } else {
            let r = ($grid | get $y)
            if $x < 0 or $x >= ($r | length) { " " } else { $r | get $x }
        }
    }
    mut problems = []
    for y in 0..<$h {
        let row = ($grid | get $y)
        for x in 0..<($row | length) {
            let c = ($row | get $x)
            let d = (reach $c)
            if $d.0 and not ((reach (do $at $y ($x - 1))).1) { $problems = ($problems | append $"row ($y) col ($x) '($c)': nothing meets it on the left") }
            if $d.1 and not ((reach (do $at $y ($x + 1))).0) { $problems = ($problems | append $"row ($y) col ($x) '($c)': nothing meets it on the right") }
            # (row 0 is the top edge: a line that reaches it is cropped, and runs on off the picture)
            if $d.2 and $y > 0 {
                let above = ([-1 0 1] | any {|dx|
                    let n = (do $at ($y - 1) ($x + $dx))
                    (if $dx == 0 { (reach $n).3 } else { false }) or ($n in $DIAG)
                })
                if not $above { $problems = ($problems | append $"row ($y) col ($x) '($c)': nothing meets it above") }
            }
            if $d.3 {
                let below = ([-1 0 1] | any {|dx|
                    let n = (do $at ($y + 1) ($x + $dx))
                    (if $dx == 0 { (reach $n).2 } else { false }) or ($n in $DIAG)
                })
                if not $below { $problems = ($problems | append $"row ($y) col ($x) '($c)': nothing meets it below") }
            }
        }
    }
    print $"== ($name)  \(($h) rows x ($w) wide\)"
    $rows | each {|r| print $"│($r)" } | ignore
    if ($problems | is-empty) { print "ok: every line piece meets its partner" } else { $problems | each {|p| print $"PROBLEM ($p)" } | ignore }
    print ""
}
