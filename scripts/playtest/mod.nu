# Gloam playtest commands: a thin layer over the `gloam-play` harness.
#
# Load:  overlay use -p ./scripts/playtest      (the controller, from the repository)
#        overlay use -p <runner dir>/playtest   (a runner, with its own module)
# Then:  playtest <command> ...                 (`playtest` alone lists the commands)
#
# Each shell call starts fresh, so load the module at the start of every call. Loading
# prints nothing. A runner module is this file with the runner's settings in front (see
# `playtest runner`); its state (the game files and which one is current) lives in its own
# folder, so runners never share anything.

const CORE = path self

# The settings of the loaded runner: name, character, harness path and game folder.
def settings []: nothing -> record {
  let s = $env.PLAYTEST? | default null
  if $s == null {
    error make {msg: "no runner settings: load a runner module made by `playtest runner`"}
  }
  $s
}

# The file that names the current game.
def current-path []: nothing -> string {
  (settings).games | path join current
}

# The current game file.
def current-game []: nothing -> string {
  let cur = current-path
  if not ($cur | path exists) {
    error make {msg: "no game yet: start one with `playtest new SEED`"}
  }
  open --raw $cur | str trim
}

# Run the harness and return everything it printed, with a last line if it failed.
def --wrapped gp [...args: string]: nothing -> string {
  let r = ^(settings).gp ...$args | complete
  let out = [$r.stdout $r.stderr] | where $it != "" | str join "\n" | str trim --right
  if $r.exit_code == 0 { $out } else { $"($out)\n! gloam-play exited with ($r.exit_code)" }
}

# List the playtest commands.
export def main []: nothing -> string {
  [
    "playtest new SEED [--quick]   start your next game (a new game file) and show it"
    "playtest send CMD ...         send harness commands to the current game, then show it"
    "playtest show                 show the current game"
    "playtest result               print the current game's RESULT line"
    "playtest games                list your games and which one is current"
    "playtest rules                the harness's own help (its command list)"
    "playtest info                 your runner name, character and folders"
    "playtest runner NAME CHAR GP  (controller) make a runner module; prints its load line"
  ] | str join "\n"
}

# Start the next game with SEED; its game file is numbered after the ones before it.
export def new [
  seed: string # the seed, such as K7QM-X2PA
  --quick # Quick Play instead of a normal run
]: nothing -> string {
  let s = settings
  mkdir $s.games
  let n = glob ($s.games | path join "game-*.json") | length | $in + 1
  let file = $s.games | path join $"game-($n).json"
  $file | save --force (current-path)
  let mode = if $quick { [--mode quick] } else { [] }
  gp new $file --seed $seed --character $s.character ...$mode
}

# Send harness commands (quote each one) to the current game, then show it.
export def send [...cmds: string]: nothing -> string {
  if ($cmds | is-empty) { error make {msg: "give at least one command, such as 'end'"} }
  gp do (current-game) ...$cmds
}

# Show the current game.
export def show []: nothing -> string {
  gp show (current-game)
}

# Print the current game's RESULT line.
export def result []: nothing -> string {
  gp result (current-game)
}

# List your games, marking the current one.
export def games []: nothing -> list<record<game: string, current: bool>> {
  let s = settings
  let cur = if ((current-path) | path exists) { open --raw (current-path) | str trim } else { "" }
  glob ($s.games | path join "game-*.json")
    | sort-by {|f| $f | path parse | get stem | str replace "game-" "" | into int }
    | each {|f| {game: ($f | path basename), current: ($f == $cur)} }
}

# The harness's own help.
export def rules []: nothing -> string {
  gp help
}

# Your runner settings.
export def info []: nothing -> record<name: string, character: string, gp: string, games: string> {
  settings
}

# (Controller) Make a runner module and return the line a runner uses to load it.
#
# The module is a copy of this file with the runner's settings in front, in
# `<dir>/<name>/playtest/mod.nu`; its games go in `<dir>/<name>/games`. Without --dir a new
# temporary folder is made.
export def runner [
  name: string # the runner's name, such as keeper-1
  character: string # haunter, keeper or witch
  harness: path # the gloam-play binary
  --dir: path # the folder to make the runner in
]: nothing -> string {
  let base = if $dir == null { mktemp --directory } else { $dir | path expand }
  let root = $base | path join $name
  let module = $root | path join playtest
  mkdir $module
  let settings = {
    name: $name
    character: $character
    gp: ($harness | path expand)
    games: ($root | path join games)
  }
  let header = [
    $"# Runner module for ($name), made by `playtest runner`. Do not edit."
    ("export-env { $env.PLAYTEST = " + ($settings | to nuon) + " }")
    ""
  ] | str join "\n"
  $header + (open --raw $CORE) | save --force ($module | path join mod.nu)
  $"overlay use -p ($module)"
}
