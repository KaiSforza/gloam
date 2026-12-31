//! The popup that shows what an upgrade changed.

/// How to move on, after "2/3  " when there is more than one card in the line.
pub fn skip_keys(at: usize, total: usize) -> String {
    let count = if total > 1 {
        format!("{at}/{total}  ")
    } else {
        String::new()
    };
    format!("{count}any key: next  Esc: skip all")
}
