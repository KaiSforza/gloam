#!/usr/bin/env nu
# Like sprite-color.nu, but a cell keeps the colour letter `idle` has for the same glyph at the
# same place (read top-aligned, else bottom-aligned); only new or changed glyphs get the glyph
# rule's letter. Frames with art and no `color` are given one; others are left alone.
#
# Usage: nu scripts/boss-color.nu crates/art/data/enemies/slag_titan.toml
def main [file: path] {
  let frames = (open $file | get frames)
  let idle_art = ($frames.idle.art | lines)
  let idle_col = ($frames.idle.color | lines)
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
        let rows = $art
        let n = ($rows | length)
        let cols = (
          $rows
          | enumerate
          | each {|r| color-row $r.item $r.index $n $idle_art $idle_col }
        )
        $out = ($out | append "color = '''" | append $cols | append "'''")
      }
    } else if $in_art {
      $art = ($art | append $line)
    }
  }
  (($out | str join "\n") + "\n") | save --force $file
  print $"coloured: ($todo | str join ', ')"
}

def idle-letter [row: int, col: int, glyph: string, idle_art: list<string>, idle_col: list<string>] {
  if $row < 0 or $row >= ($idle_art | length) { return "" }
  let g = ($idle_art | get $row | split chars | get -o $col | default " ")
  if $g != $glyph { return "" }
  ($idle_col | get -o $row | default "" | split chars | get -o $col | default " " | str trim)
}

def rule [c: string] {
  if $c == '◉' { 'e' } else if $c in ['▼' '▲' '◦' '╌' '━'] { 'a' } else if $c in ['░' '▒' '▓' '█' '▄' '▀' '▌' '▐'] { 'b' } else { 'o' }
}

def color-row [row: string, i: int, n: int, idle_art: list<string>, idle_col: list<string>] {
  let off = (($idle_art | length) - $n)
  $row
  | split chars
  | enumerate
  | each {|c|
    if $c.item == ' ' {
      ' '
    } else {
      let top = (idle-letter $i $c.index $c.item $idle_art $idle_col)
      let bot = (idle-letter ($i + $off) $c.index $c.item $idle_art $idle_col)
      if $top != "" { $top } else if $bot != "" { $bot } else { rule $c.item }
    }
  }
  | str join
  | str trim --right
}
