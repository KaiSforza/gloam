#!/usr/bin/env nu
# Align every markdown table in the given files, in place.
# Usage: nu scripts/mdtable.nu docs/design.md docs/enemies.md
# Also reports lines longer than 90 graphemes (tables are not re-wrapped).

def split-row [line: string]: nothing -> list<string> {
    $line | str trim | str trim --char '|' | split row '|' | each {|c| $c | str trim }
}

def align-block [rows: list<string>]: nothing -> list<string> {
    let cells = $rows | each {|r| split-row $r }
    let ncols = $cells | first | length
    let data = $cells | enumerate | where index != 1 | get item
    let widths = 0..<$ncols | each {|i|
        $data | each {|r| $r | get -o $i | default '' | str length -g } | math max | [$in 3] | math max
    }
    $cells | enumerate | each {|row|
        let padded = $widths | enumerate | each {|w|
            if $row.index == 1 {
                '' | fill -c '-' -w $w.item
            } else {
                $row.item | get -o $w.index | default '' | fill -w $w.item
            }
        }
        $"| ($padded | str join ' | ') |"
    }
}

def main [...files: path] {
    $files | each {|f|
        let out = open --raw $f
            | lines
            | chunk-by {|l| $l | str starts-with '|' }
            | each {|chunk|
                if ($chunk | first | str starts-with '|') { align-block $chunk } else { $chunk }
            }
            | flatten
        ($out | str join (char newline)) + (char newline) | save --force $f
        $out | enumerate
            | where {|r| ($r.item | str length -g) > 90 }
            | each {|r| print $"($f):($r.index + 1): ($r.item | str length -g) columns" }
    } | ignore
}
