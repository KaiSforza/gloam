{
  description = "Gloam: a deck-building roguelike TUI";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-parts.url = "github:hercules-ci/flake-parts";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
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

      perSystem = { inputs', self', system, ... }:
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
                ./crates/art/Cargo.toml
                ./crates/tui/Cargo.toml
                ./crates/core/Cargo.toml
                ./crates/middle/Cargo.toml
                ./crates/harness/Cargo.toml
                ./crates/store/Cargo.toml
                ./crates/web/Cargo.toml
                ./crates/browser-tests/Cargo.toml
              ]
            );
          };

          cargoToml = builtins.fromTOML (builtins.readFile ./Cargo.toml);
          tui = builtins.fromTOML (builtins.readFile ./crates/tui/Cargo.toml);
          # One place for the version: the workspace's Cargo.toml.
          version = cargoToml.workspace.package.version;
          # The commit the build is of; the sandbox has no repository to ask.
          rev = inputs.self.shortRev or inputs.self.dirtyShortRev or "unknown";

          # The game: only `bin/gloam`.
          gloam = naersk'.buildPackage {
            name = tui.package.name;
            inherit version src root;
            # The sandbox has no repository, so the game is told its commit here.
            # Only this build gets it, so a new commit never rebuilds the
            # dependencies.
            overrideMain = _: {
              GLOAM_REV = rev;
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
          # The browser build (crates/web, a workspace member): a Rust that can target wasm32,
          # and the tools that turn what it builds into a page.
          wasmRust = (import inputs.nixpkgs {
            inherit system;
            overlays = [ inputs.rust-overlay.overlays.default ];
          }).rust-bin.stable.latest.default.override {
            targets = [ "wasm32-unknown-unknown" ];
          };
          naerskWasm = pkgs.callPackage naersk {
            cargo = wasmRust;
            rustc = wasmRust;
          };

          # The wasm the web crate compiles to, built like the game is (dependencies apart).
          gloam-web-wasm = naerskWasm.buildPackage {
            pname = "gloam-web";
            inherit version src root;
            copyBins = false;
            # The `web` profile (Cargo.toml) replaces `--release`.
            release = false;
            cargoBuildOptions = opts: opts ++ [
              "--profile"
              "web"
              "--package"
              "gloam-web"
              "--target"
              "wasm32-unknown-unknown"
            ];
            overrideMain = _: {
              GLOAM_REV = rev;
              # What cargo builds is not an executable it reports, so naersk would find nothing
              # to install: the wasm is taken from the target directory.
              installPhase = ''
                mkdir -p $out/lib
                cp target/wasm32-unknown-unknown/web/gloam-web.wasm $out/lib/
              '';
            };
            doCheck = false;
          };

          # The page: one HTML file with the wasm and its JavaScript glue inside it, so that it
          # runs from a file (a browser will not fetch the wasm or load a module over file://)
          # as well as from any static file server.
          #
          # The font is a Nerd Font *Mono* (every icon one cell wide, as the game's art assumes;
          # the browser's own fonts draw them wider and that breaks the layout), and the one
          # the terminal uses is the best choice, so it is a parameter: `package` holds the
          # font files, `name` is the start of their names (`<name>-Regular.<ext>` and
          # `<name>-Bold.<ext>`). From the command line:
          #   nix build --impure --expr '(builtins.getFlake (toString ./.)).packages.${system}.gloam-web.override {
          #     font = { package = pkgs.nerd-fonts.jetbrains-mono; name = "JetBrainsMonoNLNerdFontMono"; ext = "ttf"; }; }'
          gloam-web = pkgs.lib.makeOverridable
            ({ font }:
              pkgs.runCommand "gloam-web-${version}"
                {
                  nativeBuildInputs = [ pkgs.wasm-bindgen-cli pkgs.woff2 pkgs.librsvg ];
                  fontPackage = font.package;
                  fontName = font.name;
                  fontExt = font.ext or "otf";
                }
                ''
                  for w in Regular Bold; do
                    cp "$(echo $fontPackage/share/fonts/*/*/*/$fontName-$w.$fontExt)" font-$w.$fontExt
                    woff2_compress font-$w.$fontExt
                  done
                  wasm-bindgen --target no-modules --no-typescript --out-dir glue --out-name gloam \
                    ${gloam-web-wasm}/lib/gloam-web.wasm
                  # No wasm-opt: it saved 3% and the page then never started (docs/web.md).
                  {
                    echo '<style>'
                    echo "@font-face { font-family: GloamMono; font-weight: 400; src: url(data:font/woff2;base64,$(base64 -w0 font-Regular.woff2)) format('woff2'); }"
                    echo "@font-face { font-family: GloamMono; font-weight: 700; src: url(data:font/woff2;base64,$(base64 -w0 font-Bold.woff2)) format('woff2'); }"
                    echo '</style>'
                    echo '<script>'
                    cat glue/gloam.js
                    echo '</script>'
                    echo '<script>'
                    echo "const wasm = Uint8Array.from(atob('$(base64 -w0 glue/gloam_bg.wasm)'), c => c.charCodeAt(0));"
                    # The font has to be there before the game measures a cell.
                    echo "Promise.all([document.fonts.load('16px GloamMono'), document.fonts.load('bold 16px GloamMono')]).then(() => wasm_bindgen({ module_or_path: wasm }));"
                    echo '</script>'
                  } > scripts.html
                  mkdir -p $out
                  # trunk's page (for development) has a link that builds the wasm; this one has it inline.
                  sed -e '/<link data-trunk/d' -e '/<!-- gloam-scripts -->/{r scripts.html' -e 'd}' \
                    ${./crates/web/index.html} > $out/index.html
                  # What makes it an installable, offline app (PWA): manifest, worker, icons.
                  cp ${./crates/web/manifest.webmanifest} $out/manifest.webmanifest
                  # The worker names its cache after the revision, so a new build replaces the old.
                  sed 's/^const REV = "dev"/const REV = "${rev}"/' ${./crates/web/sw.js} > $out/sw.js
                  # If sw.js is reworded the sed does nothing; fail the build instead of caching as dev.
                  grep -q 'const REV = "${rev}"' $out/sw.js
                  cp ${./crates/web/icon.svg} $out/icon.svg
                  for s in 180 192 512; do
                    rsvg-convert -w $s -h $s ${./crates/web/icon.svg} -o $out/icon-$s.png
                  done
                '')
            {
              font = {
                package = pkgs.nerd-fonts.monaspace;
                name = "MonaspiceArNerdFontMono";
                ext = "otf";
              };
            };

          # The browser tests (scripts/browser_tests.py): Python with Playwright, and the
          # browsers Playwright expects (the nixpkgs ones, which are patched to run on nix).
          # Chromium cannot make its own sandbox inside a nix build, and with no GPU WebGL is
          # software GL: both are set by the environment the check gives the script.
          browserEnv = {
            python = pkgs.python3.withPackages (p: [ p.playwright ]);
            browsers = pkgs.playwright-driver.browsers;
          };
          # `nix run .#gloam-browser-tests [-- TEST ...]`, against the site this flake builds
          # (or GLOAM_SITE). What `cargo test -- --ignored` runs when it has no browser of
          # its own.
          gloam-browser-tests = pkgs.writeShellScriptBin "gloam-browser-tests" ''
            export PLAYWRIGHT_BROWSERS_PATH=${browserEnv.browsers}
            export PLAYWRIGHT_SKIP_VALIDATE_HOST_REQUIREMENTS=true
            export GLOAM_SITE="''${GLOAM_SITE:-${gloam-web}}"
            exec ${browserEnv.python}/bin/python3 -I ${./scripts}/browser_tests.py "$@"
          '';
          # The same, as a check: nothing leaves the sandbox (the server is on loopback).
          web-browser = pkgs.runCommand "gloam-web-browser-test"
            {
              nativeBuildInputs = [ browserEnv.python ];
              PLAYWRIGHT_BROWSERS_PATH = browserEnv.browsers;
              PLAYWRIGHT_SKIP_VALIDATE_HOST_REQUIREMENTS = "true";
              GLOAM_SITE = gloam-web;
              GLOAM_BROWSER_NO_SANDBOX = "1";
              FONTCONFIG_FILE = pkgs.makeFontsConf { fontDirectories = [ ]; };
            }
            ''
              export HOME=$TMPDIR
              export GLOAM_ARTIFACTS=$TMPDIR/artifacts
              python3 -I ${./scripts}/browser_tests.py
              mkdir -p $out
            '';

        in
        {
          packages = {
            inherit gloam gloam-play gloam-web;
            default = gloam;
          } // pkgs.lib.optionalAttrs pkgs.stdenv.hostPlatform.isLinux {
            inherit gloam-browser-tests;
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
            # The game in a browser: `nix run .#gloam-web [-- PORT]` (default 8000), on this
            # machine only. (busybox's httpd: a few hundred KB, no interpreter.)
            gloam-web = {
              type = "app";
              program = toString (pkgs.writeShellScript "gloam-web" ''
                port="''${1:-''${PORT:-8000}}"
                echo "Gloam: http://localhost:$port"
                exec ${pkgs.busybox}/bin/busybox httpd -f -p "127.0.0.1:$port" -h ${gloam-web}
              '');
            };
            gloam-web-ts = {
              type = "app";
              program = toString (pkgs.writeShellScript "gloam-web" ''
                port="''${1:-''${PORT:-8000}}"
                # The address to listen on: GLOAM_WEB_HOST (default 127.0.0.1, this machine only).
                host="''${GLOAM_WEB_HOST:-127.0.0.1}"
                echo "Gloam: http://$host:$port"
                exec ${pkgs.busybox}/bin/busybox httpd -f -p "$host:$port" -h ${gloam-web}
              '');
            };
          };

          checks = {
            inherit gloam gloam-play gloam-web;
            # The harness's terminal backend is on here, so that the parity test runs.
            tests = naersk'.buildPackage {
              inherit src;
              mode = "test";
              cargoTestOptions = opts: opts ++ [ "--features" "gloam-harness/tui" ];
            };
            clippy = naersk'.buildPackage {
              inherit src;
              mode = "clippy";
              # As the gate in AGENTS.md: test code, and the harness's terminal backend.
              cargoBuildOptions = opts: opts ++ [ "--all-targets" "--features" "gloam-harness/tui" ];
            };
            # Dependency rules (deny.toml): one registry, one git source, duplicates reported.
            # The sources come from the lock file, so nothing is fetched at check time.
            deny =
              let
                vendored = pkgs.rustPlatform.importCargoLock {
                  lockFile = ./Cargo.lock;
                  outputHashes."ratzilla-0.3.1" = "sha256-eiMkqJ6qEzyGSIJGo8tJ/suEVESnesBxgBb/9kezT/w=";
                };
              in
              pkgs.runCommand "gloam-deny"
                {
                  nativeBuildInputs = [ pkgs.cargo pkgs.cargo-deny ];
                }
                ''
                  export HOME=$TMPDIR
                  cp -r ${src} work
                  chmod -R u+w work
                  cd work
                  cp ${./deny.toml} deny.toml
                  mkdir .cargo
                  cp ${vendored}/.cargo/config.toml .cargo/config.toml
                  # The config names the vendored sources by this relative path.
                  ln -s ${vendored} cargo-vendor-dir
                  cargo deny --offline check bans sources
                  mkdir -p $out
                '';
            fmt = pkgs.runCommand "gloam-fmt"
              {
                nativeBuildInputs = [ pkgs.cargo pkgs.rustfmt ];
              }
              ''
                export HOME=$TMPDIR
                cd ${src}
                cargo fmt --all -- --check
                mkdir -p $out
              '';
          } // pkgs.lib.optionalAttrs pkgs.stdenv.hostPlatform.isLinux {
            # The site in a real browser (scripts/browser_tests.py): `nix flake check`, or
            # `nix build .#checks.<system>.web-browser`.
            inherit web-browser;
          };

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
    };
}
