use ../elite-anims-lib.nu build

# Lean the coffin: for each [row, shift] move the coffin's cells on that row.
def lean [rows: list<list<int>>] {
  $rows | each {|x| {m: [$x.0, ($x.0 + 1), 14, 20, 0, $x.1]} }
}

def main [] {
  let frames = [
    {
      name: "glint"
      note: "The coffin shimmers and its mark flares."
      ops: [{mapn: ["▒", "▓", 3]}, {mapn: ["⌬", "✦", 1]}]
    }
    {
      name: "breathe"
      note: "A heavy breath: the head nods, the coffin's mark flares."
      ops: [{m: [3, 7, 1, 7, 1, 0]}, {map: {"⌬": "✦"}}]
    }
    {
      name: "raise"
      note: "The coffin hoisted up for the swing."
      ops: [{m: [1, 11, 14, 20, -1, 0]}, {s: [9, 14, "═", "o"]}]
    }
    {
      name: "heave"
      note: "The coffin swung out over the head toward you."
      ops: (lean [[1 -4] [2 -4] [3 -3] [4 -3] [5 -2] [6 -2] [7 -1]])
    }
    {
      name: "dirge"
      note: "Head bowed, the mourning notes rising."
      ops: [
        {m: [3, 7, 1, 7, 1, 0]}
        {map: {"⌬": "✦"}}
        {s: [1, 2, "·", "a"]}
        {s: [0, 5, "◦", "a"]}
        {s: [2, 8, "·", "a"]}
        {s: [1, 10, "◦", "a"]}
      ]
    }
    {
      name: "flinch"
      note: "Struck: eyes shut, the coffin knocked askew."
      ops: (
        [{eyes: "─"}, {s: [0, 3, "✦", "a"]}, {s: [2, 9, "·", "a"]}]
        ++ (lean [[1 -2] [2 -2] [3 -1] [4 -1]])
      )
    }
    {
      name: "sag"
      note: "Dying: it drops the coffin and sinks."
      ops: (
        [{cut: [10, 12]}, {eyes: "×"}]
        ++ (lean [[1 -3] [2 -3] [3 -2] [4 -2] [5 -1] [6 -1]])
      )
    }
    {
      name: "heap"
      lit: {
        art: r#' ╔════╗
 ║×░░×║
╔╩╩╩╩╩═══════╗ ╔═══╗
╚═╦══╦═══════╝ ╚▒⌬▒╝'#
      }
    }
    {
      name: "dust"
      lit: {
        art: r#'  ·  ░   ·    ◦
 ░·◦░░·░ ░░·░ ·'#
      }
    }
  ]
  let anims = r#'
[animations.idle]
loop = true
steps = [
  { frame = "idle", ms = 1400 },
  { frame = "glint", ms = 1000 },
]

[animations.windup]
steps = [ { frame = "raise", ms = 220, dx = 1 }, { frame = "raise", ms = 160, dx = 2, dy = -1 } ]

[animations.attack]
steps = [
  { frame = "heave", ms = 80, dx = -3 },
  { frame = "heave", ms = 130, dx = -6, hit = true },
  { frame = "heave", ms = 110, dx = -6 },
  { frame = "idle", ms = 150, dx = -2 },
  { frame = "idle", ms = 90, dx = -1 },
]

[animations.hit]
steps = [ { frame = "flinch", ms = 100, dx = 2 }, { frame = "flinch", ms = 100, dx = 1 }, { frame = "idle", ms = 60 } ]

# Dirge: block, and strength for the other bearer.
[animations.block]
steps = [ { frame = "dirge", ms = 170 }, { frame = "dirge", ms = 280 }, { frame = "idle", ms = 100 } ]

[animations.death]
steps = [
  { frame = "flinch", ms = 120, dx = 2 },
  { frame = "sag", ms = 190, dx = 1 },
  { frame = "heap", ms = 240 },
  { frame = "dust", ms = 240 },
]
'#
  build "pallbearer" $frames $anims
}
