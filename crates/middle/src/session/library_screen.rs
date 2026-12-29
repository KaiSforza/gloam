//! The library screen: which tab is open, what the filters keep, which entry is looked at, and
//! the words each tab shows for it.

use super::Session;
use crate::command::Command;
use crate::event::GameEvent;
use crate::library::{
    self, CardFilter, EffectFilter, EffectItem, EffectKind, EnemyFilter, Filters, IncenseFilter,
    Mark, RelicFilter, effect_kind_name, reach_name, relic_rarity_name, tier_name,
};
use crate::tone::{Tone, kind_tone};
use gloam_core::ancient::{Ancient, Boon, Cost, Gain, Tier};
use gloam_core::card::CardRef;
use gloam_core::character::Character;
use gloam_core::effect::Effect;
use gloam_core::encounter::EncounterId;
use gloam_core::enemy::EnemyKind;
use gloam_core::incense::IncenseId;
use gloam_core::relic::{Drawback, Rarity, RelicId};
use gloam_core::rewards::RoomKind;

/// The tabs of the library.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LibTab {
    Cards,
    Relics,
    Enemies,
    Ancients,
    Characters,
    Incense,
    Effects,
}

impl LibTab {
    pub const ALL: [LibTab; 7] = [
        LibTab::Cards,
        LibTab::Relics,
        LibTab::Enemies,
        LibTab::Ancients,
        LibTab::Characters,
        LibTab::Incense,
        LibTab::Effects,
    ];

    pub fn name(self) -> &'static str {
        match self {
            LibTab::Cards => "Cards",
            LibTab::Relics => "Relics",
            LibTab::Enemies => "Enemies",
            LibTab::Ancients => "Ancients",
            LibTab::Characters => "Characters",
            LibTab::Incense => "Incense",
            LibTab::Effects => "Effects",
        }
    }

    /// How many things the tab holds, before any filter.
    pub fn len(self) -> usize {
        match self {
            LibTab::Cards => gloam_core::card::CardId::ALL.len(),
            LibTab::Relics => RelicId::ALL.len(),
            LibTab::Enemies => EnemyKind::ALL.len(),
            LibTab::Ancients => Ancient::ALL.len(),
            LibTab::Characters => Character::ALL.len(),
            LibTab::Incense => IncenseId::ALL.len(),
            LibTab::Effects => EffectItem::all().len(),
        }
    }

    pub fn is_empty(self) -> bool {
        self.len() == 0
    }
}

/// Which part of the library the keys act on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LibFocus {
    #[default]
    List,
    Filters,
}

/// What the library screen is showing.
#[derive(Clone, Copy, Debug)]
pub struct LibraryScreen {
    pub tab: LibTab,
    /// The entry looked at (an index into what the tab lists after the filters).
    pub cursor: usize,
    /// The first row of the card grid shown.
    pub scroll: usize,
    /// Cards are shown in their upgraded form.
    pub upgraded: bool,
    pub cards: CardFilter,
    pub relics: RelicFilter,
    pub enemies: EnemyFilter,
    pub incense: IncenseFilter,
    pub effects: EffectFilter,
    /// Whether the keys move in the list or in the filter column.
    pub focus: LibFocus,
    /// The highlighted item of the filter column (an index into [`library::items`]).
    pub filter_cursor: usize,
}

impl Default for LibraryScreen {
    fn default() -> Self {
        LibraryScreen {
            tab: LibTab::Cards,
            cursor: 0,
            scroll: 0,
            upgraded: false,
            cards: CardFilter::default(),
            relics: RelicFilter::default(),
            enemies: EnemyFilter::default(),
            incense: IncenseFilter::default(),
            effects: EffectFilter::default(),
            focus: LibFocus::List,
            filter_cursor: 0,
        }
    }
}

/// One entry of the open tab's list.
#[derive(Clone, Debug)]
pub struct LibRow {
    pub title: String,
    /// The smaller text beside the title (rarity, HP, the act).
    pub sub: String,
    pub tone: Tone,
    /// The card, for the cards tab.
    pub card: Option<CardRef>,
    /// A one-character badge, if the entry has one.
    pub mark: Option<char>,
}

