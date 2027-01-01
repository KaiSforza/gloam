//! The plain text a player (or a script) reads in the `gloam-play` harness: header, fight,
//! map and menu lines. Plain `String` builders over core types; nothing here knows a
//! screen. Where a line needs a value from the UI, the caller passes it in.

use crate::entry::{Entry, IconKind, Preview};
use crate::text::enemy_label;
use gloam_core::card::{CardKind, CardRef, CardTarget, Segment};
use gloam_core::combat::{Combat, Phase, PickPurpose};
use gloam_core::effect::Effect;
use gloam_core::enemy::Enemy;
use gloam_core::event_room::PickKind;
use gloam_core::incense::{IncenseId, SLOTS};
use gloam_core::map::NodeId;
use gloam_core::run::{Run, RunMode};
use gloam_core::status::{Status, Statuses};

/// The three incense slots, as they are numbered for `burn`, `throw` and `drop`.
pub fn incense_text(held: &[Option<IncenseId>; SLOTS]) -> String {
    let lines: Vec<String> = held
        .iter()
        .enumerate()
        .map(|(i, slot)| match slot {
            Some(id) => format!(" {}. {}: {}", i + 1, id.name(), id.description()),
            None => format!(" {}. (empty)", i + 1),
        })
        .collect();
    format!("Incense:\n{}", lines.join("\n"))
}

/// Enemy numbers, "1, 3".
pub fn numbers(living: &[usize]) -> String {
    living
        .iter()
        .map(|i| (i + 1).to_string())
        .collect::<Vec<_>>()
        .join(", ")
}

/// The line over every screen. `screen` is the screen's name, `fight_hp` the fight's HP
/// when in a fight (the run only learns it at the fight's end).
pub fn header(
    screen: &str,
    run: &Run,
    fight_hp: Option<i32>,
    incense: &[Option<IncenseId>; SLOTS],
) -> String {
    let floor = run
        .position
        .map(|id| format!(" floor {}", run.map.node(id).floor + 1))
        .unwrap_or_default();
    let relics: Vec<&str> = run.relics.iter().map(|r| r.name()).collect();
    let hp = fight_hp.map_or(run.hp, |hp| hp.max(0));
    let incense: Vec<String> = incense
        .iter()
        .map(|slot| slot.map_or("-".to_string(), |id| id.name().to_string()))
        .collect();
    // Gold is not given or used in Quick Play.
    let gold = if run.mode == RunMode::Quick {
        String::new()
    } else {
        format!(" · {} gold", run.gold)
    };
    format!(
        "== {screen}  {} · seed {} · act {}{floor} · HP {}/{}{gold} · {} cards · relics: {} · incense: [{}]",
        run.character.name(),
        run.seed,
        run.act,
        hp,
        run.max_hp,
        run.deck.len(),
        if relics.is_empty() {
            "none".to_string()
        } else {
            relics.join(", ")
        },
        incense.join(" | ")
    )
}

/// Card text with its numbers as shown.
pub fn plain(segments: &[Segment]) -> String {
    segments
        .iter()
        .map(|s| match s {
            Segment::Text(t) | Segment::Keyword(_, t) => t.clone(),
            Segment::Number { shown, .. } => shown.to_string(),
        })
        .collect()
}

/// A card's rules as they read with nothing in play (a card on offer, or in a list).
pub fn card_rules(card: gloam_core::card::CardRef) -> String {
    plain(
        &card
            .def()
            .segments(&gloam_core::status::Statuses::default(), None),
    )
}

/// What an attack being aimed will take off: "Takes 9", or "Takes 4x3".
pub fn takes_text(shown: i32, hits: u32) -> String {
    if hits > 1 {
        format!("Takes {shown}x{hits}")
    } else {
        format!("Takes {shown}")
    }
}

pub fn kind_word(kind: CardKind) -> &'static str {
    match kind {
        CardKind::Attack => "attack",
        CardKind::Skill => "skill",
        CardKind::Power => "power",
        _ => "other",
    }
}

/// "Cut [1] attack: Deal 6 damage."
pub fn card_line(card: &CardRef) -> String {
    let def = card.def();
    format!(
        "{} [{}] {}: {}",
        def.display_name(),
        def.cost_label(),
        kind_word(def.kind),
        def.description()
    )
}

