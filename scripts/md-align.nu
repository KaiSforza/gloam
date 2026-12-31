#!/usr/bin/env nu
# Aligns the columns of every markdown table in a file, in place.
# Usage: nu scripts/md-align.nu docs/art.md
def main [file: path] {
  let lines = (open --raw $file | lines)
  mut out = []
  mut block = []
  for line in $lines {
    if ($line | str starts-with "|") {
      $block = ($block | append $line)
    } else {
      if ($block | is-not-empty) {
        $out = ($out | append (align $block))
        $block = []
      }
      $out = ($out | append $line)
    }
  }
  if ($block | is-not-empty) {
    $out = ($out | append (align $block))
  }
  (($out | str join "\n") + "\n") | save --force $file
}

# The rows of one table with every column padded to its widest cell.
def align [rows: list<string>] {
  let cells = ($rows | each {|r|
    $r | str trim --char '|' | split row '|' | each {|c| $c | str trim }
  })
  let n = ($cells | each {|r| $r | length } | math max)
  let widths = (0..<$n | each {|i|
    $cells
    | where {|r| not ($r | get $i | str starts-with '--') }
    | each {|r| $r | get -o $i | default '' | str length -g }
    | math max
  })
  $cells | each {|r|
    let padded = (0..<$n | each {|i|
      let c = ($r | get -o $i | default '')
      if ($c | str starts-with '--') {
        '' | fill --width ($widths | get $i) --character '-'
      } else {
        $c | fill --width ($widths | get $i) --alignment left
      }
    })
    '| ' + ($padded | str join ' | ') + ' |'
  }
}
