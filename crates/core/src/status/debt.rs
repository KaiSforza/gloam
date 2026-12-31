use super::{Status, StatusSpec, Tone};

/// Gold owed. It does nothing during the fight; when the fight is won, the owed gold is
/// paid (see `Run::finish_combat`).
pub struct Debt;

impl StatusSpec for Debt {
    fn status(&self) -> Status {
        Status::Debt
    }
    fn name(&self) -> &'static str {
        "Debt"
    }
    fn explain(&self) -> &'static str {
        "Gold you owe. If you win this fight it is paid, first from the gold the fight \
         gives and then from your purse, never below 0. Whatever is left over is \
         forgiven. It costs nothing if you lose, and it never carries to another fight."
    }
    fn describe(&self, n: i32) -> String {
        format!(
            "You owe {n} gold. Winning this fight pays it from the fight's gold, then your \
             purse; the rest is forgiven."
        )
    }
    fn tone(&self) -> Tone {
        Tone::Gold
    }
    fn is_debuff(&self) -> bool {
        true
    }
}