/// One row of the filter column: a group's title, or an item in it.
#[derive(Clone, Debug)]
pub struct FilterRow {
    /// The group's title, or the item's label.
    pub label: String,
    /// The box as ASCII: "( )" "(*)" for a radio button, "[ ]" "[x]" "[-]" (off, in, out).
    pub value: String,
    /// A group title: not pressable.
    pub group: bool,
    pub mark: Mark,
    /// A radio button (a sort) rather than a box.
    pub radio: bool,
    /// What [`Command::LibraryFilter`] takes for this row (`None` for a title).
    pub index: Option<usize>,
}

/// One line of an entry's detail.
#[derive(Clone, Debug)]
pub struct DetailLine {
    /// Blank text is spacing.
    pub text: String,
    pub tone: Tone,
    pub bold: bool,
}

/// The words about the entry looked at.
#[derive(Clone, Debug)]
pub struct LibDetail {
    pub title: String,
    pub tone: Tone,
    pub lines: Vec<DetailLine>,
}

fn line(text: impl Into<String>, tone: Tone, bold: bool) -> DetailLine {
    DetailLine {
        text: text.into(),
        tone,
        bold,
    }
}

fn gap() -> DetailLine {
    line("", Tone::Text, false)
}

fn relic_tone(rarity: Rarity) -> Tone {
    match rarity {
        Rarity::Starter => Tone::Dim,
        Rarity::Common => Tone::Common,
        Rarity::Uncommon => Tone::Uncommon,
        Rarity::Rare => Tone::Gold,
        Rarity::Ancient => Tone::Accent,
    }
}

fn effect_tone(kind: EffectKind) -> Tone {
    match kind {
        EffectKind::Debuff => Tone::Bad,
        EffectKind::Buff => Tone::Good,
        EffectKind::PowerCard => Tone::Power,
        EffectKind::CardWord => Tone::Accent,
    }
}

/// What an enemy's effect does, in words.
pub fn action_text(effect: Effect) -> String {
    match effect {
        Effect::Damage { amount, hits } if hits > 1 => {
            format!("Deal {amount} damage {hits} times")
        }
        Effect::Damage { amount, .. } => format!("Deal {amount} damage"),
        Effect::Block(n) => format!("Gain {n} Block"),
        Effect::Apply { status, amount } => {
            format!("Apply {amount} {} to you", status.name())
        }
        Effect::ApplySelf { status, amount } => format!("Gain {amount} {}", status.name()),
        Effect::ApplyAllies { status, amount } => {
            format!("Allies gain {amount} {}", status.name())
        }
        Effect::AddToDiscard { card, count } => {
            let name = card.def().name;
            if count == 1 {
                format!("Add a {name} to your discard pile")
            } else {
                format!("Add {count} {name}s to your discard pile")
            }
        }
        Effect::Custom(custom, arg) => (custom.text)(arg),
        other => format!("{other:?}"),
    }
}

/// Where an enemy shows up, as "Leech Pair (fight)" and so on.
pub fn found_in(kind: EnemyKind) -> Vec<String> {
    EncounterId::ALL
        .iter()
        .filter(|id| id.enemies().contains(&kind))
        .map(|id| {
            let what = match id.tier() {
                RoomKind::Normal => "fight",
                RoomKind::Elite => "elite",
                RoomKind::Boss => "boss",
            };
            format!("{} ({what})", id.name())
        })
        .collect()
}

/// What a bargain takes, without a run to measure it against.
pub fn cost_text(cost: Cost) -> String {
    match cost {
        Cost::Gold(n) => format!("{n} gold"),
        Cost::HpPercent(p) => format!("{p}% HP"),
        Cost::MaxHpPercent(p) => format!("{p}% max HP"),
    }
}

