# Check the playtest module before runners use it.
#
#   nix build .#gloam-play
#   nu scripts/playtest/test.nu result/bin/gloam-play
#
# Every step runs in a fresh `nu`, as a runner's shell calls do.

def fresh [script: string]: nothing -> record<stdout: string, stderr: string, exit_code: int> {
  ^$nu.current-exe --no-config-file --commands $script | complete
}

def check [what: string, ok: bool, detail: string = ""]: nothing -> nothing {
  if not $ok { error make {msg: $"FAIL: ($what)\n($detail)"} }
  print $"ok: ($what)"
}

def main [harness: path]: nothing -> nothing {
  let core = $env.FILE_PWD | path expand
  let gp = $harness | path expand
  let tmp = mktemp --directory

  let r = fresh $"overlay use -p ($core)"
  check "loading the core prints nothing" ($r.stdout == "" and $r.stderr == "" and $r.exit_code == 0) ($r | to nuon)

  let r = fresh $"overlay use -p ($core); playtest"
  check "`playtest` lists the commands" ($r.stdout =~ "playtest new") $r.stderr

  let r = fresh $"overlay use -p ($core); playtest show"
  check "no runner settings gives a clear error" ($r.exit_code != 0 and $r.stderr =~ "no runner settings") $r.stderr

  let make = {|name, character|
    let r = fresh $"overlay use -p ($core); playtest runner ($name) ($character) ($gp) --dir ($tmp)"
    check $"making runner ($name)" ($r.exit_code == 0) $r.stderr
    $r.stdout | str trim
  }
  let keeper = do $make keeper-1 keeper
  let witch = do $make witch-1 witch

  let r = fresh $keeper
  check "loading a runner module prints nothing" ($r.stdout == "" and $r.stderr == "" and $r.exit_code == 0) ($r | to nuon)

  let r = fresh $"($keeper); playtest show"
  check "show before a game says to start one" ($r.stderr =~ "no game yet") $r.stderr

  let r = fresh $"($keeper); playtest games | length"
  check "games is empty before the first game" (($r.stdout | str trim) == "0") ($r | to nuon)

  let r = fresh $"($keeper); playtest new K7QM-X2PA"
  check "new starts a game" ($r.exit_code == 0 and $r.stdout != "") $r.stderr

  let r = fresh $"($witch); playtest new B8FT-4NQZ"
  check "a second runner starts its own game" ($r.exit_code == 0) $r.stderr

  let r = fresh $"($keeper); playtest info | get character"
  check "the keeper module is the keeper" (($r.stdout | str trim) == "keeper") $r.stdout

  let r = fresh $"($keeper); playtest send 'choose 1'"
  check "send sends a command in a new call" ($r.exit_code == 0 and $r.stdout != "") $r.stderr

  let r = fresh $"($keeper); playtest show"
  check "show works in a new call" ($r.exit_code == 0 and $r.stdout != "") $r.stderr

  let r = fresh $"($keeper); playtest result"
  check "result works" ($r.exit_code == 0) $r.stderr

  let r = fresh $"($keeper); playtest new 2KQD-7WMF; playtest games | length"
  check "a second game gets its own file" (($r.stdout | str trim) == "2") $r.stdout

  let r = fresh $"($witch); playtest games | length"
  check "runners do not share games" (($r.stdout | str trim) == "1") $r.stdout

  rm --permanent --recursive $tmp
  print "all playtest module checks passed"
}
