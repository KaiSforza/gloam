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

## Saves

The run in progress (so the menu offers Continue) and the run history live in the browser's
`localStorage`, under `gloam.run` and `gloam.history` (JSON; the history keeps the newest 200
runs, and the best scores are worked out from it). They are written after every input and
when the page is hidden or closed, since a phone can kill a tab in the background.

A finished run's log (every decision) is kept apart, under `gloam.log.<id>`, packed: the
entries as bytes, deflated, in base64, which is 1.5 to 3 KB for a whole run (the same log is
20 to 30 KB as JSON). The logs of all 200 runs the history holds fit in about 0.5 MB; they
are kept newest first while they total 1.5 MB of text at most, and the older ones are let
go of (the run keeps its numbers and shows as not replayable), so the 5 MB `localStorage`
allows are not outgrown. A log the browser has no room for is dropped the same way and the
run is kept without it. Logs written as JSON by older versions are still read. The run in
progress keeps its log as JSON, as before.

They belong to one browser and one origin: `file://` pages and `http://localhost:8000` are
separate origins with separate saves, and clearing the site's data clears them. Without
`localStorage` (blocked by the browser) the game still runs, but keeps nothing. A save from
another save version, or damaged text, is ignored. `scripts/webpersist.py` checks it in a
browser: it plays into a run, reloads (Continue must be offered), plays until the run ends,
reloads again and opens the run history. Serve the build first (`nix run .#gloam-web -- 8199`),
then run it with a Python that has Playwright and a Playwright browser, such as
`nixpkgs#python3Packages.playwright` and `nixpkgs#playwright-driver.browsers`
(`PLAYWRIGHT_BROWSERS_PATH` set to the latter):
`python3 scripts/webpersist.py http://localhost:8199/ /tmp/persist`.

## Keys and the wheel

The game's keys are the game's: `index.html` calls `preventDefault()` on them (the game still
gets them), so the browser does not also act. That is Tab and Shift+Tab (so the focus stays on
the game), Backspace, the arrows, PageUp/PageDown, Home/End, space, Enter, F1-F4 and F6-F10,
and every printable key (`/` and `'` open quick find in Firefox). Escape is left alone, and
so are F5, F11 and F12 (reload, fullscreen, devtools). A key held with Ctrl, Alt or Meta is
the browser's (Ctrl+R, Ctrl+L, Ctrl+W, Ctrl+Shift+I, copy and paste); Shift alone is the
game's.

The scroll wheel is the game's too: the page never scrolls, and Ctrl+wheel still zooms.
Ratzilla has no wheel events, so `crates/web/src/wheel.rs` listens itself and gives the game
`ScrollUp`/`ScrollDown` (and left and right) at the cell under the pointer, worked out from
`#term`'s box and the grid's size. A mouse wheel notch (100 px) is one tick; the small steps
of a trackpad add up to one tick per 100 px, and one event gives at most five ticks. The
game's lists, menus and viewers take the wheel as they take Up and Down. `scripts/webkeys.py`
checks the keys and the wheel in a browser (run it like `webpersist.py`).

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
| Saves                  | SQLite (`gloam-store`)   | `localStorage` (`web/src/storage.rs`) |
| Cargo feature of `tui` | `native` (the default)   | off                                   |

The `native` feature of `tui` is what brings in crossterm and the store, neither of which
builds for a browser.

Ratzilla is taken from its main branch (a pinned commit) because release 0.3.1 sizes the
terminal from the window, not from the font, so the game never knew how much room it had.

[ratzilla]: https://github.com/ratatui/ratzilla
