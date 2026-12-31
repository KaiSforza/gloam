#!/usr/bin/env nu
# Gives every frame of an ENEMY sprite file that has art and no `color` a colour layer made by
# the rule the game used before sprites had one: the eye glyph is `e` (eye), the glyphs
# ▼ ▲ ◦ ╌ ━ are `a` (accent), the shades ░ ▒ ▓ █ ▄ ▀ ▌ ▐ are `b` (body), any other glyph is `o`
# (outline). Frames with no art (they are idle's) and frames that already have a colour layer
# are left alone. Draw the art of a new frame, run this, then adjust the layer by hand if
# a cell should look different.
#
# Usage: nu scripts/sprite-color.nu crates/art/data/enemies/rot_hound.toml
def main [file: path] {
  let frames = (open $file | get frames)
  let todo = ($frames | columns | where {|n|
    let f = ($frames | get $n)
    (($f | get -o art) != null) and (($f | get -o color) == null)
  })
  mut out = []
  mut frame = ""
  mut in_art = false
  mut art = []
  for line in (open --raw $file | lines) {
    $out = ($out | append $line)
    if ($line | str starts-with "[frames.") {
      $frame = ($line | str replace "[frames." "" | str replace "]" "")
    } else if ($line | str starts-with "art = '''") {
      $in_art = true
      $art = []
    } else if $in_art and $line == "'''" {
      $in_art = false
      if $frame in $todo {
        $out = ($out | append "color = '''" | append ($art | each {|r| color-row $r }) | append "'''")
      }
    } else if $in_art {
      $art = ($art | append $line)
    }
  }
  (($out | str join "\n") + "\n") | save --force $file
  print $"coloured: ($todo | str join ', ')"
}

# The colour letters of one row of art.
def color-row [row: string] {
  $row
  | split chars
  | each {|c|
    if $c == ' ' { ' ' } else if $c == '◉' { 'e' } else if $c in ['▼' '▲' '◦' '╌' '━'] { 'a' } else if $c in ['░' '▒' '▓' '█' '▄' '▀' '▌' '▐'] { 'b' } else { 'o' }
  }
  | str join
  | str trim --right
}
