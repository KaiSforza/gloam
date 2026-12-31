//! The library's side filters: check boxes with three states, and the lists they narrow.
//!
//! A box is off (it does nothing), in (only things with a ticked value stay) or out (things
//! with that value go). Boxes of one group combine as "any of the ins, none of the outs"; the
//! groups combine with each other (all must hold). A sort is a group of radio buttons.

use crate::cards::{CardSort, KINDS, RARITIES as CARD_RARITIES, kind_label, rarity_label};
use gloam_core::ancient::Ancient;
use gloam_core::card::CardRef;
use gloam_core::character::Character;
use gloam_core::encounter::EncounterId;
use gloam_core::enemy::EnemyKind;
use gloam_core::incense::{IncenseId, Reach};
use gloam_core::keyword::Keyword;
use gloam_core::relic::{Rarity, RelicId};
use gloam_core::rewards::RoomKind;
use gloam_core::status::Status;

const RARITIES: [Rarity; 5] = [
    Rarity::Starter,
    Rarity::Common,
    Rarity::Uncommon,
    Rarity::Rare,
    Rarity::Ancient,
];

const TIERS: [RoomKind; 3] = [RoomKind::Normal, RoomKind::Elite, RoomKind::Boss];

/// What one check box says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    /// No opinion.
    Off,
    /// Keep only things that have this (or another ticked value).
    In,
    /// Drop things that have this.
    Out,
}

/// The marks of one group of boxes (at most 32).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Marks {
    ins: u32,
    outs: u32,
}

impl Marks {
    pub fn get(&self, i: usize) -> Mark {
        let bit = 1u32 << i;
        if self.ins & bit != 0 {
            Mark::In
        } else if self.outs & bit != 0 {
            Mark::Out
        } else {
            Mark::Off
        }
    }

    /// Off, then in, then out, then off again.
    pub fn cycle(&mut self, i: usize) {
        let bit = 1u32 << i;
        match self.get(i) {
            Mark::Off => self.ins |= bit,
            Mark::In => {
                self.ins &= !bit;
                self.outs |= bit;
            }
            Mark::Out => self.outs &= !bit,
        }
    }

    pub fn clear(&mut self) {
        *self = Marks::default();
    }

    pub fn is_active(&self) -> bool {
        self.ins | self.outs != 0
    }

    /// Whether a thing whose value is box `i` stays.
    pub fn allows(&self, i: usize) -> bool {
        let bit = 1u32 << i;
        (self.ins == 0 || self.ins & bit != 0) && self.outs & bit == 0
    }
}

/// A titled group of boxes (or radio buttons) in the filter column.
pub struct Group {
    pub title: &'static str,
    pub labels: Vec<String>,
    /// One choice among several (a sort), not boxes.
    pub radio: bool,
}

/// What a tab offers in its filter column.
pub trait Filters {
    fn groups(&self) -> Vec<Group>;
    /// The state of item `item` of group `group`. A radio button is `In` when chosen.
    fn mark(&self, group: usize, item: usize) -> Mark;
    /// Press an item: step a box, or choose a radio button.
    fn press(&mut self, group: usize, item: usize);
    /// Put every box back to off. A sort stays.
    fn clear(&mut self);
}

/// Every pressable item of `groups` in order, as (group, item).
pub fn items(groups: &[Group]) -> Vec<(usize, usize)> {
    groups
        .iter()
        .enumerate()
        .flat_map(|(g, grp)| (0..grp.labels.len()).map(move |i| (g, i)))
        .collect()
}

/// The group that names a thing's value, for a group of marks.
fn index_of<T: PartialEq>(all: &[T], value: &T) -> usize {
    all.iter().position(|x| x == value).unwrap_or(0)
}

fn labels<T: Copy>(all: &[T], name: impl Fn(T) -> &'static str) -> Vec<String> {
    all.iter().map(|x| name(*x).to_string()).collect()
}

fn character_labels(extra: &str) -> Vec<String> {
    let mut v = labels(&Character::ALL, |c| c.name());
    v.push(extra.to_string());
    v
}

/// The box for a thing that belongs to a character, or to everyone (the last box).
fn character_index(owner: Option<Character>) -> usize {
    owner.map_or(Character::ALL.len(), |c| index_of(&Character::ALL, &c))
}

// ---- cards ---------------------------------------------------------------

/// How the library's cards are narrowed and ordered.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CardFilter {
    pub sort: CardSort,
    pub kind: Marks,
    pub rarity: Marks,
    pub who: Marks,
}

