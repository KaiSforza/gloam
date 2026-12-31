use ../elite-anims-lib.nu build

def main [] {
  let frames = [
    {
      name: "float"
      note: "A relic drifts, a shade shifts."
      ops: [{mapn: ["◌", "◦", 1]}, {mapn: ["▒", "░", 2]}]
    }
    {
      name: "float2"
      note: "Another relic drifts."
      ops: [{mapn: ["◆", "✦", 1]}, {mapn: ["░", "▒", 2]}]
    }
    {
      name: "breathe"
      note: "The relics float: the motes change places."
      ops: [{map: {"◌": "◦", "◆": "◇"}}]
    }
    {
      name: "drift"
      ops: [{map: {"◌": "·", "◆": "✦"}}, {m: [8, 9, 2, 4, 0, 1]}]
    }
    {
      name: "gather"
      note: "The three faces light up, the relics flaring."
      ops: [
        {map: {"◉": "◎", "◌": "✦", "◆": "✦"}}
      ]
    }
    {
      name: "blast"
      note: "A bolt out of the left face, straight at you."
      ops: [
        {map: {"◉": "◎", "◌": "✦", "◆": "✦"}}
        {s: [3, 0, "  ·  ·", "  a  a"]}
        {s: [4, 0, "✦═════", "aaaaaa"]}
        {s: [5, 0, "  ·  ·", "  a  a"]}
      ]
    }
    {
      name: "open"
      note: "The lids thrown open: a bright ward."
      ops: [
        {s: [0, 7, "╲◌╱", "aaa"]}
        {s: [0, 14, "╲◆╱", "aaa"]}
        {s: [0, 21, "╲◌╱", "aaa"]}
        {map: {"▒": "▓"}}
      ]
    }
    {
      name: "curse"
      note: "Cursing: the faces glare and curses drift out toward you."
      ops: [
        {map: {"◉": "◎", "◌": "·", "◆": "✦"}}
        {s: [2, 1, "·", "a"]}
        {s: [3, 3, "✦", "a"]}
        {s: [5, 2, "·", "a"]}
        {s: [6, 4, "✦", "a"]}
        {s: [7, 0, "·", "a"]}
        {s: [4, 5, "·", "a"]}
      ]
    }
    {
      name: "flinch"
      note: "Struck: the eyes shut and the relics jump."
      ops: [{eyes: "─"}, {map: {"◌": "✦"}}]
    }
    {
      name: "sag"
      note: "Dying: the box slumps, the relics fall."
      ops: [{clr: [0, 1, 0, 25]}, {cut: [8, 11]}, {eyes: "×"}]
    }
    {
      name: "heap"
      ops: [{eyes: "×"}, {crop: [4, 13]}, {cut: [1, 5]}]
    }
    {
      name: "relics"
      lit: {
        art: r#'    ·  ◌    ◆   ·  ◌
  ░·░░ ▪▪ ·░ ▪▪ ░·░'#
      }
    }
  ]
  let anims = r#'
[animations.idle]
loop = true
steps = [
  { frame = "idle", ms = 1300 },
  { frame = "float", ms = 900 },
  { frame = "idle", ms = 1000 },
  { frame = "float2", ms = 700 },
]

[animations.windup]
steps = [ { frame = "gather", ms = 210, dx = 1 }, { frame = "gather", ms = 150, dx = 2 } ]

[animations.attack]
steps = [
  { frame = "blast", ms = 80, dx = -2 },
  { frame = "blast", ms = 110, dx = -4, hit = true },
  { frame = "gather", ms = 70, dx = -2 },
  { frame = "blast", ms = 100, dx = -4, hit = true },
  { frame = "idle", ms = 130, dx = -1 },
]

[animations.hit]
steps = [ { frame = "flinch", ms = 90, dx = 2 }, { frame = "flinch", ms = 90, dx = 1 }, { frame = "idle", ms = 60 } ]

# Open: the lids fly up and a ward rises.
[animations.block]
steps = [ { frame = "open", ms = 160, dy = -1 }, { frame = "open", ms = 280 }, { frame = "idle", ms = 100 } ]

# Curse: Doubt into your discard.
[animations.debuff]
steps = [ { frame = "curse", ms = 160, dy = -1 }, { frame = "curse", ms = 240 }, { frame = "breathe", ms = 90 } ]

[animations.death]
steps = [
  { frame = "flinch", ms = 120, dx = 2 },
  { frame = "sag", ms = 190, dx = 1 },
  { frame = "heap", ms = 240 },
  { frame = "relics", ms = 260 },
]
'#
  build "reliquary" $frames $anims
}
