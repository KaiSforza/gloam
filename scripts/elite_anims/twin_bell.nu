use ../elite-anims-lib.nu build

def main [] {
  let frames = [
    {
      name: "toll"
      note: "The bell-mark flares and the shades shift."
      ops: [{mapn: ["⌬", "✦", 1]}, {mapn: ["░", "▒", 2]}]
    }
    {
      name: "sway"
      note: "The clapper swings one way..."
      ops: [{m: [13, 15, 8, 10, 0, 1]}]
    }
    {
      name: "sway2"
      note: "...and the other."
      ops: [{m: [13, 15, 8, 10, 0, -1]}]
    }
    {
      name: "rear"
      note: "Swung back: the clapper hangs far behind."
      ops: [{m: [13, 15, 8, 10, 0, -3]}, {s: [0, 9, "·"]}]
    }
    {
      name: "strike"
      note: "The clapper flung at the rim: the sound goes out in front."
      ops: [
        {m: [13, 15, 8, 10, 0, 3]}
        {s: [5, 3, "(", "a"]}
        {s: [6, 2, "(", "a"]}
        {s: [7, 1, "((", "aa"]}
        {s: [8, 0, "((", "aa"]}
      ]
    }
    {
      name: "ring"
      note: "Ringing: the sound goes out on both sides."
      ops: [
        {s: [4, 4, "(", "a"]}
        {s: [5, 3, "(", "a"]}
        {s: [6, 2, "(", "a"]}
        {s: [4, 15, ")", "a"]}
        {s: [5, 16, ")", "a"]}
        {s: [6, 17, ")", "a"]}
        {s: [3, 1, "·", "a"]}
        {s: [3, 17, "·", "a"]}
      ]
    }
    {
      name: "flinch"
      note: "Struck: eyes shut, the clapper kicked aside."
      ops: [
        {eyes: "─"}
        {m: [13, 15, 8, 10, 0, -2]}
        {s: [0, 6, "✦", "a"]}
        {s: [0, 12, "✦", "a"]}
      ]
    }
    {
      name: "sag"
      note: "Dying: the bell sinks."
      ops: [{cut: [3, 6]}, {eyes: "×"}]
    }
    {
      name: "heap"
      ops: [
        {crop: [11, 15]}
        {cut: [2, 3]}
        {m: [2, 3, 8, 10, 0, 6]}
        {s: [0, 6, "×", "o"]}
        {s: [0, 13, "×", "o"]}
      ]
    }
    {
      name: "shards"
      lit: {
        art: r#'   ╲ ·   ╱   ·
 ·   ╶╯  ╷  ╶╯  ◦'#
      }
    }
  ]
  let anims = r#'
[animations.idle]
loop = true
steps = [
  { frame = "idle", ms = 1500 },
  { frame = "toll", ms = 1100 },
]

[animations.windup]
steps = [ { frame = "rear", ms = 200, dx = 1 }, { frame = "rear", ms = 140, dx = 2 } ]

[animations.attack]
steps = [
  { frame = "strike", ms = 70, dx = -3 },
  { frame = "strike", ms = 110, dx = -5, hit = true },
  { frame = "sway", ms = 110, dx = -2 },
  { frame = "idle", ms = 80, dx = -1 },
]

[animations.hit]
steps = [ { frame = "flinch", ms = 90, dx = 2 }, { frame = "flinch", ms = 90, dx = 1 }, { frame = "idle", ms = 60 } ]

# Clang: block and Frail, the ring.
[animations.debuff]
steps = [ { frame = "ring", ms = 140, dy = -1 }, { frame = "ring", ms = 240 }, { frame = "sway", ms = 100 } ]

[animations.death]
steps = [
  { frame = "flinch", ms = 120, dx = 2 },
  { frame = "sag", ms = 170, dx = 1 },
  { frame = "heap", ms = 220 },
  { frame = "shards", ms = 220 },
]
'#
  build "twin_bell" $frames $anims
}
