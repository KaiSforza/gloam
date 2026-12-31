use ../elite-anims-lib.nu build

def main [] {
  let frames = [
    {
      name: "drip"
      note: "A drop falls off it."
      ops: [{s: [6, 0, " "]}, {s: [9, 0, " "]}, {s: [13, 19, "·"]}, {s: [14, 22, "▒"]}]
    }
    {
      name: "breathe"
      note: "Water drips off it and the arms swing the other way."
      ops: [
        {s: [0, 2, "╲"]}
        {s: [0, 7, "·"]}
        {s: [0, 12, "╱"]}
        {s: [6, 0, " "]}
        {s: [9, 0, " "]}
        {s: [13, 19, "·"]}
        {s: [14, 20, "▒░▒▒░▒"]}
      ]
    }
    {
      name: "raise"
      note: "The slab hoisted high over its head."
      ops: [{m: [3, 11, 16, 25, -2, 0]}, {s: [5, 16, "│"]}]
    }
    {
      name: "slam"
      note: "The slab brought down on the ground, the water thrown up."
      ops: [
        {m: [3, 11, 16, 25, 3, 0]}
        {s: [13, 14, "·░", "oa"]}
        {s: [12, 15, "·", "a"]}, {s: [10, 16, "│"]}
      ]
    }
    {
      name: "guard"
      note: "The slab in front of it, its spikes up like thorns."
      ops: [{m: [3, 11, 16, 25, 2, -8]}, {s: [9, 8, "│"]}]
    }
    {
      name: "flinch"
      note: "Struck: eyes shut, the arms thrown up."
      ops: [
        {eyes: "─"}
        {s: [0, 2, "╲"]}
        {s: [0, 7, "✦"]}
        {s: [0, 12, "╱"]}
      ]
    }
    {
      name: "sag"
      note: "Dying: the body sinks and the slab drops."
      ops: [{cut: [6, 9]}, {eyes: "×"}]
    }
    {
      name: "heap"
      lit: {
        art: r#' ╭────────────╮  ▲ ▲
 │░▒×░░▒▒░×░▒▒│╰──────╯
 ╰─┴────────┴─╯░▒░░▒░░▒'#
      }
    }
    {
      name: "puddle"
      lit: {
        art: r#'  ░▒░░▒░░▒▒░░▒░░
 ·░▒▒░░▒░▒░░▒▒░░·'#
      }
    }
  ]
  let anims = r#'
[animations.idle]
loop = true
steps = [
  { frame = "idle", ms = 1300 },
  { frame = "drip", ms = 900 },
]

[animations.windup]
steps = [ { frame = "raise", ms = 220, dx = 1 }, { frame = "raise", ms = 160, dx = 2 } ]

[animations.attack]
steps = [
  { frame = "slam", ms = 80, dx = -4 },
  { frame = "slam", ms = 140, dx = -7, hit = true },
  { frame = "slam", ms = 120, dx = -7 },
  { frame = "idle", ms = 140, dx = -3 },
  { frame = "idle", ms = 100, dx = -1 },
]

[animations.hit]
steps = [ { frame = "flinch", ms = 100, dx = 2 }, { frame = "flinch", ms = 100, dx = 1 }, { frame = "idle", ms = 60 } ]

# Guard: the slab comes round in front of it.
[animations.block]
steps = [ { frame = "guard", ms = 160 }, { frame = "guard", ms = 260 }, { frame = "idle", ms = 100 } ]

[animations.death]
steps = [
  { frame = "flinch", ms = 120, dx = 2 },
  { frame = "sag", ms = 180, dx = 1 },
  { frame = "heap", ms = 240 },
  { frame = "puddle", ms = 260 },
]
'#
  build "drowned_warden" $frames $anims
}
