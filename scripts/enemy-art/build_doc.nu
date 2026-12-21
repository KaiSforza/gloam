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
        "Two bells hung from one chain, the near one turned towards you with a frown, a few teeth and a hex on its crown, the far one half behind it. See the open question on this one."]
    ["hexed_stag" "The Hexed Stag" "Act 1, elite"
        "An actual deer, seen three-quarters on: a long muzzle with the lips pulled back from its teeth, two furious eyes in dark sockets under slanted brows, a crown of spears that runs off the top, a hex on its flank, and steam off its breath and back."]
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

# The art in the game today, from the enemy's source file.
def before [file: string] {
    let path = $"crates/core/src/enemy/($file).rs"
    if not ($path | path exists) { return [] }
    let lines = (open --raw $path | lines)
    let at = ($lines | enumerate | where {|r| $r.item =~ 'fn art\(' } | first | get index)
    $lines | skip ($at + 2) | take while {|l| $l !~ '^\s*\]\s*$' }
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
