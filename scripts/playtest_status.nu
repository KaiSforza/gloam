# One line per playtest game: where it is, health, deck by rarity, questions left, runs
# so far and relic icons.
#
#   nu scripts/playtest_status.nu --bin PATH --dir DIR --icons FILE --rarities FILE \
#       --ledger FILE --asked '{n1: 1}'   (a nuon record)
#
# `--bin` is the built gloam-play (`nix build .#gloam-play`, or `cargo build -p gloam-harness`).
# `--dir` holds one folder per runner, each with a `g.json` made by `gloam-play new`.
# `--icons` is the output of `cargo run -q -p gloam --example relic_icons` (name, tab, icon).
# `--rarities` is the output of `cargo run -q -p gloam --example card_rarities`.
# `--ledger` is a nuon file remembering every seed seen per runner, so a runner that
#   starts a fresh game in the same file counts as another run (default: none, 1 run).
# `--asked` says how many of their 3 questions each runner has used (default 0).
# `cards` reads starter/common/uncommon/rare, then `+N` for curses, statuses and specials.
def main [
    --bin: string
    --dir: string
    --icons: string
    --rarities: string
    --ledger: string = ''
    --asked: string = '{}'
    --questions: int = 3
] {
    let table = (open --raw $icons | lines | split column "\t" name icon | each {|r| {name: $r.name, icon: ($r.icon | default "")} })
    let rar = (open --raw $rarities | lines | split column "\t" name rarity)
    let seen = if ($ledger != '' and ($ledger | path exists)) { open $ledger } else { {} }
    let rows = (
        ls $dir
        | where type == dir
        | get name
        | each {|d|
            let f = $"($d)/g.json"
            if not ($f | path exists) { return null }
            let who = ($d | path basename)
            let head = (^$bin show $f | lines | first)
            let res = (^$bin result $f | str replace 'RESULT ' '' | from json)
            let hp = ($head | parse --regex 'HP (?<hp>-?\d+)/(?<max>\d+)' | first)
            let cards = ($head | parse --regex '(?<n>\d+) cards' | first | get n)
            let names = ($head | split row 'relics: ' | last | split row ', ')
            let icons = ($names | each {|n| $table | where name == $n | get 0?.icon | default '?' } | str join '')
            let used = ($asked | from nuon | get -o $who | default 0)
            let deck = (
                ^$bin do $f deck
                | lines
                | parse --regex '^  (?<card>.+?)\+? \[.*\] \w+:'
                | get card
                | each {|c| $rar | where name == $c | get 0?.rarity | default 'Other' }
            )
            let n = {|k| $deck | where $it == $k | length }
            # In a fight `deck` also lists the Burns and Gnaws the enemies add, so take the
            # curses from the header count, which is the real deck.
            let diff = ($cards | into int) - (do $n 'Starter') - (do $n 'Common') - (do $n 'Uncommon') - (do $n 'Rare')
            let other = if $diff > 0 { $diff } else { 0 }
            let split = $"(do $n 'Starter')/(do $n 'Common')/(do $n 'Uncommon')/(do $n 'Rare')(if $other > 0 { $' +($other)' } else { '' })"
            let seeds = ($seen | get -o $who | default [] | append $res.seed | uniq)
            {
                runner: $who
                char: ($res.character | str replace 'The ' '')
                act: $res.act
                rooms: $res.rooms
                hp: $"($hp.hp)/($hp.max)"
                cards: $"($cards) ($split)"
                asks_left: ($questions - $used)
                runs: ($seeds | length)
                state: $res.outcome
                relics: $icons
                seeds: $seeds
            }
        }
        | compact
        | sort-by runner
    )
    if $ledger != '' {
        $rows | reduce -f {} {|r, acc| $acc | upsert $r.runner $r.seeds } | save -f $ledger
    }
    $rows | reject seeds
}
