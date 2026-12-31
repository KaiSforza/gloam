//! Dumps every enemy, boss icon, ancient, emblem, card and character pose, with the exact
//! colours the enemies and characters are drawn in, so two builds of the art can be compared
//! with `diff` (the golden check of the sprite migration).
//! Usage: cargo run -q -p gloam --example art_dump > /tmp/claude-1000/opencode/golden-before.txt

use gloam_core::ancient::Ancient;
use gloam_core::card::CardId;
use gloam_core::character::Character;
use gloam_core::encounter::EncounterId;
use gloam_core::enemy::EnemyKind;
use gloam_tui::art::{Pose, ancient, boss_icon, character, emblem, enemy_icon, frame, poses};
use gloam_tui::widgets::{Tone, card_art, enemy_art, enemy_lines, player_lines_posed};
use ratatui::style::Color;

fn main() {
    for kind in EnemyKind::ALL {
        println!("enemy {kind:?} icon {:?}", enemy_icon(kind));
        println!("art {:?}", enemy_art(kind));
        let tones = [
            ("normal", Tone::Normal),
            ("dim", Tone::Dim),
            ("bright", Tone::Bright),
            ("flash", Tone::Flash(Color::Rgb(255, 0, 0))),
        ];
        for (name, tone) in tones {
            for line in enemy_lines(enemy_art(kind), kind, tone) {
                println!("{name} {line:?}");
            }
        }
        // Art that is not the sprite's own (the dying and crumbling pictures) is coloured
        // by rule: shut the eyes and shift a row to cover that path.
        let altered: Vec<String> = enemy_art(kind)
            .iter()
            .map(|l| l.replace('◉', "─"))
            .collect();
        let refs: Vec<&str> = altered.iter().map(String::as_str).collect();
        for line in enemy_lines(&refs, kind, Tone::Normal) {
            println!("altered {line:?}");
        }
    }
    for id in EncounterId::ALL {
        println!("boss {id:?} {:?}", boss_icon(id));
    }
    for who in Ancient::ALL {
        println!("ancient {who:?} {:?}", ancient(who));
        println!("emblem {who:?} {:?}", emblem(who));
    }
    for id in CardId::ALL {
        println!("card {id:?} {:?}", card_art(id));
    }
    for who in Character::ALL {
        println!(
            "character {who:?} width {} portrait {:?}",
            poses(who).width(),
            character(who)
        );
        for pose in Pose::ALL {
            let f = frame(who, pose);
            println!("pose {who:?} {pose:?} {:?} {:?}", f.art, f.parts);
            let tones = [
                Tone::Normal,
                Tone::Dim,
                Tone::Bright,
                Tone::Flash(Color::Rgb(255, 0, 0)),
            ];
            for tone in tones {
                for blink in [false, true] {
                    for line in player_lines_posed(who, pose, tone, blink, Some(1234)) {
                        println!("{who:?} {pose:?} {tone:?} {blink} {line:?}");
                    }
                }
            }
        }
    }
}
