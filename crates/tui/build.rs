//! Tells the game which commit it was built from, to show beside the version.
//!
//! The short hash comes from `GLOAM_REV` if that is set (the Nix build sets it, since
//! there is no repository in its sandbox), else from git, else from jj, else it is
//! "unknown".

use std::process::Command;

fn run(program: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(program).args(args).output().ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8(out.stdout).ok()?;
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_string())
}

fn main() {
    println!("cargo:rerun-if-env-changed=GLOAM_REV");
    // A jj repository kept next to git moves HEAD on every change.
    println!("cargo:rerun-if-changed=../../.git/HEAD");
    println!("cargo:rerun-if-changed=../../.git/refs/heads");

    let rev = std::env::var("GLOAM_REV")
        .ok()
        .filter(|s| !s.is_empty())
        .or_else(|| run("git", &["rev-parse", "--short=7", "HEAD"]))
        .or_else(|| {
            run(
                "jj",
                &[
                    "log",
                    "--no-graph",
                    "--ignore-working-copy",
                    "-r",
                    "@-",
                    "-T",
                    "commit_id.short(7)",
                ],
            )
        })
        .unwrap_or_else(|| "unknown".to_string());
    println!("cargo:rustc-env=GLOAM_REV={rev}");
}