/// One thing an ancient offers, in the parts a screen can colour apart.
#[derive(Clone, Debug)]
pub struct BoonParts {
    /// The relic it gives, if it gives one (for a screen to draw its icon).
    pub relic: Option<RelicId>,
    pub name: String,
    /// What it does (empty when the name says it).
    pub what: String,
    /// What the ancient takes for it, as "(30 gold)".
    pub cost: Option<String>,
    /// What the relic itself takes, as "(7 max HP)" or its own words.
    pub price: Option<String>,
}

/// The parts of one thing an ancient offers.
pub fn boon_parts(boon: Boon) -> BoonParts {
    let (relic, name, what, price) = match boon.gain {
        Gain::Relic(r) => {
            let (what, price) = r.split_description();
            // A max HP price reads like the ancients' own, in brackets; any other is the
            // relic's own words.
            let price = match r.def().drawback() {
                Some(Drawback::MaxHp(n)) => Some(format!("({n} max HP)")),
                _ => price.map(str::to_string),
            };
            (Some(r), r.name().to_string(), what.to_string(), price)
        }
        _ => (None, boon.name(), String::new(), None),
    };
    BoonParts {
        relic,
        name,
        what,
        cost: boon.cost.map(|c| format!("({})", cost_text(c))),
        price,
    }
}

/// One thing an ancient offers: its name, what it does, and what it takes.
pub fn boon_line(boon: Boon) -> String {
    let p = boon_parts(boon);
    let mut text = format!("  {}", p.name);
    if !p.what.is_empty() {
        text.push_str(&format!("  {}", p.what));
    }
    if let Some(cost) = p.cost {
        text.push_str(&format!("  {cost}"));
    }
    if let Some(price) = p.price {
        text.push_str(&format!(" {price}"));
    }
    text
}

impl LibraryScreen {
    /// Cards across in the card grid, for keeping its scroll in step.
    pub const CARD_COLS: usize = 5;
    /// Rows of cards the grid shows at once.
    pub const CARD_ROWS: usize = 2;

    /// The open tab's filters, if it has any.
    pub fn filters(&self) -> Option<&dyn Filters> {
        match self.tab {
            LibTab::Cards => Some(&self.cards),
            LibTab::Relics => Some(&self.relics),
            LibTab::Enemies => Some(&self.enemies),
            LibTab::Incense => Some(&self.incense),
            LibTab::Effects => Some(&self.effects),
            LibTab::Ancients | LibTab::Characters => None,
        }
    }

    fn filters_mut(&mut self) -> Option<&mut dyn Filters> {
        match self.tab {
            LibTab::Cards => Some(&mut self.cards),
            LibTab::Relics => Some(&mut self.relics),
            LibTab::Enemies => Some(&mut self.enemies),
            LibTab::Incense => Some(&mut self.incense),
            LibTab::Effects => Some(&mut self.effects),
            LibTab::Ancients | LibTab::Characters => None,
        }
    }

    fn top(&mut self) {
        self.cursor = 0;
        self.scroll = 0;
    }
}

impl Session {
    /// How many entries the open tab lists, after the filters.
    pub fn library_len(&self) -> usize {
        let l = &self.library;
        match l.tab {
            LibTab::Cards => l.cards.list(l.upgraded).len(),
            LibTab::Relics => l.relics.apply().len(),
            LibTab::Enemies => l.enemies.apply().len(),
            LibTab::Incense => l.incense.apply().len(),
            LibTab::Effects => l.effects.apply().len(),
            LibTab::Ancients | LibTab::Characters => l.tab.len(),
        }
    }

