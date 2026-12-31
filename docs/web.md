# Gloam in a browser

The terminal game, drawn by [Ratzilla][ratzilla] instead of a terminal. It is the same `tui`
crate: the page only turns browser keys and clicks into the game's own input types and draws
the result into the page.

## Play it

```sh
nix build .#gloam-web        # result/index.html is the whole game, in one file
nix run .#gloam-web          # or serve it at http://localhost:8000
```

`index.html` has the wasm and its glue inside it, so it also runs when opened straight from the
disk (`file://`), where a browser will not load a module or fetch a file.

Nothing is saved yet: a game lasts as long as the page does. The terminal's saves are SQLite,
which does not build for a browser; the browser needs a store of its own (IndexedDB or
`localStorage`) behind the same interface.

A page cannot close itself, so the browser build has no Quit: `App::set_can_quit(false)` takes
it off the title, the options and the leave dialog (which then offers only Menu or No).

## How it draws

The grid is drawn on a canvas with WebGL2 (Ratzilla's `WebGl2Backend`, with the page's font as a
dynamic glyph atlas), which keeps up on a phone. If WebGL2 is not there, it falls back to the
DOM backend (one element per run of cells), and `?dom` on the URL asks for that.

## On a phone

The page is a PWA: `nix build .#gloam-web` puts a manifest, a service worker and icons next to
`index.html`. Served over HTTPS (or from `localhost`), the browser offers to install it, and it
then opens fullscreen and works offline. On Android Chrome, the first touch also asks for
fullscreen. iPhone Safari has no fullscreen API: use Share, then Add to Home Screen. From
`file://` the page plays but is not installable and has no offline copy.

## Develop it

```sh
nix develop .#web
cd crates/web && trunk serve     # rebuilds on change, http://localhost:8080
```

The shell is the default one with a Rust that can target `wasm32`, `trunk`, `wasm-bindgen`
and `binaryen`. `crates/web` is a member of the root workspace; `nix build` builds it with
naersk for `wasm32-unknown-unknown`, then bundles it with `wasm-bindgen`.

To see it in a browser without one: `scripts/webshot.py` opens a page with Playwright, presses
keys and takes screenshots.

## How it fits

| Piece                  | Terminal                 | Browser                               |
| ---------------------- | ------------------------ | ------------------------------------- |
| Draws with             | ratatui and crossterm    | ratatui and Ratzilla                  |
| Keys and clicks        | crossterm's event types  | the same names, in `tui/src/input.rs` |
| Entry point            | `crates/tui/src/main.rs` | `crates/web/src/main.rs`              |
| Saves                  | SQLite (`gloam-store`)   | none yet                              |
| Cargo feature of `tui` | `native` (the default)   | off                                   |

The `native` feature of `tui` is what brings in crossterm and the store, neither of which
builds for a browser.

Ratzilla is taken from its main branch (a pinned commit) because release 0.3.1 sizes the
terminal from the window, not from the font, so the game never knew how much room it had.

[ratzilla]: https://github.com/ratatui/ratzilla
