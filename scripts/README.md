# Scripts

Run everything from the repository root. The Nushell scripts need `nu`; the Python ones need
Playwright and a browser (see [the web doc][web]). The TOML art in `crates/art/data` is the
source of truth: no script generates it. One entry per script:

- `golden.nu`: Rewrite the golden transcripts; read the diff.
  Usage: `nu scripts/golden.nu [--bin PATH]`
- `mdtable.nu`: Align markdown tables in place.
  Usage: `nu scripts/mdtable.nu docs/design.md`
- `wrapmd.nu`: Wrap long prose lines at 90 columns.
  Usage: `nu scripts/wrapmd.nu docs/art.md`
- `relics_list.nu`: List every relic: name, rarity, character, text.
  Usage: `nu scripts/relics_list.nu`
- `idle-audit.nu`: Check idle animations against the idle budget.
  Usage: `nu scripts/idle-audit.nu [SPRITE...]`
- `enemy-frame-color.nu`: Give frames with art and no `color` a colour layer.
  Usage: `nu scripts/enemy-frame-color.nu crates/art/data/enemies/NAME.toml`
- `enemy-frame-uncolor.nu`: Remove the `color` layer of named frames.
  Usage: `nu scripts/enemy-frame-uncolor.nu FILE.toml FRAME...`
- `enemy-frame-sizes.nu`: List frames bigger than idle, and glyph/colour gaps.
  Usage: `nu scripts/enemy-frame-sizes.nu NAME...`
- `balance.nu`: Run the balance bot and print tables.
  Usage: `nu scripts/balance.nu [GAMES] [START] [haunter|keeper|both]`
- `balance_runs.nu`: Markdown table of the playtest games in a folder.
  Usage: `nu scripts/balance_runs.nu --bin PATH --dir DIR`
- `playtest_status.nu`: One line per playtest game.
  Usage: `nu scripts/playtest_status.nu --bin PATH --dir DIR --icons F --rarities F`
- `playtest/`: The playtest module: `playtest` commands over `gloam-play`, and
  `playtest runner` to make one module per runner (see [PLAYTEST.md][playtest]).
  Usage: `overlay use -p ./scripts/playtest`, then `playtest`
- `playtest/test.nu`: Check the playtest module in fresh shells before runners use it.
  Usage: `nu scripts/playtest/test.nu result/bin/gloam-play`
- `browser_tests.py`: The browser tests (`nix flake check` runs them).
  Usage: `GLOAM_SITE=<site> python3 -I scripts/browser_tests.py [TEST...]`
- `browser_ctx.py`: Shared server, browser and checks for the tests.
  Usage: `imported by browser_tests.py, webkeys.py, webpersist.py`
- `webkeys.py`: Browser test: keys and scroll wheel.
  Usage: `GLOAM_SITE=<site> python3 -I scripts/webkeys.py`
- `webpersist.py`: Browser test: saves in localStorage.
  Usage: `GLOAM_SITE=<site> python3 -I scripts/webpersist.py`
- `webshot.py`: Screenshots of the browser build after key presses.
  Usage: `python3 scripts/webshot.py URL OUT_PREFIX [KEY...]`

[playtest]: ../PLAYTEST.md
[web]: ../docs/web.md
