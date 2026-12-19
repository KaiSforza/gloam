# Ancient Rewards Implementation Plan

**Goal:** Replace boss relics with exclusive Ancient bargains.

**Architecture:** Keep reward rolls and ancient offers separate. Relic hooks
apply intrinsic costs once.

**Tech stack:** Rust, ratatui, Nushell.

**Spec:** [Ancient rewards][spec]

## Global constraints

One gift, two bargains. Boss gold is inclusive. Preserve the final victory choice.

## Review focus

Check owned relics, Keeper exclusivity, low max HP, single charges and library filters.

## Tasks

- [ ] Test reward ranges, offer eligibility and HP losses in `crates/core/src`.
      Run `cargo test -p gloam-core` to confirm failures.
- [ ] Update `rewards.rs`, `run.rs`, `ancient/` and `relic/` to make the
      drawback the price and remove boss drops.
- [ ] Replace boss picker tests in `crates/tui/tests/ui.rs`, remove picker
      state and rendering, then check the Ancient library filter.
- [ ] Update player docs. Run workspace tests, formatting, Clippy and table lint.

[spec]: ../specs/2026-12-18-ancient-rewards-design.md
