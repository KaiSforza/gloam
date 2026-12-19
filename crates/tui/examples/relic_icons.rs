//! Print every relic with its icon, for scripts that show a run''s relics as icons.
//! Usage: cargo run -q -p gloam --example relic_icons

use gloam_core::relic::RelicId;

fn main() {
    for r in RelicId::ALL {
        println!("{}\t{}", r.name(), gloam_tui::icons::relic(r));
    }
}
