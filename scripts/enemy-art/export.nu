# Put the checked mock-ups into the game: for each design file, run it, take the art it prints and
# replace the body of `fn art` in crates/core/src/enemy/<name>.rs with it. Run from the repository
# root, then `cargo fmt`:
#
#     nu scripts/enemy-art/export.nu
#
# Only the designs listed in DONE are exported, so an enemy that has not been redrawn keeps its
# old art.

const DIR = "scripts/enemy-art"

const DONE = [
    gutter_rat twin_bell hexed_stag mother_mire lampwright sexton cairn_king ashen_tempest slag_titan
    mire_leech bog_wisp lantern_toad rot_hound cinder_moth hollow_pilgrim spore_cluster sporeling
    marsh_crawler candle_wraith tallow_brute mire_midge drowned_warden
    grave_digger shroud_widow cairn_crawler wake_mourner ossuary_knight pallbearer barrow_crow
    gravel_ghoul tomb_wight coffin_mimic bone_piper winding_sheet hollow_penitent reliquary mortsafe reed_shade glass_golem
    soot_sprite hail_wisp cinder_hound ash_wretch thunderhead cinder_colossus ember_imp slag_beetle gale_harrier soot_hag charred_zealot static_wisp smoke_drake obsidian_sentinel
]

# The rows a design file draws, after the heading and before the verdict.
def rows [name: string] {
    let out = (^nu $"($DIR)/($name).nu" | complete)
    if $out.exit_code != 0 { error make {msg: $"($name).nu failed: ($out.stderr)"} }
    let lines = ($out.stdout | lines)
    if not ($lines | any {|l| $l starts-with "ok:" }) {
        error make {msg: $"($name).nu does not pass the check"}
    }
    $lines | where {|l| $l starts-with "│" } | each {|l| $l | str replace -r '^│' '' }
}

def main [] {
    $DONE | each {|name|
        let path = $"crates/core/src/enemy/($name).rs"
        if not ($path | path exists) { error make {msg: $"no ($path)"} }
        let art = (rows $name)
        let lines = (open --raw $path | lines)
        let start = ($lines | enumerate | where {|r| $r.item =~ 'fn art\(&self\)' } | first | get index)
        let end = ($lines | enumerate | skip $start | where {|r| $r.item == "    }" } | first | get index)
        let body = ["        &["] ++ ($art | each {|r| $"            \"($r)\"," }) ++ ["        ]"]
        let out = ($lines | first ($start + 1)) ++ $body ++ ($lines | skip $end)
        ($out | str join "\n") + "\n" | save -f $path
        $"($name): ($art | length) rows"
    } | str join "\n"
}
