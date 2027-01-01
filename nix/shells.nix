# The development shells: `default` (everything is built in it), `gui` and `web`.
{
  # The web shell's Rust.
  imports = [ ./web.nix ];

  perSystem = { pkgs, self', wasmRust, ... }: {
    # The shell everything is built in. The GUI and browser shells below override it, so
    # a tool or a setting is added once. Everything that affects how cargo builds is set
    # here, so every way of building (your shell, an editor, an agent) shares one set of
    # compiled dependencies. Cargo rebuilds every crate when its environment differs,
    # including where CARGO_HOME is.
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
        nushell
        python3
      ];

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
      self'.devShells.default.overrideAttrs (old: {
        nativeBuildInputs = old.nativeBuildInputs
          ++ [ pkgs.pkg-config ]
          ++ libs
          # mold is a Linux linker.
          ++ lib.optionals isLinux [ pkgs.clang pkgs.mold ];
        shellHook = old.shellHook + ''
          # Its own target directory: the game's build is never rebuilt for Bevy's flags.
          export CARGO_TARGET_DIR="$root/target-gui"
        '';
      }
      // lib.optionalAttrs isLinux {
        PKG_CONFIG_PATH = lib.makeSearchPath "lib/pkgconfig" (map lib.getDev libs);
        LD_LIBRARY_PATH = lib.makeLibraryPath libs;
      });

    # `nix develop .#web -c trunk serve` from crates/web.
    devShells.web = self'.devShells.default.overrideAttrs (old: {
      nativeBuildInputs = old.nativeBuildInputs ++ [
        pkgs.trunk
        pkgs.wasm-bindgen-cli
        # trunk would download its own, which a sandbox or an offline machine cannot.
        pkgs.binaryen
      ];
      shellHook = old.shellHook + ''
        # The wasm32-capable Rust comes before the plain one the base shell brought.
        export PATH="${wasmRust}/bin:$PATH"
        export CARGO_TARGET_DIR="$root/target-web"
        # trunk reads NO_COLOR as a boolean; some terminals set it to 1.
        export NO_COLOR=true
      '';
    });
  };
}
