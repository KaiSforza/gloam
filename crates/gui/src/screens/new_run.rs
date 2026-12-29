//! The start-run dialog: who to play, what they start with, the seed.

use super::Ctx;
use crate::theme::{self, Rgb};
use crate::ui::{Click, Reach, panel, picture, txt};
use bevy::prelude::*;
use gloam_core::card::CardId;
use gloam_core::character::Character;
use gloam_middle::command::Command;

const PANEL_W: f32 = 300.0;
const PANEL_H: f32 = 300.0;

/// A character's color: their card borders.
fn color(ch: Character) -> Rgb {
    match ch {
        Character::Haunter => [184, 156, 240],
        Character::Keeper => [240, 176, 88],
        Character::Witch => [122, 184, 124],
    }
}

pub fn draw(ctx: &mut Ctx) {
    let menu = &ctx.session.menu;
    let chosen = menu.character;
    let n = Character::ALL.len();
    let at = Character::ALL
        .iter()
        .position(|c| *c == chosen)
        .unwrap_or(0);
    let editing = menu.editing.is_some();

    let heading = if menu.quick {
        "Quick Play: choose who walks the Mire"
    } else {
        "Choose who walks the Mire"
    };
    ctx.text(txt(heading).size(32.0).bold(), Vec2::new(0.0, 335.0));

    // The portraits, side by side.
    for (i, ch) in Character::ALL.iter().enumerate() {
        let x = (i as f32 - (n as f32 - 1.0) / 2.0) * (PANEL_W + 30.0);
        let selected = *ch == chosen;
        let edge = if selected { color(*ch) } else { theme::DIM };
        let size = Vec2::new(PANEL_W, PANEL_H);
        let spawn_at = Vec3::new(x, 150.0, 1.0);
        let fonts = ctx.fonts;
        ctx.commands
            .spawn((
                panel(size, theme::PANEL_LIT, edge, 18.0, spawn_at),
                Click(Command::PickCharacter(i)),
                Reach(size / 2.0),
            ))
            .with_children(|p| {
                p.spawn(
                    txt(ch.name())
                        .size(30.0)
                        .bold()
                        .color(edge)
                        .at(0.0, -58.0)
                        .build(fonts),
                );
                p.spawn(
                    txt(ch.tagline())
                        .size(18.0)
                        .color(theme::DIM)
                        .wrap(PANEL_W - 30.0)
                        .at(0.0, -112.0)
                        .build(fonts),
                );
            });
        // The figure, in the character's color when chosen.
        ctx.commands.spawn(picture(
            ctx.assets,
            "player.svg",
            Vec3::new(x, 200.0, 2.0),
            0.8,
        ));
    }

    details(ctx, chosen);

    // The seed, and the way on or back.
    let seed_text = match &ctx.session.menu.editing {
        Some(t) => format!("Seed  {t}_"),
        None => format!("Seed  {}", ctx.session.menu.seed),
    };
    let seed_edge = if editing { theme::SELECT } else { theme::DIM };
    ctx.row(
        &seed_text,
        "",
        Vec2::new(-330.0, -300.0),
        Vec2::new(330.0, 60.0),
        seed_edge,
        Some(if editing {
            Command::CommitSeed
        } else {
            Command::EditSeed
        }),
    );
    ctx.button(
        "Begin",
        Vec2::new(10.0, -300.0),
        Vec2::new(200.0, 60.0),
        theme::GOLD,
        Command::Begin,
    );
    ctx.button(
        "Back",
        Vec2::new(240.0, -300.0),
        Vec2::new(200.0, 60.0),
        theme::DIM,
        Command::CloseScreen,
    );
    let hint = if editing {
        "Type the seed   Backspace delete   Enter set   Esc cancel"
    } else {
        "Left/Right choose   Enter begin   r random seed   e edit seed   Esc back"
    };
    ctx.text(
        txt(hint).size(18.0).color(theme::DIM),
        Vec2::new(0.0, -345.0),
    );

    if editing {
        ctx.pointer.back = Some(Command::CancelSeedEdit);
    } else {
        ctx.pointer.back = Some(Command::CloseScreen);
        let keys = &mut ctx.pointer.keys;
        keys.push((KeyCode::ArrowLeft, Command::PickCharacter((at + n - 1) % n)));
        keys.push((KeyCode::ArrowRight, Command::PickCharacter((at + 1) % n)));
        keys.push((KeyCode::Tab, Command::PickCharacter((at + 1) % n)));
        keys.push((KeyCode::Enter, Command::Begin));
        keys.push((KeyCode::KeyR, Command::RandomSeed));
        keys.push((KeyCode::KeyE, Command::EditSeed));
    }
}

/// What the character starts with: health, energy, relic and deck.
fn details(ctx: &mut Ctx, ch: Character) {
    let edge = color(ch);
    let size = Vec2::new(1100.0, 230.0);
    let center = Vec3::new(0.0, -135.0, 1.0);
    ctx.commands
        .spawn(panel(size, theme::PANEL, edge, 14.0, center));
    let relic = ch.starter_relic();
    ctx.text(
        txt(format!("Health  {}", ch.spec().starting_hp()))
            .size(24.0)
            .bold()
            .color(theme::GOOD)
            .left(),
        Vec2::new(-380.0, -70.0),
    );
    ctx.text(
        txt(format!("Energy  {} a turn", ch.base_energy()))
            .size(24.0)
            .bold()
            .color(theme::SELECT)
            .left(),
        Vec2::new(-380.0, -105.0),
    );
    ctx.text(
        txt("Starting relic").size(18.0).color(theme::DIM).left(),
        Vec2::new(-380.0, -145.0),
    );
    ctx.text(
        txt(relic.name())
            .size(22.0)
            .bold()
            .color(theme::GOLD)
            .left(),
        Vec2::new(-380.0, -172.0),
    );
    ctx.text(
        txt(relic.description()).size(17.0).wrap(300.0).left(),
        Vec2::new(-380.0, -215.0),
    );

    // The starting deck, one line per card, with how many.
    let mut deck: Vec<(CardId, usize)> = Vec::new();
    for id in ch.starter_deck() {
        match deck.iter_mut().find(|(c, _)| *c == id) {
            Some((_, n)) => *n += 1,
            None => deck.push((id, 1)),
        }
    }
    let total: usize = deck.iter().map(|(_, n)| n).sum();
    ctx.text(
        txt(format!("Starting deck ({total} cards)"))
            .size(18.0)
            .color(theme::DIM)
            .left(),
        Vec2::new(90.0, -50.0),
    );
    for (i, (id, n)) in deck.iter().enumerate() {
        let def = id.def();
        let line = format!(
            "{n}x {} [{}] {}",
            def.name,
            def.cost_label(),
            def.description()
        );
        ctx.text(
            txt(line).size(17.0).wrap(600.0).left(),
            Vec2::new(90.0, -82.0 - 26.0 * i as f32),
        );
    }
}
