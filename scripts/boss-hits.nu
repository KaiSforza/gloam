#!/usr/bin/env nu
# Rewrites the `attack` and attack `move_<name>` animations of the six act bosses so that each
# has a long wind-up and one `hit = true` marker per hit the move deals (see docs/art.md).
# Usage (repository root): nu scripts/boss-hits.nu
# Check: cargo run -q -p gloam --example sprite_preview -- <boss> --moves

# A step: [frame ms dx dy hit]
def s [f: string, ms: int, dx: int = 0, dy: int = 0, hit: bool = false] { { f: $f, ms: $ms, dx: $dx, dy: $dy, hit: $hit } }

def block [name: string, steps: list] {
  let lines = ($steps | each {|x|
    let d = if $x.dx != 0 { $", dx = ($x.dx)" } else { "" }
    let y = if $x.dy != 0 { $", dy = ($x.dy)" } else { "" }
    let h = if $x.hit { ", hit = true" } else { "" }
    $"  { frame = \"($x.f)\", ms = ($x.ms)($d)($y)($h) },"
  } | str join "\n")
  $"[animations.($name)]\nsteps = [\n($lines)\n]\n"
}

def put [file: string, name: string, steps: list] {
  let t = (open --raw $file)
  let re = $"\\[animations\\.($name)\\]\nsteps = \\[.*?\n\\]\n"
  let pat = ("(?s)" + $re)
  if not ($t =~ $pat) { error make { msg: $"($file): no animation ($name)" } }
  $t | str replace --regex $pat (block $name $steps) | save -f $file
}

# A three-hit volley of `a`/`b` frames, 130 ms apart, after a lead-in step.
def volley [a: string, b: string, n: int, dx: int] {
  0..<$n | each {|i| s (if ($i mod 2) == 0 { $a } else { $b }) 130 $dx 0 true }
}

def main [] {
  let d = "crates/art/data/enemies"

  # Mother Mire
  let f = $"($d)/mother_mire.toml"
  put $f attack [(s lash 70 -3) (s lash 100 -8 0 true) (s lash2 90 -8) (s idle 120 -4) (s idle 140 -1)]
  put $f move_frenzy ([(s rear 150 1) (s rear2 200 2 -1) (s rear2 110 3 -1) (s lash 70 -4)] | append (volley lash lash2 3 -6) | append [(s idle 130 -3) (s idle 150 -1)])
  put $f move_crush [(s rear 180 1) (s rear2 260 2 -2) (s rear2 160 3 -2) (s slam 110 -5) (s slam 160 -8 0 true) (s idle 140 -5) (s idle 180 -2)]

  # The Lampwright
  let f = $"($d)/lampwright.toml"
  put $f attack [(s swing 70 -3) (s swing 100 -8 0 true) (s swing 90 -6) (s idle 130 -3) (s idle 140 -1)]
  put $f move_flare ([(s raise 150 1) (s raise2 220 2 -1) (s raise2 120 3 -1) (s flare 60 -3)] | append (volley flare flare2 3 -5) | append [(s idle 130 -3) (s idle 150 -1)])
  put $f move_blaze [(s raise 160 1) (s raise2 280 2 -2) (s raise2 160 3 -2) (s blaze 130 -5 -1) (s blaze 120 -8) (s swing 140 -6 0 true) (s idle 160 -3) (s idle 180 -1)]

  # The Sexton
  let f = $"($d)/sexton.toml"
  put $f attack [(s blur 70 -3) (s blur 110 -8 0 true) (s blur2 90 -8) (s idle 130 -4) (s idle 150 -1)]
  put $f move_scythe ([(s raise 160 1) (s raise2 220 2 -1) (s raise2 120 3 -1) (s blur 60 -4)] | append (volley blur blur2 3 -6) | append [(s idle 130 -3) (s idle 150 -1)])
  put $f move_interment [(s raise 180 1) (s raise2 300 2 -2) (s raise2 180 3 -2) (s slam 110 -5) (s slam 180 -8 0 true) (s idle 150 -5) (s idle 200 -2)]

  # The Cairn King
  let f = $"($d)/cairn_king.toml"
  put $f attack [(s drop 80 -3) (s drop 110 -7 0 true) (s drop 90 -5) (s idle 140 -3) (s idle 150 -1)]
  put $f move_decree [(s raise 160 1 -1) (s raise2 240 2 -1) (s drop 90 -4) (s drop 110 -7 0 true) (s idle 160 -4) (s idle 170 -1)]
  put $f move_landslide ([(s raise 160 1) (s raise2 220 2 -1) (s raise2 120 3 -1) (s slide 60 -3)] | append (volley slide slide2 3 -5) | append [(s idle 140 -3) (s idle 160 -1)])
  put $f move_entomb [(s raise 180 1) (s raise2 300 2 -2) (s raise2 180 3 -2) (s entomb 110 -4) (s entomb 200 -8 0 true) (s slide2 140 -5) (s idle 160 -3) (s idle 200 -1)]

  # The Ashen Tempest
  let f = $"($d)/ashen_tempest.toml"
  put $f attack [(s blow 70 -3) (s blow 100 -8 0 true) (s blow2 90 -8) (s idle 130 -4) (s idle 150 -1)]
  put $f move_gust ([(s gather 150 1) (s gather2 220 2 -1) (s gather2 120 3 -1) (s blow 60 -4)] | append (volley blow blow2 3 -6) | append [(s idle 130 -3) (s idle 150 -1)])
  put $f move_hail ([(s gather 150 1 -1) (s gather2 220 2 -1) (s gather2 110 3 -1) (s hail 60 -2)] | append (volley hail hail2 4 -3) | append [(s idle 130 -2) (s idle 150 -1)])
  put $f move_eye_of_the_storm [(s gather 180 1) (s gather2 300 2 -2) (s gather2 180 3 -2) (s eye 110 -4 -1) (s eye 200 -8 0 true) (s blow 140 -5) (s idle 160 -3) (s idle 200 -1)]

  # The Slag Titan
  let f = $"($d)/slag_titan.toml"
  put $f attack [(s smash 80 -3) (s smash 110 -7 0 true) (s smash2 100 -7) (s idle 150 -4) (s idle 160 -1)]
  put $f move_quake [(s raise 160 1) (s raise2 240 2 -2) (s raise2 120 3 -2) (s quake 60 -2) (s quake2 130 -2 0 true) (s idle 60 -2 -1) (s quake 130 -2 0 true) (s idle 60 -2 -1) (s quake2 130 -2 0 true) (s idle 140 -2) (s idle 160 -1)]
  put $f move_meltdown [(s raise 170 1) (s raise2 300 2 -2) (s raise2 170 3 -2) (s melt 130 -3 -1) (s melt 190 -6) (s smash2 150 -6 0 true) (s quake2 150 -3) (s idle 180 -1)]
}