impl Filters for CardFilter {
    fn groups(&self) -> Vec<Group> {
        vec![
            Group {
                title: "Sort",
                labels: CardSort::ALL.iter().map(|s| s.name().to_string()).collect(),
                radio: true,
            },
            Group {
                title: "Type",
                labels: labels(&KINDS, kind_label),
                radio: false,
            },
            Group {
                title: "Rarity",
                labels: labels(&CARD_RARITIES, rarity_label),
                radio: false,
            },
            Group {
                title: "Character",
                labels: character_labels("Neutral"),
                radio: false,
            },
        ]
    }

    fn mark(&self, group: usize, item: usize) -> Mark {
        match group {
            0 if CardSort::ALL[item] == self.sort => Mark::In,
            0 => Mark::Off,
            1 => self.kind.get(item),
            2 => self.rarity.get(item),
            _ => self.who.get(item),
        }
    }

    fn press(&mut self, group: usize, item: usize) {
        match group {
            0 => self.sort = CardSort::ALL[item],
            1 => self.kind.cycle(item),
            2 => self.rarity.cycle(item),
            _ => self.who.cycle(item),
        }
    }

    fn clear(&mut self) {
        self.kind.clear();
        self.rarity.clear();
        self.who.clear();
    }
}

impl CardFilter {
    /// Every card of the game, in its plain or upgraded form, filtered and sorted.
    pub fn list(&self, upgraded: bool) -> Vec<CardRef> {
        self.apply(
            gloam_core::card::CardId::ALL
                .iter()
                .map(|&id| CardRef {
                    id,
                    upgraded,
                    innate: false,
                })
                .collect(),
        )
    }

    /// Keep what the boxes allow, in the chosen order (equal cards keep their order).
    pub fn apply(&self, cards: Vec<CardRef>) -> Vec<CardRef> {
        let kept = cards
            .into_iter()
            .filter(|c| self.kind.allows(index_of(&KINDS, &c.def().kind)))
            .filter(|c| self.rarity.allows(index_of(&CARD_RARITIES, &c.id.rarity())))
            .filter(|c| self.who.allows(character_index(c.id.character())))
            .collect();
        // The deck viewer's sorting does the ordering.
        crate::cards::CardView {
            sort: self.sort,
            ..Default::default()
        }
        .apply(kept)
    }
}

// ---- relics --------------------------------------------------------------

/// Which relics the library shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RelicFilter {
    pub rarity: Marks,
    /// Whose relic it is: a character's own, or everyone's (the last box).
    pub who: Marks,
    /// Which ancient offers it: one of the three, or none (the last box).
    pub ancient: Marks,
}

impl Filters for RelicFilter {
    fn groups(&self) -> Vec<Group> {
        let mut ancients = labels(&Ancient::ALL, Ancient::short);
        ancients.push("Nobody".to_string());
        vec![
            Group {
                title: "Rarity",
                labels: labels(&RARITIES, relic_rarity_name),
                radio: false,
            },
            Group {
                title: "Belongs to",
                labels: character_labels("Everyone"),
                radio: false,
            },
            Group {
                title: "Offered by",
                labels: ancients,
                radio: false,
            },
        ]
    }

    fn mark(&self, group: usize, item: usize) -> Mark {
        match group {
            0 => self.rarity.get(item),
            1 => self.who.get(item),
            _ => self.ancient.get(item),
        }
    }

    fn press(&mut self, group: usize, item: usize) {
        match group {
            0 => self.rarity.cycle(item),
            1 => self.who.cycle(item),
            _ => self.ancient.cycle(item),
        }
    }

    fn clear(&mut self) {
        *self = RelicFilter::default();
    }
}

impl RelicFilter {
    pub fn apply(&self) -> Vec<RelicId> {
        RelicId::ALL
            .into_iter()
            .filter(|r| self.rarity.allows(index_of(&RARITIES, &r.rarity())))
            .filter(|r| self.who.allows(character_index(r.character())))
            .filter(|r| {
                self.ancient.allows(
                    Ancient::of_relic(*r)
                        .map_or(Ancient::ALL.len(), |a| index_of(&Ancient::ALL, &a)),
                )
            })
            .collect()
    }
}

// ---- enemies -------------------------------------------------------------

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

