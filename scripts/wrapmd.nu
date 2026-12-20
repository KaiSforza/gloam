# Wrap the over-long prose lines of a Markdown file at 90 columns.
# Lines inside code fences and table rows are left alone. A wrapped list item continues
# with the indent of its text.
#
# usage: nu scripts/wrapmd.nu <file>
def main [file: path] {
    let width = 90
    mut in_fence = false
    mut out = []
    for line in (open --raw $file | lines) {
        if ($line | str trim --left | str starts-with '```') {
            $in_fence = (not $in_fence)
            $out = ($out | append $line)
            continue
        }
        if $in_fence or ($line | str starts-with '|') or (($line | str length -g) <= $width) {
            $out = ($out | append $line)
            continue
        }
        let lead = ($line | parse --regex '^(?<lead>\s*(?:[-*]\s(?:\[.\]\s)?|\d+\.\s)?)' | get 0.lead)
        let indent = (1..($lead | str length -g) | each { ' ' } | str join)
        mut current = ''
        mut first = true
        for word in ($line | str substring ($lead | str length -g).. | split row ' ') {
            let prefix = if $first { $lead } else { $indent }
            let candidate = if ($current | is-empty) { $word } else { $"($current) ($word)" }
            if (($prefix | str length -g) + ($candidate | str length -g)) > $width and not ($current | is-empty) {
                $out = ($out | append $"($prefix)($current)")
                $first = false
                $current = $word
            } else {
                $current = $candidate
            }
        }
        let prefix = if $first { $lead } else { $indent }
        $out = ($out | append $"($prefix)($current)")
    }
    ($out | str join "\n") + "\n" | save -f $file
}
