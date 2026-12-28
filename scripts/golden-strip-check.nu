#!/usr/bin/env nu
# Check the H4 change to a golden transcript: the new file must be the old one with every
# private-use character (U+E000..U+F8FF and U+F0000..U+FFFFD, the Nerd Font icons) and the
# single space after it deleted, and nothing else changed. It also checks that the new file
# holds no private-use character at all.
#
#   nu scripts/golden-strip-check.nu OLD.txt NEW.txt
#
# Prints "ok: N lines changed" and exits 0, or says what differs and exits 1.

# Delete each private-use character together with the one space after it (if any).
def strip-icons []: string -> string {
    $in | str replace --all --regex '[\u{E000}-\u{F8FF}\u{F0000}-\u{FFFFD}] ?' ''
}

def main [old: path, new: path] {
    let old_text = (open --raw $old)
    let new_text = (open --raw $new)
    let stripped = ($old_text | strip-icons)
    let left = ($new_text | str replace --all --regex '[\u{E000}-\u{F8FF}\u{F0000}-\u{FFFFD}]' '' | str length)
    if $left != ($new_text | str length) {
        error make { msg: $"($new) still holds private-use characters" }
    }
    if $stripped != $new_text {
        let a = ($stripped | lines)
        let b = ($new_text | lines)
        let at = ($a | zip $b | enumerate | where {|r| $r.item.0 != $r.item.1 } | get index | get 0?)
        let at = ($at | default ([($a | length) ($b | length)] | math min))
        print --stderr $"differs at line ($at + 1) \(old stripped ($a | length) lines, new ($b | length)):"
        print --stderr $"  old: ($a | get -o $at)"
        print --stderr $"  new: ($b | get -o $at)"
        exit 1
    }
    let changed = ($old_text | lines | zip ($new_text | lines) | where {|r| $r.0 != $r.1 } | length)
    print $"ok: ($changed) lines changed"
}
