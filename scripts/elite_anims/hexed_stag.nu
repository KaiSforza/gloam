use ../elite-anims-lib.nu build

def main [] {
  let runes = {"⠒": "⠔", "⠔": "⠒", "⠢": "⠐", "⠐": "⠢", "⎔": "⌬", "⌬": "⎔"}
  let frames = [
    {
      name: "glint"
      note: "Two hex-marks change."
      ops: [{mapn: ["⠒", "⠔", 1]}, {mapn: ["⠢", "⠐", 1]}, {mapn: ["⎔", "⌬", 1]}]
    }
    {
      name: "glint2"
      note: "Other marks change."
      ops: [{mapn: ["⠔", "⠒", 1]}, {mapn: ["⠐", "⠢", 1]}, {mapn: ["⌬", "⎔", 1]}]
    }
    {
      name: "breathe"
      note: "The hex-marks drift."
      ops: [{map: $runes}]
    }
    {
      name: "breathe2"
      ops: [{map: {"⠒": "⠢", "⠢": "⠔", "⠔": "⠐", "⠐": "⠒"}}]
    }
    {
      name: "paw"
      note: "Pawing the ground: the front hoof lifted."
      ops: [
        {clr: [12, 15, 13, 14]}
        {s: [12, 12, "╱", "o"]}
        {s: [13, 11, "╵", "o"]}
        {map: $runes}
      ]
    }
    {
      name: "gore"
      note: "Head and antlers thrust forward."
      ops: [
        {m: [0, 5, 0, 20, 0, -3]}
        {m: [5, 9, 0, 14, 0, -2]}
        {s: [8, 12, "▒░"]}
      ]
    }
    {
      name: "bellow"
      note: "Bellowing: the sound goes out in front, the hex-marks flare."
      ops: [
        {map: {"⠒": "✦", "⠔": "·", "⠢": "✦", "⠐": "·"}}
        {s: [7, 0, "(", "a"]}
        {s: [8, 0, "(((", "aaa"]}
        {s: [9, 0, "(", "a"]}
      ]
    }
    {
      name: "flinch"
      note: "Struck: eyes shut, the marks scatter."
      ops: [{eyes: "─"}, {map: {"⌬": "✦", "⎔": "✦"}}, {s: [0, 5, "✦", "a"]}]
    }
    {
      name: "sag"
      note: "Dying: the legs fold and the head drops."
      ops: [{cut: [12, 14]}, {cut: [1, 3]}, {eyes: "×"}]
    }
    {
      name: "heap"
      ops: [{eyes: "×"}, {crop: [7, 12]}]
    }
    {
      name: "motes"
      lit: {
        art: r#' ⠒⠔  ╲ ·  ╱   ⠢   ⠔  ·
⠢ ·   ⠐ ╶────╴  ⠒ ⠔  ⠒⠢'#
      }
    }
  ]
  let anims = r#'
[animations.idle]
loop = true
steps = [
  { frame = "idle", ms = 1200 },
  { frame = "glint", ms = 900 },
  { frame = "idle", ms = 1100 },
  { frame = "glint2", ms = 800 },
]

[animations.windup]
steps = [ { frame = "paw", ms = 170, dx = 1 }, { frame = "paw", ms = 130, dx = 2, dy = -1 } ]

[animations.attack]
steps = [
  { frame = "gore", ms = 70, dx = -4 },
  { frame = "gore", ms = 110, dx = -7, hit = true },
  { frame = "gore", ms = 100, dx = -6 },
  { frame = "idle", ms = 120, dx = -2 },
]

# Charge: two rushes.
[animations.move_charge]
steps = [
  { frame = "paw", ms = 130, dx = 1 },
  { frame = "gore", ms = 70, dx = -4 },
  { frame = "gore", ms = 90, dx = -8, hit = true },
  { frame = "idle", ms = 80, dx = -4 },
  { frame = "gore", ms = 70, dx = -5 },
  { frame = "gore", ms = 90, dx = -8, hit = true },
  { frame = "idle", ms = 130, dx = -2 },
]

[animations.hit]
steps = [ { frame = "flinch", ms = 90, dx = 2 }, { frame = "flinch", ms = 90, dx = 1 }, { frame = "idle", ms = 60 } ]

# Bellow: a curse and a stronger stag.
[animations.debuff]
steps = [
  { frame = "bellow", ms = 150, dy = -1 },
  { frame = "bellow", ms = 260, dy = -1 },
  { frame = "breathe", ms = 90 },
]

[animations.death]
steps = [
  { frame = "flinch", ms = 120, dx = 2 },
  { frame = "sag", ms = 180, dx = 1 },
  { frame = "heap", ms = 230 },
  { frame = "motes", ms = 240 },
]
'#
  build "hexed_stag" $frames $anims
}
