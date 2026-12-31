# One-off: put `hit = true` markers into the animation text of each elite spec.
def rep [name: string, pairs: list<list<string>>] {
  let p = $"scripts/elite_anims/($name).nu"
  let t = (open --raw $p)
  let t = ($pairs | reduce -f $t {|pair, acc|
    if not ($acc | str contains $pair.0) { error make {msg: $"($name): missing ($pair.0)"} }
    $acc | str replace $pair.0 $pair.1
  })
  $t | save -f $p
}

def main [] {
  rep drowned_warden [['{ frame = "slam", ms = 140, dx = -7 }' '{ frame = "slam", ms = 140, dx = -7, hit = true }']]
  rep twin_bell [['{ frame = "strike", ms = 110, dx = -5 }' '{ frame = "strike", ms = 110, dx = -5, hit = true }']]
  rep hexed_stag [
    ['{ frame = "gore", ms = 110, dx = -7 }' '{ frame = "gore", ms = 110, dx = -7, hit = true }']
    ['  { frame = "gore", ms = 90, dx = -8 },
  { frame = "idle", ms = 70, dx = -4 },
  { frame = "gore", ms = 70, dx = -8 },
  { frame = "gore", ms = 90, dx = -7 },
  { frame = "idle", ms = 130, dx = -2 },' '  { frame = "gore", ms = 90, dx = -8, hit = true },
  { frame = "idle", ms = 80, dx = -4 },
  { frame = "gore", ms = 70, dx = -5 },
  { frame = "gore", ms = 90, dx = -8, hit = true },
  { frame = "idle", ms = 130, dx = -2 },']
  ]
  rep ossuary_knight [
    ['{ frame = "strike", ms = 120, dx = -8 }' '{ frame = "strike", ms = 120, dx = -8, hit = true }']
    ['  { frame = "strike", ms = 60, dx = -4 },
  { frame = "swipe", ms = 60, dx = -6 },
  { frame = "strike", ms = 60, dx = -7 },
  { frame = "swipe", ms = 60, dx = -6 },
  { frame = "strike", ms = 80, dx = -7 },' '  { frame = "strike", ms = 70, dx = -5, hit = true },
  { frame = "swipe", ms = 60, dx = -3 },
  { frame = "strike", ms = 70, dx = -6, hit = true },
  { frame = "swipe", ms = 60, dx = -3 },
  { frame = "strike", ms = 80, dx = -7, hit = true },']
  ]
  rep pallbearer [['{ frame = "heave", ms = 130, dx = -6 }' '{ frame = "heave", ms = 130, dx = -6, hit = true }']]
  rep reliquary [
    ['{ frame = "blast", ms = 110, dx = -4 }' '{ frame = "blast", ms = 110, dx = -4, hit = true }']
    ['{ frame = "blast", ms = 100, dx = -4 }' '{ frame = "blast", ms = 100, dx = -4, hit = true }']
  ]
  rep mortsafe [
    ['{ frame = "slam", ms = 120, dx = -7 }' '{ frame = "slam", ms = 120, dx = -7, hit = true }']
    ['  { frame = "gape", ms = 70, dx = -4 },
  { frame = "strain", ms = 50, dx = -2 },
  { frame = "gape", ms = 70, dx = -5 },
  { frame = "strain", ms = 50, dx = -2 },
  { frame = "gape", ms = 80, dx = -5 },' '  { frame = "gape", ms = 70, dx = -4, hit = true },
  { frame = "strain", ms = 50, dx = -2 },
  { frame = "gape", ms = 70, dx = -5, hit = true },
  { frame = "strain", ms = 50, dx = -2 },
  { frame = "gape", ms = 80, dx = -5, hit = true },']
  ]
  rep thunderhead [
    ['{ frame = "bolt", ms = 120, dx = -4 }' '{ frame = "bolt", ms = 120, dx = -4, hit = true }']
    ['  { frame = "pour", ms = 60, dx = -2 },
  { frame = "pour2", ms = 60, dx = -3 },
  { frame = "pour", ms = 60, dx = -3 },
  { frame = "pour2", ms = 60, dx = -3 },
  { frame = "pour", ms = 60, dx = -3 },
  { frame = "pour2", ms = 80, dx = -2 },' '  { frame = "pour", ms = 70, dx = -2, hit = true },
  { frame = "pour2", ms = 60, dx = -3 },
  { frame = "pour", ms = 70, dx = -3, hit = true },
  { frame = "pour2", ms = 60, dx = -3 },
  { frame = "pour", ms = 70, dx = -3, hit = true },
  { frame = "pour2", ms = 60, dx = -3 },
  { frame = "pour", ms = 70, dx = -2, hit = true },']
  ]
  rep cinder_colossus [
    ['{ frame = "stomp", ms = 130, dx = -6 }' '{ frame = "stomp", ms = 130, dx = -6, hit = true }']
    ['{ frame = "fling", ms = 130, dx = -3 }' '{ frame = "fling", ms = 130, dx = -3, hit = true }']
  ]
  rep obsidian_sentinel [
    ['{ frame = "slash", ms = 120, dx = -8 }' '{ frame = "slash", ms = 120, dx = -8, hit = true }']
    ['  { frame = "shatter", ms = 70, dx = -4 },
  { frame = "shatter", ms = 90, dx = -6 },
  { frame = "idle", ms = 60, dx = -2 },
  { frame = "shatter", ms = 70, dx = -6 },
  { frame = "shatter", ms = 90, dx = -5 },' '  { frame = "shatter", ms = 70, dx = -4, hit = true },
  { frame = "shatter", ms = 90, dx = -6 },
  { frame = "idle", ms = 60, dx = -2 },
  { frame = "shatter", ms = 70, dx = -6, hit = true },
  { frame = "shatter", ms = 90, dx = -5 },']
  ]
}
