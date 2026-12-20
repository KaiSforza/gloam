# List every relic: name, rarity, character, description.
# Usage: nu scripts/relics_list.nu
let dir = ($env.FILE_PWD | path dirname | path join crates core src relic)

# The text after `fn <name>(&self)` up to the next `fn `, or "".
def body [src: string, name: string] {
    let parts = ($src | split row ('fn ' ++ $name ++ '(&self)'))
    if ($parts | length) < 2 { return "" }
    $parts | get 1 | split row "\n    fn " | first
}

# The first string literal in `text`, or "".
def lit [text: string] {
    let s = ($text | parse --regex '(?s)"(?<t>(?:[^"\\]|\\.)*)"')
    if ($s | is-empty) { "" } else { $s | first | get t }
}

glob ($dir | path join "*.rs")
| where {|f| ($f | path basename) not-in ["mod.rs" "tests.rs" "probe.rs"] }
| each {|f|
    let src = (open --raw $f)
    let ch = (body $src character)
    let who = ($ch | parse --regex 'Character::(?<c>\w+)' | get -o 0.c | default "any")
    {
        name: (lit (body $src name))
        rarity: ($src | parse --regex 'Rarity::(?<r>\w+)' | get -o 0.r | default "")
        who: $who
        text: (lit (body $src description))
    }
}
| sort-by rarity name
