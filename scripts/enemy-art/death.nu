# Mock-ups of the three ways an enemy leaves the stage, one for each act, to see them before they
# are put into the game (crates/tui/src/anim.rs).
#
#   flicker  act 1, the Lamplighter: the picture gutters like a lamp and goes out
#   pieces   act 2, the Gravewarden: it breaks into chunks that fall and pile up as rubble
#   ash      act 3, Mother Ashweather: it goes to ash, which burns down and blows away
#
#     nu scripts/enemy-art/death.nu

# A number in 0..1 that is the same every time for the same cell and seed.
def h [x: int, y: int, seed: int] {
    let n = ((($x * 73856093) + ($y * 19349663) + ($seed * 83492791)) * 2654435761) mod 1000
    $n / 1000
}

# What a fill glyph turns into one step down, until nothing is left.
def lower [c: string, steps: int] {
    mut c = $c
    for _ in 0..<$steps {
        $c = (match $c {
            "█" => "▓"
            "▓" => "▒"
            "▒" => "░"
            "░" => "·"
            " " => " "
            "·" => " "
            _ => "▒"
        })
    }
    $c
}

def rows [name: string] {
    ^nu $"scripts/enemy-art/($name).nu" | lines | where {|l| $l starts-with "│" } | each {|l| $l | str replace -r '^│' '' }
}

def blank [h: int, w: int] { 0..<$h | each { 0..<$w | each { " " } } }

def put [grid: list, y: int, x: int, c: string] {
    let h = ($grid | length)
    let w = ($grid | first | length)
    if $y < 0 or $y >= $h or $x < 0 or $x >= $w { $grid } else {
        $grid | update $y {|r| $r | update $x $c }
    }
}

def cells [art: list<string>] {
    $art | enumerate | each {|r|
        let y = $r.index
        $r.item | split chars | enumerate | where {|c| $c.item != " " } | each {|c| {y: $y, x: $c.index, c: $c.item} }
    } | flatten
}

def show [grid: list] { $grid | each {|r| $r | str join | str trim --right } }

# --- flicker -------------------------------------------------------------------------------

# state 0 whole, 1 low, 2 lower, 3 out
def flicker [art: list<string>, state: int] {
    let w = ($art | each {|r| $r | str length -g } | math max)
    mut g = (blank ($art | length) $w)
    if $state >= 3 { return (show $g) }
    for k in (cells $art) {
        let keep = (match $state { 0 => true, 1 => ((h $k.x $k.y 5) > 0.25), _ => ((h $k.x $k.y 5) > 0.6) })
        if $keep { $g = (put $g $k.y $k.x (lower $k.c $state)) }
    }
    show $g
}

# --- pieces --------------------------------------------------------------------------------

def pieces [art: list<string>, p: float] {
    let hgt = ($art | length)
    let w = (($art | each {|r| $r | str length -g } | math max) + 4)
    mut g = (blank $hgt $w)
    let ks = (cells $art)
    # rubble first, so that what is still falling is drawn over it
    for pass in [true false] {
        for k in $ks {
            let cx = ($k.x // 3)
            let cy = ($k.y // 2)
            let delay = ((h $cx $cy 2) * 0.45)
            let f = ([0.0 (($p - $delay) / 0.5)] | math max | [$in 1.0] | math min)
            let y2 = ($k.y + (($f * $f * (($hgt - 1 - $k.y) | into float)) | math floor | into int))
            let jit = ((((h $cx $cy 3) - 0.5) * 2.0 * $f * 2.0) | math round | into int)
            let landed = ($f >= 1.0)
            if $landed == $pass {
                let gone = ($p > 0.85 and (h $k.x $k.y 4) < (($p - 0.85) / 0.15))
                if not $gone {
                    let glyph = (if $landed { (if (h $k.x $k.y 6) < 0.5 { "░" } else { "▒" }) } else { $k.c })
                    $g = (put $g $y2 ($k.x + $jit + 1) $glyph)
                }
            }
        }
    }
    show $g
}

# --- ash -----------------------------------------------------------------------------------

def ash [art: list<string>, p: float] {
    let hgt = ($art | length)
    let w = (($art | each {|r| $r | str length -g } | math max) + 8)
    mut g = (blank $hgt $w)
    for k in (cells $art) {
        let t = ((h $k.x $k.y 1) * 0.6)
        let q = (($p - $t) / 0.4)
        if $q <= 0.0 {
            $g = (put $g $k.y $k.x $k.c)
        } else {
            let s = (($q * 4.0) | math floor | into int)
            if $s < 4 {
                let dx = (($q * 5.0) | math floor | into int)
                let dy = (0 - (($q * 2.0) | math floor | into int))
                $g = (put $g ($k.y + $dy) ($k.x + $dx) (lower $k.c ($s + 1)))
            }
        }
    }
    show $g
}

# Print frames side by side.
def side [frames: list, gap: int = 3] {
    let h = ($frames | each {|f| $f | length } | math max)
    let ws = ($frames | each {|f| $f | each {|r| $r | str length -g } | math max })
    0..<$h | each {|y|
        $frames | enumerate | each {|f|
            let row = (if $y < ($f.item | length) { $f.item | get $y } else { "" })
            let w = ($ws | get $f.index)
            $row + ("" | fill -w ($w - ($row | str length -g)))
        } | str join ("" | fill -w $gap)
    } | each {|r| $r | str trim --right } | str join "\n"
}

def main [] {
    let leech = (rows mire_leech)
    print "flicker (act 1, Mire Leech): whole, low, lower, out"
    print (side [(flicker $leech 0) (flicker $leech 1) (flicker $leech 2)])
    print ""
    let crawler = (rows cairn_crawler)
    print "pieces (act 2, Cairn Crawler): p = 0.2, 0.4, 0.6, 0.8, 1.0"
    print (side [(pieces $crawler 0.2) (pieces $crawler 0.4)])
    print (side [(pieces $crawler 0.6) (pieces $crawler 0.8)])
    print (side [(pieces $crawler 1.0)])
    print ""
    let hound = (rows cinder_hound)
    print "ash (act 3, Cinder Hound): p = 0.2, 0.4, 0.6, 0.8"
    print (side [(ash $hound 0.2) (ash $hound 0.4)])
    print (side [(ash $hound 0.6) (ash $hound 0.8)])
}
