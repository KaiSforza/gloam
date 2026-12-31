//! The choices on each screen, worded: the menu entries of a `Session`.

use super::{Pick, Screen, Session};
use crate::command::Command;
use crate::entry::{Entry, IconKind, Preview};
use crate::tone::{Tone, kind_tone};
use gloam_core::ancient::Tier;
use gloam_core::card::CardRef;
use gloam_core::event_room::PickKind;
use gloam_core::quick::{POOL_PICKS, SHOP_PICKS};
use gloam_core::quick_shop::{OfferKind, VITALITY};
use gloam_core::run::{REST_HEAL_PERCENT, Room, RunMode};

impl Session {
    pub fn entries(&self) -> Vec<Entry> {
        let run = &self.run;
        if self.picking.is_some() {
            let kind = self.pick_kind();
            let mut v: Vec<Entry> = run
                .deck
                .iter()
                .enumerate()
                .map(|(i, card)| {
                    let def = card.def();
                    let title = format!("{}  [{}]", def.display_name(), def.cost);
                    let color = if def.upgraded {
                        Tone::Good
                    } else {
                        kind_tone(def.kind)
                    };
                    if kind == Some(PickKind::Upgrade) {
                        // Show what the upgrade does: before, then after.
                        if !card.upgradable() {
                            let why = if card.upgraded {
                                "Already upgraded."
                            } else {
                                "Can't be improved."
                            };
                            return Entry::new(Command::Pick(i), title, why).enabled(false);
                        }
                        let up = card.id.upgraded_def();
                        let detail = format!(
                            "{}  →  {}  [{}]",
                            def.description(),
                            up.description(),
                            up.cost
                        );
                        return Entry::new(Command::Pick(i), title, detail).color(color);
                    }
                    if matches!(kind, Some(PickKind::Remove | PickKind::Transform))
                        && !card.removable()
                    {
                        return Entry::new(
                            Command::Pick(i),
                            title,
                            "Eternal: it can't leave your deck.",
                        )
                        .enabled(false);
                    }
                    if self.picking == Some(Pick::Innate) && !card.can_be_made_innate() {
                        return Entry::new(
                            Command::Pick(i),
                            title,
                            "Already Innate, or only junk.",
                        )
                        .enabled(false);
                    }
                    Entry::new(Command::Pick(i), title, def.description()).color(color)
                })
                .map(|e| e.icon(IconKind::Deck))
                .collect();
            // A card picked for removal waits for Confirm.
            if let (Some(i), Some(prompt)) = (self.removal_selected(), self.removal_prompt()) {
                v.push(Entry::new(Command::Pick(i), "Confirm", prompt).color(Tone::Good));
            }
            // The Locket's pick can't be put off: no Back.
            if self.picking != Some(Pick::Innate) {
                v.push(Entry::new(
                    Command::BackFromPick,
                    "Back",
                    "Choose something else.",
                ));
            }
            return v;
        }
        match self.screen() {
            Screen::Ancient => run
                .offers
                .iter()
                .enumerate()
                .map(|(i, b)| {
                    let (tag, color) = match b.tier() {
                        Tier::Gift => ("Gift", Tone::Good),
                        Tier::Bargain => ("Bargain", Tone::Gold),
                    };
                    Entry::new(
                        Command::Boon(i),
                        format!("[{tag}] {}", b.name()),
                        b.description(run),
                    )
                    .preview(Preview::of_gain(b.gain))
                    .color(color)
                })
                .collect(),
            Screen::Rewards => self.reward_entries(self.cards_open()),
            Screen::QuickPool => self.pool_entries(),
            Screen::QuickShop => self.quick_shop_entries(),
            Screen::Rest => {
                let heal = (run.max_hp * REST_HEAL_PERCENT / 100)
                    .max(1)
                    .min(run.max_hp - run.hp);
                let cursed = !run.can_rest_heal();
                vec![
                    Entry::new(
                        Command::RestHeal,
                        "Rest",
                        if cursed {
                            "The Chalice of Rot forbids healing.".to_string()
                        } else {
                            format!("Heal {heal} HP ({} / {}).", run.hp, run.max_hp)
                        },
                    )
                    .icon(IconKind::Heal)
                    .color(Tone::Good)
                    .enabled(!cursed),
                    Entry::new(
                        Command::RestUpgrade,
                        "Upgrade a card",
                        if run.has_upgradable_card() {
                            "Improve a card in your deck for the rest of the run."
                        } else {
                            "Every card in your deck is already upgraded."
                        },
                    )
                    .icon(IconKind::Upgrade)
                    .color(Tone::Keyword)
                    .enabled(run.has_upgradable_card()),
                    Entry::new(Command::Leave, "Leave", "Move on without doing anything."),
                ]
            }
            Screen::Event => {
                let mut v = Vec::new();
                if run.event().is_some_and(|e| e.result.is_some()) {
                    if run.rewards.is_some() {
                        v.push(
                            Entry::new(
                                Command::ReviewRewards,
                                "Choose a card",
                                "Anything left behind is lost when you move on.",
                            )
                            .color(Tone::Gold),
                        );
                    }
                    v.push(Entry::new(Command::Leave, "Continue", "Back to the map."));
                } else {
                    for (i, (o, ok)) in run.event_options().into_iter().enumerate() {
                        let mut entry =
                            Entry::new(Command::EventOption(i), o.label, o.description(run))
                                .previews(
                                    o.gains.iter().map(|g| Preview::of_event_gain(*g)).collect(),
                                );
                        if !o.is_leaving() {
                            entry = entry.color(Tone::Select);
                        }
                        v.push(entry.enabled(ok));
                    }
                }
                v
            }
            Screen::Shop => {
                let mut v = Vec::new();
                if let Some(Room::Shop(shop)) = &run.room {
                    for (i, it) in shop.cards.iter().enumerate() {
                        let def = it.item.def();
                        let title = if it.sold {
                            format!("SOLD  {}", def.display_name())
                        } else {
                            format!("{}  [{}]", def.display_name(), def.cost)
                        };
                        v.push(
                            Entry::new(Command::BuyCard(i), title, def.description())
                                .preview(Some(Preview::Card(it.item)))
                                .color(kind_tone(def.kind))
                                .price(it.price)
                                .enabled(!it.sold && run.gold >= it.price),
                        );
                    }
                    for (i, it) in shop.relics.iter().enumerate() {
                        let title = if it.sold {
                            format!("SOLD  {}", it.item.name())
                        } else {
                            it.item.name().to_string()
                        };
                        let entry = Entry::new(Command::BuyRelic(i), title, it.item.description());
                        v.push(
                            (if it.sold {
                                entry
                            } else {
                                entry.icon(IconKind::Star)
                            })
                            .preview(Some(Preview::Relic(it.item)))
                            .color(Tone::Accent)
                            .price(it.price)
                            .enabled(!it.sold && run.gold >= it.price),
                        );
                    }
                    for (i, it) in shop.incense.iter().enumerate() {
                        let title = if it.sold {
                            format!("SOLD  {}", it.item.name())
                        } else {
                            it.item.name().to_string()
                        };
                        let entry =
                            Entry::new(Command::BuyIncense(i), title, it.item.description());
                        v.push(
                            (if it.sold {
                                entry
                            } else {
                                entry.icon(IconKind::Incense(it.item))
                            })
                            .color(Tone::Accent)
                            .price(it.price)
                            .enabled(!it.sold && run.gold >= it.price),
                        );
                    }
                    for (i, it) in shop.gray.iter().enumerate() {
                        let def = it.item.def();
                        let title = if it.sold {
                            format!("SOLD  {}", def.display_name())
                        } else {
                            format!("{}  [{}]", def.display_name(), def.cost)
                        };
                        v.push(
                            Entry::new(Command::BuyGray(i), title, def.description())
                                .preview(Some(Preview::Card(it.item)))
                                .color(kind_tone(def.kind))
                                .price(it.price)
                                .enabled(!it.sold && run.gold >= it.price),
                        );
                    }
                    v.push(
                        Entry::new(
                            Command::ShopRemoval,
                            "Remove a card",
                            "Pay to remove a card from your deck.",
                        )
                        .icon(IconKind::Remove)
                        .price(shop.removal_price)
                        .enabled(!shop.removal_used && run.gold >= shop.removal_price),
                    );
                }
                v.push(Entry::new(
                    Command::Register,
                    "Register",
                    "Gold spent at shops this run.",
                ));
                v.push(Entry::new(Command::Leave, "Leave", "Leave the shop."));
                v
            }
            Screen::ActComplete => {
                let mut v = Vec::new();
                if run.rewards.is_some() {
                    v.push(
                        Entry::new(
                            Command::ReviewRewards,
                            "Collect your rewards",
                            "Anything left behind is lost when you move on.",
                        )
                        .color(Tone::Gold),
                    );
                }
                v.push(Entry::new(
                    Command::NextAct,
                    "Onward",
                    "Descend to the next act.",
                ));
                v
            }
            Screen::Victory => {
                let mut v = Vec::new();
                if run.rewards.is_some() {
                    v.push(
                        Entry::new(
                            Command::ReviewRewards,
                            "Collect your rewards",
                            "Take what the last boss left behind before you finish.",
                        )
                        .color(Tone::Gold),
                    );
                }
                v.push(
                    Entry::new(
                        Command::FinishRun,
                        "Finish the run",
                        "Keep this score and return to the main menu.",
                    )
                    .color(Tone::Good),
                );
                v
            }
            Screen::GameOver => vec![Entry::new(
                Command::BackToMenu,
                "Main menu",
                "Start another run, or browse the library.",
            )]
            .into_iter()
            .chain(
                self.can_quit
                    .then(|| Entry::new(Command::Quit, "Quit", "Leave the game.")),
            )
            .collect(),
            Screen::Title => {
                let mut v = Vec::new();
                if let Some(saved) = &self.resume {
                    let r = &saved.run;
                    v.push(
                        Entry::new(
                            Command::Continue,
                            "Continue run",
                            format!(
                                "Act {}, {}/{} HP, {}{} played. Seed {}.",
                                r.act,
                                r.hp,
                                r.max_hp,
                                // Gold is not used in Quick Play.
                                if r.mode == RunMode::Quick {
                                    String::new()
                                } else {
                                    format!("{} gold, ", r.gold)
                                },
                                gloam_core::score::format_time(saved.run_ms / 1000),
                                r.seed
                            ),
                        )
                        .color(Tone::Good),
                    );
                }
                let (start, start_detail) = if self.resume.is_some() {
                    ("Start new run", "Asks first: it replaces the saved run.")
                } else {
                    ("Start run", "Choose who to play, then begin.")
                };
                v.push(Entry::new(Command::StartRun, start, start_detail).color(Tone::Good));
                v.push(
                    Entry::new(
                        Command::QuickPlay,
                        "Quick Play",
                        "A short run: pick your cards, then three short acts with a free shop each.",
                    )
                    .color(Tone::Good),
                );
                v.extend([
                    Entry::new(
                        Command::OpenLibrary,
                        "Library",
                        "Every card, relic and enemy in the game.",
                    ),
                    Entry::new(
                        Command::OpenHistory,
                        "Run history",
                        "Every finished run: scroll through them, sort and filter.",
                    ),
                    Entry::new(
                        Command::OpenSettings,
                        "Settings",
                        "How much things move, and how long explanations take to appear.",
                    ),
                ]);
                if self.can_quit {
                    v.push(Entry::new(Command::Quit, "Quit", "Leave the game."));
                }
                v
            }
            Screen::NewRun | Screen::Library | Screen::History | Screen::Combat | Screen::Map => {
                Vec::new()
            }
        }
    }

