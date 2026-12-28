#!/usr/bin/env nu
# move-art.nu: lift one trait method out of every spec file in a directory.
#
# Usage:
#   nu scripts/move-art.nu <method> <dir> [--id-fn <name>] [--remove]
#
#   <method>   trait method to lift, e.g. `art`
#   <dir>      directory of spec files, e.g. crates/core/src/card
#   --id-fn    method that names the spec's key (default `id`). Its body must be
#              exactly `Type::Variant`, e.g. `CardId::Cut`. Files where it is not
#              (mod.rs, tests, probe specs) are listed on stderr and skipped.
#   --remove   after printing, delete the method (and its `///` / `#[..]` lines)
#              from each file it was lifted from. Imports are NOT touched; let
#              clippy and rustc point at the unused ones.
#
# Output (stdout): one match arm per file, `Type::Variant => <body>,`, sorted by
# the order of the files found. Paste it into a `match` in the destination crate and
# run `cargo fmt`. The body is taken verbatim (byte for byte) from between the
# method's braces, so it must be a single expression: no `let`, no early return, and
# no `{`/`}` inside string literals. A body that breaks that rule is reported on
# stderr and skipped, never guessed at.
#
# Used for cards (Task 13) and enemies (Task 14: 'art' and 'icon' with --id-fn kind; for
# 'icon' the 'None' default arm is added by hand). Leading '//' lines inside a body are
# hoisted above the arm. Tasks 15-16 reuse it with their own method and key function, e.g.
#   nu scripts/move-art.nu art crates/core/src/enemy --id-fn kind
# Task 15 (relic/incense `icon`, status `glyph`): a trailing `// note` after the value
# now ends up after the comma; status files key on `fn status`, so `--id-fn status`.
# relic/probe.rs (three specs in one file, cfg(test)) is done by hand. Adapt only if a
# spec's method returns more than one expression (state-dependent art) or the key
# function is not a bare `Type::Variant`.
# Task 16 (ancient art/emblem, character poses): not a fit, because the ancient art is a
# `const` table and the emblem a block with a comment, and the character art comes from
# `.poses` files. Done with scripts/move-ancient-art.nu (3 ancients) and by hand
# (3 characters).

def strip-strings [line: string]: nothing -> string {
    $line | str replace --all --regex '"(?:[^"\\]|\\.)*"' '""'
}

def depth-delta [line: string]: nothing -> int {
    let s = (strip-strings $line)
    ($s | split chars | where $it == '{' | length) - ($s | split chars | where $it == '}' | length)
}

# Index of the `fn <name>(&self` line, or null.
def find-fn [lines: list<string>, name: string]: nothing -> any {
    let pat = ('^\s*(pub )?fn ' + $name + '\(&?self')
    let hit = ($lines | enumerate | where {|r| $r.item =~ $pat })
    if ($hit | is-empty) { null } else { $hit.0.index }
}

# End index (the closing-brace line) of the item starting at `start`.
def find-end [lines: list<string>, start: int]: nothing -> int {
    mut depth = 0
    mut seen = false
    mut i = $start
    while $i < ($lines | length) {
        let d = (depth-delta ($lines | get $i))
        if $d != 0 or ($lines | get $i | str contains '{') { $seen = true }
        $depth = $depth + $d
        if $seen and $depth <= 0 { break }
        $i = $i + 1
    }
    $i
}

def main [
    method: string
    dir: string
    --id-fn: string = "id"
    --remove
] {
    let files = (glob $'($dir)/*.rs' | sort)
    let arms = ($files | each {|f|
        let lines = (open --raw $f | lines)
        let m = (find-fn $lines $method)
        let k = (find-fn $lines $id_fn)
        if $m == null or $k == null { return null }
        let k_end = (find-end $lines $k)
        let key = ($lines | slice ($k + 1)..($k_end - 1) | str trim | str join ' ')
        if not ($key =~ '^\w+::\w+$') {
            print -e $"skip ($f): key is `($key)`"
            return null
        }
        let m_end = (find-end $lines $m)
        let all = ($lines | slice ($m + 1)..($m_end - 1) | each {|l| $l | str trim --right })
        # Leading '//' lines are notes about the value; they go above the arm, not into it.
        let notes = ($all | take while {|l| $l =~ '^\s*//' })
        let body = ($all | skip ($notes | length))
        let text = ($body | str join "\n")
        if ($text =~ '(^|\W)(let|return)\W') or ($body | is-empty) {
            print -e $"skip ($f): body is not a single expression"
            return null
        }
        let first = ($body | first | str trim --left)
        let rest = ($body | skip 1)
        let joined = ([$"        ($key) => ($first)" ...$rest] | str join "\n")
        # A `// note` after the last line stays after the comma: `'x', // note`.
        let cm = ($joined | parse --regex '(?s)^(?<a>.*\S)[ \t]+(?<c>//[^\n"]*)$')
        let arm = if ($cm | is-empty) or ($cm.0.a | str contains "//") { $"($joined)," } else { $"($cm.0.a), ($cm.0.c)" }
        if $remove {
            mut start = $m
            while $start > 0 and (($lines | get ($start - 1)) =~ '^\s*(///|#\[)') { $start = $start - 1 }
            let kept = ($lines | enumerate | where {|r| $r.index < $start or $r.index > $m_end } | get item)
            ($kept | str join "\n") + "\n" | save --force $f
        }
        let note_lines = ($notes | each {|l| '        ' + ($l | str trim --left) })
        ($note_lines ++ [$arm]) | str join "\n"
    } | compact)
    $arms | str join "\n"
}
