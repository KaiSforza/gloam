# A canvas to put pieces on at exact coordinates, so nothing depends on counting spaces.
# Each piece is [row col text]; later pieces draw over earlier ones. A space in a piece leaves
# what is already there.

export def paint [h: int, w: int, pieces: list] {
    mut grid = (0..<$h | each { 0..<$w | each { " " } })
    for p in $pieces {
        let r = $p.0
        let c = $p.1
        let chars = ($p.2 | split chars)
        for i in 0..<($chars | length) {
            let ch = ($chars | get $i)
            if $ch != " " {
                $grid = ($grid | update $r {|row| $row | update ($c + $i) $ch })
            }
        }
    }
    $grid | each {|row| $row | str join | str trim --right }
}
