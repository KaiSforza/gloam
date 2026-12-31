use ../elite-anims-lib.nu build

def cells [list: list<list<any>>, k: string] {
  $list | each {|x| {s: [$x.0, $x.1, $x.2, $k]} }
}

def main [] {
  let frames = [
    {
      name: "ember"
      note: "Sparks drift, the furnace shades shift."
      ops: [{mapn: ["✦", "·", 2]}, {mapn: ["⠒", "⠔", 1]}, {mapn: ["█", "▓", 2]}]
    }
    {
      name: "glow2"
      note: "The furnace brightens."
      ops: [{mapn: ["▓", "█", 2]}]
    }
    {
      name: "breathe"
      note: "The embers drift."
      ops: [{map: {"✦": "·", "·": "✦", "⠒": "⠔"}}]
    }
    {
      name: "glow"
      note: "The furnace in its chest flares."
      ops: [{map: {"▓": "█", "█": "▓"}}, {s: [1, 17, "·", "a"]}]
    }
    {
      name: "raise"
      note: "Both fists hoisted up over its head."
      ops: [
        {m: [4, 11, 0, 4, -2, 0]}
        {m: [4, 11, 21, 25, -2, 0]}
        {map: {"◉": "◎"}}
      ]
    }
    {
      name: "stomp"
      note: "Fists down and a boot on the ground: the floor cracks."
      ops: (
        [{map: {"◉": "◎"}}]
        ++ (cells [[13 1 "╱"] [13 2 "╲"] [13 3 "╱"] [12 0 "·"] [12 4 "·"] [13 19 "╲"] [13 20 "╱"] [13 21 "╲"] [12 23 "·"]] "a")
      )
    }
    {
      name: "fling"
      note: "Embers flung in a spray toward you."
      ops: (
        [{map: {"◉": "◎"}}, {m: [4, 11, 0, 4, -1, 0]}]
        ++ (cells [[0 0 "✦"] [1 3 "·"] [2 1 "✦"] [1 5 "✦"] [0 4 "·"] [2 4 "✦"]] "a")
      )
    }
    {
      name: "stoke"
      note: "Arms crossed over the furnace, spikes of slag on the shoulders."
      ops: (
        [{m: [4, 11, 0, 4, 0, 8]}, {m: [4, 11, 21, 25, 0, -8]}]
        ++ (cells [[3 6 "▲"] [3 10 "▲"] [3 14 "▲"] [3 18 "▲"] [1 17 "✦"]] "a")
      )
    }
    {
      name: "flinch"
      note: "Struck: eyes shut, the embers scattered."
      ops: (
        [{eyes: "─"}, {map: {"✦": "·"}}]
        ++ (cells [[0 3 "✦"] [2 22 "✦"] [1 20 "✦"]] "a")
      )
    }
    {
      name: "sag"
      note: "Dying: the furnace gutters and it folds."
      ops: [{cut: [5, 9]}, {eyes: "×"}, {map: {"✦": "·"}}]
    }
    {
      name: "heap"
      lit: {
        art: r#'      ┏━━━━━┓
      ┃░×░×▒┃  ✦    ·
┏━━┓┏━┻━━━━━┻━━━━┓┏━━┓
┃▓█┃┃▓█▓▒▓░▓▒▓█▓░┃┃▒▓┃
┗━━┛┗━━━━━━━━━━━━┛┗━━┛'#
      }
    }
    {
      name: "ash"
      lit: {
        art: r#'  ·   ⠒    ✦   ·
 ░·░▒░░·░▒░░·░░▒░'#
      }
    }
  ]
  let anims = r#'
[animations.idle]
loop = true
steps = [
  { frame = "idle", ms = 1300 },
  { frame = "ember", ms = 900 },
  { frame = "idle", ms = 1000 },
  { frame = "glow2", ms = 900 },
]

[animations.windup]
steps = [ { frame = "raise", ms = 240, dx = 1 }, { frame = "raise", ms = 170, dx = 2, dy = -1 } ]

[animations.attack]
steps = [
  { frame = "stomp", ms = 80, dx = -3 },
  { frame = "stomp", ms = 130, dx = -6, hit = true },
  { frame = "stomp", ms = 110, dx = -6 },
  { frame = "idle", ms = 150, dx = -2 },
  { frame = "idle", ms = 100, dx = -1 },
]

# Embers: a spray of sparks and burning cards.
[animations.move_embers]
steps = [
  { frame = "raise", ms = 110, dx = 1 },
  { frame = "fling", ms = 80, dx = -2 },
  { frame = "fling", ms = 130, dx = -3, hit = true },
  { frame = "glow", ms = 130, dx = -1 },
  { frame = "idle", ms = 80 },
]

[animations.hit]
steps = [ { frame = "flinch", ms = 90, dx = 2 }, { frame = "flinch", ms = 100, dx = 1 }, { frame = "idle", ms = 60 } ]

# Stoke: block and Thorns.
[animations.block]
steps = [ { frame = "stoke", ms = 170 }, { frame = "stoke", ms = 280 }, { frame = "idle", ms = 100 } ]

[animations.death]
steps = [
  { frame = "flinch", ms = 120, dx = 2 },
  { frame = "sag", ms = 190, dx = 1 },
  { frame = "heap", ms = 240 },
  { frame = "ash", ms = 260 },
]
'#
  build "cinder_colossus" $frames $anims
}
