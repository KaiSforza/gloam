//! A simple bot that plays whole runs with no model, for balance numbers.
//!
//! Usage: cargo run --release -p gloam-harness --example balance -- [GAMES] [START] [haunter|keeper|both]
//!
//! Prints one `FIGHT` line per fight (tab separated) and one `RESULT` line per run.
//! The bot is greedy: block when the enemies' intents need it, play powers, then attack the
//! weakest enemy. It reads fights like a modest player, so treat its numbers as a floor.
//! Collect them with `scripts/balance.nu`.

use gloam_core::card::{CardKind, CardTarget};
use gloam_core::combat::Phase;
use gloam_core::incense::Reach;
use gloam_core::rewards::RoomKind;
use gloam_core::seed::Seed;
use gloam_harness::{Game, parse_character};
use gloam_middle::entry::Preview;
use gloam_middle::session::Screen;

const STEP_LIMIT: usize = 6000;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let games: u64 = args.first().and_then(|a| a.parse().ok()).unwrap_or(20);
    let start: u64 = args.get(1).and_then(|a| a.parse().ok()).unwrap_or(0);
    let who = args.get(2).map(String::as_str).unwrap_or("both");
    let chars: Vec<&str> = if who == "both" {
        vec!["haunter", "keeper"]
    } else {
        vec![who]
    };
    for i in start..start + games {
        for name in &chars {
            // Spread the seeds out so neighbours differ.
            let bits = (i + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xA5A5;
            let seed = Seed::from_bits(bits);
            let character = parse_character(name).expect("character");
            play_run(Game::new(seed, character), name);
        }
    }
}

fn tier_name(t: RoomKind) -> &'static str {
    match t {
        RoomKind::Boss => "boss",
        RoomKind::Elite => "elite",
        _ => "normal",
    }
}

struct Fight {
    enc: String,
    tier: &'static str,
    act: u32,
    floor: u32,
    hp_before: i32,
    max_hp: i32,
}

fn play_run(mut g: Game, name: &str) {
    let mut fight: Option<Fight> = None;
    let mut steps = 0;
    while !g.is_over() && steps < STEP_LIMIT {
        steps += 1;
        let cmd = match g.session().screen() {
            Screen::Combat => {
                let ui = g.session().combat.as_ref().expect("combat");
                let c = &ui.combat;
                if fight.is_none() {
                    fight = Some(Fight {
                        enc: ui.encounter.name().to_string(),
                        tier: tier_name(ui.encounter.tier()),
                        act: g.session().run.act,
                        floor: g
                            .session()
                            .run
                            .position
                            .map(|id| g.session().run.map.node(id).floor as u32 + 1)
                            .unwrap_or(0),
                        hp_before: c.player.hp,
                        max_hp: c.player.max_hp,
                    });
                }
                match c.phase {
                    Phase::Won | Phase::Lost => {
                        let f = fight.take().expect("fight");
                        println!(
                            "FIGHT\t{name}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                            g.session().run.seed,
                            f.act,
                            f.floor,
                            f.enc,
                            f.tier,
                            f.hp_before,
                            c.player.hp.max(0),
                            f.max_hp,
                            c.turn,
                        );
                        if c.phase == Phase::Lost {
                            println!("DEATH\t{name}\t{}\t{}", g.session().run.seed, f.enc);
                        }
                        "continue".to_string()
                    }
                    Phase::Discarding { .. } => "discard 1".to_string(),
                    Phase::Choosing { .. } => "choose 1".to_string(),
                    Phase::PickingCard { .. } => "pick 1".to_string(),
                    // The bot keeps nothing: `end` says the (no) marked cards are enough.
                    Phase::Keeping { .. } => "end".to_string(),
                    Phase::PickingIncense => {
                        let slot = c
                            .incense
                            .iter()
                            .position(|i| i.is_some_and(|i| i.reach() != Reach::Ally))
                            .map_or(1, |s| s + 1);
                        format!("pick {slot}")
                    }
                    Phase::PlayerTurn => combat_move(c),
                }
            }
            Screen::Map => map_move(&g),
            Screen::GameOver | Screen::Victory => break,
            _ => choose(&g),
        };
        if g.apply(&cmd).is_err() {
            // Whatever it was, step past it.
            if g.apply("end anyway").is_err() && g.apply("choose 1").is_err() {
                g.apply("continue").ok();
            }
        }
    }
    if steps >= STEP_LIMIT {
        eprintln!("STUCK\n{}", g.view());
    }
    println!("{}\t{name}", g.result());
}