/// "  [Weak 2, Thorns 1]", or nothing when there are no statuses.
pub fn statuses_text(s: &Statuses) -> String {
    let all: Vec<String> = s
        .iter()
        .map(|(st, n)| {
            if st.counted() {
                format!("{} {n}", st.name_at(n))
            } else {
                st.name().to_string()
            }
        })
        .collect();
    if all.is_empty() {
        String::new()
    } else {
        format!("  [{}]", all.join(", "))
    }
}

/// What enemy `i` will do next, in words ("Nibble · attacks 4"), or that it is Stunned.
pub fn enemy_intent_text(c: &Combat, i: usize, e: &Enemy) -> String {
    if e.statuses.get(Status::Stunned) > 0 {
        return "does nothing this turn (Stunned)".to_string();
    }
    let mut intent = vec![e.intent.name().to_string()];
    let it = c.intent(i);
    if let Some((dmg, hits)) = it.attack {
        intent.push(if hits > 1 {
            format!("attacks {dmg}x{hits}")
        } else {
            format!("attacks {dmg}")
        });
    }
    // What the move puts on you and on itself, so a Thorns or a Strength is not a surprise.
    let (mut shield, mut puts, mut gains) = (0, Vec::new(), Vec::new());
    for effect in e.intent.effects() {
        match effect {
            Effect::Block(n) => shield += n,
            Effect::Apply { status, amount } => puts.push(format!("{amount:+} {}", status.name())),
            Effect::AddToDiscard { card, count } => {
                puts.push(format!("{count} {} into your discard", card.def().name))
            }
            Effect::ApplySelf { status, amount } => {
                gains.push(format!("{amount:+} {}", status.name()))
            }
            Effect::ApplyAllies { status, amount } => {
                gains.push(format!("{amount:+} {} to the others", status.name()))
            }
            _ => {}
        }
    }
    let with = |word: &str, list: &[String]| {
        if list.is_empty() {
            word.to_string()
        } else {
            format!("{word} ({})", list.join(", "))
        }
    };
    for (on, word) in [
        (
            it.block,
            if shield > 0 {
                format!("blocks {shield}")
            } else {
                "blocks".to_string()
            },
        ),
        (it.debuff, with("debuffs you", &puts)),
        (it.buff, with("buffs itself", &gains)),
        (it.steal, "steals a card".to_string()),
        (it.summon, "summons".to_string()),
    ] {
        if on {
            intent.push(word.to_string());
        }
    }
    intent.join(" · ")
}

pub fn enemy_text(c: &Combat, i: usize, e: &Enemy) -> String {
    format!(
        " {}. {}  HP {}/{}{}{}  next: {}",
        i + 1,
        enemy_label(c, i),
        e.hp,
        e.max_hp,
        if e.block > 0 {
            format!("  Block {}", e.block)
        } else {
            String::new()
        },
        statuses_text(&e.statuses),
        enemy_intent_text(c, i, e)
    )
}

/// You: HP, Block and Energy, and your statuses.
pub fn player_text(c: &Combat) -> String {
    let p = &c.player;
    format!(
        "You: HP {}/{}  Block {}  Energy {}{}",
        p.hp,
        p.max_hp,
        p.block,
        p.energy,
        statuses_text(&p.statuses)
    )
}

