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

          lock = [
            ./Cargo.toml
            ./Cargo.lock
          ];

          # Only what cargo needs, so editing docs or scripts rebuilds nothing.
          src = pkgs.lib.fileset.toSource {
            root = ./.;
            fileset = pkgs.lib.fileset.unions (lock ++ [ ./crates ]);
          };

          # What the dependencies are built from: the manifests alone.
          root = pkgs.lib.fileset.toSource {
            root = ./.;
            fileset = pkgs.lib.fileset.unions (
              lock
              ++ [
                ./crates/tui/Cargo.toml
                ./crates/core/Cargo.toml
                ./crates/middle/Cargo.toml
                ./crates/harness/Cargo.toml
                ./crates/store/Cargo.toml
              ]
            );
          };

          cargoToml = builtins.fromTOML (builtins.readFile ./Cargo.toml);
          tui = builtins.fromTOML (builtins.readFile ./crates/tui/Cargo.toml);
          # One place for the version: the workspace's Cargo.toml.
          version = cargoToml.workspace.package.version;

          # The game: only `bin/gloam`.
          gloam = naersk'.buildPackage {
            name = tui.package.name;
            inherit version src root;
            # The sandbox has no repository, so the game is told its commit here.
            # Only this build gets it, so a new commit never rebuilds the
            # dependencies.
            overrideMain = _: {
              GLOAM_REV = inputs.self.shortRev or inputs.self.dirtyShortRev or "unknown";
            };
            cargoBuildOptions = opts: opts ++ [ "--package" "gloam" ];
            meta.mainProgram = tui.package.default-run;
          };

          # The text harness (docs/harness.md): only `bin/gloam-play`. Its own derivation
          # and output, built from the same sources (cargo needs every workspace member's
          # sources, including the terminal's, to load the workspace).
          gloam-play = naersk'.buildPackage {
            name = "gloam-play";
            inherit version src root;
            cargoBuildOptions = opts: opts ++ [ "--package" "gloam-harness" ];
            meta.mainProgram = "gloam-play";
          };
        in
        {
          packages = {
            inherit gloam gloam-play;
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
              program = "${gloam-play}/bin/gloam-play";
            };
          };

          checks = {
            inherit gloam gloam-play;
            # The harness's terminal backend is on here, so that the parity test runs.
            tests = naersk'.buildPackage {
              inherit src;
              mode = "test";
              cargoTestOptions = opts: opts ++ [ "--features" "gloam-harness/tui" ];
            };
            clippy = naersk'.buildPackage {
              inherit src;
              mode = "clippy";
            };
          };

          # The Bevy GUI (crates/gui, its own workspace): the system libraries a window, a GPU
          # and audio need. `nix develop .#gui -c cargo run --manifest-path crates/gui/Cargo.toml`.
          devShells.gui =
            let
              inherit (pkgs) lib;
              isLinux = pkgs.stdenv.hostPlatform.isLinux;
              # Linux only: windowing, GPU and audio come from these. On macOS the SDK in
              # stdenv supplies Metal, AppKit and CoreAudio, so nothing is added there.
              libs = lib.optionals isLinux (
                with pkgs;
                [
                  alsa-lib
                  fontconfig
                  udev
                  vulkan-loader
                  wayland
                  libxkbcommon
                  libx11
                  libxcursor
                  libxi
                  libxrandr
                ]
              );
            in
            pkgs.mkShell ({
              packages = with pkgs; [
                rustc
                cargo
                clippy
                rustfmt
                rust-analyzer
                pkg-config
                git
              ]
              ++ libs
              # mold is a Linux linker.
              ++ lib.optionals isLinux [ pkgs.clang pkgs.mold ];
              shellHook = ''
                root="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
                export CARGO_HOME="$root/.cargo-home"
                # Its own target directory: the game's build is never rebuilt for Bevy's flags.
                export CARGO_TARGET_DIR="$root/target-gui"
                # Development saves stay in the repo, apart from real games.
                export GLOAM_DB="$root/gloam.db"
              '';
            }
            // lib.optionalAttrs isLinux {
              PKG_CONFIG_PATH = lib.makeSearchPath "lib/pkgconfig" (map lib.getDev libs);
              LD_LIBRARY_PATH = lib.makeLibraryPath libs;
            });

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
