#!/usr/bin/env nu
# Lists the frames of enemy sprite files that are wider or taller than idle, and the cells
# where a colour letter and a glyph disagree (a glyph with no letter, a letter on a blank).
#
# Usage: nu scripts/enemy-frame-sizes.nu shroud_widow grave_digger
def main [...names: string] {
  $names | each {|n|
    let data = (open $"crates/art/data/enemies/($n).toml")
    let w = {|art| $art | lines | each {|l| $l | str length -g } | math max }
    let iw = (do $w $data.frames.idle.art)
    let ih = ($data.frames.idle.art | lines | length)
    $data.frames | columns | each {|f|
      let fr = ($data.frames | get $f)
      let art = ($fr | get -o art)
      if $art != null {
        let rows = ($art | lines)
        let cols = ($fr | get -o color | default "" | lines)
        let bad = ($rows | enumerate | each {|r|
          let cr = ($cols | get -o $r.index | default "" | split chars)
          $r.item | split chars | enumerate | each {|c|
            let l = ($cr | get -o $c.index | default ' ')
            if (($c.item == ' ') != ($l == ' ')) { 1 } else { 0 }
          } | math sum
        } | math sum)
        { sprite: $n, frame: $f, width: (do $w $art), idle_w: $iw, height: ($rows | length), idle_h: $ih, color_mismatch: $bad }
      }
    }
  } | flatten | where {|r| $r.width > $r.idle_w or $r.height > $r.idle_h or $r.color_mismatch > 0 }
}
