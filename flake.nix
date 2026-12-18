{
  description = "Gloamspire: a deck-building roguelike TUI";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs = { self, nixpkgs, flake-utils }:
    flake-utils.lib.eachDefaultSystem (system:
      let pkgs = nixpkgs.legacyPackages.${system};
      in {
        devShells.default = pkgs.mkShell {
          packages = with pkgs; [
            rustc
            cargo
            clippy
            rustfmt
            rust-analyzer
            cargo-nextest
            git
          ];

          # Everything that affects how cargo builds is set here, so every way
          # of building (your shell, an editor, an agent) shares one set of
          # compiled dependencies. Cargo rebuilds every crate when its
          # environment differs, including where CARGO_HOME is.
          shellHook = ''
            root="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
            # Downloaded crates live in the project (git-ignored), not in
            # ~/.cargo, so the build never depends on who runs it.
            export CARGO_HOME="$root/.cargo-home"
            # Always the same output directory, whatever the working directory.
            export CARGO_TARGET_DIR="$root/target"
          '';
        };
      });
}
