"""What the browser tests share: a static server for the site, a browser, and checks.

Used by `browser_tests.py` (and by the single-test scripts, `webkeys.py` and
`webpersist.py`, which can still be run by themselves).

Environment:
  GLOAM_SITE                the site directory (`nix build .#gloam-web`)
  GLOAM_ARTIFACTS           where screenshots of failures go (default: a temp directory)
  GLOAM_BROWSER_NO_SANDBOX  `1` when the browser cannot make its own sandbox (a nix build)
  PLAYWRIGHT_BROWSERS_PATH  where Playwright finds its browsers (nix: playwright-driver.browsers)
"""

import functools
import http.server
import os
import sys
import tempfile
import threading

# Software GL, so WebGL works with no GPU (a build machine, a CI runner).
GL_ARGS = ["--use-gl=angle", "--use-angle=swiftshader", "--enable-unsafe-swiftshader"]
TIMEOUT = 20000  # ms to wait for the game to react


class Failure(Exception):
    """A check that failed (the test goes on until it ends, then fails)."""


class Quiet(http.server.SimpleHTTPRequestHandler):
    def log_message(self, *args):
        pass


class Site:
    """A threaded static file server on 127.0.0.1 (a free port) for the site directory."""

    def __init__(self, directory):
        handler = functools.partial(Quiet, directory=directory)
        self.server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), handler)
        self.thread = threading.Thread(target=self.server.serve_forever, daemon=True)
        # `localhost`, not the IP: it is what a player types, and a secure context for
        # service workers either way.
        self.url = f"http://localhost:{self.server.server_address[1]}/"

    def __enter__(self):
        self.thread.start()
        return self

    def __exit__(self, *exc):
        self.server.shutdown()
        self.server.server_close()


