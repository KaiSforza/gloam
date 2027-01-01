# The game (`bin/gloam`) and the text harness (`bin/gloam-play`), with their apps.
{
  imports = [ ./common.nix ];

  perSystem = { common, ... }:
    let
      inherit (common) naersk src root version rev tui stableDeps;

      # The game: only `bin/gloam`.
      gloam = naersk.buildPackage {
        name = tui.package.name;
        inherit version src root;
        overrideDeps = stableDeps "gloam";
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
      gloam-play = naersk.buildPackage {
        name = "gloam-play";
        inherit version src root;
        overrideDeps = stableDeps "gloam-play";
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
      };
    };
}
