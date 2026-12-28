# Build docs/artwork/enemy-redesign.md from the mock-ups in this folder.
#
# Each design file draws one enemy and checks it (see check.nu). This script runs them, takes the
# art out of what they print, and sets it beside the enemy's art in the game today, so the
# document can't drift from the drawings. Run it from the repository root:
#
#     nu scripts/enemy-art/build_doc.nu

const DIR = "scripts/enemy-art"

# [file, name, ancient and tier, what changed]
const ENEMIES = [
    ["gutter_rat" "Gutter Rat" "Act 1, normal"
        "A sewer rat that has seen things: eyes at different heights, one ear chewed, ragged teeth, bumps down its back, three and a half legs, a kinked tail with a bitten tip. The head is turned towards you."]
    ["twin_bell" "Twin Bell" "Act 1, elite"
        "One bell on a rotten beam, turned towards you, the face on the left and a broad flank with a hex on the right, a frown in the rim and a clapper like a tongue. The fight has two of them."]
    ["hexed_stag" "The Hexed Stag" "Act 1, elite"
        "An actual deer, seen three-quarters on: a long muzzle with the lips pulled back from its teeth, two furious eyes in dark sockets under slanted brows, a crown of spears that runs off the top, a hex on its flank, and steam off its breath and back."]
    ["mire_leech" "Mire Leech" "Act 1, normal" "A fat leech rearing its head, a lure-lamp dangling in front of its face; angry brows, close-set eyes and teeth, three body segments on little suckers."]
    ["bog_wisp" "Bog Wisp" "Act 1, normal" "A teardrop of marsh light narrowing to a point, glaring brows, close-set eyes and teeth, cold sparks drifting off it."]
    ["lantern_toad" "Lantern Toad" "Act 1, normal" "A squat toad with eyes on top of its head, a wide mouth of teeth and warts, and a lantern hung from a pole on its back."]
    ["rot_hound" "Rot Hound" "Act 1, normal" "A dog gone to the mire: points for ears, a snarl of teeth on the left, a spined back, ribs showing through rotten fur, flies."]
    ["cinder_moth" "Cinder Moth" "Act 1, normal" "A scowling moth with burnt-edged wings spread to the right, antennae, and embers where the wings have charred through."]
    ["hollow_pilgrim" "Hollow Pilgrim" "Act 1, normal" "A robed walker with a staff; the hood holds only two eyes and teeth, and a hollow ring marks the chest."]
    ["spore_cluster" "Spore Cluster" "Act 1, normal" "Three puffballs grown together: a big snarling one, a small one on top and a small one to the right, spores drifting off."]
    ["sporeling" "Sporeling" "Act 1, normal" "A puffball the size of a fist that still has a face."]
    ["marsh_crawler" "Marsh Crawler" "Act 1, normal" "A many-legged crawler: snarling head with feelers on the left, a shell of three plates with spines, a row of legs."]
    ["candle_wraith" "Candle Wraith" "Act 1, normal" "A candle that has burned itself a face, a tall flame for hair, one hooked arm, wax dripping into a pool."]
    ["tallow_brute" "Tallow Brute" "Act 1, normal" "A hulking figure of rendered fat, a small angry head sunk between its shoulders, a candle club over one shoulder."]
    ["mire_midge" "Mire Midge" "Act 1, normal" "A small round bloodsucker with a long stinger pointing at you, two thin wings and a scowl."]
    ["drowned_warden" "The Drowned Warden" "Act 1, elite" "A jailer pulled out of the marsh in his armour: water runs out of the helm, eyes burn in the slit, a spiked shield is held out to the right."]
    ["grave_digger" "Grave Digger" "Act 2, normal" "A skull on a hunched body of rotted cloth, a spade over the shoulder with earth still on the blade."]
    ["shroud_widow" "Shroud Widow" "Act 2, normal" "A veiled mourner with tear tracks under a skull face, a torn gown, a candle drifting at her side."]
    ["cairn_crawler" "Cairn Crawler" "Act 2, normal" "Three grave-stones that crawl, a skull face on the front one, cracks and a hex on the last."]
    ["wake_mourner" "Wake Mourner" "Act 2, normal" "A bowed figure in black, a skull face wet with tears, holding a funeral wreath up like a portrait."]
    ["barrow_crow" "Barrow Crow" "Act 2, normal" "A carrion crow on a flat grave-slab, one empty eye, ragged wings and tail."]
    ["gravel_ghoul" "Gravel Ghoul" "Act 2, normal" "A hunched heap of gravel and grave-dirt with a hollow face and a dark mouth, one long arm dragging on the ground."]
    ["tomb_wight" "Tomb Wight" "Act 2, normal" "A crowned skull rising out of its tomb in a shroud worn to threads, one hand reaching for you."]
    ["coffin_mimic" "Coffin Mimic" "Act 2, normal" "A coffin on four legs with the lid lifted: eyes and a row of square teeth in the dark, a tongue hanging out."]
    ["bone_piper" "Bone Piper" "Act 2, normal" "A skeleton in a ragged cloak playing a thigh-bone pipe, the notes drifting off as pale lights."]
    ["winding_sheet" "Winding Sheet" "Act 2, normal" "A burial sheet with nobody in it, bandages wound round it, two dark holes and a stitched mouth."]
    ["hollow_penitent" "Hollow Penitent" "Act 2, normal" "A penitent in a pointed hood with two empty holes for eyes, a rope belt and a stub of candle."]
    ["ossuary_knight" "Ossuary Knight" "Act 2, elite" "A knight made of the bones of a crypt: a skull helm, a ribcage for a breastplate, a broken sword."]
    ["pallbearer" "Pallbearer" "Act 2, elite" "A veiled bearer bent under a coffin on one shoulder; the fight has two of them."]
    ["reliquary" "The Reliquary" "Act 2, elite" "A shrine in the shape of a house: a great skull behind the middle door, a small one in each side door, a bony hand reaching out."]
    ["soot_sprite" "Soot Sprite" "Act 3, normal" "A puff of soot with two ember eyes, its bottom edge burnt away to threads, smoke and a tail of ash."]
    ["hail_wisp" "Hail Wisp" "Act 3, normal" "A wisp of cold ash drawn to a point, two pale eyes, a burnt edge, hailstones drifting round it."]
    ["cinder_hound" "Cinder Hound" "Act 3, normal" "A lean hound burnt to its ribs, ears broken to stubs, a long snout with nothing in the mouth, glowing cracks, smoke off its back."]
    ["ash_wretch" "Ash Wretch" "Act 3, normal" "A hunched thing of ash with a hollow face and one long arm reaching for you, the hem crumbling away."]
    ["ember_imp" "Ember Imp" "Act 3, normal" "A small imp of cinder with ears broken to stubs, ember eyes, thin arms and a tail ending in a spark."]
    ["slag_beetle" "Slag Beetle" "Act 3, normal" "A beetle with a domed shell of cooled slag in three plates, a small head with ember eyes and feelers, short legs."]
    ["gale_harrier" "Gale Harrier" "Act 3, normal" "A hawk of the ash wind: hooked beak, one dull eye, wings swept up and burnt to rags, tail feathers trailing."]
    ["soot_hag" "Soot Hag" "Act 3, normal" "A bent old woman sooted black, a hood over a hollow face with two dim eyes, a shawl on a hunched back, a staff."]
    ["charred_zealot" "Charred Zealot" "Act 3, normal" "A fanatic burnt to a cinder, arms raised in prayer with a spark in each hand, the robe scorched to rags."]
    ["static_wisp" "Static Wisp" "Act 3, normal" "A charge of lightning held in a ring of ash, two pale eyes, arcs and sparks crackling off it."]
    ["smoke_drake" "Smoke Drake" "Act 3, normal" "A drake more smoke than flesh: a long head with an ember eye, wings of drifting vapour, a trailing tail."]
    ["thunderhead" "Thunderhead" "Act 3, elite" "An anvil of storm cloud burnt to ash, a hollow face on the stalk, a bolt that never quite strikes, rain either side."]
    ["cinder_colossus" "Cinder Colossus" "Act 3, elite" "A giant burnt out to a shell: small hollow head on huge shoulders, arms like logs, a crack of embers down the chest, sparks off its back."]
    ["obsidian_sentinel" "Obsidian Sentinel" "Act 3, elite" "A guard cut from black glass, a plain helm with two horn stubs, a great slab of a shield with shards along its edge."]
    ["mother_mire" "Mother Mire" "Act 1, boss"
        "The mother of the leeches: a reed crown, three close-set eyes and a bared mouth on the left, a hunched body that narrows into a skirt of roots, bubbles rising off it."]
    ["lampwright" "The Lampwright" "Act 1, boss"
        "A tall stooped figure whose head is a lantern cage; its flame is a grin and two eyes. A thin left side, a cloak blown out to the right and ragged at the hem, will-o'-wisp lamps floating beside it."]
    ["sexton" "The Sexton" "Act 2, boss"
        "The keeper of the graveyard: a hood with two eyes and bared teeth in the dark of it, a funeral bell at his belt, a great scythe in his right hand."]
    ["cairn_king" "The Cairn King" "Act 2, boss"
        "A heap of grave-stones stood up: a crown of spikes, his face turned left with the right side of his head dark, three tiers of stone, a boulder floating over the right shoulder."]
    ["ashen_tempest" "The Ashen Tempest" "Act 3, boss"
        "A storm that burned down to ash: a cloud with three bumps on top, one huge eye under a brow, a mouth of jagged teeth, a funnel hanging from it, a bolt and rain beside it."]
    ["slag_titan" "The Slag Titan" "Act 3, boss"
        "A smith's golem: an anvil of a head turned left with smoke rising off it, a furnace in his chest, one fist raised to the right, sparks where the iron cracks."]
]

