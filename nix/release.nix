# The game as a release binary that needs no Nix to run.
#
# Linux: `packages.gloam-static`, linked statically with musl, for the system it is built on
# (x86_64 or aarch64). It is built natively, not cross-compiled: the host Rust only gains the
# musl target, and the C code of the bundled SQLite is compiled with the musl gcc of pkgsStatic.
# macOS has no such package: the release workflow builds it with the runner's own toolchain
# (docs/playing.md, "Releases").
{ inputs, ... }:
{
  imports = [ ./common.nix ];

  perSystem = { pkgs, system, common, ... }:
    let
      inherit (common) src root version rev tui;
      inherit (pkgs) lib;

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

      gloam-static = naerskMusl.buildPackage {
        name = "${tui.package.name}-static";
        inherit version src root;
        overrideMain = _: {
          GLOAM_REV = rev;
        };
        cargoBuildOptions = opts: opts ++ [ "--package" "gloam" ];
        CARGO_BUILD_TARGET = target;
        "CARGO_TARGET_${lib.toUpper underscored}_LINKER" = musl-gcc;
        "CC_${underscored}" = musl-gcc;
        # No test run: the checks do that, with the native toolchain.
        doCheck = false;
        meta.mainProgram = tui.package.default-run;
      };
    in
    {
      packages = lib.optionalAttrs pkgs.stdenv.hostPlatform.isLinux {
        inherit gloam-static;
      };
    };
}
