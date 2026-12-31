#!/usr/bin/env nu
# Rewrites the idle twin frame of the act-3 sprites as idle plus a handful of cell edits, and the
# `idle` animation as two long steps. Usage: nu scripts/enemy-art/idle_variants.nu
# An edit is [row, glyph, new] (the first `glyph` of that row), [row, glyph, new, nth], or
# [row, col, new] (a column). Columns/occurrences refer to the ORIGINAL idle row.
const SPECS = [
  { name: soot_sprite, frame: drift, steps: [1100 800], edits: [[0 "⠒" "⠔"] [2 "✦" "·"] [5 "▒" "░"]] }
  { name: hail_wisp, frame: drift, steps: [1200 800], edits: [[1 "◦" "·"] [4 "◌" "◦"] [5 "▓" "░" 1]] }
  { name: cinder_hound, frame: breathe, steps: [1300 900], edits: [[3 "⠔" "⠒"] [6 "✦" "·"] [2 "⠒" "⠔"]] }
  { name: ash_wretch, frame: sway, steps: [1400 1000], edits: [[2 "✦" "·"] [7 "·" "░"]] }
  { name: static_wisp, frame: crackle, steps: [900 700], edits: [[0 "✦" "·"] [7 "✦" "·"] [2 "▒" "░"] [2 "░" "▒"]] }
  { name: slag_beetle, frame: twitch, steps: [1300 800], edits: [[0 7 " "] [0 8 "◦"] [3 "✦" "·"] [4 4 "█"] [4 5 "▒"]] }
  { name: gale_harrier, frame: shimmer, steps: [1100 700], edits: [[3 "·" "✦"] [2 10 "░"] [2 15 "░"] [8 5 "⠢"] [8 6 "⠒"]] }
  { name: soot_hag, frame: sway, steps: [1200 800], edits: [[1 "◌" "◦"] [2 "·" " "] [4 5 "▒"] [4 6 "▓"]] }
  { name: charred_zealot, frame: flicker, steps: [1100 700], edits: [[0 "✦" "·"] [5 "✦" "·"] [8 4 "▒"]] }
  { name: smoke_drake, frame: billow, steps: [1200 800], edits: [[0 4 " "] [0 5 "⠢"] [5 "✦" "·"] [7 8 "▒"] [7 9 "▓"]] }
  { name: glass_golem, frame: glint, steps: [1300 800], edits: [[2 "✦" "·"] [5 "✦" "█"] [7 "◇" "✦"]] }
]

def main [] {
  $SPECS | each {|s| apply $s } | ignore
}

def apply [s: record] {
  let idle = (open $"crates/art/data/enemies/($s.name).toml" | get frames.idle.art | str trim --right --char "\n" | split row "\n")
  let rows = ($idle | each {|r| $r | split chars })
  let edited = ($s.edits | reduce --fold $rows {|e, acc|
    let r = $e.0
    let row = ($acc | get $r)
    let col = if ($e.1 | describe) == "int" {
      $e.1
    } else {
      let nth = ($e | get -o 3 | default 0)
      let hits = ($rows | get $r | enumerate | where item == $e.1 | get index)
      $hits | get $nth
    }
    let padded = if ($row | length) <= $col { $row | append (0..($col - ($row | length)) | each { " " }) } else { $row }
    $acc | update $r ($padded | update $col $e.2)
  })
  let art = ($edited | each {|r| $r | str join | str trim --right } | str join "\n")
  let file = $"scripts/enemy-art/anim/($s.name).txt"
  let parts = (open --raw $file | split row "\n@anim\n")
  let blocks = ($parts | first | split row "@frame " | skip 1 | where {|b| not ($b | str starts-with "flap\n") })
  let new_block = $"($s.frame)\n($art)\n"
  let has = ($blocks | any {|b| $b | str starts-with $"($s.frame)\n" })
  let blocks = if $has {
    $blocks | each {|b| if ($b | str starts-with $"($s.frame)\n") { $new_block } else { $b } }
  } else {
    $blocks | prepend $new_block
  }
  let frames = ($blocks | each {|b| $"@frame ($b | str trim --right)\n" } | str join "")
  let anim = ($parts | get 1 | lines | each {|l|
    if ($l | str starts-with 'steps = [ { frame = "idle"') {
      $"steps = [ { frame = \"idle\", ms = ($s.steps.0) }, { frame = \"($s.frame)\", ms = ($s.steps.1) } ]"
    } else { $l }
  } | str join "\n")
  $"($frames)@anim\n($anim)" | save --force $file
}
