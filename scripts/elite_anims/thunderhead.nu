use ../elite-anims-lib.nu build

# One single-glyph write for each [row, col, glyph] (colour: accent when `k` is "a").
def cells [list: list<list<any>>, k: string] {
  $list | each {|x| {s: [$x.0, $x.1, $x.2, $k]} }
}

# The rain on both sides, cleared.
def no-rain [] {
  [{clr: [4, 9, 0, 8]}, {clr: [4, 9, 20, 25]}]
}

def main [] {
  let swap = {"▓": "▒", "▒": "▓"}
  let frames = [
    {
      name: "flicker"
      note: "The cloud shimmers."
      ops: [{mapn: ["▓", "▒", 3]}, {mapn: ["✦", "◦", 1]}]
    }
    {
      name: "flicker2"
      note: "The cloud shimmers again."
      ops: [{mapn: ["▒", "▓", 3]}]
    }
    {
      name: "breathe"
      note: "The cloud churns and the rain falls a row."
      ops: [{m: [4, 8, 0, 8, 1, 0]}, {m: [4, 8, 20, 25, 1, 0]}, {map: $swap}]
    }
    {
      name: "breathe2"
      ops: [{m: [4, 8, 0, 8, 2, 0]}, {m: [4, 8, 20, 25, 2, 0]}, {map: {"✦": "◦"}}]
    }
    {
      name: "charge"
      note: "The rain stops and the cloud crackles."
      ops: (
        (no-rain)
        ++ [{map: {"◉": "◎", "▒": "▓"}}]
        ++ (cells [[0 5 "✦"] [0 12 "✦"] [0 20 "✦"] [3 3 "✦"] [3 21 "✦"]] "a")
      )
    }
    {
      name: "bolt"
      note: "A bolt out of the cloud and down on you."
      ops: (
        (no-rain)
        ++ [{map: {"◉": "◎"}}, {s: [3, 7, "█", "b"]}]
        ++ (cells [[4 7 "╱"] [5 6 "╱"] [6 5 "╱"] [7 4 "╱"] [8 3 "╱"] [9 2 "╱"] [10 1 "╱"] [11 0 "✦"]] "a")
      )
    }
    {
      name: "pour"
      note: "The rain driven down in sheets."
      ops: (
        (no-rain)
        ++ [{map: {"◉": "◎"}}]
        ++ (cells [[4 1 "╱"] [4 4 "╱"] [4 7 "╱"] [5 0 "╱"] [5 3 "╱"] [5 6 "╱"] [6 2 "╱"] [6 5 "╱"] [7 1 "╱"] [7 4 "╱"] [7 7 "╱"] [8 0 "╱"] [8 3 "╱"] [8 6 "╱"] [9 2 "╱"] [9 5 "╱"] [10 1 "╱"] [10 4 "╱"] [11 0 "╱"] [11 3 "╱"]] "o")
        ++ (cells [[4 21 "╱"] [4 24 "╱"] [5 22 "╱"] [6 20 "╱"] [6 23 "╱"] [7 21 "╱"] [7 24 "╱"] [8 22 "╱"] [9 21 "╱"] [10 23 "╱"]] "o")
      )
    }
    {
      name: "pour2"
      ops: (
        (no-rain)
        ++ [{map: {"◉": "◎"}}]
        ++ (cells [[4 2 "╱"] [4 5 "╱"] [5 1 "╱"] [5 4 "╱"] [5 7 "╱"] [6 0 "╱"] [6 3 "╱"] [6 6 "╱"] [7 2 "╱"] [7 5 "╱"] [8 1 "╱"] [8 4 "╱"] [8 7 "╱"] [9 0 "╱"] [9 3 "╱"] [10 2 "╱"] [10 5 "╱"] [11 1 "╱"] [11 4 "╱"]] "o")
        ++ (cells [[4 22 "╱"] [5 21 "╱"] [5 24 "╱"] [6 21 "╱"] [7 22 "╱"] [8 20 "╱"] [8 23 "╱"] [9 24 "╱"] [10 21 "╱"]] "o")
      )
    }
    {
      name: "swell"
      note: "The cloud thickens, dark and heavy."
      ops: (
        [{map: {"░": "▒", "▒": "▓", "◉": "◎"}}]
        ++ (cells [[0 3 "✦"] [0 22 "✦"]] "a")
      )
    }
    {
      name: "flinch"
      note: "Struck: eyes shut, sparks off the cloud."
      ops: (
        [{eyes: "─"}, {map: {"✦": "·"}}]
        ++ (cells [[0 4 "✦"] [0 12 "✦"] [0 21 "✦"]] "a")
      )
    }
    {
      name: "sag"
      note: "Dying: the cloud sags down on itself."
      ops: [{cut: [6, 9]}, {eyes: "×"}]
    }
    {
      name: "heap"
      lit: {
        art: r#'  ┏━━━━━━━━━━━━━━━━━━━━┓
  ┃▒░▓▒░▒×░×▒▓░▒▓▒░▓▒░▓┃
  ┗━━━━━━━━━━━━━━━━━━━━┛
   ░▒░░▒░░▒░░▒░░▒░░▒░░'#
      }
    }
    {
      name: "drizzle"
      lit: {
        art: r#'   ╱    ·     ╱    ·    ╱
  ░░▒░░ ░ ░░▒░ ░░▒░░ ░░'#
      }
    }
  ]
  let anims = r#'
[animations.idle]
loop = true
steps = [
  { frame = "idle", ms = 1100 },
  { frame = "flicker", ms = 900 },
  { frame = "idle", ms = 1000 },
  { frame = "flicker2", ms = 1000 },
]

[animations.windup]
steps = [ { frame = "charge", ms = 220, dx = 1 }, { frame = "charge", ms = 160, dx = 2, dy = -1 } ]

[animations.attack]
steps = [
  { frame = "bolt", ms = 60, dx = -2 },
  { frame = "bolt", ms = 120, dx = -4, hit = true },
  { frame = "bolt", ms = 100, dx = -4 },
  { frame = "charge", ms = 130, dx = -2 },
  { frame = "idle", ms = 90, dx = -1 },
]

# Downpour: four sheets of rain.
[animations.move_downpour]
steps = [
  { frame = "charge", ms = 110, dx = 1 },
  { frame = "pour", ms = 70, dx = -2, hit = true },
  { frame = "pour2", ms = 60, dx = -3 },
  { frame = "pour", ms = 70, dx = -3, hit = true },
  { frame = "pour2", ms = 60, dx = -3 },
  { frame = "pour", ms = 70, dx = -3, hit = true },
  { frame = "pour2", ms = 60, dx = -3 },
  { frame = "pour", ms = 70, dx = -2, hit = true },
  { frame = "breathe", ms = 120, dx = -1 },
]

[animations.hit]
steps = [ { frame = "flinch", ms = 90, dx = 2 }, { frame = "flinch", ms = 90, dx = 1 }, { frame = "idle", ms = 60 } ]

# Gather Storm: block and strength.
[animations.block]
steps = [ { frame = "swell", ms = 170, dy = -1 }, { frame = "swell", ms = 280 }, { frame = "idle", ms = 100 } ]

[animations.death]
steps = [
  { frame = "flinch", ms = 120, dx = 2 },
  { frame = "sag", ms = 190, dx = 1 },
  { frame = "heap", ms = 240 },
  { frame = "drizzle", ms = 260 },
]
'#
  build "thunderhead" $frames $anims
}
