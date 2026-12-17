use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
pub enum Power {
    Strength,
    Vulnerable,
    Weak,
    Poison,
    Frail,
}

#[derive(Clone, Debug, Default)]
pub struct Powers {
    pub map: std::collections::BTreeMap<Power, i32>,
}

impl Powers {
    pub fn get(&self, p: Power) -> i32 {
        *self.map.get(&p).unwrap_or(&0)
    }
    pub fn add(&mut self, p: Power, amount: i32) {
        let v = self.map.entry(p).or_insert(0);
        *v += amount;
        if *v <= 0 {
            self.map.remove(&p);
        }
    }
    pub fn remove_one(&mut self, p: Power) {
        if let Some(v) = self.map.get_mut(&p) {
            *v -= 1;
            if *v <= 0 {
                self.map.remove(&p);
            }
        }
    }
}