    /// Quick Play's card pool: every card (selected ones marked), then Confirm.
    fn pool_entries(&self) -> Vec<Entry> {
        let full = self.quick_selected.len() >= POOL_PICKS;
        let mut v: Vec<Entry> = self
            .run
            .quick_pool
            .iter()
            .enumerate()
            .map(|(i, id)| {
                let card = CardRef::from(*id);
                let def = card.def();
                let on = self.quick_selected.contains(&i);
                let title = format!(
                    "[{}] {}  [{}]",
                    if on { 'x' } else { ' ' },
                    def.display_name(),
                    def.cost
                );
                let color = if on { Tone::Good } else { kind_tone(def.kind) };
                Entry::new(Command::PoolToggle(i), title, def.description())
                    .preview(Some(Preview::Card(card)))
                    .color(color)
                    .enabled(on || !full)
            })
            .collect();
        let n = self.quick_selected.len();
        v.push(
            Entry::new(
                Command::PoolConfirm,
                format!("Confirm ({n}/{POOL_PICKS})"),
                match n {
                    0 => "Take no cards and set out.".to_string(),
                    1 => "Add the selected card to your deck and set out.".to_string(),
                    _ => format!("Add the {n} selected cards to your deck and set out."),
                },
            )
            .color(Tone::Select),
        );
        v
    }

