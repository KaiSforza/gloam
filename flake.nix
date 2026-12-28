{
  description = "Gloamspire: a deck-building roguelike TUI";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-parts.url = "github:hercules-ci/flake-parts";
    naersk = {
      url = "github:nix-community/naersk";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = inputs@{ flake-parts, naersk, ... }:
    flake-parts.lib.mkFlake { inherit inputs; } {
      systems = [
        "x86_64-linux"
        "aarch64-linux"
        "x86_64-darwin"
        "aarch64-darwin"
      ];

      perSystem = { inputs', ... }:
        let
          pkgs = inputs'.nixpkgs.legacyPackages;
          naersk' = pkgs.callPackage naersk { };

          # Only what cargo needs, so editing docs or scripts rebuilds nothing.
          src = pkgs.lib.fileset.toSource {
            root = ./.;
            fileset = pkgs.lib.fileset.unions [
              ./Cargo.toml
              ./Cargo.lock
              ./crates
            ];
          };
          root = pkgs.lib.fileset.toSource {
            root = ./.;
            fileset = pkgs.lib.fileset.unions [
              ./Cargo.toml
              ./Cargo.lock
              ./crates/tui/Cargo.toml
              ./crates/core/Cargo.toml
              ./crates/middle/Cargo.toml
              ./crates/harness/Cargo.toml
            ];
          };

          gloam =
            let
              cargoToml = builtins.fromTOML (builtins.readFile ./Cargo.toml);
              tui = builtins.fromTOML (builtins.readFile ./crates/tui/Cargo.toml);
            in
            naersk'.buildPackage {
              pname = tui.package.name;
              # One place for the version: the workspace's Cargo.toml.
              version = cargoToml.workspace.package.version;
              inherit src root;
              # The sandbox has no repository, so the game is told its commit here.
              # Only the main build gets it, so a new commit never rebuilds the
              # dependencies.
              overrideMain = _: {
                GLOAM_REV = inputs.self.shortRev or inputs.self.dirtyShortRev or "unknown";
              };
              cargoBuildOptions = opts: opts ++ [ "--package" "gloam" ];
              meta.mainProgram = tui.package.default-run;
            };
        in
        {
          packages = {
            inherit gloam;
            default = gloam;
          };

          apps = {
            default = {
              type = "app";
              program = "${gloam}/bin/gloam";
            };
            # Plays the game as text, for scripts and agents (docs/harness.md).
            gloam-play = {
              type = "app";
              program = "${gloam}/bin/gloam-play";
            };
          };

          checks = {
            inherit gloam;
            tests = naersk'.buildPackage {
              inherit src;
              mode = "test";
            };
            clippy = naersk'.buildPackage {
              inherit src;
              mode = "clippy";
            };
          };

          devShells.default = pkgs.mkShell {
            packages = with pkgs; [
              rustc
              cargo
              clippy
              rustfmt
              rust-analyzer
              cargo-nextest
              nixpkgs-fmt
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
              # Development saves and history stay in the repo, apart from real games.
              export GLOAM_DB="$root/gloam.db"
            '';
          };
        };
    };
}
