# Gloam in a browser

The terminal game, drawn by [Ratzilla][ratzilla] instead of a terminal. It is the same `tui`
crate: the page only turns browser keys and clicks into the game's own input types and draws
the result into the page.

## Play it

```nu
nix build .#gloam-web                           # result/index.html is the whole game, in one file
nix run .#gloam-web                             # or serve it at http://127.0.0.1:8000
nix run .#gloam-web -- 9000 --host 192.168.1.5  # another port, or another address to listen on
```

`nix run .#gloam-web` is a Nushell script over [Ferron][ferron]'s `ferron serve`, which logs
each request to stdout. It takes the port as its one argument (default 8000) and the address to
listen on as `--host` (default `127.0.0.1`, this machine only). `--host` must be an IP address:
Ferron does not look names up, so `localhost` fails. `nix run .#gloam-web -- --help` lists
both. Nothing is read from the environment.

`index.html` has the wasm and its glue inside it, so it also runs when opened straight from the
disk (`file://`), where a browser will not load a module or fetch a file.

## GitHub Pages

`.github/workflows/pages.yml` builds `gloam-web` on every push to `main` and deploys it, as it
is, to GitHub Pages (https://kaisforza.github.io/gloam/). Every path in the page is relative, so
it works under `/gloam/`. Once, in the repository's settings: Pages, Source, GitHub Actions.

## Saves

The run in progress (so the menu offers Continue) and the run history live in the browser's
`localStorage`, under `gloam.run` and `gloam.history` (JSON; the history keeps the newest 500
runs, and the best scores are worked out from it; the terminal build's SQLite history is not
capped). They are written after every input and
when the page is hidden or closed, since a phone can kill a tab in the background.

A finished run's log (every decision) is kept apart, under `gloam.log.<id>`, packed: the
entries as bytes, deflated, in base64, which is 1.5 to 3 KB for a whole run (the same log is
20 to 30 KB as JSON). The logs of all 500 runs the history holds come to about 1.5 MB at 3 KB
each at most; they are kept newest first while they total 1.5 MB of text at most, and the
older ones are let go of (the run keeps its numbers and shows as not replayable), so the 5 MB
`localStorage` allows are not outgrown (history of 500 runs about 0.8 MB, from a 40-card, 12-relic run's
summary of 1.6 KB; a copy of it as below another 0.8 MB; logs 1.5 MB at most; the logs of a
replaced history, as below, up to 1.5 MB more; the run in progress 0.2 MB at most: 4.8 MB in
all, counting a character as a byte). If a write fails for room, the logs of runs below the
oldest one in the history are removed, oldest first, until it fits. A log the browser has no
room for is dropped the same way and the run is kept without it. Logs written as JSON by older versions are still read. The run in
progress keeps its log as JSON, as before.

They belong to one browser and one origin: `file://` pages and `http://localhost:8000` are
separate origins with separate saves, and clearing the site's data clears them. Without
`localStorage` (blocked by the browser) the game still runs, but keeps nothing. A save from
another save version, or damaged text, is ignored.

Unreadable saves are not thrown away, though. Before the first write over a `gloam.history` or
`gloam.run` whose text cannot be read (damaged, or of another version), the text is copied to
`gloam.history.bak` or `gloam.run.bak`, but only if that key is empty, so the first copy
survives. If the copy cannot be made (no room), nothing is written over the text: the write
fails and the game keeps the run to try again. Beside a copy of the run in progress the reason it
was set aside is written to `gloam.run.bak.why` (plain text such as `refused: ...`; only when
that copy was made now, never for an older one). The game shows nothing else about it. A key
that cannot be read at all (the browser throws) is not written over. To get a copy back: open the developer tools, Application (or
Storage), Local Storage, this site. Copy the value of the `.bak` key, and paste it as the value
of the key without `.bak` (the run history of the new runs since then is replaced), then
reload. A copy of a run in progress is only readable by the version that wrote it. Delete the
`.bak` key afterwards, or it will keep the old text and no newer copy is made. The logs
`gloam.log.<id>` of the old history stay where they are (and count against the 5 MB, which
is why they are the first to go when room runs out); new runs take the first id above the
highest the old text names (found by scanning it, so cut text works too) whose log key is
free.

The `persist` browser test (see
[Testing](#testing)) plays into a run, reloads (Continue must be offered), plays until the run
ends, reloads again and opens the run history.

## Keys and the wheel

The game's keys are the game's: `index.html` calls `preventDefault()` on them (the game still
gets them), so the browser does not also act. That is Tab and Shift+Tab (so the focus stays on
the game), Backspace, the arrows, PageUp/PageDown, Home/End, space, Enter, F1-F4 and F6-F10,
and every printable key (`/` and `'` open quick find in Firefox). Escape is left alone, and
so are F5, F11 and F12 (reload, fullscreen, devtools). A key held with Ctrl, Alt or Meta is
the browser's (Ctrl+R, Ctrl+L, Ctrl+W, Ctrl+Shift+I, copy and paste); Shift alone is the
game's. The game itself ignores any key with Ctrl or Alt held (Ctrl-C alone is taken), in the
terminal too, so Ctrl+E never ends a turn.

The scroll wheel is the game's too: the page never scrolls, and Ctrl+wheel still zooms.
Ratzilla has no wheel events, so `crates/web/src/wheel.rs` listens itself and gives the game
`ScrollUp`/`ScrollDown` (and left and right) at the cell under the pointer, worked out from
`#term`'s box and the grid's size. A mouse wheel notch (100 px) is one tick; the small steps
of a trackpad add up to one tick per 100 px, and one event gives at most five ticks. The
game's lists, menus and viewers take the wheel as they take Up and Down. The `keys` browser
test checks the keys and the wheel.

On a touch screen a swipe scrolls. The page gives every touch to the game (`touch-action:
none`), so the browser neither scrolls nor sends a wheel; `crates/web/src/touch.rs` follows one
finger with pointer events and gives the game the same scroll events, at the cell where the
finger went down. The content follows the finger (drag up to scroll down), one tick per 32 CSS
px up or down and 48 across, whatever the grid's size: on a phone a row is only a few pixels.
A tap is still a click, and a swipe never is: mouse events in the 400 ms after a swipe that
scrolled are dropped. The `touch` browser test checks both on a phone-sized page.

The map is built for a finger: each room is a 7x3-cell box, no two boxes meet, and the map
scrolls (a swipe, the wheel, PgUp/PgDn) instead of squeezing onto the screen. With Confirm
choices on, the first tap on a room chooses it and a second goes in. The relics, which the top
bar explains only to a resting mouse, open in a window of their own with a tap on the bar.
When the page's main pointer is coarse (`matchMedia("(pointer: coarse)")`), the game starts
with the Top bar option on Large: two-row buttons, when the grid has a row over the minimum,
which a phone's has.

A page cannot close itself, so the browser build has no Quit: `App::set_can_quit(false)` takes
it off the title, the options and the leave dialog (which then offers only Menu or No).

## How it draws

The grid is drawn on a canvas with WebGL2 (Ratzilla's `WebGl2Backend`, with the page's font as a
dynamic glyph atlas), which keeps up on a phone. If WebGL2 is not there, it falls back to the
DOM backend (one element per run of cells), and `?dom` on the URL asks for that.

## On a phone

The page is a PWA: `nix build .#gloam-web` puts a manifest, a service worker and icons next to
`index.html`. Served over HTTPS (or from `localhost`), the browser offers to install it, and it
then opens fullscreen and works offline. Tap to click and swipe to scroll (see above). On
Android Chrome, the first touch also asks for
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

### Size

`nix build` compiles the wasm with `[profile.web]` in the root `Cargo.toml` (`opt-level = "s"`,
LTO, one codegen unit, stripped, `panic = "abort"`; `crates/web` installs a panic hook that
reports before the abort). The profile applies to the browser build only. The wasm after
`wasm-bindgen`, which the page inlines as base64:

| Build                          |     Bytes | Change |
| ------------------------------ | --------: | -----: |
| `release` (before)             | 4,793,947 |      - |
| `web` profile (now)            | 3,116,669 |   -35% |
| `web` + `wasm-opt -Os` (tried) | 3,008,837 |   -37% |

`wasm-opt -Os --all-features` saved only 3% more, and with it the page never started (all 6
browser tests timed out), so the build does not run it. Try again with a newer binaryen, or
with an explicit feature list, if the last 100 KB matter.

To see it in a browser without one: `scripts/webshot.py` opens a page with Playwright, presses
keys and takes screenshots.

## Testing

The built site is tested in a real browser (Playwright's Chromium) by `scripts/browser_tests.py`.
Its tests, one line each in the output:

| Test      | What it checks                                                               |
| --------- | ---------------------------------------------------------------------------- |
| `smoke`   | the menu is drawn, the font loads, Enter reaches character select            |
| `dom`     | `?dom` draws with the DOM, no canvas                                         |
| `webgl`   | the canvas has WebGL2 (software GL) and draws, no fallback                   |
| `pwa`     | manifest and icons are served, the service worker registers over http        |
| `keys`    | Tab keeps the focus; the game's keys and the wheel are the game's; F5 is not |
| `persist` | a run in progress and the run history survive a reload                       |
| `touch`   | on a phone-sized touch page, a tap clicks and a swipe scrolls (clicks not)   |

The script serves the site directory from a small server of its own on `127.0.0.1` (the service
worker and `localStorage` need an http origin), so it needs nothing running. Screenshots of
failing tests go to `$GLOAM_ARTIFACTS` (a temporary directory if unset). Waits are for a
condition, never a fixed time. All of it takes about a minute.

Three ways to run it, all the same script:

```sh
# 1. cargo test: each test is an ignored test of crates/browser-tests, so a plain
#    `cargo test` never needs a browser. With nothing set up, it uses `nix run`, which has
#    python, playwright, the browsers and the site (about 5 s a test, after the first build).
cargo test -p gloam-browser-tests -- --ignored
cargo test -p gloam-browser-tests keys -- --ignored
# With your own python (one that has `playwright`; PLAYWRIGHT_BROWSERS_PATH names the
# browsers) and site:
GLOAM_PYTHON=$(which python3) GLOAM_SITE=$(nix build .#gloam-web --print-out-paths) \
  cargo test -p gloam-browser-tests -- --ignored

# 2. the script, through the flake (a test name or more selects: `-- keys persist`):
nix run .#gloam-browser-tests

# 3. nix: the same, in the sandbox, as part of the flake's checks (about 30 s):
nix build .#checks.x86_64-linux.web-browser       # or: nix flake check
```

The check, `checks.<system>.web-browser` (Linux only), runs the script with the site and with
Playwright's browsers from nixpkgs. Inside a nix build Chromium cannot make its own sandbox, so
the check sets `GLOAM_BROWSER_NO_SANDBOX=1`, which makes the script pass `--no-sandbox`; it always
passes the software GL flags (`--use-angle=swiftshader`), so WebGL needs no GPU. A failure shows
the script's output in `nix log`, and no screenshot (the build directory is gone): run the
script locally to get them.

On GitHub Actions the browser tests are one line, since the flake brings everything:

```yaml
# .github/workflows/check.yml
name: check
on: [push, pull_request]
jobs:
  flake-check:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: DeterminateSystems/nix-installer-action@main
      - uses: DeterminateSystems/magic-nix-cache-action@main
      - run: nix flake check --print-build-logs
```

`nix flake check` also builds the game and its other checks (tests and clippy); to run only
the browser test, use `nix build .#checks.x86_64-linux.web-browser --print-build-logs`.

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

[ferron]: https://ferron.sh
[ratzilla]: https://github.com/ratatui/ratzilla
