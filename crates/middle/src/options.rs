//! The options a player can change: how much things move, and how long explanations take.

/// One option: its name and the values it cycles through.
pub struct Setting {
    pub name: &'static str,
    pub values: &'static [&'static str],
}

/// The options, in the order they are listed.
pub const SETTINGS: [Setting; 2] = [
    Setting {
        name: "Animation",
        values: &["Off", "Fast", "Normal"],
    },
    Setting {
        name: "Explanations",
        values: &["Short", "Normal", "Long"],
    },
];

/// What each option is set to (an index into its values), and whether they are showing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Options {
    pub open: bool,
    pub at: [usize; 2],
}

impl Default for Options {
    fn default() -> Options {
        Options {
            open: false,
            at: [2, 1],
        }
    }
}

impl Options {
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
}