    /// The entries of the open tab, filtered and in order.
    pub fn library_rows(&self) -> Vec<LibRow> {
        let l = &self.library;
        let row = |title: String, sub: String, tone: Tone| LibRow {
            title,
            sub,
            tone,
            card: None,
            mark: None,
        };
        match l.tab {
            LibTab::Cards => l
                .cards
                .list(l.upgraded)
                .into_iter()
                .map(|c| {
                    let def = c.def();
                    LibRow {
                        card: Some(c),
                        ..row(
                            def.display_name(),
                            format!("[{}]", def.cost_label()),
                            kind_tone(def.kind),
                        )
                    }
                })
                .collect(),
            LibTab::Relics => l
                .relics
                .apply()
                .into_iter()
                .map(|r| {
                    row(
                        r.name().to_string(),
                        relic_rarity_name(r.rarity()).to_string(),
                        relic_tone(r.rarity()),
                    )
                })
                .collect(),
            LibTab::Enemies => l
                .enemies
                .apply()
                .into_iter()
                .map(|k| {
                    let (lo, hi) = k.hp_range();
                    row(k.name().to_string(), format!("HP {lo}-{hi}"), Tone::Text)
                })
                .collect(),
            LibTab::Ancients => Ancient::ALL
                .iter()
                .enumerate()
                .map(|(i, a)| row(a.name().to_string(), format!("Act {}", i + 1), Tone::Text))
                .collect(),
            LibTab::Characters => Character::ALL
                .iter()
                .map(|c| {
                    row(
                        c.name().to_string(),
                        format!("HP {}", c.spec().starting_hp()),
                        Tone::Text,
                    )
                })
                .collect(),
            LibTab::Incense => l
                .incense
                .apply()
                .into_iter()
                .map(|i| {
                    row(
                        i.name().to_string(),
                        i.verb().to_string(),
                        Tone::IncenseOf(i),
                    )
                })
                .collect(),
            LibTab::Effects => l
                .effects
                .apply()
                .into_iter()
                .map(|e| {
                    let tone = match e {
                        EffectItem::Status(s) if s.is_debuff() => Tone::Bad,
                        EffectItem::Status(_) => Tone::Good,
                        EffectItem::Word(_) => Tone::Accent,
                    };
                    row(
                        e.name().to_string(),
                        effect_kind_name(e.kind()).to_string(),
                        tone,
                    )
                })
                .collect(),
        }
    }

