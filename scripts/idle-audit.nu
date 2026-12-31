#!/usr/bin/env nu
# Audits the `idle` animation of enemy sprites against the idle budget (see docs/art.md and
# crates/tui/tests/idle_budget.rs, which asserts the same rules):
#
#   * between two consecutive idle steps (the wrap-around too, when it loops) at most 6 cells
#     change, at most 3 in any one row;
#   * no changed cell may be a structural line glyph (╱ ╲ │ ┃ ─ ━ ┏ ┓ ┗ ┛ ╭ ╮ ╰ ╯ and the
#     joints ┬ ┴ ├ ┤), except when the other glyph is a single-cell eye or spark
#     (◉ × · ◦ ✦ ◌), such as eyes closing;
#   * every idle step lasts at least 500 ms.
#
# Frames are compared cell by cell from the top left. A frame with no art is idle's.
#
# Usage: nu scripts/idle-audit.nu [<sprite_name>...]     (default: every enemy)
# Prints one line per transition; exits 1 when something breaks the budget.
const STRUCT = [╱ ╲ │ ┃ ─ ━ ┏ ┓ ┗ ┛ ╭ ╮ ╰ ╯ ┬ ┴ ├ ┤]
const LIGHT = [◉ × · ◦ ✦ ◌]
const MAX_CELLS = 6
const MAX_ROW = 3
const MIN_MS = 500

def main [...names: string] {
  let dir = ($env.FILE_PWD | path dirname | path join crates art data enemies)
  let files = if ($names | is-empty) {
    glob $"($dir)/*.toml" | where {|f| not (($f | path basename) | str starts-with "_") } | sort
  } else {
    $names | each {|n| $dir | path join $"($n).toml" }
  }
  let rows = ($files | each {|f| audit $f } | flatten)
  $rows | table --width 120 | print
  let bad = ($rows | where {|r| $r.issues != "" })
  if ($bad | is-empty) {
    print $"idle budget: ok \(($files | length) sprites)"
  } else {
    print $"idle budget: ($bad | length) transitions break it"
    exit 1
  }
}

def frame-rows [t: record, name: string] {
  let f = ($t.frames | get -o $name)
  let art = if ($f != null) and (($f | get -o art) != null) { $f.art } else { $t.frames.idle.art }
  $art | lines | each {|r| $r | split chars }
}

def cell [row: list, i: int] { $row | get -o $i | default ' ' }

def audit [file: path] {
  let t = (open $file)
  let anim = ($t | get -o animations | default {} | get -o idle)
  if $anim == null { return [{ sprite: $t.name, step: "(still)", cells: 0, max_row: 0, ms: 0, issues: "" }] }
  let steps = $anim.steps
  let looped = ($anim | get -o loop | default false)
  let n = ($steps | length)
  let pairs = if $n < 2 { [] } else {
    0..<(if $looped { $n } else { $n - 1 }) | each {|i| { a: ($steps | get $i), b: ($steps | get (($i + 1) mod $n)) } }
  }
  let short = ($steps | where ms < $MIN_MS | each {|s| $"($s.frame) ($s.ms) ms" })
  let first = if ($short | is-empty) { [] } else {
    [{ sprite: $t.name, step: "(timing)", cells: 0, max_row: 0, ms: 0, issues: $"steps under ($MIN_MS) ms: ($short | str join ', ')" }]
  }
  $first | append ($pairs | each {|p|
    let ra = (frame-rows $t $p.a.frame)
    let rb = (frame-rows $t $p.b.frame)
    let h = ([($ra | length) ($rb | length)] | math max)
    let diffs = (0..<$h | each {|y|
      let x = ($ra | get -o $y | default [])
      let z = ($rb | get -o $y | default [])
      let w = ([($x | length) ($z | length)] | math max)
      if $w == 0 { [] } else {
        0..<$w | each {|i| { y: $y, i: $i, a: (cell $x $i), b: (cell $z $i) } } | where {|d| $d.a != $d.b }
      }
    } | flatten)
    let per_row = ($diffs | group-by y | values | each {|g| $g | length })
    let max_row = if ($per_row | is-empty) { 0 } else { $per_row | math max }
    let structural = ($diffs | where {|d|
      (($d.a in $STRUCT) or ($d.b in $STRUCT)) and not (($d.a in $LIGHT) or ($d.b in $LIGHT))
    })
    mut issues = []
    if ($diffs | length) > $MAX_CELLS { $issues = ($issues | append $"($diffs | length) cells change \(max ($MAX_CELLS))") }
    if $max_row > $MAX_ROW { $issues = ($issues | append $"($max_row) cells in one row \(max ($MAX_ROW))") }
    if not ($structural | is-empty) {
      $issues = ($issues | append $"structural glyphs flip: ($structural | each {|d| $"r($d.y)c($d.i) ($d.a)>($d.b)" } | str join ' ')")
    }
    { sprite: $t.name, step: $"($p.a.frame)>($p.b.frame)", cells: ($diffs | length), max_row: $max_row, ms: $p.a.ms, issues: ($issues | str join '; ') }
  })
}