# The art in the game today, from the enemy's arm in the tui art table.
def before [file: string] {
    let lines = (open --raw "crates/tui/src/art/enemies.rs" | lines)
    let kind = ($file | str pascal-case)
    let at = ($lines | enumerate | where {|r| $r.item =~ $"EnemyKind::($kind) => &\\[" })
    if ($at | is-empty) { return [] }
    $lines | skip ($at.0.index + 1) | take while {|l| $l !~ '^\s*\],?\s*$' }
    | each {|l| $l | str replace -r '^\s*"' '' | str replace -r '",?\s*$' '' }
}

# The art a design file draws: the rows it prints between its heading and its verdict.
def after [file: string] {
    let out = (^nu $"($DIR)/($file).nu" | complete)
    if $out.exit_code != 0 { error make {msg: $"($file).nu failed: ($out.stderr)"} }
    let lines = ($out.stdout | lines)
    if not ($lines | any {|l| $l starts-with "ok:" }) {
        error make {msg: $"($file).nu does not pass the check:\n($out.stdout)"}
    }
    $lines | where {|l| $l starts-with "│" } | each {|l| $l | str replace -r "^│" "" }
}

# Wrap a paragraph to 88 columns.
def wrap [text: string, width: int = 88, indent: int = 0] {
    mut lines = []
    mut line = ""
    for word in ($text | split row " ") {
        if ($line | str length -g) + ($word | str length -g) + 1 > ($width - $indent) and $line != "" {
            $lines = ($lines | append $line)
            $line = $word
        } else {
            $line = (if $line == "" { $word } else { $"($line) ($word)" })
        }
    }
    $lines | append $line | str join "\n"
}