    /// What the open tab says when nothing is left after the filters.
    pub fn library_empty_text(&self) -> &'static str {
        match self.library.tab {
            LibTab::Cards => "No card matches these filters.",
            LibTab::Relics => "No relic matches these filters.",
            LibTab::Enemies => "No enemy matches these filters.",
            LibTab::Incense => "No incense matches these filters.",
            LibTab::Effects => "No effect matches these filters.",
            LibTab::Ancients | LibTab::Characters => "Nothing here.",
        }
    }

    /// The open tab's filter column, group titles and items in order. Empty when the tab has
    /// no filters.
    pub fn library_filter_rows(&self) -> Vec<FilterRow> {
        let Some(filters) = self.library.filters() else {
            return Vec::new();
        };
        let mut rows = Vec::new();
        let mut index = 0;
        for (g, group) in filters.groups().iter().enumerate() {
            rows.push(FilterRow {
                label: group.title.to_string(),
                value: String::new(),
                group: true,
                mark: Mark::Off,
                radio: group.radio,
                index: None,
            });
            for (i, label) in group.labels.iter().enumerate() {
                let mark = filters.mark(g, i);
                let value = match (group.radio, mark) {
                    (true, Mark::In) => "(*)",
                    (true, _) => "( )",
                    (false, Mark::Off) => "[ ]",
                    (false, Mark::In) => "[x]",
                    (false, Mark::Out) => "[-]",
                };
                rows.push(FilterRow {
                    label: label.clone(),
                    value: value.to_string(),
                    group: false,
                    mark,
                    radio: group.radio,
                    index: Some(index),
                });
                index += 1;
            }
        }
        rows
    }

    /// The words about the entry under the cursor (a tab with nothing left gives an empty
    /// title and no lines).
    pub fn library_detail(&self) -> LibDetail {
        let l = &self.library;
        let nothing = LibDetail {
            title: String::new(),
            tone: Tone::Text,
            lines: Vec::new(),
        };
        match l.tab {
            LibTab::Cards => match l.cards.list(l.upgraded).get(l.cursor) {
                Some(&card) => {
                    let def = card.def();
                    LibDetail {
                        title: def.display_name(),
                        tone: kind_tone(def.kind),
                        lines: vec![
                            line(
                                format!("{:?}  [{}]", def.kind, def.cost_label()),
                                Tone::Dim,
                                false,
                            ),
                            gap(),
                            line(crate::play_text::card_rules(card), Tone::Text, false),
                        ],
                    }
                }
                None => nothing,
            },
            LibTab::Relics => match l.relics.apply().get(l.cursor) {
                Some(&relic) => relic_detail(relic),
                None => nothing,
            },
            LibTab::Enemies => match l.enemies.apply().get(l.cursor) {
                Some(&kind) => enemy_detail(kind),
                None => nothing,
            },
            LibTab::Ancients => match Ancient::ALL.get(l.cursor) {
                Some(&who) => ancient_detail(who),
                None => nothing,
            },
            LibTab::Characters => match Character::ALL.get(l.cursor) {
                Some(&who) => character_detail(who),
                None => nothing,
            },
            LibTab::Incense => match l.incense.apply().get(l.cursor) {
                Some(&id) => incense_detail(id),
                None => nothing,
            },
            LibTab::Effects => match l.effects.apply().get(l.cursor) {
                Some(&effect) => effect_detail(effect),
                None => nothing,
            },
        }
    }

    /// Keep the cursor in the list, and the card grid's scroll on it.
    fn library_settle(&mut self) {
        let len = self.library_len();
        let l = &mut self.library;
        l.cursor = l.cursor.min(len.saturating_sub(1));
        if l.tab == LibTab::Cards {
            let row = l.cursor / LibraryScreen::CARD_COLS;
            if row < l.scroll {
                l.scroll = row;
            } else if row >= l.scroll + LibraryScreen::CARD_ROWS {
                l.scroll = row + 1 - LibraryScreen::CARD_ROWS;
            }
        } else {
            l.scroll = 0;
        }
    }

    /// Do `cmd` if it is about the library screen. `None` when it is some other command's.
    pub(super) fn apply_library(&mut self, cmd: Command) -> Option<Vec<GameEvent>> {
        match cmd {
            Command::LibraryTab(i) => {
                if let Some(&tab) = LibTab::ALL.get(i) {
                    let l = &mut self.library;
                    l.tab = tab;
                    l.top();
                    l.focus = LibFocus::List;
                    l.filter_cursor = 0;
                }
            }
            Command::LibraryMove(by) => {
                let len = self.library_len();
                let l = &mut self.library;
                l.cursor = (l.cursor as i64 + i64::from(by))
                    .clamp(0, len as i64 - 1)
                    .max(0) as usize;
                self.library_settle();
            }
            Command::LibrarySelect(i) => {
                self.library.cursor = i;
                self.library_settle();
            }
            Command::LibraryFilter(index) => {
                let l = &mut self.library;
                let Some(filters) = l.filters() else {
                    return Some(Vec::new());
                };
                let Some(&(g, i)) = library::items(&filters.groups()).get(index) else {
                    return Some(Vec::new());
                };
                if let Some(f) = l.filters_mut() {
                    f.press(g, i);
                }
                l.filter_cursor = index;
                l.top();
            }
            Command::LibraryClearFilters => {
                let l = &mut self.library;
                if let Some(f) = l.filters_mut() {
                    f.clear();
                }
                l.top();
            }
            Command::LibraryUpgraded => {
                if self.library.tab == LibTab::Cards {
                    self.library.upgraded = !self.library.upgraded;
                    self.library_settle();
                }
            }
            Command::LibraryFocus(focus) => {
                let n = self.library_filter_count();
                let l = &mut self.library;
                if focus == LibFocus::List || n > 0 {
                    l.focus = focus;
                    l.filter_cursor = l.filter_cursor.min(n.saturating_sub(1));
                }
            }
            Command::LibraryFilterMove(by) => {
                let n = self.library_filter_count();
                let l = &mut self.library;
                if n > 0 {
                    l.filter_cursor =
                        (l.filter_cursor as i64 + i64::from(by)).clamp(0, n as i64 - 1) as usize;
                }
            }
            Command::LibraryFilterLook(i) => {
                let n = self.library_filter_count();
                self.library.filter_cursor = i.min(n.saturating_sub(1));
            }
            _ => return None,
        }
        Some(Vec::new())
    }

    /// How many pressable items the open tab's filter column has.
    fn library_filter_count(&self) -> usize {
        self.library
            .filters()
            .map_or(0, |f| library::items(&f.groups()).len())
    }
}