class Ctx:
    """One test's browser and its checks."""

    def __init__(self, playwright, url, name, artifacts):
        self.url = url
        self.name = name
        self.artifacts = artifacts
        self.failed = []
        self.pages = []
        self.errors = []
        args = list(GL_ARGS)
        if os.environ.get("GLOAM_BROWSER_NO_SANDBOX") == "1":
            args.append("--no-sandbox")
        self.browser = playwright.chromium.launch(args=args, timeout=60000)

    # -- pages -------------------------------------------------------------------------

    def page(self, width=1500, height=900, touch=False):
        """A new page; `touch` makes it a phone's (a touch screen, mobile viewport)."""
        extra = {"has_touch": True, "is_mobile": True} if touch else {}
        page = self.browser.new_page(viewport={"width": width, "height": height}, **extra)
        page.set_default_timeout(TIMEOUT)
        page.on("pageerror", lambda e: self.errors.append(f"pageerror: {e}"))
        page.on(
            "console",
            lambda m: self.errors.append(f"console.{m.type}: {m.text}")
            if m.type in ("error", "warning")
            else None,
        )
        self.pages.append(page)
        return page

    def open(self, page, query="?dom", fresh=True):
        """Load the game (`?dom` for a page with text to read) and wait for its menu."""
        page.goto(self.url + query, wait_until="domcontentloaded")
        if fresh:
            page.evaluate("() => localStorage.clear()")
            page.reload(wait_until="domcontentloaded")
        self.wait_game(page)

    def wait_game(self, page):
        """Wait until the game has drawn its first frame (the grid is on the page)."""
        page.wait_for_function(
            "() => document.querySelector('#term_ratzilla_grid, #term canvas')"
            " && document.activeElement && document.activeElement.closest('#term')"
        )
        if "?dom" in page.url:
            page.wait_for_function(
                "() => document.getElementById('term').innerText.trim().length > 20"
            )

    # -- reading and driving the page ----------------------------------------------------

    @staticmethod
    def text(page):
        return page.evaluate("() => document.getElementById('term').innerText")

    def wait_text(self, page, needle, present=True):
        """Wait until the game's text has (or has not) `needle` in it."""
        page.wait_for_function(
            "([n, p]) => document.getElementById('term').innerText.includes(n) === p",
            arg=[needle, present],
        )

    def settled(self, page, gap=300, tries=40):
        """Wait until the game's text stops changing (a wipe or other animation is over).

        Returns the settled text: two reads `gap` ms apart are equal.
        """
        last = self.text(page)
        for _ in range(tries):
            page.wait_for_timeout(gap)
            now = self.text(page)
            if now == last:
                return now
            last = now
        raise Failure("the screen never settled")

    def press(self, page, key):
        """Press a key; True if what the game shows changed within a moment."""
        before = self.text(page)
        page.keyboard.press(key)
        return self.changed(page, before)

    def changed(self, page, before, timeout=2000):
        try:
            page.wait_for_function(
                "(b) => document.getElementById('term').innerText !== b",
                arg=before,
                timeout=timeout,
            )
            return True
        except Exception:
            return False

    def wheel(self, page, dy):
        before = self.text(page)
        page.mouse.wheel(0, dy)
        return self.changed(page, before)

    @staticmethod
    def text_at(page, needle):
        """The page point (x, y) at the middle of the first `needle` the game shows."""
        return page.evaluate(
            """(n) => {
                // The grid splits its text into many small nodes: join them, and keep where
                // each character came from. (Its spaces are no-break spaces.)
                const chars = [];
                let all = '';
                const walk = document.createTreeWalker(document.getElementById('term'), NodeFilter.SHOW_TEXT);
                for (let t = walk.nextNode(); t; t = walk.nextNode()) {
                    for (let i = 0; i < t.data.length; i++) chars.push([t, i]);
                    all += t.data.replace(/\\u00a0/g, ' ');
                }
                const at = all.indexOf(n);
                if (at < 0) return null;
                const [first, i] = chars[at];
                const [last, j] = chars[at + n.length - 1];
                const r = document.createRange();
                r.setStart(first, i);
                r.setEnd(last, j + 1);
                const b = r.getBoundingClientRect();
                return [b.left + b.width / 2, b.top + b.height / 2];
            }""",
            needle,
        )

    @staticmethod
    def swipe(page, start, end, steps=12):
        """Drag one finger from `start` to `end` (page points), as a touch screen does."""
        cdp = page.context.new_cdp_session(page)
        (x0, y0), (x1, y1) = start, end
        cdp.send("Input.dispatchTouchEvent", {"type": "touchStart", "touchPoints": [{"x": x0, "y": y0}]})
        for i in range(1, steps + 1):
            x, y = x0 + (x1 - x0) * i / steps, y0 + (y1 - y0) * i / steps
            cdp.send("Input.dispatchTouchEvent", {"type": "touchMove", "touchPoints": [{"x": x, "y": y}]})
        cdp.send("Input.dispatchTouchEvent", {"type": "touchEnd", "touchPoints": []})
        cdp.detach()

    # -- checks ------------------------------------------------------------------------

    def check(self, name, ok, detail=""):
        print(("  ok   " if ok else "  FAIL ") + name + (f" ({detail})" if detail and not ok else ""))
        if not ok:
            self.failed.append(name)

    def require(self, name, ok, detail=""):
        """A check the rest of the test cannot do without."""
        self.check(name, ok, detail)
        if not ok:
            raise Failure(name)

    def no_errors(self, name="no console errors", ignore=()):
        errors = [e for e in self.errors if not any(i in e for i in ignore)]
        self.check(name, not errors, "; ".join(errors)[:300])

    def screenshot(self, page, name):
        os.makedirs(self.artifacts, exist_ok=True)
        path = os.path.join(self.artifacts, f"{self.name}-{name}.png")
        page.screenshot(path=path)
        return path

    def screenshot_all(self):
        for i, page in enumerate(self.pages):
            try:
                print("  screenshot:", self.screenshot(page, f"failed-{i}"))
            except Exception as e:  # the page may be gone
                print("  (no screenshot:", str(e).splitlines()[0], ")")

    def close(self):
        self.browser.close()


def artifacts_dir():
    return os.environ.get("GLOAM_ARTIFACTS") or tempfile.mkdtemp(prefix="gloam-browser-")


def site_dir():
    site = os.environ.get("GLOAM_SITE")
    if not site or not os.path.isfile(os.path.join(site, "index.html")):
        sys.exit("GLOAM_SITE must be the site directory (nix build .#gloam-web): no index.html in "
                 + repr(site))
    return site


def run_one(test, url=None):
    """Run `test(ctx)` on its own (what the single-test scripts' command lines do)."""
    from playwright.sync_api import sync_playwright

    with sync_playwright() as p:
        site = None
        if url is None:
            site = Site(site_dir()).__enter__()
            url = site.url
        ctx = Ctx(p, url, test.__name__, artifacts_dir())
        try:
            test(ctx)
        except Failure:
            pass
        except Exception as e:
            ctx.check(f"no exception ({type(e).__name__})", False, str(e).splitlines()[0])
        if ctx.failed:
            ctx.screenshot_all()
        ctx.close()
        if site:
            site.__exit__()
    print(f"{len(ctx.failed)} failed" if ctx.failed else "all ok")
    sys.exit(1 if ctx.failed else 0)
