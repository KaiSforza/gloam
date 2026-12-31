//! The browser tests: the built site in a real browser (Playwright's Chromium), one cargo
//! test each. They are `#[ignore]`d, so `cargo test` never needs a browser or nix:
//!
//! ```sh
//! cargo test -p gloam-browser-tests -- --ignored            # all of them
//! cargo test -p gloam-browser-tests keys -- --ignored       # one
//! ```
//!
//! Each runs `scripts/browser_tests.py <name>` (the same script `nix flake check` runs) and
//! fails with its output if it fails. What it needs, found in this order:
//!
//! - the python and browsers: `GLOAM_PYTHON` (a python with `playwright`; Playwright's
//!   browsers come from `PLAYWRIGHT_BROWSERS_PATH`), else `nix run .#gloam-browser-tests`,
//!   which has both, from the repository root;
//! - the site: `GLOAM_SITE` (the output of `nix build .#gloam-web`); if unset, with
//!   `GLOAM_PYTHON` the test builds it with `nix build .#gloam-web --print-out-paths`, and
//!   `nix run` uses the flake's own.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

fn root() -> &'static Path {
    Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
}

fn env(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.is_empty())
}

/// `GLOAM_SITE`, or the site `nix build .#gloam-web` makes (once for all the tests).
fn site() -> Result<PathBuf, String> {
    static SITE: OnceLock<Result<PathBuf, String>> = OnceLock::new();
    SITE.get_or_init(|| {
        if let Some(site) = env("GLOAM_SITE") {
            return Ok(PathBuf::from(site));
        }
        eprintln!("GLOAM_SITE is not set: building the site with `nix build .#gloam-web`");
        let out = Command::new("nix")
            .args(["build", ".#gloam-web", "--print-out-paths", "--no-link"])
            .current_dir(root())
            .output()
            .map_err(|e| {
                format!("GLOAM_SITE is not set and `nix build .#gloam-web` did not start: {e}")
            })?;
        if !out.status.success() {
            return Err(format!(
                "GLOAM_SITE is not set and `nix build .#gloam-web` failed:\n{}",
                String::from_utf8_lossy(&out.stderr)
            ));
        }
        Ok(PathBuf::from(String::from_utf8_lossy(&out.stdout).trim()))
    })
    .clone()
}

fn browser_test(name: &str) {
    let mut command;
    if let Some(python) = env("GLOAM_PYTHON") {
        let site = site().unwrap_or_else(|e| panic!("{e}"));
        command = Command::new(python);
        command
            .args(["-I", "scripts/browser_tests.py", name])
            .env("GLOAM_SITE", site);
    } else {
        // The flake's python, browsers and (unless GLOAM_SITE says otherwise) site.
        command = Command::new("nix");
        command.args(["run", ".#gloam-browser-tests", "--", name]);
    }
    let out = command
        .current_dir(root())
        .output()
        .unwrap_or_else(|e| panic!("could not start the browser test runner ({command:?}): {e}"));
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        out.status.success(),
        "browser test {name:?} failed ({:?}); its output:\n{text}",
        out.status.code()
    );
    println!("{text}");
}

macro_rules! browser_tests {
    ($($name:ident),*) => {$(
        #[test]
        #[ignore = "needs a browser: run with --ignored (see docs/web.md)"]
        fn $name() {
            browser_test(stringify!($name));
        }
    )*};
}

// One per test of scripts/browser_tests.py (`browser_tests.py --list`).
browser_tests!(smoke, dom, webgl, pwa, keys, persist);
