# Measure the idle animation of sprites: cells changed between consecutive steps
# (wrap-around included), the most in one row, and the shortest step.
def rows-of [sp: record, frame: string]: nothing -> list<string> {
  let f = ($sp.frames | get -o $frame)
  let art = if $f == null or ($f.art? | default null) == null { $sp.frames.idle.art } else { $f.art }
  $art | lines
}

def main [...names: string] {
  let list = if ($names | is-empty) {
    [drowned_warden twin_bell hexed_stag ossuary_knight pallbearer reliquary mortsafe thunderhead cinder_colossus obsidian_sentinel]
  } else { $names }
  $list | each {|n|
    let sp = (open $"crates/art/data/enemies/($n).toml")
    let steps = ($sp.animations.idle?.steps? | default [{frame: "idle", ms: 1000}])
    let k = ($steps | length)
    let trans = (
      0..<$k | each {|i|
        let a = (rows-of $sp ($steps | get $i).frame)
        let b = (rows-of $sp ($steps | get (($i + 1) mod $k)).frame)
        let h = ([($a | length) ($b | length)] | math max)
        let per = (0..<$h | each {|r|
          let x = ($a | get -o $r | default "" | split chars)
          let y = ($b | get -o $r | default "" | split chars)
          let w = ([($x | length) ($y | length)] | math max)
          0..<$w | where {|c| ($x | get -o $c | default " ") != ($y | get -o $c | default " ") } | length
        })
        {total: ($per | math sum), row: ($per | math max)}
      }
    )
    {
      sprite: $n
      steps: $k
      max_total: ($trans | get total | math max)
      max_row: ($trans | get row | math max)
      min_ms: ($steps | get ms | math min)
    }
  }
}
