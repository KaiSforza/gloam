# One-off: rewrite the idle frames and animation of each elite spec so idle is calm
# (few single-cell changes, slow steps). Run once from the repo root.
def sub [name: string, new_frames: string, idle: string] {
  let p = $"scripts/elite_anims/($name).nu"
  let t = (open --raw $p)
  let t = ($t | str replace -r '(?s)\[animations\.idle\].*?\n\n(?=\[animations|#)' $"($idle)\n\n")
  let t = ($t | str replace "  let frames = [\n" $"  let frames = [\n($new_frames)")
  $t | save -f $p
}

def fr [name: string, note: string, ops: string] {
  $"    {\n      name: \"($name)\"\n      note: \"($note)\"\n      ops: [($ops)]\n    }\n"
}

def idle [steps: string] {
  $"[animations.idle]\nloop = true\nsteps = [\n($steps)\n]"
}

def main [] {
  sub drowned_warden (fr "drip" "A drop falls off it." '{s: [6, 0, " "]}, {s: [9, 0, " "]}, {s: [13, 19, "·"]}, {s: [14, 22, "▒"]}') (idle '  { frame = "idle", ms = 1300 },
  { frame = "drip", ms = 900 },')
  sub twin_bell (fr "toll" "The clapper tip shifts a cell." '{m: [14, 15, 8, 10, 0, 1]}') (idle '  { frame = "idle", ms = 1500 },
  { frame = "toll", ms = 1100 },')
  sub hexed_stag (
    (fr "glint" "Two hex-marks change." '{mapn: ["⠒", "⠔", 1]}, {mapn: ["⠢", "⠐", 1]}, {mapn: ["⎔", "⌬", 1]}')
    + (fr "glint2" "Other marks change." '{mapn: ["⠔", "⠒", 1]}, {mapn: ["⠐", "⠢", 1]}, {mapn: ["⌬", "⎔", 1]}')
  ) (idle '  { frame = "idle", ms = 1200 },
  { frame = "glint", ms = 900 },
  { frame = "idle", ms = 1100 },
  { frame = "glint2", ms = 800 },')
  sub ossuary_knight (
    (fr "glint" "The blade shimmers." '{mapn: ["▓", "▒", 4]}')
    + (fr "spark" "The shield mark flares." '{mapn: ["⌬", "✦", 1]}')
  ) (idle '  { frame = "idle", ms = 1300 },
  { frame = "glint", ms = 900 },
  { frame = "idle", ms = 1000 },
  { frame = "spark", ms = 700 },')
  sub pallbearer (fr "glint" "The coffin shimmers and its mark flares." '{mapn: ["▒", "▓", 3]}, {mapn: ["⌬", "✦", 1]}') (idle '  { frame = "idle", ms = 1400 },
  { frame = "glint", ms = 1000 },')
  sub reliquary (
    (fr "float" "A relic drifts, a shade shifts." '{mapn: ["◌", "◦", 1]}, {mapn: ["▒", "░", 2]}')
    + (fr "float2" "Another relic drifts." '{mapn: ["◆", "✦", 1]}, {mapn: ["░", "▒", 2]}')
  ) (idle '  { frame = "idle", ms = 1300 },
  { frame = "float", ms = 900 },
  { frame = "idle", ms = 1000 },
  { frame = "float2", ms = 700 },')
  sub mortsafe (fr "creak" "The teeth tick and dust sifts." '{mapn: ["╵", "╷", 2]}, {s: [1, 12, "·", "a"]}') (idle '  { frame = "idle", ms = 1500 },
  { frame = "creak", ms = 1000 },')
  sub thunderhead (
    (fr "flicker" "The cloud shimmers." '{mapn: ["▓", "▒", 3]}, {mapn: ["✦", "◦", 1]}')
    + (fr "flicker2" "The cloud shimmers again." '{mapn: ["▒", "▓", 3]}')
  ) (idle '  { frame = "idle", ms = 1100 },
  { frame = "flicker", ms = 900 },
  { frame = "idle", ms = 1000 },
  { frame = "flicker2", ms = 1000 },')
  sub cinder_colossus (
    (fr "ember" "Sparks drift, the furnace shades shift." '{mapn: ["✦", "·", 2]}, {mapn: ["⠒", "⠔", 1]}, {mapn: ["█", "▓", 2]}')
    + (fr "glow2" "The furnace brightens." '{mapn: ["▓", "█", 2]}')
  ) (idle '  { frame = "idle", ms = 1300 },
  { frame = "ember", ms = 900 },
  { frame = "idle", ms = 1000 },
  { frame = "glow2", ms = 900 },')
  sub obsidian_sentinel (
    (fr "flare" "A gleam on the slab." '{mapn: ["⌬", "✦", 1]}, {mapn: ["◌", "·", 1]}, {s: [1, 17, "·", "a"]}')
    + (fr "glint" "The glass shimmers." '{mapn: ["█", "▓", 3]}')
  ) (idle '  { frame = "idle", ms = 1400 },
  { frame = "flare", ms = 800 },
  { frame = "idle", ms = 1000 },
  { frame = "glint", ms = 900 },')
}
