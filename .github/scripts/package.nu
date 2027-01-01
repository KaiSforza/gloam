# Checks a built game binary and packs it for a release.
#
#   nu .github/scripts/package.nu <binary> <target-triple> <output-dir>
#
# Fails unless the binary needs no Nix and starts. Then writes, into the output directory,
# `gloam-<version>-<triple>.tar.gz` (a directory of that name holding `gloam`) and its
# `.sha256`. Run from the repository root: the version is the workspace's.

# The binary must not name anything in the Nix store.
def check-no-store [binary: path]: nothing -> nothing {
  let at = open --raw $binary | into binary | bytes index-of ("/nix/store" | into binary)
  if $at != -1 {
    error make { msg: $"($binary) mentions /nix/store at byte ($at)" }
  }
}

# Linux: static, so no loader and no libraries at all.
def check-linux [binary: path]: nothing -> nothing {
  let kind = ^file --brief $binary
  print $kind
  if not ($kind =~ 'statically linked|static-pie linked') {
    error make { msg: $"($binary) is not statically linked" }
  }
  let ldd = ^ldd $binary | complete
  print $ldd.stdout
  if ($ldd.stdout =~ '=>|/nix/store') {
    error make { msg: $"ldd finds libraries for ($binary)" }
  }
}

# macOS: only what the system ships.
def check-macos [binary: path]: nothing -> nothing {
  let libs = ^otool -L $binary
    | lines
    | skip 1
    | each {|line| $line | str trim | split row ' (' | first }
  print $libs
  let bad = $libs
    | where {|lib| not (($lib | str starts-with '/usr/lib/') or ($lib | str starts-with '/System/')) }
  if ($bad | is-not-empty) {
    error make { msg: $"($binary) links outside the system: ($bad | str join ', ')" }
  }
}

def main [binary: path, triple: string, out: path]: nothing -> nothing {
  let version = open Cargo.toml | get workspace.package.version

  check-no-store $binary
  match $nu.os-info.name {
    'linux' => { check-linux $binary }
    'macos' => { check-macos $binary }
    $other => { error make { msg: $"no linking check for ($other)" } }
  }

  # It starts, and is the version asked for.
  let said = ^$binary --version | str trim
  print $said
  if not ($said | str starts-with $"gloam ($version)") {
    error make { msg: $"`gloam --version` says ($said), expected gloam ($version)" }
  }

  let name = $"gloam-($version)-($triple)"
  let stage = $out | path join $name
  mkdir $stage
  cp $binary ($stage | path join gloam)
  ^chmod 755 ($stage | path join gloam)
  let archive = $out | path join $"($name).tar.gz"
  ^tar -czf $archive -C $out $name
  rm --permanent --recursive $stage
  let sum = open --raw $archive | hash sha256
  $"($sum)  ($name).tar.gz\n" | save --force $"($archive).sha256"
  print $"($archive): ($sum)"
}
