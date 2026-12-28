# Table of every playtest game in a folder, for the docs/balance debriefs.
#
#   nu scripts/balance_runs.nu --bin PATH --dir DIR
#
# `--bin` is the built gloam-play (`nix build .#gloam-play`, or `cargo build -p gloam-harness`).
# `--dir` holds one folder per run, each with a `g.json` made by `gloam-play new`.
# Prints a markdown table (run, character, seed, outcome, where it ended, HP, commands,
# deck size and bosses beaten), narrow enough for a 90 column markdown file.
def main [
    --bin: string
    --dir: string
] {
    ls $dir
    | where type == dir
    | get name
    | each {|d|
        let f = $"($d)/g.json"
        if not ($f | path exists) { return null }
        let res = (^$bin result $f | str replace 'RESULT ' '' | from json)
        {
            run: ($d | path basename)
            char: ($res.character | str replace 'The ' '')
            seed: $res.seed
            outcome: $res.outcome
            act: $res.act
            rooms: $res.rooms
            hp: $"($res.hp)/($res.max_hp)"
            cmds: $res.commands
            deck: $res.deck
            bosses: $res.bosses
        }
    }
    | compact
    | sort-by {|r| ($r.run | parse --regex '^([a-z]+)(\d+)(.*)$' | first | { k: $in.capture0, n: ($in.capture1 | into int), s: $in.capture2 } | [$in.k ($in.n | into string | fill -a r -w 3 -c '0') $in.s] | str join) }
    | to md --pretty
}