    /// Quick Play's free shop: what each offer gives (taken ones marked), then Leave.
    fn quick_shop_entries(&self) -> Vec<Entry> {
        let mut v = Vec::new();
        if let Some(Room::QuickShop(shop)) = &self.run.room {
            for (i, o) in shop.offers.iter().enumerate() {
                let name = o.kind.name();
                let title = if o.taken {
                    format!("TAKEN  {name}")
                } else {
                    name.to_string()
                };
                let card_names = || {
                    o.cards
                        .iter()
                        .map(|c| c.def().display_name())
                        .collect::<Vec<_>>()
                        .join(", ")
                };
                let detail = match o.kind {
                    OfferKind::Relic => match o.relic {
                        Some(r) => format!("{}: {}", r.name(), r.description()),
                        None => "A relic.".to_string(),
                    },
                    OfferKind::RareCards => format!("Pick 1 of 3 rare cards: {}.", card_names()),
                    OfferKind::TwoCards => {
                        format!("Two uncommon cards, both added: {}.", card_names())
                    }
                    OfferKind::RandomUpgrade => {
                        "One random card of your deck is upgraded.".to_string()
                    }
                    OfferKind::PickUpgrade => "Choose a card of your deck to upgrade.".to_string(),
                    OfferKind::Removal => "Choose a card to remove from your deck.".to_string(),
                    OfferKind::Incense => match o.incense {
                        Some(id) => format!("{}: {}", id.name(), id.description()),
                        None => "An incense.".to_string(),
                    },
                    OfferKind::Heal => {
                        format!("Heal to full ({} / {}).", self.run.hp, self.run.max_hp)
                    }
                    OfferKind::Vitality => format!(
                        "+{VITALITY} max HP and heal {VITALITY} ({} / {}).",
                        self.run.hp, self.run.max_hp
                    ),
                };
                let mut entry = Entry::new(Command::TakeOffer(i), title, detail)
                    .color(if o.taken { Tone::Dim } else { Tone::Accent })
                    .enabled(!o.taken);
                if !o.taken && shop.taken >= SHOP_PICKS {
                    entry = entry.disabled_because("you already took 3 offers");
                }
                if let Some(r) = o.relic {
                    entry = entry.preview(Some(Preview::Relic(r)));
                } else if !o.cards.is_empty() {
                    entry = entry.previews(o.cards.iter().map(|c| Preview::Card(*c)).collect());
                }
                v.push(entry);
            }
        }
        v.push(Entry::new(Command::Leave, "Leave", "Leave the shop."));
        v
    }

