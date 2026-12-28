#!/usr/bin/env nu
# move-ancient-art.nu: one-off for Task 16. Lifts `fn art` (its `const ART` table) and
# `fn emblem` out of crates/core/src/ancient/{lamplighter,gravewarden,ashweather}.rs
# into crates/tui/src/art/ancients.rs, byte for byte, and removes them from core.
#
# Usage: nu scripts/move-ancient-art.nu
# Run `cargo fmt --all` afterwards; imports (`Emblem`) are fixed by hand.

const names = [lamplighter gravewarden ashweather]

def variant [n: string]: nothing -> string { ($n | str substring 0..0 | str upcase) + ($n | str substring 1..) }

def main [] {
    let dir = 'crates/core/src/ancient'
    let parts = ($names | each {|n|
        let f = $"($dir)/($n).rs"
        let lines = (open --raw $f | lines)
        let e0 = ($lines | enumerate | where {|r| $r.item == "    fn emblem(&self) -> Emblem {" } | get 0.index)
        let e1 = ($lines | enumerate | where {|r| $r.index > $e0 and $r.item == '    }' } | get 0.index)
        let a0 = ($lines | enumerate | where {|r| $r.item == "    fn art(&self) -> &'static [&'static str] {" } | get 0.index)
        let c0 = ($lines | enumerate | where {|r| $r.item == "const ART: [&str; 30] = [" } | get 0.index)
        let c1 = ($lines | enumerate | where {|r| $r.index > $c0 and $r.item == '];' } | get 0.index)
        let up = ($n | str upcase)
        let v = (variant $n)
        let emblem = $"        Ancient::($v) => {\n" + ($lines | slice ($e0 + 1)..($e1 - 1) | each {|l| '    ' + $l } | str join "\n") + "\n        }"
        let art_const = ([$"const ($up)_ART: [&str; 30] = ["] ++ ($lines | slice ($c0 + 1)..$c1) | str join "\n")
        # Remove: the art fn (3 lines), the emblem fn, and the blank line + const.
        let kept = ($lines | enumerate | where {|r|
            not (($r.index >= $a0 and $r.index <= $a0 + 2) or ($r.index >= $e0 and $r.index <= $e1) or ($r.index >= $c0 - 1 and $r.index <= $c1))
        } | get item)
        (($kept | str join "\n") + "\n") | save --force $f
        { arm: $"        Ancient::($v) => &($up)_ART," emblem: $emblem art: $art_const }
    })
    let out = [
        "//! The ancients' pictures: the big one for their screen and the small emblem for the map."
        ""
        "use gloam_core::ancient::Ancient;"
        ""
        "pub const EMBLEM_H: usize = 5;"
        "pub const EMBLEM_MAX_W: usize = 10;"
        ""
        "/// A picture for the map: each row is its cells, one character each, and a string of the"
        "/// same length naming what colours them: `F` fold (thin outline), `B` body, `G` glow"
        "/// (lamps, fire, eyes), `M` mote (smoke, ash, sparks); a space for an empty cell."
        "pub type Emblem = [(&'static str, &'static str); EMBLEM_H];"
        ""
        "/// A big picture of them in block and box-drawing characters: up to 30 lines and 116"
        "/// columns. The front end centres it and lays the choices over its bottom."
        "pub fn ancient(who: Ancient) -> &'static [&'static str] {"
        "    match who {"
        ($parts | get arm | str join "\n")
        "    }"
        "}"
        ""
        "/// A small emblem for the map, [`EMBLEM_H`] rows tall and up to [`EMBLEM_MAX_W`] cells"
        "/// wide (every row of one emblem the same width)."
        "pub fn emblem(who: Ancient) -> Emblem {"
        "    match who {"
        ($parts | get emblem | str join "\n")
        "    }"
        "}"
        ""
        ($parts | get art | str join "\n\n")
    ] | str join "\n"
    ($out + "\n") | save --force crates/tui/src/art/ancients.rs
}