/// The fight as lines. `card_segments(i)` is the rules text of hand card `i` as the
/// screen would show it (it knows what is being aimed at).
pub fn combat_text(
    c: &Combat,
    encounter_name: &str,
    card_segments: impl Fn(usize) -> Vec<Segment>,
) -> Vec<String> {
    let p = &c.player;
    let mut out = vec![format!("{encounter_name} (turn {})", c.turn)];
    out.push(player_text(c));
    if let Some(mush) = c.mush() {
        out.push(format!("Mush: HP {}/{}", mush.hp, mush.max_hp));
    }
    out.push("Enemies:".into());
    for (i, e) in c.enemies.iter().enumerate().filter(|(_, e)| e.is_alive()) {
        out.push(enemy_text(c, i, e));
    }
    out.push("Hand:".into());
    let preview = c.preview();
    for (i, card) in c.hand.iter().enumerate() {
        let def = card.def();
        let cost = if def.x_cost || def.unplayable {
            def.cost_label()
        } else {
            let now = c.cost_of(card);
            let later = preview.cost_later.get(i).copied().unwrap_or(now);
            // A discount that goes once another card is played (the first card of the turn
            // costs less) would be easy to plan on: say what it costs after that too.
            if later == now {
                now.to_string()
            } else {
                format!("{now}\u{2192}{later}")
            }
        };
        let mut flags = Vec::new();
        if def.target == CardTarget::Enemy {
            flags.push("target");
        }
        if matches!(c.phase, Phase::PlayerTurn) && !c.can_play(i) {
            flags.push("can't play");
        }
        if c.kept.contains(&card.uid) {
            flags.push(if matches!(c.phase, Phase::Keeping { .. }) {
                "marked to keep"
            } else {
                "pinned"
            });
        }
        // What an attack would really do to each living enemy (their Spore and Vulnerable
        // counted), since the card text cannot know which one you will aim at.
        let mut vs = String::new();
        if def.target == CardTarget::Enemy {
            let each: Vec<String> = c
                .living_enemies()
                .into_iter()
                .filter_map(|e| {
                    let (shown, _, hits) = c.card_damage_preview(&def, e)?;
                    let times = if hits > 1 {
                        format!("x{hits}")
                    } else {
                        String::new()
                    };
                    Some(format!("{}: {shown}{times}", e + 1))
                })
                .collect();
            if !each.is_empty() {
                vs = format!("  [damage vs {}]", each.join(", "));
            }
        }
        out.push(format!(
            " {}. {} [{}] {}: {}{}{}",
            i + 1,
            def.display_name(),
            cost,
            kind_word(def.kind),
            plain(&card_segments(i)),
            vs,
            if flags.is_empty() {
                String::new()
            } else {
                format!("  ({})", flags.join(", "))
            }
        ));
    }
    if c.incense.iter().any(Option::is_some) {
        out.push("Incense:".into());
        for (i, slot) in c.incense.iter().enumerate() {
            if let Some(id) = slot {
                out.push(format!(
                    " {}. {} ({}): {}",
                    i + 1,
                    id.name(),
                    id.verb().to_lowercase(),
                    id.description()
                ));
            }
        }
    }
    out.push(format!(
        "Piles: draw {}, discard {}, exhausted {}",
        c.draw.len(),
        c.discard.len(),
        c.exhaust.len()
    ));
    if let Phase::Choosing { choices } = c.phase {
        out.push("Offered (take one for this combat):".into());
        for (i, id) in choices.into_iter().enumerate() {
            let def = id.def();
            let cost = if def.x_cost || def.unplayable {
                def.cost_label()
            } else {
                def.cost.to_string()
            };
            out.push(format!(
                " {}. {} [{}] {}: {}",
                i + 1,
                def.display_name(),
                cost,
                kind_word(def.kind),
                plain(&def.segments(&p.statuses, None)),
            ));
        }
    }
    out.push(match c.phase {
        Phase::PlayerTurn if c.incense.iter().any(Option::is_some) => {
            "Do: play H [T], burn S, throw S [T], drop S, end".into()
        }
        Phase::PlayerTurn => "Do: play H [T], end".into(),
        Phase::Discarding { count } => {
            format!("Discard {count} more card(s): discard H")
        }
        Phase::Choosing { .. } => "Do: choose N (1-3)".into(),
        Phase::PickingIncense => {
            "Choose an incense to use again and keep. Do: pick S (its slot)".into()
        }
        Phase::PickingCard {
            purpose: PickPurpose::CostCut { amount },
        } => format!("Choose a card: it costs {amount} less this fight. Do: pick H"),
        Phase::Keeping { max } => format!(
            "Your turn is ending. Keep up to {max} card(s) in your hand ({} marked): \
             pick H marks or unmarks a card, end keeps the marked ones",
            c.kept.len()
        ),
        Phase::Won => "VICTORY. Do: continue".into(),
        Phase::Lost => "DEFEAT. Do: continue".into(),
    });
    out
}

