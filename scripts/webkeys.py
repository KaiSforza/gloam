"""Browser test: the game's keys and the scroll wheel.

    GLOAM_SITE=$(nix build .#gloam-web --print-out-paths) python3 -I scripts/webkeys.py

(or through `browser_tests.py keys`; see docs/web.md). Opens the site with `?dom`, so the
page has text to read, and asserts:
  - Tab / Shift+Tab reach the game (the menu cursor moves) and the focus stays on the grid;
  - the keys the game uses are default-prevented, and F5, F11, F12, Escape and Ctrl+R,
    Ctrl+L, Ctrl+W, Ctrl+Shift+I are not (synthetic keydown events, so nothing reloads);
  - the wheel reaches the game (it moves the menu cursor, then scrolls the library), a
    horizontal wheel does no harm, the page itself does not scroll, and Ctrl+wheel is left to
    the browser for zooming.
"""

import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from browser_ctx import run_one  # noqa: E402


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


def scroll_pos(page):
    return page.evaluate("() => [scrollX, scrollY]")


def test_keys(ctx):
    page = ctx.page()
    ctx.open(page)
    page.mouse.move(750, 700)
    ctx.screenshot(page, "menu")
    grid = active(page)
    ctx.check("the grid has the focus at the start", grid == "term_ratzilla_grid", grid)

    # Tab and Shift+Tab: the game moves its cursor, the focus stays.
    ctx.check("Tab reaches the game", ctx.press(page, "Tab"))
    ctx.check("Tab keeps the focus on the grid", active(page) == grid, active(page))
    page.keyboard.press("Shift+Tab")  # (the menu has no use for it: the library does)
    ctx.check("Shift+Tab keeps the focus on the grid", active(page) == grid, active(page))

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
        ctx.check(f"{key!r} {mods or ''} is the game's", prevented(page, key, **mods))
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
        ctx.check(f"{key!r} {mods or ''} stays the browser's", not prevented(page, key, **mods))

    # The wheel.
    ctx.check("the wheel is the game's", wheel_prevented(page))
    ctx.check("Ctrl+wheel stays the browser's (zoom)", not wheel_prevented(page, ctrlKey=True))
    ctx.check("one wheel notch moves the menu cursor", ctx.wheel(page, 100))
    one = ctx.text(page)
    ctx.check("a second notch moves it again", ctx.wheel(page, 100))
    ctx.check("wheel up moves it back", ctx.wheel(page, -100) and ctx.text(page) == one)
    # Many small trackpad steps add up to a notch (10 x 12 px is 120 px: one tick).
    mid = ctx.text(page)
    for _ in range(10):
        page.mouse.wheel(0, 12)
    ctx.check("a trackpad swipe moves it by one", ctx.changed(page, mid))
    page.mouse.wheel(40, 0)
    ctx.check("the page does not scroll", scroll_pos(page) == [0, 0])

    # Into the library (the third entry), where the wheel scrolls the cards.
    ctx.open(page)
    page.mouse.move(750, 700)
    ctx.wheel(page, 100)
    ctx.wheel(page, 100)
    page.keyboard.press("Enter")
    ctx.wait_text(page, "Quick Play", present=False)
    shown = ctx.settled(page)  # (the menu-to-library wipe is still on screen until then)
    ctx.screenshot(page, "library")
    # Shift+Tab goes back a tab in the library, Tab forward: both reach the game.
    ctx.check("Tab reaches the game (library)", ctx.press(page, "Tab"))
    tabbed = ctx.text(page)
    ctx.check("Shift+Tab reaches the game (library)", ctx.press(page, "Shift+Tab"))
    ctx.check("Shift+Tab undoes Tab", ctx.text(page) == shown and tabbed != shown)
    ctx.check("the focus is still on the grid after them", active(page) == grid, active(page))
    page.mouse.move(750, 700)
    moved = False
    for _ in range(6):
        moved = ctx.wheel(page, 100) or moved
    ctx.screenshot(page, "library-scrolled")
    ctx.check("the wheel scrolls the library", moved and ctx.text(page) != shown)
    ctx.check("the page still did not scroll", scroll_pos(page) == [0, 0])
    ctx.check("the focus is still on the grid", active(page) == grid, active(page))
    ctx.no_errors()


if __name__ == "__main__":
    run_one(test_keys)
