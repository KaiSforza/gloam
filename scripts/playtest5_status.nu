# Round 5 status: links each runner's newest game file as status/<runner>/g.json,
# then runs scripts/playtest_status.nu on it.
#   nu scripts/playtest5_status.nu --root SCRATCH --asked '{R1: 1}'
def main [
    --root: string   # scratchpad dir that holds playtest5/, icons.tsv, rarities.tsv
    --bin: string = ''   # a built gloam-play; default: nix build .#gloam-play
    --asked: string = '{}'
] {
    let bin = if $bin == '' {
        (^nix build .#gloam-play --no-link --print-out-paths | str trim | path join bin gloam-play)
    } else { $bin }
    let p = $"($root)/playtest5"
    let st = $"($p)/status"
    ls $p | where type == dir | get name | where {|d| ($d | path basename) =~ '^R\d+$' } | each {|d|
        let n = ($d | path basename)
        mkdir $"($st)/($n)"
        let games = (ls $d | where name =~ '\.json$' | sort-by modified | get name)
        if ($games | is-empty) { return }
        ^ln -sfn ($games | last) $"($st)/($n)/g.json"
    } | ignore
    let call = $"source scripts/playtest_status.nu; main --bin '($bin)' --dir '($st)' --icons '($root)/icons.tsv' --rarities '($root)/rarities.tsv' --ledger '($p)/seen.nuon' --asked '($asked)' | to nuon"
    ^nu -c $call | from nuon
    | each {|r| {
        runner: $r.runner
        run: $"($r.char) a($r.act) r($r.rooms)"
        hp: $r.hp
        deck: ($r.cards | str replace ' ' '/' | str replace --all ' ' '')
        relics: ($r.relics | str length -g)
        q: $r.asks_left
        runs: $r.runs
        state: $r.state
    } }
}
