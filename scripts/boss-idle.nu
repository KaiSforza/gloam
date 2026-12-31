#!/usr/bin/env nu
# Gives each act boss a calm idle: `idle` -> `idle_a` -> `idle_b`, where each of the two frames
# differs from `idle` in at most 3 single cells (a shade shifting, a spark or an eye twinkling),
# never in outline glyphs. Rewrites the `[animations.idle]` table, adds `[frames.idle_a]` and
# `[frames.idle_b]` (once; delete them to regenerate) and colours them (boss-color.nu).
# Edits: ["sh" row n] shifts the n-th shade glyph of the row (░<->▒, ▓->▒);
#        ["g" row from to] replaces the first `from` in the row.
# Usage: nu scripts/boss-idle.nu        (from the repository root)
# Check: nu scripts/idle-measure-bosses.nu

def shift-shade [row: string, n: int] {
  mut k = 0
  mut out = []
  for c in ($row | split chars) {
    if $c in ['░' '▒' '▓'] {
      if $k == $n { $out = ($out | append (if $c == '░' { '▒' } else { '░' })) } else { $out = ($out | append $c) }
      $k = $k + 1
    } else { $out = ($out | append $c) }
  }
  $out | str join
}

def edit [rows: list<string>, e: list] {
  $rows | enumerate | each {|r|
    if $r.index != ($e | get 1) { $r.item } else if ($e | first) == "sh" {
      shift-shade $r.item ($e | get 2)
    } else {
      $r.item | str replace ($e | get 2) ($e | get 3)
    }
  }
}

def frame [name: string, base: list<string>, edits: list] {
  let rows = ($edits | reduce --fold $base {|e, acc| edit $acc $e })
  $"\n[frames.($name)]\nart = '''\n(($rows | each {|r| $r | str trim --right }) | str join "\n")\n'''\n"
}

def main [] {
  let plan = {
    mother_mire: { a: [["sh" 3 2] ["sh" 6 3] ["g" 10 "◦" "·"]], b: [["g" 5 "◉" "•"] ["sh" 11 2] ["sh" 13 5]],
      steps: '[ { frame = "idle", ms = 1500 }, { frame = "idle_a", ms = 900 }, { frame = "idle_b", ms = 1200 } ]' }
    lampwright: { a: [["g" 3 "◌" "◦"] ["sh" 10 3] ["sh" 14 5]], b: [["g" 13 "◌" "◦"] ["sh" 12 2] ["sh" 15 6]],
      steps: '[ { frame = "idle", ms = 1400 }, { frame = "idle_a", ms = 1000 }, { frame = "idle_b", ms = 800 } ]' }
    sexton: { a: [["sh" 10 1] ["sh" 13 4] ["sh" 15 3]], b: [["g" 5 "◉" "─"] ["sh" 12 2] ["sh" 14 6]],
      steps: '[ { frame = "idle", ms = 1600 }, { frame = "idle_a", ms = 1000 }, { frame = "idle_b", ms = 700 } ]' }
    cairn_king: { a: [["sh" 7 2] ["g" 8 "⌬" "◇"] ["sh" 12 3]], b: [["g" 3 "◉" "─"] ["sh" 9 4] ["sh" 16 2]],
      steps: '[ { frame = "idle", ms = 1500 }, { frame = "idle_a", ms = 1100 }, { frame = "idle_b", ms = 800 } ]' }
    ashen_tempest: { a: [["sh" 2 4] ["sh" 3 8] ["g" 16 "✦" "·"]], b: [["sh" 4 10] ["sh" 9 5] ["g" 15 "◆" "·"]],
      steps: '[ { frame = "idle", ms = 1300 }, { frame = "idle_a", ms = 900 }, { frame = "idle_b", ms = 1100 } ]' }
    slag_titan: { a: [["g" 0 "⠒" "⠠"] ["sh" 9 4] ["sh" 14 3]], b: [["g" 1 "⠢" "⠒"] ["sh" 12 2] ["g" 16 "✦" "·"]],
      steps: '[ { frame = "idle", ms = 1500 }, { frame = "idle_a", ms = 1000 }, { frame = "idle_b", ms = 800 } ]' }
  }
  $plan | columns | each {|name|
    let file = $"crates/art/data/enemies/($name).toml"
    let p = ($plan | get $name)
    let base = (open $file | get frames.idle.art | lines)
    mut text = (open --raw $file)
    if not ($text | str contains "[frames.idle_a]") {
      $text = ($text | str replace "[animations.idle]" ((frame idle_a $base $p.a) + (frame idle_b $base $p.b) + "\n[animations.idle]"))
    }
    $text = ($text | str replace --regex '\[animations\.idle\]\nloop = true\nsteps = \[[^\n]*\]\n' $"[animations.idle]\nloop = true\nsteps = ($p.steps)\n")
    $text | save -f $file
    nu scripts/boss-color.nu $file
  } | ignore
}
