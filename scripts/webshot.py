"""Open the browser build, press keys and take screenshots.

    python3 scripts/webshot.py URL OUT_PREFIX [KEY ...]

Takes OUT_PREFIX-0.png on load and one more after each key (a Playwright key name, such as
Enter or ArrowDown). Run it with Playwright and a browser from nix: see docs/web.md.
"""

import os
import sys
from playwright.sync_api import sync_playwright

url, prefix, *keys = sys.argv[1:]
with sync_playwright() as p:
    browser = p.chromium.launch()
    page = browser.new_page(viewport={"width": 1500, "height": 900})
    page.on("console", lambda m: print("console:", m.text))
    page.on("pageerror", lambda e: print("error:", e))
    page.goto(url)
    page.wait_for_timeout(2500)
    print("probe:", page.evaluate("""() => { const t = document.getElementById('term'); const s = t.querySelector('span'); const r = t.getBoundingClientRect(); const q = s.getBoundingClientRect(); const g = t.firstElementChild; return {win: [innerWidth, innerHeight], term: [r.width, r.height], span: [q.width, q.height], cols: g.firstElementChild.childElementCount, rows: g.childElementCount, rows_with_text: [...g.children].map((r, i) => r.innerText.trim() ? i : -1).filter(i => i >= 0).slice(-3), first_row_rect: g.firstElementChild.getBoundingClientRect().toJSON(), last_row_rect: g.lastElementChild.getBoundingClientRect().toJSON(), grid_rect: g.getBoundingClientRect().toJSON()}; }"""))
    page.screenshot(path=f"{prefix}-0.png")
    for i, key in enumerate(keys, 1):
        page.keyboard.press(key)
        page.wait_for_timeout(int(os.environ.get("WEBSHOT_WAIT", "700")))
        page.screenshot(path=f"{prefix}-{i}.png")
    browser.close()
