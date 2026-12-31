"""Browser test: saves in localStorage.

    GLOAM_SITE=$(nix build .#gloam-web --print-out-paths) python3 -I scripts/webpersist.py

(or through `browser_tests.py persist`; see docs/web.md). Plays into a run, reloads the page
(the main menu must offer Continue), plays on until the run ends, reloads again and opens the
run history, which must show the run. Screenshots of failures go to $GLOAM_ARTIFACTS.
"""

import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from browser_ctx import run_one  # noqa: E402


def kept(page):
    return page.evaluate(
        "() => ({run: (localStorage.getItem('gloam.run') || '').length,"
        " history: (localStorage.getItem('gloam.history') || '').length})"
    )


def reload(ctx, page):
    page.reload(wait_until="domcontentloaded")
    ctx.wait_game(page)


def test_persist(ctx):
    page = ctx.page()
    ctx.open(page)
    ctx.check("a fresh menu does not offer Continue", "Continue" not in ctx.text(page))
    ctx.check("nothing is kept yet", kept(page) == {"run": 0, "history": 0})

    # Enter through the menu onto the map: a run is in progress.
    for _ in range(3):
        ctx.press(page, "Enter")
    try:
        page.wait_for_function("() => (localStorage.getItem('gloam.run') || '').length > 0")
    except Exception:
        pass
    saved = kept(page)
    ctx.require("the run in progress is written to localStorage", saved["run"] > 0, str(saved))

    reload(ctx, page)
    ctx.screenshot(page, "reloaded")
    ctx.check("the reloaded menu offers Continue", "Continue" in ctx.text(page))
    ctx.check("the run is still kept", kept(page)["run"] > 0)

    # Play on until the run ends (Enter takes the first choice, `e` ends the turn, so a
    # fight is eventually lost).
    page.keyboard.press("Enter")  # Continue run
    for i in range(500):
        page.keyboard.press("e" if i % 3 else "Enter")
        if i % 10 == 9:
            if kept(page)["history"] > 0:
                break
            page.wait_for_timeout(50)
    ended = kept(page)
    ctx.screenshot(page, "ended")
    ctx.require("the finished run is written to the history", ended["history"] > 0, str(ended))
    ctx.check("the saved run is cleared when it ends", ended["run"] == 0, str(ended))

    reload(ctx, page)
    ctx.check("the menu has no Continue after the run ended", "Continue" not in ctx.text(page))
    ctx.check("the best runs list shows the run", "Best runs" in ctx.text(page))
    for key in ["ArrowDown"] * 3 + ["Enter"]:  # Run history is the 4th entry (no Continue)
        ctx.press(page, key)
    ctx.wait_text(page, "Run history")
    page.wait_for_function(
        "() => document.getElementById('term').innerText.includes('kept in all')"
    )
    ctx.screenshot(page, "history")
    ctx.check("the run history shows the run", "1 of 1" in ctx.text(page), ctx.text(page)[:80])
    ctx.no_errors()


if __name__ == "__main__":
    run_one(test_persist)
