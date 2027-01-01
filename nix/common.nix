# What every part of the build shares, as the `common` argument of each `perSystem`: naersk,
# the sources, the version and the commit.
{ inputs, ... }:
{
  perSystem = { pkgs, ... }:
    let
      inherit (pkgs) lib;
      lock = [
        ../Cargo.toml
        ../Cargo.lock
      ];
      cargoToml = builtins.fromTOML (builtins.readFile ../Cargo.toml);
      members = cargoToml.workspace.members;
      memberToml = member: builtins.fromTOML (builtins.readFile (../. + "/${member}/Cargo.toml"));

      # The version the dependencies' build sees for the workspace's own crates. naersk builds
      # the dependencies from a stub of the workspace made of its manifests, and the real
      # version is in them (and in the derivation's name), so every version bump would build
      # every dependency again. Cargo does not recompile a dependency when a crate that uses
      # it changes version, so the main build still reuses them.
      pinned = "0.0.0";
      toml = pkgs.formats.toml { };
      cargoLock = builtins.fromTOML (builtins.readFile ../Cargo.lock);

      # naersk's `dummySrc`, from the pinned manifests: every member is a library with an
      # empty build script (so `[build-dependencies]` build too) and nothing else.
      stub = t:
        builtins.removeAttrs t [ "bin" "example" "lib" "test" "bench" "default-run" ]
        // lib.optionalAttrs (t ? package) {
          package = builtins.removeAttrs t.package [ "default-run" "metabuild" "build" ];
        };
      depsSrc = pkgs.runCommandLocal "gloam-deps-src" { } ''
        mkdir -p $out
        cp ${toml.generate "Cargo.toml" (lib.recursiveUpdate cargoToml {
          workspace.package.version = pinned;
        })} $out/Cargo.toml
        # The workspace's crates are the packages with no source.
        cp ${toml.generate "Cargo.lock" (cargoLock // {
          package = map (p: if p ? source then p else p // { version = pinned; }) cargoLock.package;
        })} $out/Cargo.lock
        ${lib.concatMapStrings (member: ''
          mkdir -p $out/${member}/src
          cp ${toml.generate "Cargo.toml" (stub (memberToml member))} $out/${member}/Cargo.toml
          printf '//! stub crate\n/// stub main function\nfn main() {}\n' > $out/${member}/build.rs
          printf '//! stub lib\n#![no_std]\n' > $out/${member}/src/lib.rs
        '') members}
      '';
    in
    {
      _module.args.common = {
        naersk = pkgs.callPackage inputs.naersk { };

        # Only what cargo needs, so editing docs or scripts rebuilds nothing.
        src = pkgs.lib.fileset.toSource {
          root = ../.;
          fileset = pkgs.lib.fileset.unions (lock ++ [ ../crates ]);
        };

        # What naersk reads the workspace from: the manifests alone.
        root = pkgs.lib.fileset.toSource {
          root = ../.;
          fileset = pkgs.lib.fileset.unions (
            lock ++ map (member: ../. + "/${member}/Cargo.toml") members
          );
        };

        # For every naersk build, `overrideDeps = common.stableDeps "<name>";`: its
        # dependencies built from the pinned stub, under a name with no version in it. Builds
        # that share a toolchain and cargo options then share one dependency build, whatever
        # the version.
        stableDeps = name: _: {
          name = "${name}-deps";
          version = pinned;
          src = depsSrc;
        };

        # The terminal crate's manifest: the game's package name and default binary.
        tui = builtins.fromTOML (builtins.readFile ../crates/tui/Cargo.toml);
        # One place for the version: the workspace's Cargo.toml.
        version = cargoToml.workspace.package.version;
        # The commit the build is of; the sandbox has no repository to ask. Only a final build
        # may take it (in `overrideMain`), or every commit builds the dependencies again.
        rev = inputs.self.shortRev or inputs.self.dirtyShortRev or "unknown";
      };
    };
}