# Re-wrap a hand-written markdown file to 88 columns: paragraphs and list items are joined and
# wrapped again; headings and tables are left alone.
def rewrap [text: string] {
    mut out = []
    mut para = []
    mut prefix = ""
    for line in ($text | lines) {
        let keep = ($line | str starts-with "#") or ($line | str starts-with "|") or ($line | str trim) == ""
        let item = ($line | str starts-with "- ")
        if $keep or $item {
            if ($para | is-not-empty) {
                let body = ($para | str join " ")
                let pre = $prefix
                let w = (wrap $body 88 ($pre | str length))
                $out = ($out | append ($w | lines | enumerate | each {|r| (if $r.index == 0 { $pre } else { if $pre == "" { "" } else { "  " } }) + $r.item }))
                $para = []
            }
        }
        if $keep { $out = ($out | append $line); $prefix = "" } else if $item {
            $prefix = "- "
            $para = [($line | str substring 2..)]
        } else {
            if ($para | is-empty) and $prefix == "- " and ($line | str starts-with "  ") { }
            $para = ($para | append ($line | str trim))
        }
    }
    if ($para | is-not-empty) {
        let pre = $prefix
        let w = (wrap ($para | str join " ") 88 ($pre | str length))
        $out = ($out | append ($w | lines | enumerate | each {|r| (if $r.index == 0 { $pre } else { if $pre == "" { "" } else { "  " } }) + $r.item }))
    }
    $out | str join "\n"
}

def block [rows: list<string>] {
    ["```"] ++ $rows ++ ["```"] | str join "\n"
}

def main [] {
    let sections = ($ENEMIES | each {|e|
        let b = (before $e.0)
        let a = (after $e.0)
        let w = ($a | each {|r| $r | str length -g } | math max)
        [
            $"### ($e.1)"
            ""
            $"($e.2). ($a | length) rows by ($w) columns \(was ($b | length) rows\)."
            ""
            (wrap $e.3)
            ""
            "Now:"
            ""
            (block $a)
            ""
            "Before:"
            ""
            (block $b)
            ""
        ] | str join "\n"
    })
    let head = (rewrap (open --raw $"($DIR)/redesign_head.md"))
    ($head + "\n" + ($sections | str join "\n")) | save -f docs/artwork/enemy-redesign.md
    print $"wrote docs/artwork/enemy-redesign.md \(($ENEMIES | length) enemies)"
}
