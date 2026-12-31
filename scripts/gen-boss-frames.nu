#!/usr/bin/env nu
# Builds the extra animation frames of the Act 3 bosses (Ashen Tempest, Slag Titan) from their
# `idle` art by small edits, and prints them as TOML text (frames only, no colour layer: run
# `nu scripts/boss-color.nu <file>` on the result). The animations tables are in
# `docs`-style chunk files written by hand.
#
# An edit is a list:
#   ["o" row col text]       put-text `text` on the row at the column
#   ["s" row from to]        replace every `from` in the row
#   ["rr" r0 r1 from to]     replace every `from` in rows r0..=r1
# A frame is { name, comment, rows (base rows to keep, a list; empty = all), edits, extra }
# where `extra` (optional) is a list of whole rows to use instead of the base.
#
# Usage: nu scripts/gen-boss-frames.nu ashen_tempest | save --append crates/art/data/enemies/ashen_tempest.toml

def put-text [row: string, col: int, text: string] {
  let tc = ($text | split chars)
  let n = ($tc | length)
  let cs = ($row | split chars)
  let cs = if ($cs | length) < ($col + $n) {
    $cs | append (1..(($col + $n) - ($cs | length)) | each { ' ' })
  } else { $cs }
  $cs
  | enumerate
  | each {|c| if $c.index >= $col and $c.index < ($col + $n) { $tc | get ($c.index - $col) } else { $c.item } }
  | str join
}

def apply-edit [rows: list<string>, e: list] {
  match ($e | first) {
    "o" => {
      $rows | enumerate | each {|r| if $r.index == ($e | get 1) { put-text $r.item ($e | get 2) ($e | get 3) } else { $r.item } }
    }
    "s" => {
      $rows | enumerate | each {|r| if $r.index == ($e | get 1) { $r.item | str replace -a ($e | get 2) ($e | get 3) } else { $r.item } }
    }
    "rr" => {
      $rows | enumerate | each {|r|
        if $r.index >= ($e | get 1) and $r.index <= ($e | get 2) { $r.item | str replace -a ($e | get 3) ($e | get 4) } else { $r.item }
      }
    }
    _ => { error make { msg: $"bad edit ($e)" } }
  }
}

def build [base: list<string>, f: record] {
  let edits = ($f | get -o edits | default [])
  let rows = ($edits | reduce --fold $base {|e, acc| apply-edit $acc $e })
  let keep = ($f | get -o rows | default [])
  let rows = if ($keep | is-empty) { $rows } else { $keep | each {|i| $rows | get $i } }
  let rows = if ($f | get -o extra) != null { $f.extra } else { $rows }
  let body = ($rows | each {|r| $r | str trim --right } | str join "\n")
  $"\n# ($f.comment)\n[frames.($f.name)]\nart = '''\n($body)\n'''\n"
}

