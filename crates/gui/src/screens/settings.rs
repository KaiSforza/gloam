//! The settings, over whatever screen is showing.

use super::Ctx;
use crate::theme;
use bevy::prelude::*;
use gloam_middle::command::Command;
use gloam_middle::options::SETTINGS;

pub fn draw(ctx: &mut Ctx) {
    // What was behind answers to nothing now.
    ctx.pointer.keys.clear();
    ctx.pointer.away = None;
    ctx.pointer.back = Some(Command::CloseSettings);
    ctx.pointer
        .keys
        .push((KeyCode::Enter, Command::CloseSettings));
    ctx.shade();
    let in_run = ctx.session.mode == gloam_middle::session::Mode::Run;
    ctx.dialog(
        Vec2::new(760.0, if in_run { 480.0 } else { 400.0 }),
        if in_run { "Menu" } else { "Settings" },
    );
    let base = if in_run { 110.0 } else { 50.0 };
    let options = &ctx.session.options;
    let rows: Vec<String> = (0..SETTINGS.len())
        .map(|i| format!("{}:  {}", SETTINGS[i].name, options.value(i)))
        .collect();
    for (i, row) in rows.iter().enumerate() {
        let y = base - 80.0 * i as f32;
        ctx.button(
            row,
            Vec2::new(0.0, y),
            Vec2::new(520.0, 64.0),
            theme::SELECT,
            Command::StepSetting(i),
        );
    }
    ctx.button(
        "Close",
        Vec2::new(0.0, base - 170.0),
        Vec2::new(240.0, 60.0),
        theme::DIM,
        Command::CloseSettings,
    );
    if in_run {
        ctx.button(
            "Main menu",
            Vec2::new(-130.0, base - 265.0),
            Vec2::new(240.0, 50.0),
            theme::DIM,
            Command::BackToMenu,
        );
        ctx.button(
            "Quit game",
            Vec2::new(130.0, base - 265.0),
            Vec2::new(240.0, 50.0),
            theme::BAD,
            Command::QuitGame,
        );
    }
    ctx.text(
        crate::ui::txt("Click a setting to change it")
            .size(18.0)
            .color(theme::DIM),
        Vec2::new(0.0, base - 215.0),
    );
}
