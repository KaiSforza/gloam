use ../elite-anims-lib.nu build

def main [] {
  let frames = [
    {
      name: "creak"
      note: "The teeth tick and dust sifts."
      ops: [{mapn: ["╵", "╷", 2]}, {s: [1, 12, "·", "a"]}]
    }
    {
      name: "breathe"
      note: "The teeth chatter and grave-dust sifts down."
      ops: [{map: {"╵": "╷", "·": "░"}}, {s: [1, 12, "·", "a"]}]
    }
    {
      name: "strain"
      note: "Straining at its bars: the eyes blaze."
      ops: [{map: {"◉": "◎"}}, {s: [1, 10, "·  ·", "a  a"]}]
    }
    {
      name: "gape"
      note: "The jaw dropped open."
      ops: [
        {map: {"◉": "◎"}}
        {s: [7, 9, "║╦╦╦╦║", "oooooo"]}
        {s: [8, 9, "╚╵╵╵╵╝", "oooooo"]}
      ]
    }
    {
      name: "slam"
      note: "Down on the ground, the dust thrown up."
      ops: [
        {map: {"◉": "◎"}}
        {s: [7, 9, "║╦╦╦╦║", "oooooo"]}
        {s: [8, 9, "╚╵╵╵╵╝", "oooooo"]}
        {s: [14, 6, "·░░    ░░·", "oooooooooo"]}
        {s: [13, 8, "·", "o"]}
        {s: [13, 15, "·", "o"]}
      ]
    }
    {
      name: "lock"
      note: "Barred over: iron across its face, the ward alight."
      ops: [
        {s: [4, 9, "╔╪╪╪╪╗", "oooooo"]}
        {s: [5, 11, "╫╫", "oo"]}
        {s: [6, 10, "╫", "o"]}
        {s: [6, 13, "╫", "o"]}
        {map: {"⌬": "✦"}}
        {s: [1, 12, "·", "a"]}
      ]
    }
    {
      name: "flinch"
      note: "Struck: eyes shut, the bars rattled."
      ops: [{eyes: "─"}, {map: {"⌬": "✦", "╵": "╷"}}, {s: [1, 9, "·    ·", "a    a"]}]
    }
    {
      name: "sag"
      note: "Dying: the cage buckles."
      ops: [{cut: [8, 11]}, {eyes: "×"}]
    }
    {
      name: "heap"
      ops: [{eyes: "×"}, {crop: [4, 13]}, {cut: [2, 6]}]
    }
    {
      name: "dust"
      lit: {
        art: r#'   ╷  ░ ·   ░  ·
 ·░░▒░░·░░░▒░░·░ ░'#
      }
    }
  ]
  let anims = r#'
[animations.idle]
loop = true
steps = [
  { frame = "idle", ms = 1500 },
  { frame = "creak", ms = 1000 },
]

[animations.windup]
steps = [
  { frame = "strain", ms = 110, dx = 1 },
  { frame = "strain", ms = 70 },
  { frame = "strain", ms = 110, dx = 2 },
]

[animations.attack]
steps = [
  { frame = "slam", ms = 80, dx = -3 },
  { frame = "slam", ms = 120, dx = -7, hit = true },
  { frame = "slam", ms = 110, dx = -7 },
  { frame = "gape", ms = 150, dx = -3 },
  { frame = "idle", ms = 100, dx = -1 },
]

# Rattle: three jerks at the bars.
[animations.move_rattle]
steps = [
  { frame = "strain", ms = 80, dx = 1 },
  { frame = "gape", ms = 70, dx = -4, hit = true },
  { frame = "strain", ms = 50, dx = -2 },
  { frame = "gape", ms = 70, dx = -5, hit = true },
  { frame = "strain", ms = 50, dx = -2 },
  { frame = "gape", ms = 80, dx = -5, hit = true },
  { frame = "idle", ms = 140, dx = -2 },
]

[animations.hit]
steps = [ { frame = "flinch", ms = 90, dx = 2 }, { frame = "flinch", ms = 90, dx = 1 }, { frame = "idle", ms = 60 } ]

# Lock: bars shut and the ward lit.
[animations.block]
steps = [ { frame = "lock", ms = 160 }, { frame = "lock", ms = 280 }, { frame = "idle", ms = 100 } ]

[animations.death]
steps = [
  { frame = "flinch", ms = 120, dx = 2 },
  { frame = "sag", ms = 190, dx = 1 },
  { frame = "heap", ms = 240 },
  { frame = "dust", ms = 240 },
]
'#
  build "mortsafe" $frames $anims
}
