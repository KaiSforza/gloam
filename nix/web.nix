# The browser build (crates/web): the wasm, the page it goes into, and the app that serves it.
# Also gives the wasm-capable Rust to the other modules, as the `wasmRust` argument.
{ inputs, ... }:
{
  imports = [ ./common.nix ];

  perSystem = { pkgs, system, common, ... }:
    let
      inherit (common) src root version rev stableDeps;

      # A Rust that can target wasm32, and a naersk that builds with it.
      wasmRust = (import inputs.nixpkgs {
        inherit system;
        overlays = [ inputs.rust-overlay.overlays.default ];
      }).rust-bin.stable.latest.default.override {
        targets = [ "wasm32-unknown-unknown" ];
      };
      naerskWasm = pkgs.callPackage inputs.naersk {
        cargo = wasmRust;
        rustc = wasmRust;
      };

      # The wasm the web crate compiles to, built like the game is (dependencies apart).
      gloam-web-wasm = naerskWasm.buildPackage {
        pname = "gloam-web";
        inherit version src root;
        overrideDeps = stableDeps "gloam-web";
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
                ${../crates/web/index.html} > $out/index.html
              # What makes it an installable, offline app (PWA): manifest, worker, icons.
              cp ${../crates/web/manifest.webmanifest} $out/manifest.webmanifest
              # The worker names its cache after the revision, so a new build replaces the old.
              sed 's/^const REV = "dev"/const REV = "${rev}"/' ${../crates/web/sw.js} > $out/sw.js
              # If sw.js is reworded the sed does nothing; fail the build instead of caching as dev.
              grep -q 'const REV = "${rev}"' $out/sw.js
              cp ${../crates/web/icon.svg} $out/icon.svg
              for s in 180 192 512; do
                rsvg-convert -w $s -h $s ${../crates/web/icon.svg} -o $out/icon-$s.png
              done
            '')
        {
          font = {
            package = pkgs.nerd-fonts.monaspace;
            name = "MonaspiceArNerdFontMono";
            ext = "otf";
          };
        };
    in
    {
      _module.args.wasmRust = wasmRust;

      packages = {
        inherit gloam-web;
      };

      # The game in a browser: `nix run .#gloam-web [-- PORT] [--host IP]` (default
      # 127.0.0.1:8000). A Nushell wrapper over `ferron serve`, which logs to stdout.
      apps.gloam-web = {
        type = "app";
        program = toString (pkgs.writers.writeNu "gloam-web" ''
          # Serve the game on HOST:PORT, logging each request to stdout.
          def main [
            port: int = 8000 # the port to serve on
            --host: string = "127.0.0.1" # the IP address to listen on
          ]: nothing -> nothing {
            print $"Gloam: http://($host):($port)"
            # A list, so that `exec` reads none of ferron's flags as its own.
            exec ...[${pkgs.ferron}/bin/ferron serve -l $host -p $port -r ${gloam-web}]
          }
        '');
      };

      checks = {
        inherit gloam-web;
      };
    };
}
