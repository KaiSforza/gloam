//! Filtering the relics and enemies in the library.

use crate::cardview::next_of;
use gloam_core::ancient::Ancient;
use gloam_core::character::Character;
use gloam_core::encounter::EncounterId;
use gloam_core::enemy::EnemyKind;
use gloam_core::relic::{Rarity, RelicId};
use gloam_core::rewards::RoomKind;

const RARITIES: [Rarity; 6] = [
    Rarity::Starter,
    Rarity::Common,
    Rarity::Uncommon,
    Rarity::Rare,
    Rarity::Boss,
    Rarity::Ancient,
];

const TIERS: [RoomKind; 3] = [RoomKind::Normal, RoomKind::Elite, RoomKind::Boss];

/// How the relics on show are narrowed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RelicView {
    /// Only this rarity, if set.
    pub rarity: Option<Rarity>,
    /// Only relics this character can get (their own and everyone's), if set.
    pub who: Option<Character>,
    /// Only relics this ancient offers, if set.
    pub ancient: Option<Ancient>,
}

impl RelicView {
    /// Step option `which` (0 rarity, 1 character, 2 ancient).
    pub fn cycle(&mut self, which: usize) {
        match which {
            0 => self.rarity = next_of(&RARITIES, self.rarity),
            1 => self.who = next_of(&Character::ALL, self.who),
            _ => self.ancient = next_of(&Ancient::ALL, self.ancient),
        }
    }

    /// The label for option `which`, and whether it narrows the list.
    pub fn label(&self, which: usize) -> (String, bool) {
        match which {
            0 => (
                format!(
                    "Rarity: {}",
                    self.rarity.map_or("All", crate::theme::relic_rarity_name)
                ),
                self.rarity.is_some(),
            ),
            1 => (
                format!("For: {}", self.who.map_or("All", |c| c.name())),
                self.who.is_some(),
            ),
            _ => (
                format!("Ancient: {}", self.ancient.map_or("All", Ancient::short)),
                self.ancient.is_some(),
            ),
        }
    }

    pub fn apply(&self) -> Vec<RelicId> {
        RelicId::ALL
            .into_iter()
            .filter(|r| self.rarity.is_none_or(|x| r.rarity() == x))
            .filter(|r| {
                self.who
                    .is_none_or(|c| r.character().is_none_or(|own| own == c))
            })
            .filter(|r| {
                self.ancient
                    .is_none_or(|a| Ancient::of_relic(*r) == Some(a))
            })
            .collect()
    }
}

/// What the enemies are ordered by.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EnemySort {
    /// The game's order.
    #[default]
    Default,
    Name,
    Hp,
}

impl EnemySort {
    const ALL: [EnemySort; 3] = [EnemySort::Default, EnemySort::Name, EnemySort::Hp];

    fn name(self) -> &'static str {
        match self {
            EnemySort::Default => "Default",
            EnemySort::Name => "Name",
            EnemySort::Hp => "HP",
        }
    }
}

/// How the enemies on show are narrowed and ordered.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EnemyView {
    /// Only enemies met in this ancient's act, if set.
    pub ancient: Option<Ancient>,
    /// Only normal enemies, elites or bosses, if set.
    pub tier: Option<RoomKind>,
    pub sort: EnemySort,
}

pub fn tier_name(tier: RoomKind) -> &'static str {
    match tier {
        RoomKind::Normal => "Normal",
        RoomKind::Elite => "Elite",
        RoomKind::Boss => "Boss",
    }
}

/// Which ancient's act an enemy is met in. What a Spore Cluster leaves behind goes with it.
pub fn enemy_home(kind: EnemyKind) -> Ancient {
    let kind = if kind == EnemyKind::Sporeling {
        EnemyKind::SporeCluster
    } else {
        kind
    };
    EncounterId::ALL
        .iter()
        .find(|e| e.enemies().contains(&kind))
        .map_or(Ancient::Lamplighter, |e| e.ancient())
}

/// A boss stands in the middle of a boss fight; an elite is in an elite fight; the rest are
/// normal enemies.
pub fn enemy_tier(kind: EnemyKind) -> RoomKind {
    let boss = EncounterId::ALL
        .iter()
        .any(|e| e.tier() == RoomKind::Boss && e.enemies()[e.enemies().len() / 2] == kind);
    if boss {
        RoomKind::Boss
    } else if EncounterId::ALL
        .iter()
        .any(|e| e.tier() == RoomKind::Elite && e.enemies().contains(&kind))
    {
        RoomKind::Elite
    } else {
        RoomKind::Normal
    }
}

impl EnemyView {
    /// Step option `which` (0 place, 1 tier, 2 sort).
    pub fn cycle(&mut self, which: usize) {
        match which {
            0 => self.ancient = next_of(&Ancient::ALL, self.ancient),
            1 => self.tier = next_of(&TIERS, self.tier),
            _ => {
                let at = EnemySort::ALL
                    .iter()
                    .position(|s| *s == self.sort)
                    .unwrap_or(0);
                self.sort = EnemySort::ALL[(at + 1) % EnemySort::ALL.len()];
            }
        }
    }

