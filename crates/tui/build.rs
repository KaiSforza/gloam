//! Tells the game which commit it was built from, to show beside the version.
//!
//! The short hash comes from `GLOAM_REV` if that is set (the Nix build sets it, since
//! there is no repository in its sandbox); otherwise the build is stamped "dev". The
//! repository is not asked: that made every head move rebuild the game.

fn main() {
    println!("cargo:rerun-if-env-changed=GLOAM_REV");
    let rev = std::env::var("GLOAM_REV")
        .ok()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "dev".to_string());
    println!("cargo:rustc-env=GLOAM_REV={rev}");
}