pub fn relic_rarity_name(rarity: Rarity) -> &'static str {
    match rarity {
        Rarity::Starter => "Starter",
        Rarity::Common => "Common",
        Rarity::Uncommon => "Uncommon",
        Rarity::Rare => "Rare",
        Rarity::Ancient => "Ancient",
    }
}

pub fn tier_name(tier: RoomKind) -> &'static str {
    match tier {
        RoomKind::Normal => "Normal",
        RoomKind::Elite => "Elite",
        RoomKind::Boss => "Boss",
    }
}

/// How the library's enemies are narrowed and ordered.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EnemyFilter {
    pub sort: EnemySort,
    /// The ancient whose act they are met in.
    pub place: Marks,
    /// Normal enemies, elites or bosses.
    pub tier: Marks,
}

impl Filters for EnemyFilter {
    fn groups(&self) -> Vec<Group> {
        vec![
            Group {
                title: "Sort",
                labels: EnemySort::ALL
                    .iter()
                    .map(|s| s.name().to_string())
                    .collect(),
                radio: true,
            },
            Group {
                title: "Place",
                labels: labels(&Ancient::ALL, Ancient::place),
                radio: false,
            },
            Group {
                title: "Tier",
                labels: labels(&TIERS, tier_name),
                radio: false,
            },
        ]
    }

    fn mark(&self, group: usize, item: usize) -> Mark {
        match group {
            0 if EnemySort::ALL[item] == self.sort => Mark::In,
            0 => Mark::Off,
            1 => self.place.get(item),
            _ => self.tier.get(item),
        }
    }

    fn press(&mut self, group: usize, item: usize) {
        match group {
            0 => self.sort = EnemySort::ALL[item],
            1 => self.place.cycle(item),
            _ => self.tier.cycle(item),
        }
    }

    fn clear(&mut self) {
        self.place.clear();
        self.tier.clear();
    }
}

impl EnemyFilter {
    pub fn apply(&self) -> Vec<EnemyKind> {
        let mut kinds: Vec<EnemyKind> = EnemyKind::ALL
            .into_iter()
            .filter(|k| self.place.allows(index_of(&Ancient::ALL, &k.home())))
            .filter(|k| self.tier.allows(index_of(&TIERS, &k.tier())))
            .collect();
        match self.sort {
            EnemySort::Default => {}
            EnemySort::Name => kinds.sort_by_key(|k| k.name()),
            EnemySort::Hp => kinds.sort_by_key(|k| (k.hp_range().1, k.name())),
        }
        kinds
    }
}

// ---- encounters ----------------------------------------------------------

/// Which encounters (the groups of enemies a room holds) the library shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EncounterFilter {
    /// The ancient whose act they are met in.
    pub place: Marks,
    /// Normal fights, elites or bosses.
    pub tier: Marks,
}

impl Filters for EncounterFilter {
    fn groups(&self) -> Vec<Group> {
        vec![
            Group {
                title: "Place",
                labels: labels(&Ancient::ALL, Ancient::place),
                radio: false,
            },
            Group {
                title: "Tier",
                labels: labels(&TIERS, tier_name),
                radio: false,
            },
        ]
    }

    fn mark(&self, group: usize, item: usize) -> Mark {
        match group {
            0 => self.place.get(item),
            _ => self.tier.get(item),
        }
    }

    fn press(&mut self, group: usize, item: usize) {
        match group {
            0 => self.place.cycle(item),
            _ => self.tier.cycle(item),
        }
    }

    fn clear(&mut self) {
        *self = EncounterFilter::default();
    }
}

impl EncounterFilter {
    pub fn apply(&self) -> Vec<EncounterId> {
        EncounterId::ALL
            .into_iter()
            .filter(|e| self.place.allows(index_of(&Ancient::ALL, &e.ancient())))
            .filter(|e| self.tier.allows(index_of(&TIERS, &e.tier())))
            .collect()
    }
}

// ---- incense -------------------------------------------------------------

const REACHES: [Reach; 6] = [
    Reach::Yourself,
    Reach::AllEnemies,
    Reach::AllAllies,
    Reach::AllUnits,
    Reach::Enemy,
    Reach::Ally,
];

/// Who an incense reaches, in words.
pub fn reach_name(reach: Reach) -> &'static str {
    match reach {
        Reach::Yourself => "You",
        Reach::AllEnemies => "All enemies",
        Reach::AllAllies => "Your side",
        Reach::AllUnits => "Everyone",
        Reach::Enemy => "One enemy",
        Reach::Ally => "Mush",
    }
}

