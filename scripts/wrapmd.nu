# Wrap the over-long prose lines of a Markdown file at 90 columns.
# Lines inside code fences and table rows are left alone. A wrapped list item continues
# with the indent of its text.
#
# usage: nu scripts/wrapmd.nu <file>
def main [file: path] {
  let width = 90
  let state = (
    open --raw $file
    | lines
    | reduce --fold {fence: false, out: []} {|line, acc|
      if ($line | str trim --left | str starts-with '```') {
        {fence: (not $acc.fence), out: ($acc.out | append $line)}
      } else if $acc.fence or ($line | str starts-with '|') or (($line | str length -g) <= $width) {
        {fence: $acc.fence, out: ($acc.out | append $line)}
      } else {
        {fence: $acc.fence, out: ($acc.out | append (wrap-line $line $width))}
      }
    }
  )
  ($state.out | str join "\n") + "\n" | save -f $file
}

# One long line as a list of lines no wider than `width` (a single long word stays whole).
def wrap-line [line: string, width: int]: nothing -> list<string> {
  let lead = ($line | parse --regex '^(?<lead>\s*(?:[-*]\s(?:\[.\]\s)?|\d+\.\s)?)' | get 0.lead)
  let lead_len = ($lead | str length -g)
  let indent = (1..$lead_len | each { ' ' } | str join)
  let words = ($line | str substring $lead_len.. | split row ' ')
  let done = (
    $words
    | reduce --fold {rows: [], current: ''} {|word, acc|
      let prefix = if ($acc.rows | is-empty) { $lead } else { $indent }
      let candidate = if ($acc.current | is-empty) { $word } else { $"($acc.current) ($word)" }
      if (($prefix | str length -g) + ($candidate | str length -g)) > $width and not ($acc.current | is-empty) {
        {rows: ($acc.rows | append $"($prefix)($acc.current)"), current: $word}
      } else {
        {rows: $acc.rows, current: $candidate}
      }
    }
  )
  let prefix = if ($done.rows | is-empty) { $lead } else { $indent }
  $done.rows | append $"($prefix)($done.current)"
}
