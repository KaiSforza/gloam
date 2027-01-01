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

  # Each part is a flake-parts module in nix/, and imports the parts it needs itself:
  #   common.nix         the sources, version, commit and naersk every build shares
  #   game.nix           the game and the text harness, their apps and checks
  #   web.nix            the wasm, the page, and `nix run .#gloam-web`
  #   browser-tests.nix  the browser tests, as a command and a check (Linux)
  #   checks.nix         tests, clippy, cargo deny and rustfmt
  #   shells.nix         the default, gui and web development shells
  #   release.nix        the game as a binary that runs without Nix, for the release workflow
  outputs = inputs@{ flake-parts, ... }:
    flake-parts.lib.mkFlake { inherit inputs; } {
      systems = [
        "x86_64-linux"
        "aarch64-linux"
        "x86_64-darwin"
        "aarch64-darwin"
      ];

      imports = [
        ./nix/game.nix
        ./nix/web.nix
        ./nix/browser-tests.nix
        ./nix/checks.nix
        ./nix/shells.nix
        ./nix/release.nix
      ];
    };
}
