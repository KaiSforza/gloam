# The game as a release binary that needs no Nix to run: `packages.gloam-release`.
#
# Linux: linked statically with musl, for the system it is built on (x86_64 or aarch64). It
# is built natively, not cross-compiled: the host Rust only gains the musl target, and the C
# code of the bundled SQLite is compiled with the musl gcc of pkgsStatic.
#
# macOS: the normal build. nixpkgs' Apple SDK resolves to the system's own libraries, so the
# binary links only /usr/lib and /System.
#
# Both: `allowedReferences = [ ]`, so the build fails if the binary names any store path.
{ inputs, ... }:
{
  imports = [ ./common.nix ];

  perSystem = { pkgs, system, common, ... }:
    let
      inherit (common) naersk src root version rev tui stableDeps;
      inherit (pkgs) lib;
      isLinux = pkgs.stdenv.hostPlatform.isLinux;

      # x86_64-unknown-linux-musl, aarch64-unknown-linux-musl
      target = "${pkgs.stdenv.hostPlatform.parsed.cpu.name}-unknown-linux-musl";
      # The form cargo and the cc crate want in the names of their variables.
      underscored = builtins.replaceStrings [ "-" ] [ "_" ] target;

      muslRust = (import inputs.nixpkgs {
        inherit system;
        overlays = [ inputs.rust-overlay.overlays.default ];
      }).rust-bin.stable.latest.default.override {
        targets = [ target ];
      };
      naerskMusl = pkgs.callPackage inputs.naersk {
        cargo = muslRust;
        rustc = muslRust;
      };

      cc = pkgs.pkgsStatic.stdenv.cc;
      musl-gcc = "${cc}/bin/${cc.targetPrefix}cc";

      common' = {
        name = "${tui.package.name}-release";
        inherit version src root;
        overrideDeps = stableDeps "gloam-release";
        overrideMain = _: {
          GLOAM_REV = rev;
          # A release binary runs without Nix: it may not name anything in the store.
          allowedReferences = [ ];
        };
        cargoBuildOptions = opts: opts ++ [ "--package" "gloam" ];
        # No test run: the checks do that, with the native toolchain.
        doCheck = false;
        meta.mainProgram = tui.package.default-run;
      };

      gloam-release =
        if isLinux then
          naerskMusl.buildPackage
            (common' // {
              CARGO_BUILD_TARGET = target;
              "CARGO_TARGET_${lib.toUpper underscored}_LINKER" = musl-gcc;
              "CC_${underscored}" = musl-gcc;
            })
        else
          naersk.buildPackage (common' // {
            overrideMain = old: (common'.overrideMain old) // {
              nativeBuildInputs = (old.nativeBuildInputs or [ ]) ++ [ pkgs.darwin.sigtool ];
              # The `libc` crate links libiconv, which nixpkgs keeps in the store. macOS ships
              # the same Apple libraries in /usr/lib, so every store dylib is pointed there and
              # every store rpath dropped; the changed binary is then signed again (ad hoc),
              # as Apple silicon runs nothing with a broken signature.
              postFixup = ''
                bin=$out/bin/gloam
                for lib in $(otool -L "$bin" | tail -n +2 | awk '{print $1}' | grep '^/nix/store/'); do
                  install_name_tool -change "$lib" "/usr/lib/$(basename "$lib")" "$bin"
                done
                for rpath in $(otool -l "$bin" | awk '/LC_RPATH/ {getline; getline; print $2}' | grep '^/nix/store/'); do
                  install_name_tool -delete_rpath "$rpath" "$bin"
                done
                codesign --force --sign - "$bin"
                otool -L "$bin"
              '';
            };
          });
    in
    {
      packages = lib.optionalAttrs (isLinux || pkgs.stdenv.hostPlatform.isDarwin) {
        inherit gloam-release;
      };
    };
}