    /// The card picker over the spoils is open (and there are cards to pick from).
    pub fn cards_open(&self) -> bool {
        self.reward_cards_open && self.run.rewards.as_ref().is_some_and(|r| r.cards.is_some())
    }

    /// The spoils: the gold, a way to choose a card, the relic, and always last the way
    /// out. With the picker open it is the cards on offer and a way back instead.
    pub fn reward_entries(&self, picking_a_card: bool) -> Vec<Entry> {
        let run = &self.run;
        let mut v = Vec::new();
        if let Some(rw) = &run.rewards {
            if picking_a_card {
                for (i, id) in rw.cards.iter().flatten().enumerate() {
                    let def = id.def();
                    v.push(
                        Entry::new(
                            Command::RewardCard(i),
                            format!("{}  [{}]", def.display_name(), def.cost),
                            def.description(),
                        )
                        .color(kind_tone(def.kind)),
                    );
                }
                v.push(Entry::new(
                    Command::CloseCards,
                    "Back",
                    "Close this without taking a card.",
                ));
                return v;
            }
            if let Some(g) = rw.gold {
                v.push(
                    Entry::new(Command::Gold, format!("{g} gold"), "Take the gold.")
                        .icon(IconKind::Gold)
                        .color(Tone::Gold),
                );
            }
            if let Some(cards) = &rw.cards {
                let more = if rw.extra_cards.is_some() {
                    " Another choice follows."
                } else {
                    ""
                };
                v.push(
                    Entry::new(
                        Command::RewardCards,
                        "Add a card to your deck",
                        format!("Choose one of {} cards, or none.{more}", cards.len()),
                    )
                    .icon(IconKind::Deck)
                    .color(Tone::Text),
                );
                let instead = run.gold_for_skipping_cards();
                if instead > 0 {
                    v.push(
                        Entry::new(
                            Command::RewardGoldInstead,
                            format!("{instead} gold instead of a card"),
                            "Take the gold and leave the cards.",
                        )
                        .icon(IconKind::Gold)
                        .color(Tone::Gold),
                    );
                }
            }
            if let Some(id) = rw.incense {
                let full = if run.incense_has_room() {
                    ""
                } else {
                    " Your incense is full: discard one first."
                };
                v.push(
                    Entry::new(
                        Command::RewardIncense,
                        id.name(),
                        format!("{}{full}", id.description()),
                    )
                    .icon(IconKind::Incense(id))
                    .color(Tone::Incense)
                    .icon_color(Tone::IncenseOf(id)),
                );
            }
            if let Some(r) = rw.relic {
                v.push(
                    Entry::new(
                        Command::RewardRelic,
                        format!("Relic: {}", r.name()),
                        r.description(),
                    )
                    .icon(IconKind::Relic(r))
                    .preview(Some(Preview::Relic(r)))
                    .color(Tone::Accent),
                );
            }
        }
        v.push(Entry::new(
            Command::Proceed,
            if run.act_complete {
                "Continue"
            } else {
                "Continue to the map"
            },
            if run.act_complete {
                "Review unclaimed rewards before leaving this act."
            } else {
                "Leave the rest for now. You can come back for it until you enter the next room."
            },
        ));
        v
    }
}
