//! The options a player can change: how much things move, and how long explanations take.

/// One option: its name and the values it cycles through.
pub struct Setting {
    pub name: &'static str,
    pub values: &'static [&'static str],
}

/// The options, in the order they are listed.
pub const SETTINGS: [Setting; SETTING_COUNT] = [
    Setting {
        name: "Animation",
        values: &["Off", "Fast", "Normal"],
    },
    Setting {
        name: "Explanations",
        values: &["Short", "Normal", "Long"],
    },
    Setting {
        name: "Confirm choices",
        values: &["Off", "On"],
    },
    Setting {
        name: "Scrolling",
        values: &["Smooth", "Rows"],
    },
];

/// How many options there are.
pub const SETTING_COUNT: usize = 4;

/// The place of "Confirm choices" in [`SETTINGS`].
pub const CONFIRM_CARDS: usize = 2;

/// The place of "Scrolling" in [`SETTINGS`].
pub const SCROLLING: usize = 3;

/// What each option is set to (an index into its values), and whether they are showing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Options {
    pub open: bool,
    pub at: [usize; SETTING_COUNT],
}

impl Default for Options {
    fn default() -> Options {
        Options {
            open: false,
            at: [2, 1, 0, 0],
        }
    }
}

impl Options {
    /// Whether every playable card waits for a confirmation before it is played.
    pub fn confirm_cards(&self) -> bool {
        self.at[CONFIRM_CARDS] == 1
    }

    /// Whether card grids scroll by text rows (the default) rather than a whole row of cards
    /// at a time.
    pub fn scroll_smooth(&self) -> bool {
        self.at[SCROLLING] == 0
    }

    /// The value of option `i`, in words.
    pub fn value(&self, i: usize) -> &'static str {
        SETTINGS[i].values[self.at[i]]
    }

    /// Move option `i` to its next value, from the last round to the first.
    pub fn step(&mut self, i: usize) {
        if let Some(s) = SETTINGS.get(i) {
            self.at[i] = (self.at[i] + 1) % s.values.len();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_option_cycles_through_its_values() {
        let mut o = Options::default();
        assert_eq!(o.value(0), "Normal");
        o.step(0);
        assert_eq!(o.value(0), "Off");
        o.step(1);
        assert_eq!(o.value(1), "Long");
        o.step(7);
    }

    #[test]
    fn confirm_cards_starts_off_and_toggles() {
        let mut o = Options::default();
        assert_eq!(SETTINGS[CONFIRM_CARDS].name, "Confirm choices");
        assert_eq!(o.value(CONFIRM_CARDS), "Off");
        assert!(!o.confirm_cards());
        o.step(CONFIRM_CARDS);
        assert_eq!(o.value(CONFIRM_CARDS), "On");
        assert!(o.confirm_cards());
        o.step(CONFIRM_CARDS);
        assert!(!o.confirm_cards());
    }

    #[test]
    fn scrolling_starts_smooth_and_toggles_to_rows() {
        let mut o = Options::default();
        assert_eq!(SETTINGS[SCROLLING].name, "Scrolling");
        assert_eq!(SETTINGS[SCROLLING].values, ["Smooth", "Rows"]);
        assert_eq!(o.value(SCROLLING), "Smooth");
        assert!(o.scroll_smooth());
        o.step(SCROLLING);
        assert_eq!(o.value(SCROLLING), "Rows");
        assert!(!o.scroll_smooth());
        o.step(SCROLLING);
        assert!(o.scroll_smooth());
        assert_eq!(o.at.len(), SETTINGS.len());
    }
}
