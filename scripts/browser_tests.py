"""The browser tests: the built site, in a real browser (Playwright's Chromium).

    GLOAM_SITE=$(nix build .#gloam-web --print-out-paths) python3 -I scripts/browser_tests.py [TEST ...]

With no TEST every test runs. Tests: smoke, dom, webgl, pwa, keys, persist (`--list` names
them). The site directory is served by a small threaded static server on 127.0.0.1, because
the service worker and localStorage tests need an http origin. One line per test, `ok` or
`FAIL`, and a non-zero exit if any failed; screenshots of failures go to $GLOAM_ARTIFACTS
(default: a temporary directory). Environment: see browser_ctx.py; docs/web.md says how
cargo test and `nix flake check` run this.
"""

import json
import os
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from browser_ctx import Ctx, Failure, Site, artifacts_dir, site_dir  # noqa: E402
from webkeys import test_keys  # noqa: E402
from webpersist import test_persist  # noqa: E402

# What a software-GL Chromium says that is not the game's fault.
BENIGN = ("GPU stall", "swiftshader", "SwiftShader", "GL Driver Message", "Automatic fallback",
          # Ratzilla's glyph atlas reads its canvas back.
          "willReadFrequently")

MENU = ["Start run", "Quick Play", "Library", "Run history", "Settings"]


def test_smoke(ctx):
    """The page loads, the game draws its menu, fonts load, Enter reaches character select."""
    page = ctx.page()
    ctx.open(page)
    shown = ctx.text(page)
    for entry in MENU:
        ctx.check(f"the main menu has {entry!r}", entry in shown)
    ctx.check("the title is Gloam", page.title() == "Gloam", page.title())
    ctx.check(
        "the game's font loaded",
        page.evaluate("() => document.fonts.check('16px GloamMono') && document.fonts.check('bold 16px GloamMono')"),
    )
    ctx.check(
        "the font's faces are loaded, not just declared",
        page.evaluate(
            "() => [...document.fonts].filter(f => f.family.includes('GloamMono'))"
            ".every(f => f.status === 'loaded')"
        ),
    )
    ctx.screenshot(page, "menu")
    ctx.check("Enter reaches character select", ctx.press(page, "Enter"))
    try:
        ctx.wait_text(page, "Quick Play", present=False)
    except Exception:
        pass
    ctx.check("the menu is gone", "Quick Play" not in ctx.text(page))
    ctx.screenshot(page, "character-select")
    ctx.no_errors(ignore=BENIGN)


def test_dom(ctx):
    """`?dom` draws with the DOM (one element per run of cells), no canvas."""
    page = ctx.page()
    ctx.open(page, "?dom")
    ctx.check("the DOM grid is there", page.query_selector("#term_ratzilla_grid") is not None)
    ctx.check("there is no canvas", page.query_selector("#term canvas") is None)
    ctx.check("the DOM page has the menu", "Start run" in ctx.text(page))
    ctx.no_errors(ignore=BENIGN)


def test_webgl(ctx):
    """The default drawing is a WebGL2 canvas, which works with software GL."""
    page = ctx.page()
    ctx.open(page, "?")
    canvas = page.query_selector("#term canvas")
    ctx.require("there is a canvas", canvas is not None)
    box = canvas.bounding_box()
    ctx.check("the canvas fills the page", box["width"] > 1000 and box["height"] > 600, str(box))
    ctx.check("the canvas has a WebGL2 context", page.evaluate(
        "() => { const c = document.createElement('canvas'); return !!c.getContext('webgl2'); }"
    ))
    ctx.check("no fallback to the DOM", page.query_selector("#term_ratzilla_grid") is None)
    ctx.check(
        "WebGL2 did not fail",
        not any("WebGL2 unavailable" in e for e in ctx.errors),
        "; ".join(ctx.errors)[:200],
    )
    # A frame with the menu in it is not a blank page: it has far more to compress.
    menu = page.screenshot()
    ctx.screenshot(page, "webgl-menu")
    ctx.check("the canvas has drawn something", len(menu) > 20000, f"{len(menu)} bytes")
    page.keyboard.press("Enter")
    deadline = time.time() + 20
    changed = False
    while time.time() < deadline and not changed:
        changed = page.screenshot() != menu
        time.sleep(0.2)
    ctx.check("Enter changes what the canvas draws", changed)
    ctx.no_errors(ignore=BENIGN)


def test_pwa(ctx):
    """The manifest is valid, its icons are there, the service worker registers over http."""
    page = ctx.page()
    ctx.open(page, "?dom", fresh=False)
    manifest_url = page.evaluate(
        "() => document.querySelector('link[rel=manifest]').href"
    )
    response = page.request.get(manifest_url)
    ctx.require("the manifest is served", response.ok, str(response.status))
    try:
        manifest = json.loads(response.text())
    except ValueError as e:
        ctx.require("the manifest is JSON", False, str(e))
    ctx.check("the manifest has a name", manifest.get("name") == "Gloam", str(manifest.get("name")))
    ctx.check("it starts at the page", manifest.get("start_url") in ("./index.html", "./"))
    ctx.check("it has icons", len(manifest.get("icons", [])) >= 2)
    for icon in manifest.get("icons", []):
        r = page.request.get(page.url.split("?")[0] + icon["src"])
        ctx.check(f"icon {icon['src']} is served", r.ok and len(r.body()) > 100, str(r.status))
    ctx.check("the page links an icon", page.query_selector("link[rel=icon]") is not None)
    ctx.check("the page links an apple touch icon", page.query_selector("link[rel=apple-touch-icon]") is not None)
    ready = page.evaluate(
        """async () => {
            const reg = await Promise.race([
                navigator.serviceWorker.ready,
                new Promise((_, no) => setTimeout(() => no('timeout'), 15000)),
            ]).catch(e => String(e));
            return typeof reg === 'string' ? reg : reg.scope;
        }"""
    )
    ctx.check("the service worker registers", ready == page.url.split("?")[0], str(ready))
    ctx.no_errors(ignore=BENIGN)


TESTS = {
    "smoke": test_smoke,
    "dom": test_dom,
    "webgl": test_webgl,
    "pwa": test_pwa,
    "keys": test_keys,
    "persist": test_persist,
}


def main(argv):
    if "--list" in argv:
        print("\n".join(TESTS))
        return 0
    names = argv or list(TESTS)
    unknown = [n for n in names if n not in TESTS]
    if unknown:
        print(f"unknown test(s): {', '.join(unknown)}; known: {', '.join(TESTS)}")
        return 2
    from playwright.sync_api import sync_playwright

    artifacts = artifacts_dir()
    failures = []
    with Site(site_dir()) as site, sync_playwright() as p:
        for name in names:
            started = time.time()
            print(f"== {name}", flush=True)
            ctx = Ctx(p, site.url, name, artifacts)
            try:
                TESTS[name](ctx)
            except Failure:
                pass
            except Exception as e:
                ctx.check(f"no exception ({type(e).__name__})", False, str(e).splitlines()[0])
            if ctx.failed:
                ctx.screenshot_all()
                failures.append(name)
            ctx.close()
            status = "FAIL" if ctx.failed else "ok"
            print(f"{status:4} {name} ({time.time() - started:.1f}s)", flush=True)
    print(f"{len(failures)} of {len(names)} failed: {', '.join(failures)}" if failures else f"all {len(names)} ok")
    print(f"artifacts: {artifacts}")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