/// Where a relic comes from, in words.
pub fn relic_found_text(relic: RelicId) -> String {
    match relic.rarity() {
        Rarity::Starter => "You begin every run with this.".to_string(),
        Rarity::Ancient => match Ancient::of_relic(relic) {
            Some(a) => match relic.character() {
                Some(c) => format!("{} only. Offered by {}.", c.name(), a.name()),
                None => format!("Only {} offers this, at the start of an act.", a.name()),
            },
            None => "Not obtainable yet.".to_string(),
        },
        _ if RelicId::OFFERABLE.contains(&relic) => format!(
            "{}Dropped by elites and found in shops.",
            relic
                .character()
                .map_or_else(String::new, |c| format!("{} only. ", c.name())),
        ),
        _ => "Not obtainable yet.".to_string(),
    }
}

fn relic_detail(relic: RelicId) -> LibDetail {
    let rarity = relic.rarity();
    let tone = relic_tone(rarity);
    let found = relic_found_text(relic);
    LibDetail {
        title: relic.name().to_string(),
        tone,
        lines: vec![
            line(relic_rarity_name(rarity), tone, true),
            gap(),
            line(crate::text::relic_text(relic).text(), Tone::Text, false),
            gap(),
            line(found, Tone::Dim, false),
        ],
    }
}

fn enemy_detail(kind: EnemyKind) -> LibDetail {
    let (lo, hi) = kind.hp_range();
    let home = kind.home();
    let mut lines = vec![
        line(format!("HP {lo}-{hi}"), Tone::Hp, true),
        line(
            format!(
                "Met in act {}, {} ({})   {}",
                home.act(),
                home.place(),
                home.name(),
                tier_name(kind.tier())
            ),
            Tone::Accent,
            false,
        ),
        line(kind.blurb(), Tone::Text, false),
        gap(),
        line("Moves", Tone::Text, true),
    ];
    for mv in kind.moves() {
        let text = mv
            .effects()
            .into_iter()
            .map(action_text)
            .collect::<Vec<_>>()
            .join(". ");
        lines.push(line(
            format!("  {:<8}{text}.", mv.name()),
            Tone::Attack,
            false,
        ));
    }
    lines.push(gap());
    lines.push(line("Found in", Tone::Text, true));
    for place in found_in(kind) {
        lines.push(line(format!("  {place}"), Tone::Dim, false));
    }
    LibDetail {
        title: kind.name().to_string(),
        tone: Tone::Text,
        lines,
    }
}

fn ancient_detail(who: Ancient) -> LibDetail {
    let act = Ancient::ALL.iter().position(|a| *a == who).unwrap_or(0) + 1;
    let bosses: Vec<&str> = EncounterId::bosses(who).iter().map(|b| b.name()).collect();
    let mut lines = vec![
        line(
            format!("Offers boons at the start of act {act}"),
            Tone::Accent,
            false,
        ),
        line(
            format!("Boss at the end: {}", bosses.join(" or ")),
            Tone::Attack,
            false,
        ),
        line(
            "One gift and two bargains are offered. A gift is free; a bargain has a price.",
            Tone::Dim,
            false,
        ),
        gap(),
        line("Gifts", Tone::Good, true),
    ];
    lines.extend(
        who.pool(Tier::Gift)
            .into_iter()
            .map(|b| line(boon_line(b), Tone::Text, false)),
    );
    lines.push(gap());
    lines.push(line("Bargains", Tone::Attack, true));
    lines.extend(
        who.pool(Tier::Bargain)
            .into_iter()
            .map(|b| line(boon_line(b), Tone::Text, false)),
    );
    LibDetail {
        title: who.name().to_string(),
        tone: Tone::Accent,
        lines,
    }
}

