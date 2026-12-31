"""Check that the browser build keeps its saves in localStorage.

    python3 scripts/webpersist.py URL OUT_PREFIX [KEY ...]

Opens URL (with ?dom, so the page has text to read), plays KEY ... (Playwright key names; by
default Enter, to get from the menu onto the map), reloads the page and reports what
localStorage holds and whether the main menu now offers Continue. Screenshots go to
OUT_PREFIX-*.png. Exits 1 if the run in progress did not come back.

Env: GLOAM_CHROMIUM (browser executable, default: Playwright's own), WEBSHOT_WAIT (ms per key).
Run it with Playwright from nix: see docs/web.md.
"""

import os
import sys
from playwright.sync_api import sync_playwright

url, prefix, *keys = sys.argv[1:]
keys = keys or ["Enter"] * 3
wait = int(os.environ.get("WEBSHOT_WAIT", "700"))
args = ["--use-gl=angle", "--use-angle=swiftshader", "--enable-unsafe-swiftshader"]


def text(page):
    return page.evaluate("() => document.getElementById('term').innerText")


def kept(page):
    return page.evaluate(
        "() => ({run: (localStorage.getItem('gloam.run') || '').length,"
        " history: (localStorage.getItem('gloam.history') || '').length})"
    )


with sync_playwright() as p:
    custom = os.environ.get("GLOAM_CHROMIUM") or None
    browser = p.chromium.launch(
        # A system browser in a sandboxed shell can't set up its own sandbox.
        # (The ?dom page needs no GL, and a system browser may hang on the GL flags.)
        args=["--no-sandbox"] if custom else args,
        executable_path=custom,
        timeout=30000,
    )
    print("browser:", browser.version)
    page = browser.new_page(viewport={"width": 1500, "height": 900})
    page.on("pageerror", lambda e: print("error:", e))
    page.on("console", lambda m: print("console:", m.text))
    page.goto(url + "?dom", wait_until="domcontentloaded", timeout=30000)
    page.wait_for_timeout(2500)
    page.evaluate("() => localStorage.clear()")
    page.reload()
    page.wait_for_timeout(2500)
    print("fresh menu offers Continue:", "Continue" in text(page))
    page.screenshot(path=f"{prefix}-0-fresh.png")
    for i, key in enumerate(keys, 1):
        page.keyboard.press(key)
        page.wait_for_timeout(wait)
        page.screenshot(path=f"{prefix}-1-key{i}.png")
    print("after play, localStorage:", kept(page))
    page.reload()
    page.wait_for_timeout(2500)
    page.screenshot(path=f"{prefix}-2-reloaded.png")
    after = kept(page)
    continues = "Continue" in text(page)
    print("after reload, localStorage:", after)
    print("reloaded menu offers Continue:", continues)
    ok = continues and after["run"] > 0

    # Second half: play on until the run ends (Enter takes the first choice, `e` ends the
    # turn, so a fight is eventually lost), then reload and read the run history.
    page.keyboard.press("Enter")  # Continue run
    page.wait_for_timeout(wait)
    for i in range(400):
        page.keyboard.press("e" if i % 3 else "Enter")
        page.wait_for_timeout(60)
        if i % 10 == 9 and kept(page)["history"] > 0:
            break
    page.screenshot(path=f"{prefix}-3-ended.png")
    ended = kept(page)
    print("after the run ended, localStorage:", ended)
    page.reload()
    page.wait_for_timeout(2500)
    for key in ["ArrowDown"] * 3 + ["Enter"]:  # Run history is the 4th entry (no Continue)
        page.keyboard.press(key)
        page.wait_for_timeout(200)
    page.wait_for_timeout(wait)
    page.screenshot(path=f"{prefix}-4-history.png")
    shown = text(page)
    print("history screen:", " | ".join(l for l in shown.splitlines() if l.strip())[:300])
    browser.close()
    sys.exit(0 if ok and ended["history"] > 0 else 1)
