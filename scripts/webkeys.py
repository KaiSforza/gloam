"""Check the browser build's keys and wheel.

    python3 scripts/webkeys.py URL OUT_PREFIX

Opens URL (with ?dom, so the page has text to read) and asserts:
  - Tab / Shift+Tab reach the game (the menu cursor moves) and the focus stays on the grid;
  - the keys the game uses are default-prevented, and F5, F11, F12, Escape and Ctrl+R,
    Ctrl+L, Ctrl+W, Ctrl+Shift+I are not (synthetic keydown events, so nothing reloads);
  - the wheel reaches the game (it moves the menu cursor, then scrolls the library), a
    horizontal wheel does no harm, the page itself does not scroll, and Ctrl+wheel is left to
    the browser for zooming.
Screenshots go to OUT_PREFIX-*.png. Prints one line per check; exits 1 if any failed.
Run it with Playwright from nix: see docs/web.md.
"""

import os
import sys
from playwright.sync_api import sync_playwright

url, prefix = sys.argv[1:3]
failed = []


def check(name, ok, detail=""):
    print(("ok   " if ok else "FAIL ") + name + (f" ({detail})" if detail and not ok else ""))
    if not ok:
        failed.append(name)


def text(page):
    return page.evaluate("() => document.getElementById('term').innerText")


def active(page):
    return page.evaluate(
        "() => { const a = document.activeElement; return a ? (a.id || a.tagName) : null; }"
    )


def prevented(page, key, **mods):
    """Whether a keydown of `key` is default-prevented by the page (synthetic, so no reload)."""
    return page.evaluate(
        """([key, mods]) => {
            const ev = new KeyboardEvent('keydown', {key, cancelable: true, bubbles: true, ...mods});
            // (Not at the grid: the game would take the key too.)
            return !document.documentElement.dispatchEvent(ev);
        }""",
        [key, mods],
    )


def wheel_prevented(page, **mods):
    return page.evaluate(
        """(mods) => {
            const ev = new WheelEvent('wheel', {deltaY: 100, cancelable: true, bubbles: true, ...mods});
            return !document.documentElement.dispatchEvent(ev);
        }""",
        mods,
    )


with sync_playwright() as p:
    custom = os.environ.get("GLOAM_CHROMIUM") or None
    browser = p.chromium.launch(
        args=["--no-sandbox"]
        if custom
        else ["--use-gl=angle", "--use-angle=swiftshader", "--enable-unsafe-swiftshader"],
        executable_path=custom,
        timeout=30000,
    )
    page = browser.new_page(viewport={"width": 1500, "height": 900})
    page.on("pageerror", lambda e: print("pageerror:", e))
    page.goto(url + "?dom", wait_until="domcontentloaded", timeout=30000)
    page.wait_for_timeout(2500)
    page.evaluate("() => localStorage.clear()")
    page.reload()
    page.wait_for_timeout(2500)
    page.mouse.move(750, 700)
    page.screenshot(path=f"{prefix}-0-menu.png")
    grid = active(page)
    check("the grid has the focus at the start", grid == "term_ratzilla_grid", grid)

    # Tab and Shift+Tab: the game moves its cursor, the focus stays.
    start = text(page)
    page.keyboard.press("Tab")
    page.wait_for_timeout(300)
    tabbed = text(page)
    check("Tab reaches the game", tabbed != start)
    check("Tab keeps the focus on the grid", active(page) == grid, active(page))
    page.keyboard.press("Shift+Tab")  # (the menu has no use for it: the library does)
    page.wait_for_timeout(300)
    check("Shift+Tab keeps the focus on the grid", active(page) == grid, active(page))

    # Which keys the page keeps for the game.
    for key, mods in [
        ("Tab", {}),
        ("Tab", {"shiftKey": True}),
        ("Backspace", {}),
        (" ", {}),
        ("/", {}),
        ("'", {}),
        ("a", {}),
        ("A", {"shiftKey": True}),
        ("ArrowUp", {}),
        ("ArrowDown", {}),
        ("PageUp", {}),
        ("PageDown", {}),
        ("Home", {}),
        ("End", {}),
        ("Enter", {}),
        ("F1", {}),
        ("F3", {}),
        ("F6", {}),
    ]:
        check(f"{key} {mods or ''} is the game's", prevented(page, key, **mods))
    # And the ones that stay the browser's.
    for key, mods in [
        ("F5", {}),
        ("F11", {}),
        ("F12", {}),
        ("Escape", {}),
        ("r", {"ctrlKey": True}),
        ("l", {"ctrlKey": True}),
        ("w", {"ctrlKey": True}),
        ("t", {"ctrlKey": True}),
        ("I", {"ctrlKey": True, "shiftKey": True}),
        ("c", {"ctrlKey": True}),
        ("v", {"ctrlKey": True}),
        ("ArrowLeft", {"altKey": True}),
        ("d", {"metaKey": True}),
    ]:
        check(f"{key} {mods or ''} stays the browser's", not prevented(page, key, **mods))

    # The wheel.
    check("the wheel is the game's", wheel_prevented(page))
    check("Ctrl+wheel stays the browser's (zoom)", not wheel_prevented(page, ctrlKey=True))
    before = text(page)
    page.mouse.wheel(0, 100)
    page.wait_for_timeout(300)
    one = text(page)
    check("one wheel notch moves the menu cursor", one != before)
    page.mouse.wheel(0, 100)
    page.wait_for_timeout(300)
    check("a second notch moves it again", text(page) != one)
    page.mouse.wheel(0, -100)
    page.wait_for_timeout(300)
    check("wheel up moves it back", text(page) == one)
    # Many small trackpad steps add up to a notch (10 x 12 px is 120 px: one tick).
    for _ in range(10):
        page.mouse.wheel(0, 12)
    page.wait_for_timeout(300)
    check("a trackpad swipe moves it by one", text(page) != one)
    page.mouse.wheel(40, 0)
    page.wait_for_timeout(200)
    check("the page does not scroll", page.evaluate("() => [scrollX, scrollY]") == [0, 0])

    # Into the library (the third entry), where the wheel scrolls the cards.
    page.reload()
    page.wait_for_timeout(2500)
    page.mouse.move(750, 700)
    page.mouse.wheel(0, 100)
    page.mouse.wheel(0, 100)
    page.wait_for_timeout(300)
    page.keyboard.press("Enter")
    page.wait_for_timeout(800)
    page.screenshot(path=f"{prefix}-1-library.png")
    shown = text(page)
    # Shift+Tab goes back a tab in the library, Tab forward: both reach the game.
    page.keyboard.press("Tab")
    page.wait_for_timeout(300)
    tabbed = text(page)
    check("Tab reaches the game (library)", tabbed != shown)
    page.keyboard.press("Shift+Tab")
    page.wait_for_timeout(300)
    check("Shift+Tab reaches the game (library)", text(page) != tabbed)
    check("Shift+Tab undoes Tab", text(page) == shown)
    check("the focus is still on the grid after them", active(page) == grid, active(page))
    page.mouse.move(750, 700)
    for _ in range(6):
        page.mouse.wheel(0, 100)
        page.wait_for_timeout(100)
    page.wait_for_timeout(500)
    page.screenshot(path=f"{prefix}-2-library-scrolled.png")
    check("the wheel scrolls the library", text(page) != shown)
    check("the page still did not scroll", page.evaluate("() => [scrollX, scrollY]") == [0, 0])
    check("the focus is still on the grid", active(page) == grid, active(page))
    browser.close()

print(f"{len(failed)} failed" if failed else "all ok")
sys.exit(1 if failed else 0)