fn character_detail(who: Character) -> LibDetail {
    let relic = who.starter_relic();
    let mut lines = vec![
        line(who.tagline(), Tone::Text, false),
        gap(),
        line(
            format!("Health  {}", who.spec().starting_hp()),
            Tone::Good,
            true,
        ),
        line(
            format!("Energy  {} a turn", who.base_energy()),
            Tone::Select,
            true,
        ),
        gap(),
        line("Starting relic", Tone::Dim, false),
        line(relic.name(), Tone::Text, true),
        line(relic.description(), Tone::Text, false),
        gap(),
    ];
    let mut deck: Vec<(gloam_core::card::CardId, usize)> = Vec::new();
    for id in who.starter_deck() {
        match deck.iter_mut().find(|(c, _)| *c == id) {
            Some((_, n)) => *n += 1,
            None => deck.push((id, 1)),
        }
    }
    let total: usize = deck.iter().map(|(_, n)| n).sum();
    lines.push(line(
        format!("Starting deck ({total} cards)"),
        Tone::Dim,
        false,
    ));
    for (id, n) in deck {
        let def = id.def();
        lines.push(line(
            format!(
                "{n}x {:<9}[{}] {}",
                def.name,
                def.cost_label(),
                def.description()
            ),
            kind_tone(def.kind),
            false,
        ));
    }
    LibDetail {
        title: who.name().to_string(),
        tone: Tone::Accent,
        lines,
    }
}

/// How incense is carried and used, said under every incense.
pub fn incense_note(id: IncenseId) -> String {
    format!(
        "You carry up to {} incense. Each is used once: {}, or throw it away unused at any \
         time but the enemies' turn. Found as a reward and in shops.",
        gloam_core::incense::SLOTS,
        if id.reach().is_thrown() {
            "thrown at one target"
        } else {
            "burned, and it works on everything it reaches"
        },
    )
}

fn incense_detail(id: IncenseId) -> LibDetail {
    let tone = Tone::IncenseOf(id);
    LibDetail {
        title: id.name().to_string(),
        tone,
        lines: vec![
            line(format!("{} incense", id.verb()), tone, true),
            gap(),
            line(id.description(), Tone::Text, false),
            gap(),
            line(
                format!("Reaches  {}", reach_name(id.reach())),
                Tone::Text,
                false,
            ),
            line(
                format!(
                    "Belongs to  {}",
                    id.character().map_or("Everyone", |c| c.name())
                ),
                Tone::Text,
                false,
            ),
            gap(),
            line(incense_note(id), Tone::Dim, false),
        ],
    }
}

/// The extra facts about a status (none for a card word), one sentence each.
pub fn effect_notes(effect: EffectItem) -> Vec<String> {
    let EffectItem::Status(s) = effect else {
        return Vec::new();
    };
    let mut notes: Vec<String> = Vec::new();
    if s.decays() {
        notes.push("Counts down by 1 at the end of its owner's turn.".to_string());
    }
    if s.spec().signed() {
        notes.push("Can go below zero, and then it is a debuff.".to_string());
    }
    let example = s.describe(3);
    if example != s.explain() {
        notes.push(format!("At 3: {example}"));
    }
    notes
}

fn effect_detail(effect: EffectItem) -> LibDetail {
    let kind = effect.kind();
    let tone = effect_tone(kind);
    let mut lines = vec![
        line(effect_kind_name(kind), tone, true),
        gap(),
        line(effect.explain(), Tone::Text, false),
    ];
    let notes = effect_notes(effect);
    if !notes.is_empty() {
        lines.push(gap());
    }
    lines.extend(notes.into_iter().map(|n| line(n, Tone::Dim, false)));
    LibDetail {
        title: effect.name().to_string(),
        tone,
        lines,
    }
}
