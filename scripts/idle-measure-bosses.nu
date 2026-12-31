#!/usr/bin/env nu
# For each boss: the changed cells (total, worst row) between consecutive idle steps, wrap-around
# included, and the shortest step. Budget: total <= 6, row <= 3, ms >= 500.
def cells [art: string] { $art | lines | each {|r| $r | split chars } }

def diff [a: string, b: string] {
  let x = (cells $a)
  let y = (cells $b)
  let n = ([($x | length) ($y | length)] | math max)
  0..<$n | each {|i|
    let r = ($x | get -o $i | default [])
    let s = ($y | get -o $i | default [])
    let w = ([($r | length) ($s | length)] | math max)
    if $w == 0 { 0 } else { 0..<$w | where {|j| ($r | get -o $j | default " ") != ($s | get -o $j | default " ") } | length }
  }
}

def main [...names: string] {
  let all = if ($names | is-empty) { ["mother_mire" "lampwright" "sexton" "cairn_king" "ashen_tempest" "slag_titan"] } else { $names }
  $all | each {|n|
    let t = (open $"crates/art/data/enemies/($n).toml")
    let steps = ($t.animations.idle.steps)
    let arts = ($steps | each {|s| if ($t.frames | get $s.frame | get -o art) == null { $t.frames.idle.art } else { $t.frames | get $s.frame | get art } })
    let k = ($arts | length)
    let d = (0..<$k | each {|i| diff ($arts | get $i) ($arts | get (($i + 1) mod $k)) })
    { sprite: $n, steps: $k, total: ($d | each {|r| $r | math sum } | math max), row: ($d | each {|r| $r | math max } | math max), min_ms: ($steps | get ms | math min) }
  }
}