/// The map screen: the nodes you can go to (`available`, numbered for `node N`).
pub fn map_choices(run: &Run, available: &[NodeId]) -> Vec<String> {
    let mut out = vec!["Choose where to go next:".to_string()];
    for (i, &id) in available.iter().enumerate() {
        let node = run.map.node(id);
        let next: Vec<&str> = node
            .next
            .iter()
            .map(|&n| run.map.node(n).kind.name())
            .collect();
        out.push(format!(
            " {}. {}  (floor {}){}",
            i + 1,
            node.kind.name(),
            node.floor + 1,
            if next.is_empty() {
                String::new()
            } else {
                format!("  leads to: {}", next.join(", "))
            }
        ));
    }
    if run.rewards.is_some() {
        out.push(
            "(You left rewards behind: choose is not needed; they stay until the next room.)"
                .into(),
        );
    }
    out.push("Do: node N, map, deck".into());
    out
}

/// The whole map, one floor per line from the top. Every node says where it leads, so a
/// route can be planned: `Fight[1]->0,1` is the Fight in column 1, which leads to columns 0
/// and 1 of the next floor. `*2` marks a node you can go to now, and 2 is its number for
/// `node N`.
pub fn map_text(run: &Run, avail: &[NodeId]) -> String {
    let here = run.position;
    let mark = |id: NodeId| {
        let n = run.map.node(id);
        let tag = if Some(id) == here {
            "@".to_string()
        } else if let Some(i) = avail.iter().position(|&a| a == id) {
            format!("*{}", i + 1)
        } else if run.visited.contains(&id) {
            "+".to_string()
        } else {
            String::new()
        };
        let leads: Vec<String> = n
            .next
            .iter()
            .map(|&next| {
                if next == run.map.boss() {
                    "boss".to_string()
                } else {
                    run.map.node(next).col.to_string()
                }
            })
            .collect();
        if leads.is_empty() {
            format!("{tag}{}[{}]", n.kind.name(), n.col)
        } else {
            format!("{tag}{}[{}]->{}", n.kind.name(), n.col, leads.join(","))
        }
    };
    let mut rows = Vec::new();
    for floor in (0..run.map.floor_count()).rev() {
        let nodes: Vec<String> = run.map.floor_nodes(floor).into_iter().map(mark).collect();
        rows.push(format!("{:>2}: {}", floor + 1, nodes.join(" | ")));
    }
    rows.push(format!("boss: {}", mark(run.map.boss())));
    rows.push(
        "([c] column, ->c the columns it leads to on the next floor; @ you, *N you can go: `node N`, + visited)"
            .into(),
    );
    rows.join("\n")
}

/// What an entry gives or takes, as one line, when it is a card or a relic.
pub fn preview_line(p: &Preview) -> Option<String> {
    match p {
        Preview::Card(c) => Some(card_line(c)),
        Preview::Relic(r) => Some(format!("{}: {}", r.name(), r.description())),
        Preview::Note(_) => None,
    }
}

/// One numbered menu entry, then its preview lines. `icon` draws the relic or incense
/// glyph that leads some titles.
pub fn entry_line(i: usize, e: &Entry, gold: i32, icon: &dyn Fn(IconKind) -> char) -> Vec<String> {
    entry_line_of(i, e, gold, e.full_title(icon))
}

/// [`entry_line`] with no icon: the title is the words only.
pub fn plain_entry_line(i: usize, e: &Entry, gold: i32) -> Vec<String> {
    entry_line_of(i, e, gold, e.plain_title().to_string())
}

fn entry_line_of(i: usize, e: &Entry, gold: i32, title: String) -> Vec<String> {
    let mut line = format!(" {}. {title}", i + 1);
    if let Some(p) = e.price {
        line.push_str(&format!("  [{p} gold]"));
    }
    if !e.detail.is_empty() {
        line.push_str(&format!(" — {}", e.detail));
    }
    if !e.enabled {
        // Say why, when it is the money.
        match e.price {
            Some(p) if gold < p => line.push_str(&format!("  (can't: costs {p}, you have {gold})")),
            _ => match e.why_not {
                Some(why) => line.push_str(&format!("  (can't: {why})")),
                None => line.push_str("  (can't: not available now)"),
            },
        }
    }
    let mut out = vec![line];
    out.extend(
        e.previews
            .iter()
            .filter_map(preview_line)
            .map(|t| format!("      {t}")),
    );
    out
}

