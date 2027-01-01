#!/usr/bin/env nu
# Gives every frame of an ENEMY sprite file that has art and no `color` a colour layer: a cell
# whose glyph is the same as idle's cell at the same place takes idle's letter, any other cell
# is coloured by glyph (eyes `e`, shades and ╱╲ `b`, dots and sparks `a`, the rest `o`). Run it
# after drawing frames, preview, then fix single cells by hand. (This replaces the older
# sprite-color.nu and boss-color.nu, which are deleted.)
#
# Usage: nu scripts/enemy-frame-color.nu crates/art/data/enemies/shroud_widow.toml
def main [file: path] {
  let data = (open $file)
  let frames = $data.frames
  let idle_art = ($frames.idle.art | lines)
  let idle_color = ($frames.idle.color | lines)
  let todo = ($frames | columns | where {|n|
    let f = ($frames | get $n)
    (($f | get -o art) != null) and (($f | get -o color) == null)
  })
  let text = (open --raw $file)
  let result = ($todo | reduce --fold $text {|name, acc|
    let art = ($frames | get $name | get art)
    let rows = ($art | lines | enumerate | each {|r|
      color-row $r.item ($idle_art | get -o $r.index | default "") ($idle_color | get -o $r.index | default "")
    })
    let block = $"art = '''\n($art)'''\n"
    $acc | str replace $block $"($block)color = '''\n(($rows | str join "\n"))\n'''\n"
  })
  $result | save --force $file
  print $"coloured: ($todo | str join ', ')"
}

# The colour letters of one row of art, given idle's art and colour row at the same height.
def color-row [row: string, iart: string, icol: string] {
  let ia = ($iart | split chars)
  let ic = ($icol | split chars)
  $row
  | split chars
  | enumerate
  | each {|c|
    let g = $c.item
    let same = (($ia | get -o $c.index) == $g) and (($ic | get -o $c.index | default ' ') != ' ')
    if $g == ' ' {
      ' '
    } else if $same {
      $ic | get $c.index
    } else if $g in ['◉' '×' '─'] {
      'e'
    } else if $g in ['░' '▒' '▓' '█' '▄' '▀' '▌' '▐' '╱' '╲'] {
      'b'
    } else if $g in ['·' '✦' '⠒' '⠔' '◌' '◦' '◯' '▼' '▲' '╌' '⌬' '○' '▪'] {
      'a'
    } else {
      'o'
    }
  }
  | str join
  | str trim --right
}