/// The next command in a fight.
fn combat_move(c: &gloam_core::combat::Combat) -> String {
    let incoming: i32 = (0..c.enemies.len())
        .filter(|&i| c.enemies[i].is_alive())
        .filter_map(|i| c.intent(i).attack)
        .map(|(d, h)| d * h as i32)
        .sum();
    let need = incoming - c.player.block;
    let mut block_card = None;
    let mut power_card = None;
    let mut attack_card = None;
    let mut other_card = None;
    for (i, card) in c.hand.iter().enumerate() {
        if !c.can_play(i) {
            continue;
        }
        let def = card.def();
        let is_block = def.description().contains("Block");
        let slot = if def.kind == CardKind::Power {
            &mut power_card
        } else if def.kind == CardKind::Attack {
            &mut attack_card
        } else if is_block {
            &mut block_card
        } else {
            &mut other_card
        };
        if slot.is_none() {
            *slot = Some(i);
        }
    }
    let pick = if need > 0 && block_card.is_some() {
        block_card
    } else {
        power_card
            .or(attack_card)
            .or(other_card)
            .or(if need > 0 { block_card } else { None })
    };
    let Some(i) = pick else {
        return "end anyway".to_string();
    };
    let def = c.hand[i].def();
    if def.target == CardTarget::Enemy {
        let t = (0..c.enemies.len())
            .filter(|&k| c.enemies[k].is_alive())
            .min_by_key(|&k| c.enemies[k].hp)
            .unwrap_or(0);
        format!("play {} {}", i + 1, t + 1)
    } else {
        format!("play {}", i + 1)
    }
}

/// Rest when hurt, shop with gold, avoid elites unless healthy, else the first fight.
fn map_move(g: &Game) -> String {
    let run = &g.session().run;
    let hurt = run.hp * 100 < run.max_hp * 65;
    let healthy = run.hp * 100 >= run.max_hp * 80;
    let mut best = (i32::MIN, 0);
    for (i, id) in g.session().available_nodes().into_iter().enumerate() {
        let s = match run.map.node(id).kind.name() {
            "Rest" if hurt => 9,
            "Rest" => 3,
            "Shop" if run.gold >= 100 => 8,
            "Shop" => 2,
            "Elite" if healthy => 7,
            "Elite" => -5,
            "Event" => 4,
            "Treasure" => 8,
            _ => 5,
        };
        if s > best.0 {
            best = (s, i);
        }
    }
    format!("node {}", best.1 + 1)
}

/// Which option to take on a screen that is not a fight or the map.
fn choose(g: &Game) -> String {
    let session = g.session();
    let run = &session.run;
    let entries = session.entries();
    if session.pick_kind().is_some() {
        let first = entries.iter().position(|e| e.enabled).unwrap_or(0);
        return format!("choose {}", first + 1);
    }
    let hurt = run.hp * 100 < run.max_hp * 70;
    let mut best = (i32::MIN, 0);
    for (i, e) in entries.iter().enumerate() {
        if !e.enabled {
            continue;
        }
        let t = e.title.to_lowercase();
        let has = |f: fn(&Preview) -> bool| e.previews.iter().any(f);
        let mut s = if t.contains("register") {
            0
        } else if has(|p| matches!(p, Preview::Relic(_))) {
            10
        } else if has(|p| matches!(p, Preview::Card(_))) {
            if run.deck.len() < 24 { 5 } else { 1 }
        } else if t.contains("gold") {
            8
        } else if t.contains("rest") || t.contains("heal") {
            if hurt { 9 } else { 3 }
        } else if t.contains("upgrade") || t.contains("smith") {
            if hurt { 4 } else { 7 }
        } else if t.contains("skip") || t.contains("leave") || t.contains("continue") {
            2
        } else {
            3
        };
        if let Some(p) = e.price {
            // Shops: spend freely but keep a little for the next one.
            if p > run.gold {
                continue;
            }
            s -= 1;
        }
        // Earlier options are the gift, then the bargains.
        s = s * 10 - i as i32;
        if s > best.0 {
            best = (s, i);
        }
    }
    format!("choose {}", best.1 + 1)
}