    pub fn label(&self, which: usize) -> (String, bool) {
        match which {
            0 => (
                format!("Place: {}", self.ancient.map_or("All", Ancient::place)),
                self.ancient.is_some(),
            ),
            1 => (
                format!("Tier: {}", self.tier.map_or("All", tier_name)),
                self.tier.is_some(),
            ),
            _ => (
                format!("Sort: {}", self.sort.name()),
                self.sort != EnemySort::Default,
            ),
        }
    }

    pub fn apply(&self) -> Vec<EnemyKind> {
        let mut kinds: Vec<EnemyKind> = EnemyKind::ALL
            .into_iter()
            .filter(|k| self.ancient.is_none_or(|a| enemy_home(*k) == a))
            .filter(|k| self.tier.is_none_or(|t| enemy_tier(*k) == t))
            .collect();
        match self.sort {
            EnemySort::Default => {}
            EnemySort::Name => kinds.sort_by_key(|k| k.name()),
            EnemySort::Hp => kinds.sort_by_key(|k| (k.hp_range().1, k.name())),
        }
        kinds
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_filter_shows_everything() {
        assert_eq!(RelicView::default().apply(), RelicId::ALL.to_vec());
        assert_eq!(EnemyView::default().apply(), EnemyKind::ALL.to_vec());
    }

    #[test]
    fn relics_filter_by_rarity_character_and_ancient() {
        let mut v = RelicView::default();
        v.cycle(0);
        v.cycle(0);
        assert_eq!(v.rarity, Some(Rarity::Common));
        assert!(v.apply().iter().all(|r| r.rarity() == Rarity::Common));
        v.rarity = Some(Rarity::Ancient);
        assert_eq!(v.apply().len(), 18);
        v.ancient = Some(Ancient::Gravewarden);
        let got = v.apply();
        assert_eq!(got.len(), 6);
        assert!(
            got.iter()
                .all(|r| Ancient::of_relic(*r) == Some(Ancient::Gravewarden))
        );
        // "For" keeps what the character can get, theirs and everyone's.
        let keeper = RelicView {
            who: Some(Character::Keeper),
            ..RelicView::default()
        }
        .apply();
        assert!(keeper.contains(&RelicId::SootLens) && !keeper.contains(&RelicId::PaleWick));
        assert!(keeper.contains(&RelicId::AdderFang));
    }

    #[test]
    fn cycling_goes_through_every_value_and_back_to_all() {
        let mut v = RelicView::default();
        for _ in 0..RARITIES.len() {
            v.cycle(0);
            assert!(v.rarity.is_some());
        }
        v.cycle(0);
        assert_eq!(v.rarity, None);
        let mut e = EnemyView::default();
        for _ in 0..Ancient::ALL.len() {
            e.cycle(0);
        }
        e.cycle(0);
        assert_eq!(e.ancient, None);
    }

    #[test]
    fn every_enemy_has_a_place_and_a_tier() {
        for a in Ancient::ALL {
            let here = EnemyView {
                ancient: Some(a),
                ..EnemyView::default()
            }
            .apply();
            assert!(here.len() >= 5, "{a:?}");
        }
        let total: usize = Ancient::ALL
            .into_iter()
            .map(|a| {
                EnemyView {
                    ancient: Some(a),
                    ..EnemyView::default()
                }
                .apply()
                .len()
            })
            .sum();
        assert_eq!(total, EnemyKind::ALL.len());
        assert_eq!(enemy_tier(EnemyKind::MotherMire), RoomKind::Boss);
        assert_eq!(enemy_tier(EnemyKind::Sexton), RoomKind::Boss);
        assert_eq!(enemy_tier(EnemyKind::AshenTempest), RoomKind::Boss);
        assert_eq!(enemy_tier(EnemyKind::MireLeech), RoomKind::Normal);
        assert_eq!(enemy_tier(EnemyKind::TwinBell), RoomKind::Elite);
        assert_eq!(enemy_home(EnemyKind::Sporeling), Ancient::Lamplighter);
        assert_eq!(enemy_home(EnemyKind::Pallbearer), Ancient::Gravewarden);
        assert_eq!(enemy_home(EnemyKind::Thunderhead), Ancient::Ashweather);
    }

    #[test]
    fn each_place_has_a_full_cast() {
        for a in Ancient::ALL {
            let count = |t: RoomKind| {
                EnemyView {
                    ancient: Some(a),
                    tier: Some(t),
                    ..EnemyView::default()
                }
                .apply()
                .len()
            };
            // The Spore Cluster's Sporeling is one of the Mire's.
            assert!((10..=13).contains(&count(RoomKind::Normal)), "{a:?}");
            assert_eq!(count(RoomKind::Elite), 3, "{a:?}");
            assert_eq!(count(RoomKind::Boss), 2, "{a:?}");
        }
    }

    #[test]
    fn enemies_sort_by_name_and_hp() {
        let by_name = EnemyView {
            sort: EnemySort::Name,
            ..EnemyView::default()
        }
        .apply();
        let mut names: Vec<_> = by_name.iter().map(|k| k.name()).collect();
        let sorted = {
            let mut n = names.clone();
            n.sort();
            n
        };
        assert_eq!(names, sorted);
        names.clear();
        let by_hp = EnemyView {
            sort: EnemySort::Hp,
            ..EnemyView::default()
        }
        .apply();
        assert!(
            by_hp
                .windows(2)
                .all(|w| w[0].hp_range().1 <= w[1].hp_range().1)
        );
    }
}
