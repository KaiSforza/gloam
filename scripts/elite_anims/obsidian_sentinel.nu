use ../elite-anims-lib.nu build

def cells [list: list<list<any>>, k: string] {
  $list | each {|x| {s: [$x.0, $x.1, $x.2, $k]} }
}

def main [] {
  let frames = [
    {
      name: "flare"
      note: "A gleam on the slab."
      ops: [{mapn: ["⌬", "✦", 1]}, {mapn: ["◌", "·", 1]}, {s: [1, 17, "·", "a"]}]
    }
    {
      name: "glint"
      note: "The glass shimmers."
      ops: [{mapn: ["█", "▓", 3]}]
    }
    {
      name: "breathe"
      note: "The cracks in the glass flicker the other way."
      ops: [{map: {"╱": "╲", "╲": "╱", "◌": "◦"}}]
    }
    {
      name: "gleam"
      note: "A gleam crosses the slab."
      ops: [{map: {"⌬": "✦", "◌": "·"}}, {s: [1, 17, "·", "a"]}]
    }
    {
      name: "raise"
      note: "The slab hoisted high."
      ops: [{m: [2, 12, 15, 25, -2, 0]}, {s: [5, 15, "┃", "o"]}]
    }
    {
      name: "slash"
      note: "The slab swung down at you, its arc of glass hanging in the air."
      ops: (
        [{m: [3, 4, 15, 25, 0, -1]}, {m: [4, 5, 15, 25, 0, -1]}, {m: [5, 6, 15, 25, 0, -1]}, {m: [6, 7, 15, 25, 0, -1]}, {map: {"◉": "◎"}}]
        ++ (cells [[3 1 "╱"] [4 0 "│"] [5 0 "│"] [6 0 "│"] [7 0 "│"] [8 0 "│"] [9 1 "╲"]] "a")
      )
    }
    {
      name: "shatter"
      note: "The slab cracks across and shards fly."
      ops: (
        [{map: {"◉": "◎"}}, {m: [3, 4, 15, 25, 0, -1]}, {m: [4, 5, 15, 25, 0, -1]}]
        ++ (cells [[5 19 "╱"] [6 21 "╲"] [8 18 "╱"] [9 20 "╲"]] "o")
        ++ (cells [[2 0 "◇"] [4 1 "·"] [6 0 "▲"] [8 1 "◇"] [10 0 "·"] [12 1 "▲"] [1 14 "·"] [0 13 "◇"]] "a")
      )
    }
    {
      name: "guard"
      note: "The slab brought round in front, its spires up."
      ops: [{m: [2, 12, 15, 25, 2, -9]}, {s: [9, 6, "┃", "o"]}]
    }
    {
      name: "flinch"
      note: "Struck: eyes shut and glass flying."
      ops: (
        [{eyes: "─"}, {map: {"◌": "✦"}}]
        ++ (cells [[0 3 "✦"] [0 12 "✦"] [1 13 "·"]] "a")
      )
    }
    {
      name: "sag"
      note: "Dying: it cracks across and sinks."
      ops: [{cut: [7, 10]}, {eyes: "×"}]
    }
    {
      name: "heap"
      lit: {
        art: r#'    ┏━┻━━┻━┓       ╱╲
    ┃▓×░×▒▓┃  ┏━━━━━━━━┓
  ┏━┻━━━━━━┻━┓┃▓█▒▓▓█▓▒┃
  ┃▓█▓▒▓█▒▓▓█┃┃█▒▓▓█▓▒▓┃
  ┗━━━━━━━━━━┛┗━━━━━━━━┛'#
      }
    }
    {
      name: "shards"
      lit: {
        art: r#'   ·   ╱╲   ·    ╱╲   ·
 ░▓╹▓░ ░▓░░▒░ ░▓╹▓░ ░▓░'#
      }
    }
  ]
  let anims = r#'
[animations.idle]
loop = true
steps = [
  { frame = "idle", ms = 1400 },
  { frame = "flare", ms = 800 },
  { frame = "idle", ms = 1000 },
  { frame = "glint", ms = 900 },
]

[animations.windup]
steps = [ { frame = "raise", ms = 240, dx = 1 }, { frame = "raise", ms = 170, dx = 2, dy = -1 } ]

[animations.attack]
steps = [
  { frame = "slash", ms = 80, dx = -4 },
  { frame = "slash", ms = 120, dx = -8, hit = true },
  { frame = "slash", ms = 110, dx = -8 },
  { frame = "idle", ms = 160, dx = -3 },
  { frame = "idle", ms = 100, dx = -1 },
]

# Shatter: two blows that break the slab.
[animations.move_shatter]
steps = [
  { frame = "raise", ms = 110, dx = 1 },
  { frame = "shatter", ms = 70, dx = -4, hit = true },
  { frame = "shatter", ms = 90, dx = -6 },
  { frame = "idle", ms = 60, dx = -2 },
  { frame = "shatter", ms = 70, dx = -6, hit = true },
  { frame = "shatter", ms = 90, dx = -5 },
  { frame = "idle", ms = 140, dx = -2 },
]

[animations.hit]
steps = [ { frame = "flinch", ms = 90, dx = 2 }, { frame = "flinch", ms = 100, dx = 1 }, { frame = "idle", ms = 60 } ]

# Guard: the slab comes round in front, thorns up.
[animations.block]
steps = [ { frame = "guard", ms = 170 }, { frame = "guard", ms = 290 }, { frame = "idle", ms = 100 } ]

[animations.death]
steps = [
  { frame = "flinch", ms = 120, dx = 2 },
  { frame = "sag", ms = 190, dx = 1 },
  { frame = "heap", ms = 240 },
  { frame = "shards", ms = 260 },
]
'#
  build "obsidian_sentinel" $frames $anims
}
