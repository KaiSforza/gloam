#!/usr/bin/env nu
# Removes the `color` layer of the named frames of an enemy sprite file, so that
# `scripts/enemy-frame-color.nu` can make them again after the art was edited.
#
# Usage: nu scripts/enemy-frame-uncolor.nu crates/art/data/enemies/grave_digger.toml chop dig_a
def main [file: path, ...frames: string] {
  let text = (open --raw $file)
  let result = ($frames | reduce --fold $text {|name, acc|
    $acc | str replace --regex $"\(?s\)\(\\[frames\\.($name)\\]\\nart = '''.*?'''\\n\)color = '''.*?'''\\n" '${1}'
  })
  $result | save --force $file
}
