use ../elite-anims-lib.nu build

# Lean the blade: row r0..<r1 moved by dc columns each (one op per row).
def lean [rows: list<list<int>>] {
  $rows | each {|x| {m: [$x.0, ($x.0 + 1), 19, 25, 0, $x.1]} }
}

def main [] {
  let frames = [
    {
      name: "glint"
      note: "The blade shimmers."
      ops: [{mapn: ["▓", "▒", 4]}]
    }
    {
      name: "spark"
      note: "The shield mark flares."
      ops: [{mapn: ["⌬", "✦", 1]}]
    }
    {
      name: "breathe"
      note: "The blade dims and the shield-mark flares."
      ops: [{map: {"⌬": "✦", "▓": "▒"}}]
    }
    {
      name: "nod"
      note: "The skull leans a little."
      ops: [{m: [1, 5, 4, 12, 0, 1]}]
    }
    {
      name: "rear"
      note: "Blade drawn back over the shoulder."
      ops: (
        (lean [[0 1] [1 1] [2 1] [3 1] [4 1] [5 1] [6 1]])
        ++ [{s: [0, 22, "✦", "a"]}, {m: [1, 5, 4, 12, 0, 1]}]
      )
    }
    {
      name: "strike"
      note: "The blade swung down toward you."
      ops: (
        (lean [[0 -3] [1 -3] [2 -3] [3 -3] [4 -3] [5 -2] [6 -1]])
        ++ [{m: [1, 5, 4, 12, 0, -1]}]
      )
    }
    {
      name: "swipe"
      note: "Halfway round, between two cuts of the flurry."
      ops: (
        (lean [[0 -1] [1 -1] [2 -1] [3 -2] [4 -2] [5 -1] [6 0]])
        ++ [{s: [3, 0, "═══", "aaa"]}]
      )
    }
    {
      name: "shield"
      note: "The shield hoisted before the face, the bones glowing."
      ops: [
        {m: [6, 10, 3, 8, -3, 0]}
        {s: [7, 3, "░░░░░", "bbbbb"]}
        {s: [8, 3, "░░░░░", "bbbbb"]}
        {s: [9, 3, "▒▒▒▒▒", "bbbbb"]}
        {s: [0, 6, "✦", "a"]}
        {s: [0, 9, "✦", "a"]}
      ]
    }
    {
      name: "flinch"
      note: "Struck: eyes shut and bone chips flying."
      ops: [
        {eyes: "─"}
        {s: [0, 3, "✦", "a"]}
        {s: [1, 13, "·", "a"]}
        {s: [0, 11, "✦", "a"]}
        {m: [1, 5, 4, 12, 0, 1]}
      ]
    }
    {
      name: "sag"
      note: "Dying: it folds and the sword drops."
      ops: [{cut: [6, 9]}, {eyes: "×"}]
    }
    {
      name: "heap"
      lit: {
        art: r#'    ╔══════╗
    ║×░░×░░║
  ╔═╩╩═══╩═╩══╗
  ║▒░▓░▒▓░▒░░▒╠═╡▓▓▓▓▓▓╲
  ╚═╦═══════╦═╝'#
      }
    }
    {
      name: "dust"
      lit: {
        art: r#'  · ░ ·   ░  ◦  ·
 ░·◦░░▒░·░ ░▒░◦░ ░'#
      }
    }
  ]
  let anims = r#'
[animations.idle]
loop = true
steps = [
  { frame = "idle", ms = 1300 },
  { frame = "glint", ms = 900 },
  { frame = "idle", ms = 1000 },
  { frame = "spark", ms = 700 },
]

[animations.windup]
steps = [ { frame = "rear", ms = 210, dx = 1 }, { frame = "rear", ms = 150, dx = 2 } ]

[animations.attack]
steps = [
  { frame = "strike", ms = 80, dx = -4 },
  { frame = "strike", ms = 120, dx = -8, hit = true },
  { frame = "strike", ms = 110, dx = -8 },
  { frame = "idle", ms = 150, dx = -3 },
  { frame = "idle", ms = 100, dx = -1 },
]

# Flurry: three quick cuts.
[animations.move_flurry]
steps = [
  { frame = "rear", ms = 110, dx = 1 },
  { frame = "strike", ms = 70, dx = -5, hit = true },
  { frame = "swipe", ms = 60, dx = -3 },
  { frame = "strike", ms = 70, dx = -6, hit = true },
  { frame = "swipe", ms = 60, dx = -3 },
  { frame = "strike", ms = 80, dx = -7, hit = true },
  { frame = "idle", ms = 140, dx = -2 },
]

[animations.hit]
steps = [ { frame = "flinch", ms = 90, dx = 2 }, { frame = "flinch", ms = 100, dx = 1 }, { frame = "idle", ms = 60 } ]

# Raise Shield: block and a stronger knight.
[animations.block]
steps = [ { frame = "shield", ms = 170 }, { frame = "shield", ms = 280 }, { frame = "idle", ms = 100 } ]

[animations.death]
steps = [
  { frame = "flinch", ms = 120, dx = 2 },
  { frame = "sag", ms = 190, dx = 1 },
  { frame = "heap", ms = 240 },
  { frame = "dust", ms = 240 },
]
'#
  build "ossuary_knight" $frames $anims
}
