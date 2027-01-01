# What every part of the build shares, as the `common` argument of each `perSystem`: naersk,
# the sources, the version and the commit.
{ inputs, ... }:
{
  perSystem = { pkgs, ... }:
    let
      lock = [
        ../Cargo.toml
        ../Cargo.lock
      ];
      cargoToml = builtins.fromTOML (builtins.readFile ../Cargo.toml);
    in
    {
      _module.args.common = {
        naersk = pkgs.callPackage inputs.naersk { };

        # Only what cargo needs, so editing docs or scripts rebuilds nothing.
        src = pkgs.lib.fileset.toSource {
          root = ../.;
          fileset = pkgs.lib.fileset.unions (lock ++ [ ../crates ]);
        };

        # What the dependencies are built from: the manifests alone.
        root = pkgs.lib.fileset.toSource {
          root = ../.;
          fileset = pkgs.lib.fileset.unions (
            lock
            ++ [
              ../crates/art/Cargo.toml
              ../crates/tui/Cargo.toml
              ../crates/core/Cargo.toml
              ../crates/middle/Cargo.toml
              ../crates/harness/Cargo.toml
              ../crates/store/Cargo.toml
              ../crates/web/Cargo.toml
              ../crates/browser-tests/Cargo.toml
            ]
          );
        };

        # The terminal crate's manifest: the game's package name and default binary.
        tui = builtins.fromTOML (builtins.readFile ../crates/tui/Cargo.toml);
        # One place for the version: the workspace's Cargo.toml.
        version = cargoToml.workspace.package.version;
        # The commit the build is of; the sandbox has no repository to ask.
        rev = inputs.self.shortRev or inputs.self.dirtyShortRev or "unknown";
      };
    };
}
