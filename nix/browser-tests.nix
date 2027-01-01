# The browser tests (scripts/browser_tests.py), Linux only: a command to run them, and a check.
#
# Python with Playwright, and the browsers Playwright expects (the nixpkgs ones, which are
# patched to run on nix). Chromium cannot make its own sandbox inside a nix build, and with no
# GPU WebGL is software GL: both are set by the environment the check gives the script.
{
  # The site it tests.
  imports = [ ./web.nix ];

  perSystem = { pkgs, lib, self', ... }:
    let
      inherit (self'.packages) gloam-web;
      python = pkgs.python3.withPackages (p: [ p.playwright ]);
      browsers = pkgs.playwright-driver.browsers;
    in
    lib.mkIf pkgs.stdenv.hostPlatform.isLinux {
      # `nix run .#gloam-browser-tests [-- TEST ...]`, against the site this flake builds
      # (or GLOAM_SITE). What `cargo test -- --ignored` runs when it has no browser of
      # its own.
      packages.gloam-browser-tests = pkgs.writers.writeNuBin "gloam-browser-tests" ''
        def --wrapped main [...args: string]: nothing -> nothing {
          $env.PLAYWRIGHT_BROWSERS_PATH = "${browsers}"
          $env.PLAYWRIGHT_SKIP_VALIDATE_HOST_REQUIREMENTS = "true"
          $env.GLOAM_SITE = $env.GLOAM_SITE? | default "${gloam-web}"
          exec ${python}/bin/python3 -I ${../scripts}/browser_tests.py ...$args
        }
      '';

      # The same, as a check: nothing leaves the sandbox (the server is on loopback).
      # `nix flake check`, or `nix build .#checks.<system>.web-browser`.
      checks.web-browser = pkgs.runCommand "gloam-web-browser-test"
        {
          nativeBuildInputs = [ python ];
          PLAYWRIGHT_BROWSERS_PATH = browsers;
          PLAYWRIGHT_SKIP_VALIDATE_HOST_REQUIREMENTS = "true";
          GLOAM_SITE = gloam-web;
          GLOAM_BROWSER_NO_SANDBOX = "1";
          FONTCONFIG_FILE = pkgs.makeFontsConf { fontDirectories = [ ]; };
        }
        ''
          export HOME=$TMPDIR
          export GLOAM_ARTIFACTS=$TMPDIR/artifacts
          python3 -I ${../scripts}/browser_tests.py
          mkdir -p $out
        '';
    };
}