/// Which incense the library shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IncenseFilter {
    /// Who it reaches when it is used. The thrown ones are aimed at one thing.
    pub reach: Marks,
    /// Whose it is: a character's own, or everyone's (the last box).
    pub who: Marks,
}

impl Filters for IncenseFilter {
    fn groups(&self) -> Vec<Group> {
        vec![
            Group {
                title: "Reaches",
                labels: labels(&REACHES, reach_name),
                radio: false,
            },
            Group {
                title: "Belongs to",
                labels: character_labels("Everyone"),
                radio: false,
            },
        ]
    }

    fn mark(&self, group: usize, item: usize) -> Mark {
        match group {
            0 => self.reach.get(item),
            _ => self.who.get(item),
        }
    }

    fn press(&mut self, group: usize, item: usize) {
        match group {
            0 => self.reach.cycle(item),
            _ => self.who.cycle(item),
        }
    }

    fn clear(&mut self) {
        *self = IncenseFilter::default();
    }
}

impl IncenseFilter {
    pub fn apply(&self) -> Vec<IncenseId> {
        IncenseId::ALL
            .into_iter()
            .filter(|i| self.reach.allows(index_of(&REACHES, &i.reach())))
            .filter(|i| self.who.allows(character_index(i.character())))
            .collect()
    }
}

// ---- effects -------------------------------------------------------------

/// What an entry of the Effects tab is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EffectItem {
    /// A status a creature can carry.
    Status(Status),
    /// A word of card text that is not a status: Exhaust, Grow, Block.
    Word(Keyword),
}

/// What kind of effect it is, for the filter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EffectKind {
    Buff,
    Debuff,
    /// What a Power card leaves running.
    PowerCard,
    CardWord,
}

const EFFECT_KINDS: [EffectKind; 4] = [
    EffectKind::Buff,
    EffectKind::Debuff,
    EffectKind::PowerCard,
    EffectKind::CardWord,
];

pub fn effect_kind_name(kind: EffectKind) -> &'static str {
    match kind {
        EffectKind::Buff => "Buff",
        EffectKind::Debuff => "Debuff",
        EffectKind::PowerCard => "Power card",
        EffectKind::CardWord => "Card word",
    }
}

impl EffectItem {
    /// Every status, then every card word that no status already explains.
    pub fn all() -> Vec<EffectItem> {
        Status::ALL
            .into_iter()
            .map(EffectItem::Status)
            .chain(
                Keyword::ALL
                    .into_iter()
                    .filter(|k| {
                        !Status::ALL
                            .into_iter()
                            .any(|s| Keyword::of_status(s) == Some(*k))
                    })
                    .map(EffectItem::Word),
            )
            .collect()
    }

    pub fn name(self) -> &'static str {
        match self {
            EffectItem::Status(s) => s.name(),
            // The status called Power is the attack buff; this is the card type.
            EffectItem::Word(Keyword::Power) => "Power cards",
            EffectItem::Word(k) => k.name(),
        }
    }

    pub fn explain(self) -> &'static str {
        match self {
            EffectItem::Status(s) => s.explain(),
            EffectItem::Word(k) => k.explain(),
        }
    }

    pub fn kind(self) -> EffectKind {
        match self {
            EffectItem::Status(s) if s.is_debuff() => EffectKind::Debuff,
            EffectItem::Status(s) if s.is_power() => EffectKind::PowerCard,
            EffectItem::Status(_) => EffectKind::Buff,
            EffectItem::Word(_) => EffectKind::CardWord,
        }
    }
}

/// Which statuses and card words the library shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EffectFilter {
    pub kind: Marks,
}

impl Filters for EffectFilter {
    fn groups(&self) -> Vec<Group> {
        vec![Group {
            title: "Kind",
            labels: labels(&EFFECT_KINDS, effect_kind_name),
            radio: false,
        }]
    }

    fn mark(&self, _group: usize, item: usize) -> Mark {
        self.kind.get(item)
    }

    fn press(&mut self, _group: usize, item: usize) {
        self.kind.cycle(item);
    }

    fn clear(&mut self) {
        self.kind.clear();
    }
}

impl EffectFilter {
    pub fn apply(&self) -> Vec<EffectItem> {
        EffectItem::all()
            .into_iter()
            .filter(|e| self.kind.allows(index_of(&EFFECT_KINDS, &e.kind())))
            .collect()
    }
}

#[cfg(test)]
mod tests;
