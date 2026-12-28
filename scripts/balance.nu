# Run the balance bot and print tables of what it saw.
#
#   nu scripts/balance.nu [GAMES] [START] [haunter|keeper|both]
#
# Needs `cargo build --release -p gloam-harness --example balance` first. The bot is greedy and
# plays like a modest player, so read the numbers as a floor, and compare enemies with
# each other rather than trusting any single value.

# Wide tables, so no column is cut off.
def show [t: any] { print ($t | table --width 250) }

def main [games: int = 50, start: int = 0, who: string = "both"] {
    let raw = (^./target/release/examples/balance $games $start $who | lines)
    let fights = (
        $raw
        | where $it starts-with "FIGHT"
        | each {|l|
            let c = ($l | split row (char tab))
            {
                char: $c.1, seed: $c.2, act: ($c.3 | into int), floor: ($c.4 | into int),
                enc: $c.5, tier: $c.6, before: ($c.7 | into int), after: ($c.8 | into int),
                max: ($c.9 | into int), turns: ($c.10 | into int),
            }
        }
        | each {|f| $f | insert lost ($f.before - $f.after) | insert died ($f.after == 0) }
    )
    let runs = (
        $raw
        | where $it starts-with "RESULT"
        | each {|l|
            let p = ($l | str replace 'RESULT ' '' | split row (char tab))
            ($p.0 | from json) | insert who $p.1
        }
    )
    print $"runs: ($runs | length)"
    print "== outcome by character"
    show (
        $runs | group-by who | transpose who rs | each {|g|
            {
                who: $g.who, runs: ($g.rs | length),
                won: ($g.rs | where outcome == won | length),
                stuck: ($g.rs | where outcome == ongoing | length),
                mean_act: ($g.rs | get act | math avg | math round --precision 2),
                mean_score: ($g.rs | get score | math avg | math round),
            }
        }
    )
    print "== where runs end (act)"
    show ($runs | group-by act | transpose act rs | each {|g| {act: $g.act, runs: ($g.rs | length)} } | sort-by act)
    print "== fights by enemy group (lost = HP lost; died = ended the run)"
    show (
        $fights | group-by enc | transpose enc fs | each {|g|
            {
                enc: $g.enc, tier: ($g.fs.0.tier), act: ($g.fs.0.act), n: ($g.fs | length),
                lost_avg: ($g.fs | get lost | math avg | math round --precision 1),
                lost_max: ($g.fs | get lost | math max),
                turns: ($g.fs | get turns | math avg | math round --precision 1),
                kills: ($g.fs | where died | length),
                kill_pct: (($g.fs | where died | length) * 100 / ($g.fs | length) | math round),
            }
        } | sort-by act tier lost_avg
    )
    print "== by tier and act"
    show (
        $fights | group-by --to-table tier | each {|t|
            $t.items | group-by act | transpose act fs | each {|g|
                {
                    tier: $t.tier, act: $g.act, n: ($g.fs | length),
                    lost_avg: ($g.fs | get lost | math avg | math round --precision 1),
                    kill_pct: (($g.fs | where died | length) * 100 / ($g.fs | length) | math round --precision 1),
                }
            }
        } | flatten | sort-by act tier
    )
}