/// The line over a card pick, with the pick's name in it ("Upgrade").
pub fn pick_card_hint(kind: PickKind) -> String {
    match kind {
        PickKind::Upgrade => "Choose a card (Upgrade); it shows what it becomes first, choose \
            again to confirm."
            .into(),
        PickKind::Remove => "Choose a card (Remove); one choose removes it for good.".into(),
        PickKind::Transform => {
            "Choose a card (Transform); one choose turns it into a random one.".into()
        }
    }
}

/// The line over the shop's card removal: it is paid for and done by a single choose.
pub const SHOP_REMOVAL_HINT: &str =
    "Choose a card to remove (you pay for it); one choose removes it for good.";

pub const INNATE_HINT: &str = "Make which card Innate? It is in your opening hand every fight.";

/// The closing line of a menu screen.
pub const MENU_DO: &str = "Do: choose N, deck, relics";

mod intents;
pub use intents::{IntentShape, Intents, intents, intents_moved};

#[cfg(test)]
mod tests;

/// What an event option's prize is, for the popup over it: a title, its tone and a sentence.
/// `count` is how many of them (relics come in twos).
pub fn gain_note(
    gain: gloam_core::event_room::Gain,
    count: usize,
) -> (String, crate::tone::Tone, String) {
    use crate::tone::Tone;
    use gloam_core::event_room::{Gain, PickKind};
    use gloam_core::rewards::RoomKind;
    let s = |t: &str| t.to_string();
    match gain {
        Gain::Gold(n) => (format!("{n} gold"), Tone::Gold, s("Spend it in shops.")),
        Gain::Relic if count > 1 => (
            format!("{count} random relics"),
            Tone::Accent,
            s(
                "Ones you don't own yet, chosen the way an elite's drop is. You see which when you take them.",
            ),
        ),
        Gain::Relic => (
            s("A random relic"),
            Tone::Accent,
            s(
                "One you don't own yet, chosen the way an elite's drop is. You see which when you take it.",
            ),
        ),
        Gain::Card(_) => (String::new(), Tone::Text, String::new()),
        Gain::Heal(p) => (
            format!("Heal {p}%"),
            Tone::Good,
            format!("Restores {p}% of your max HP, up to full."),
        ),
        Gain::Pick(PickKind::Upgrade) => (
            s("Upgrade a card"),
            Tone::Select,
            s("You choose a card in your deck. It becomes its upgraded version."),
        ),
        Gain::Pick(PickKind::Remove) => (
            s("Remove a card"),
            Tone::Select,
            s("You choose a card in your deck to remove for good. Eternal cards can't be chosen."),
        ),
        Gain::Pick(PickKind::Transform) => (
            s("Transform a card"),
            Tone::Select,
            s(
                "You choose a card in your deck. It is replaced by a random card, never the same one.",
            ),
        ),
        Gain::Fight(RoomKind::Elite) => (
            s("An elite fight"),
            Tone::Attack,
            s("The room becomes a fight against an elite, with an elite's rewards."),
        ),
        Gain::Fight(_) => (
            s("A fight"),
            Tone::Attack,
            s("The room becomes a fight, with the usual rewards."),
        ),
        Gain::GrayChoice => (
            s("Choose 1 of 3 gray cards"),
            Tone::Common,
            s(
                "Three different gray cards are shown, as after a fight. Pick one for your deck, or none. Gray cards belong to no character.",
            ),
        ),
        Gain::GrayRandom { count, rare_only } => {
            let kind = if rare_only { "rare gray" } else { "gray" };
            if count == 1 {
                (
                    format!("1 random {kind} card"),
                    Tone::Common,
                    format!("One {kind} card, chosen at random, joins your deck at once."),
                )
            } else {
                (
                    format!("{count} random {kind} cards"),
                    Tone::Common,
                    format!(
                        "{count} different {kind} cards, chosen at random, join your deck at once."
                    ),
                )
            }
        }
    }
}