def tempest [] {
  [
    { name: swirl, comment: "Swirling: the debris has moved a step round the funnel.", edits: [
      ["o" 2 3 "╱╲╲"] ["o" 10 0 "   ╱   "] ["o" 11 0 "     ╱  "] ["o" 12 0 "  ╱      "]
      ["o" 13 0 "    ╱     "] ["o" 14 0 "      ╱    "] ["o" 15 0 "   ╱"]
      ["o" 10 18 "  ╲ "] ["o" 11 17 "   ◆  "] ["o" 12 16 "   ╱  "] ["o" 13 15 "   ◆  "]
      ["o" 14 14 "     ╲  "] ["o" 15 13 "        ◆  "]
    ] }
    { name: swirl2, comment: "Swirling, the eye blinking.", edits: [
      ["o" 2 3 "╲╱╲"] ["o" 4 6 "─"] ["o" 10 0 "    ╱  "] ["o" 11 0 "      ╱ "] ["o" 12 0 "   ╱     "]
      ["o" 13 0 "     ╱    "] ["o" 14 0 "       ╱   "] ["o" 15 0 "    ╱"]
      ["o" 10 18 "   ╲"] ["o" 11 17 "    ◆ "] ["o" 12 16 "    ╱ "] ["o" 13 15 "    ◆ "]
      ["o" 14 14 "      ╲ "] ["o" 15 13 "         ◆ "]
    ] }
    { name: gather, comment: "Gathering: the eye narrows, sparks spit and the debris is dragged in.", edits: [
      ["o" 0 0 "✦"] ["o" 0 23 "✦"] ["o" 4 4 "━━◉━━"]
      ["o" 11 17 "  ◆   "] ["o" 13 15 "  ◆   "] ["o" 15 13 "    ◆     "]
    ] }
    { name: gather2, comment: "Charged: lightning crackling in the cloud.", edits: [
      ["o" 0 0 "✦"] ["o" 0 11 "✦"] ["o" 0 23 "✦"] ["o" 2 3 "╲╱╲"] ["o" 4 4 "━━◉━━"]
      ["o" 7 7 "✦"] ["o" 7 14 "✦"] ["o" 6 20 "✦"]
      ["o" 11 17 "  ◆   "] ["o" 13 15 "  ◆   "] ["o" 15 13 "    ◆     "]
    ] }
    { name: blow, comment: "Blowing: the wind streams out toward you, the debris blown away.", edits: [
      ["o" 9 0 "  ═══╸"] ["o" 10 0 "═══╸  "] ["o" 11 0 "═════╸  "] ["o" 12 0 "═══╸     "]
      ["o" 13 0 "═══════╸  "] ["o" 14 0 "  ═══╸     "] ["o" 15 0 "     ╸"]
      ["o" 9 19 "  "] ["o" 10 18 "    "] ["o" 11 17 "      "] ["o" 12 16 "      "]
      ["o" 13 15 "      "] ["o" 14 14 "        "] ["o" 15 13 "          "] ["o" 16 18 "    "]
    ] }
    { name: blow2, comment: "Blowing, the gust the other way.", edits: [
      ["o" 9 0 "═══╸  "] ["o" 10 0 "     ╸ "] ["o" 11 0 "  ═══╸  "] ["o" 12 0 "         "]
      ["o" 13 0 "  ═════╸  "] ["o" 14 0 "           "] ["o" 15 0 "═══╸"]
      ["o" 9 19 "  "] ["o" 10 18 "    "] ["o" 11 17 "      "] ["o" 12 16 "      "]
      ["o" 13 15 "      "] ["o" 14 14 "        "] ["o" 15 13 "          "] ["o" 16 18 "    "]
    ] }
    { name: hail, comment: "Hail: stones rattle down around the funnel.", edits: [
      ["o" 9 0 "  ◦  ·"] ["o" 10 0 " ·   ◦ "] ["o" 11 0 "◦   ·   "] ["o" 12 0 " ·  ◦    "]
      ["o" 13 0 "◦  ·  ◦   "] ["o" 14 0 "  ◦   ·    "] ["o" 15 0 "·  ◦"]
      ["o" 10 18 "·  ◦"] ["o" 11 17 " ◦    "] ["o" 12 16 "◦   ·  "] ["o" 13 15 "  ·  ◦"]
      ["o" 14 14 " ·    ◦  "] ["o" 15 13 "  ◦     ·   "] ["o" 16 18 "·  ◦"]
    ] }
    { name: hail2, comment: "Hail, the next volley.", edits: [
      ["o" 9 0 "◦   ·  "] ["o" 10 0 "  ◦   ·"] ["o" 11 0 " ·   ◦  "] ["o" 12 0 "◦   ·   ◦"]
      ["o" 13 0 " ·  ◦   · "] ["o" 14 0 "◦   ·     "] ["o" 15 0 " ◦  ·"]
      ["o" 10 18 "◦  ·"] ["o" 11 17 "  ·   "] ["o" 12 16 " ·  ◦  "] ["o" 13 15 "◦   ·  "]
      ["o" 14 14 "  ◦   ·  "] ["o" 15 13 " ·   ◦    ·"] ["o" 16 18 "◦  ·"]
    ] }
    { name: surge, comment: "Surging: the cloud swells and the eye blazes.", edits: [
      ["o" 0 0 "░▒▓"] ["o" 0 19 "▓▒░"] ["o" 4 6 "✦"] ["o" 2 11 "✦"] ["o" 2 19 "✦"]
      ["o" 17 0 "░▒░▒░░▒▒░░▒░▒▒░░▒░░▒░▒░▒░"] ["o" 15 0 "◌"]
    ] }
    { name: surge2, comment: "Surging: the sparks move round the cloud.", edits: [
      ["o" 0 0 "▓▒░"] ["o" 0 19 "░▒▓"] ["o" 4 6 "✦"] ["o" 3 14 "✦"] ["o" 5 22 "✦"] ["o" 7 9 "✦"]
      ["o" 17 0 "▒░▒░░▒▒░░▒░▒▒░░▒░░▒░▒░▒░"] ["o" 15 0 "◦"] ["o" 11 22 "·"]
    ] }
    { name: eye, comment: "The Eye of the Storm: the eye opens wide and lightning splits the air.", edits: [
      ["o" 0 0 "✦"] ["o" 0 23 "✦"] ["o" 4 4 "◉◉◉◉◉"] ["o" 15 12 "✦"]
      ["o" 9 0 "   ╲  "] ["o" 10 0 "  ╱    "] ["o" 11 0 "   ╲    "] ["o" 12 0 "  ╱      "]
      ["o" 13 0 "   ╲      "] ["o" 14 0 "  ╱        "] ["o" 15 0 "   ╲"] ["o" 16 0 "✦"]
      ["o" 9 19 "  "] ["o" 10 18 "    "] ["o" 11 17 "      "] ["o" 12 16 "      "]
      ["o" 13 15 "      "] ["o" 14 14 "        "] ["o" 16 18 "    "]
    ] }
    { name: flinch, comment: "Struck: the eye shut, the cloud ragged.", edits: [
      ["o" 4 6 "─"] ["o" 0 0 "✦"] ["o" 0 23 "✦"] ["o" 2 3 "╱╲╱"]
    ] }
    { name: fade1, comment: "Dying: the cloud thins and the eye goes dark.", edits: [
      ["rr" 0 17 "▓" "▒"] ["o" 4 6 "×"] ["o" 0 3 "·  ·"] ["o" 2 3 "╱ ╲"]
    ] }
    { name: fade2, comment: "Dying: nothing but rags of cloud, the eye a hollow.", edits: [
      ["rr" 0 17 "▓" "░"] ["rr" 0 17 "▒" "░"] ["o" 4 6 "×"] ["o" 0 0 "                      "]
      ["o" 3 12 "· "] ["o" 5 18 " ·"] ["o" 6 8 "▼ ▼ ▼ ▼ ▼ ▼"]
    ] }
    { name: thin, comment: "Dying: the funnel unwinds.", extra: [
      "  ░░░░░░░░░░░░░░░░░░░░"
      "    ╲░░░░░░░░░░░░╱"
      "      ╲░░░░░░░░╱"
      "        ╲░░░░╱"
      "          ╲░╱"
      "           ╵"
      "      ░ ·  ░░  ·   ░"
    ] }
    { name: drizzle, comment: "Dying: only rain.", extra: [
      "   ╷   ╷    ╷   ╷"
      "     ·    ╷   ·"
      "  ·   ╷  ·    ╷"
      "   ░·░░ ░░·░░░░ ░"
    ] }
    { name: mist, comment: "Dying: mist.", extra: [
      "    ·    ░    ·"
    ] }
  ]
}

