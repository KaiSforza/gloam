# The workspace checks `nix flake check` runs besides the builds: tests, clippy, cargo deny
# and rustfmt. (The packages add themselves as checks in their own modules.)
{
  imports = [ ./common.nix ];

  perSystem = { pkgs, common, ... }:
    let
      inherit (common) naersk src root stableDeps;
    in
    {
      checks = {
        # The harness's terminal backend is on here, so that the parity test runs.
        tests = naersk.buildPackage {
          inherit src root;
          overrideDeps = stableDeps "gloam-tests";
          mode = "test";
          cargoTestOptions = opts: opts ++ [ "--features" "gloam-harness/tui" ];
        };
        clippy = naersk.buildPackage {
          inherit src root;
          overrideDeps = stableDeps "gloam-clippy";
          mode = "clippy";
          # As the gate in AGENTS.md: test code, and the harness's terminal backend.
          cargoBuildOptions = opts: opts ++ [ "--all-targets" "--features" "gloam-harness/tui" ];
        };
        # Dependency rules (deny.toml): one registry, one git source, duplicates reported.
        # The sources come from the lock file, so nothing is fetched at check time.
        deny =
          let
            vendored = pkgs.rustPlatform.importCargoLock {
              lockFile = ../Cargo.lock;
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
              cp ${../deny.toml} deny.toml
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
      };
    };
}
