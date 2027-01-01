#!/usr/bin/env nu
# Write the golden transcripts again (crates/harness/tests/golden/*.txt) with the built
# gloam-play of the harness crate (the text has no glyphs). Run it only after a change that
# is meant to alter the game's output; the tests crates/harness/tests/golden.rs (headless)
# and golden_tui.rs (the terminal's backend) compare against these files, and
# crates/harness/tests/golden/cases.rs has the same games and seeds (keep the two tables
# the same). Read the diff of every file it changes.
#
#   nix develop -c nu scripts/golden.nu   # builds target/debug/gloam-play, then uses it
#   nu scripts/golden.nu --bin PATH       # uses another gloam-play, built by you
# Run the golden tests right after.

# Seeds are spelled as the game spells them (L reads as 1), so `new` prints no note.
const GAMES = [
    [name character mode seed];
    [haunter haunter normal "3ABC-DEF4"]
    [keeper keeper normal "6FG7-HJ8K"]
    [witch witch normal "4NP5-QR6S"]
    [breath keeper normal "4A2B-C4D7"]
    [defeat witch normal "9WX2-YZ3A"]
    [quick haunter quick "4K1M-7PQR"]
    [quick_keeper keeper quick "5MNP-2XYZ"]
]

# Run gloam-play; stop the script with its message if it fails.
def play [bin: string, args: list<string>]: nothing -> string {
    let r = (^$bin ...$args | complete)
    if $r.exit_code != 0 {
        error make { msg: $"gloam-play ($args | str join ' ') failed: ($r.stdout)($r.stderr)" }
    }
    $r.stdout
}

def main [--bin: path] {
    let root = ($env.FILE_PWD | path dirname)
    # Without --bin, build the current tree first: a stale binary would write old goldens.
    let bin = if $bin == null {
        let r = (cd $root; ^cargo build -p gloam-harness --bin gloam-play | complete)
        if $r.exit_code != 0 {
            error make { msg: $"cargo build failed: ($r.stderr)" }
        }
        $root | path join target debug gloam-play
    } else {
        $bin | path expand
    }
    if not ($bin | path exists) {
        error make { msg: $"($bin) does not exist" }
    }
    let dir = ($env.FILE_PWD | path dirname | path join crates harness tests golden)
    let tmp = (mktemp --directory)
    try {
        $GAMES | each {|g|
            let file = ($tmp | path join $"($g.name).json")
            let list = (open --raw ($dir | path join $"($g.name).cmds")
                | lines
                | where {|l| ($l | str trim) != "" })
            let head = (play $bin [new $file --seed $g.seed --character $g.character --mode $g.mode])
            let chunks = ($list | each {|c| play $bin [do $file $c] })
            ([$head] ++ $chunks | str join "") | save --force ($dir | path join $"($g.name).txt")
            print $"($g.name): ($list | length) commands"
        } | ignore
    } catch {|e|
        rm --recursive --force $tmp
        error make { msg: $e.msg }
    }
    rm --recursive --force $tmp
}