def titan [] {
  let gone_hammer = [
    ["o" 0 22 "     "] ["o" 1 22 "     "] ["o" 2 22 "     "] ["o" 3 22 "     "]
    ["o" 4 24 "   "] ["o" 5 23 "   "] ["o" 6 22 "   "] ["o" 7 21 "   "] ["o" 8 21 "  "]
    ["o" 9 24 " "]
  ]
  [
    { name: embers, comment: "Smouldering: the smoke curls the other way and the furnace flickers.", edits: [
      ["o" 0 8 "⠔"] ["o" 0 13 "⠒"] ["o" 1 10 "⠒"] ["o" 1 15 "⠢"] ["o" 9 24 "·"] ["s" 11 "┃▲┃" "┃▼┃"] ["s" 12 "┃▲┃" "┃▼┃"]
    ] }
    { name: blink, comment: "Eyes shut for a moment.", edits: [
      ["s" 4 "◉" "─"] ["o" 0 8 "⠠"] ["o" 1 10 "⠔"]
    ] }
    { name: raise, comment: "Gathering: steam vents from the head and embers rise from the arm.", edits: [
      ["o" 0 7 "░▒░ ░▒░"] ["o" 1 8 "░▒░░"] ["o" 9 24 "✦"] ["o" 10 25 "·"]
    ] }
    { name: raise2, comment: "The hammer glowing white-hot, the furnace roaring.", edits: [
      ["o" 0 7 "░▒▓░▒▓░"] ["o" 1 8 "▒▓▒▓"] ["s" 1 "▓█▓" "✦█✦"] ["s" 2 "█▓█" "█✦█"] ["o" 9 22 "✦ ✦ ·"]
      ["rr" 10 13 "▲" "▼"]
    ] }
    { name: smash, comment: "Smashing down: the hammer brought round in front of him.", edits: ($gone_hammer | append [
      ["o" 8 22 "╲"] ["o" 9 23 "╲"] ["o" 10 22 "┏━━━┓"] ["o" 11 22 "┃▓█▓┃"] ["o" 12 22 "┃█▓█┃"] ["o" 13 22 "┗━━━┛"]
      ["o" 14 23 "░▒░▒"] ["o" 15 23 "·░▒"]
    ]) }
    { name: smash2, comment: "The hammer driving into the ground, dust and slag thrown up.", edits: ($gone_hammer | append [
      ["o" 8 22 "╲"] ["o" 9 23 "╲"] ["o" 10 24 "╲"] ["o" 11 22 "┏━━━┓"] ["o" 12 22 "┃▓█▓┃"] ["o" 13 22 "┃█▓█┃"] ["o" 14 22 "┗━━━┛"]
      ["o" 15 21 "░▒░▒░▒"] ["o" 16 20 "· ░▒░▒░"] ["o" 17 19 "░▒░▒░▒░▒"]
    ]) }
    { name: quake, comment: "Quake: dust leaps up on both sides of the feet.", edits: [
      ["o" 0 7 "░▒░ ░▒░"] ["o" 15 22 "░▒░░▒"] ["o" 16 0 "░▒"] ["o" 16 21 "░▒░░░"] ["o" 17 0 "▒░╲╱"] ["o" 17 20 "╱╲░▒░░"]
    ] }
    { name: quake2, comment: "Quake: the ground splits and stones jump.", edits: [
      ["o" 0 7 "░▒░ ░▒░"] ["o" 14 0 "◦"] ["o" 14 25 "◦"] ["o" 15 0 "░▒░"] ["o" 15 22 "░▒░░▒"]
      ["o" 16 0 "╲╱╲"] ["o" 16 21 "╱╲╱╲░"] ["o" 17 0 "╱╲╱╲▒░"] ["o" 17 20 "╲╱╲╱░▒░"]
    ] }
    { name: forge, comment: "Forging: sparks fly and the plates thicken.", edits: [
      ["rr" 9 14 "▒" "▓"] ["o" 9 24 "✦"] ["o" 12 0 "✦"] ["o" 14 24 "✦"] ["o" 11 0 "·"] ["o" 0 8 "✦"]
    ] }
    { name: forge2, comment: "Forged: heavier plates, sparks all round.", edits: [
      ["rr" 9 14 "▒" "▓"] ["rr" 9 14 "▓" "█"] ["rr" 10 13 "▲" "▼"] ["o" 9 0 "✦"] ["o" 13 24 "✦"]
      ["o" 15 24 "·"] ["o" 12 25 "✦"] ["o" 11 0 "✦"] ["o" 0 13 "✦"]
    ] }
    { name: melt, comment: "Meltdown: the furnace bursts through the chest, fire above the head.", edits: [
      ["o" 0 6 "░▒▓▒░▒▓░"] ["o" 1 7 "▒▓▒▓▒▓"] ["s" 4 "◉" "✦"] ["rr" 10 13 "▲" "✦"] ["o" 9 24 "✦"]
      ["o" 16 0 "·"] ["o" 17 0 "░▒░"]
    ] }
    { name: flinch, comment: "Struck: the eyes shut, embers thrown.", edits: [
      ["s" 4 "◉" "─"] ["o" 0 8 "✦"] ["o" 9 24 "✦"] ["o" 10 25 "✦"]
    ] }
    { name: crack, comment: "Dying: the furnace dies, cracks run across the plate.", edits: [
      ["s" 4 "◉" "×"] ["rr" 10 13 "▲" "·"] ["o" 14 9 "╱╲╱"] ["o" 9 24 "✦"] ["o" 0 8 " "] ["o" 0 13 " "]
    ] }
    { name: crumble, comment: "Dying: the hammer falls from his hand; the head slumps.", edits: ($gone_hammer | append [
      ["s" 4 "◉" "×"] ["rr" 10 13 "▲" "·"] ["o" 14 9 "╱╲╱"] ["o" 14 22 "┏━━━┓"] ["o" 15 22 "┃▓█▓┃"] ["o" 16 22 "┃█▓█┃"] ["o" 17 22 "┗━━━┛"]
    ]) rows: [2 3 4 6 8 9 10 11 12 13 14 15 16 17] }
    { name: heap, comment: "Dying: the body breaks into slabs.", extra: [
      "      ┏━━━━━┓"
      "      ┃▓×▓╲┃"
      "   ┏━━┻━┳━━━┻━━━━━┓"
      "   ┃▓▒▓▓█┃▓╲▒▓▓█▓▒┃  ┏━━━┓"
      "   ┃▓╱▓▒·┃·┃▓█╱▒▓┃  ┃▓█▓┃"
      "   ┗━┳━━━━┻━┳━━━━━┛  ┗━━━┛"
      "   ░▒░▒░▒░▒░▒░▒░▒░▒░▒░▒░"
    ] }
    { name: scrap, comment: "Dying: scrap and cooling slag.", extra: [
      "    ┏━┓ ░ ┏━━━┓"
      "  ░▒┗━┛▒░┗━┓▓█▓┃░▒"
      " ░▒░▒░▒░▒░▒░┗━━━┛▒░░"
    ] }
    { name: cool, comment: "Dying: only the smoke.", extra: [
      "  ⠒   ·  ⠔   ░   ·"
    ] }
  ]
}

def main [boss: string] {
  let file = $"crates/art/data/enemies/($boss).toml"
  let base = (open $file | get frames.idle.art | lines)
  let fs = match $boss {
    "ashen_tempest" => { tempest }
    "slag_titan" => { titan }
    _ => { error make { msg: $"no frames for ($boss)" } }
  }
  $fs | each {|f| build $base $f } | str join ""
}
