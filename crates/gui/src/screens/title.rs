//! The main menu.

use super::Ctx;
use crate::theme;
use crate::ui::{Click, Reach, panel, txt};
use bevy::prelude::*;
use gloam_middle::command::Command;

/// The choices, in order: what they say, and what they do.
fn choices(ctx: &Ctx) -> Vec<(&'static str, Command)> {
    let mut v = vec![
        ("Start run", Command::StartRun),
        ("Quick Play", Command::QuickPlay),
    ];
    if ctx.session.resume.is_some() {
        v.insert(0, ("Continue", Command::Continue));
    }
    v.extend([
        ("Library", Command::OpenLibrary),
        ("History", Command::OpenHistory),
        ("Quit", Command::Quit),
    ]);
    v
}

pub fn draw(ctx: &mut Ctx) {
    ctx.commands.spawn((
        crate::ui::Drawn,
        txt("Gloam")
            .size(96.0)
            .bold()
            .color(theme::ACCENT)
            .at(0.0, 220.0)
            .build(ctx.fonts),
    ));
    for (i, (label, cmd)) in choices(ctx).into_iter().enumerate() {
        let y = 80.0 - 80.0 * i as f32;
        let size = Vec2::new(320.0, 60.0);
        ctx.commands
            .spawn((
                panel(
                    size,
                    theme::PANEL_LIT,
                    theme::GOLD,
                    14.0,
                    Vec3::new(0.0, y, 1.0),
                ),
                Click(cmd),
                Reach(size / 2.0),
            ))
            .with_children(|p| {
                p.spawn(txt(label).size(30.0).build(ctx.fonts));
            });
    }
}
