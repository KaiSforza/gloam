//! One module per screen, and the router that picks the one to draw.
//!
//! The router matches on every `Screen` with no catch-all arm, so a screen added to the game
//! does not compile here until it has a place.

mod combat;
mod map;
mod menu;
mod new_run;
mod settings;
mod title;

use crate::app::{Game, Pointer};
use crate::theme::{self, Rgb};
use crate::ui::{Click, Drawn, Fonts, Reach, Txt, panel, txt};
use bevy::prelude::*;
use bevy_vello::prelude::*;
use gloam_middle::command::Command;
use gloam_middle::session::{Screen, Session};

/// What a screen is drawn with.
pub struct Ctx<'a, 'w, 's> {
    pub commands: &'a mut Commands<'w, 's>,
    pub assets: &'a AssetServer,
    pub fonts: &'a Fonts,
    pub session: &'a Session,
    pub pointer: &'a mut Pointer,
    /// What is drawn now goes in front of everything before it, up to this layer: a dialog
    /// raises it, and what is behind it can no longer be clicked.
    pub layer: f32,
}

impl Ctx<'_, '_, '_> {
    /// A button `size` big at `at`, edged in `edge`, that sends `cmd` when clicked.
    pub fn button(&mut self, label: &str, at: Vec2, size: Vec2, edge: Rgb, cmd: Command) {
        self.row(label, "", at, size, edge, Some(cmd));
    }

    /// A panel with a title and, under it, what it does. It sends `cmd` when clicked, if it
    /// has one.
    pub fn row(
        &mut self,
        title: &str,
        detail: &str,
        at: Vec2,
        size: Vec2,
        edge: Rgb,
        cmd: Option<Command>,
    ) {
        let fonts = self.fonts;
        let mut e = self.commands.spawn((
            panel(
                size,
                theme::PANEL_LIT,
                edge,
                14.0,
                at.extend(self.layer + 2.0),
            ),
            Reach(size / 2.0),
        ));
        if let Some(cmd) = cmd {
            e.insert(Click(cmd));
        }
        e.with_children(|p| {
            if detail.is_empty() {
                p.spawn(txt(title).size(28.0).wrap(size.x - 20.0).build(fonts));
            } else {
                p.spawn(txt(title).size(26.0).bold().at(0.0, 12.0).build(fonts));
                p.spawn(
                    txt(detail)
                        .size(18.0)
                        .color(theme::DIM)
                        .wrap(size.x - 20.0)
                        .at(0.0, -14.0)
                        .build(fonts),
                );
            }
        });
    }

    /// Text at `at` on the page itself.
    pub fn text(&mut self, t: Txt, at: Vec2) {
        let fonts = self.fonts;
        self.commands
            .spawn((
                Drawn,
                Transform::from_translation(at.extend(self.layer + 3.0)),
                Visibility::default(),
            ))
            .with_children(|p| {
                p.spawn(t.build(fonts));
            });
    }

    /// Dim everything drawn so far and stop it being clicked: what comes next is a dialog.
    pub fn shade(&mut self) {
        self.layer += 200.0;
        let mut scene = VelloScene2d::new();
        scene.fill(
            peniko::Fill::NonZero,
            kurbo::Affine::IDENTITY,
            peniko::Color::new([0.0, 0.0, 0.0, 0.65]),
            None,
            &kurbo::Rect::new(-4000.0, -4000.0, 4000.0, 4000.0),
        );
        self.commands.spawn((
            Drawn,
            scene,
            Transform::from_xyz(0.0, 0.0, self.layer),
            Reach(Vec2::splat(4000.0)),
        ));
    }

    /// A framed box `size` big in the middle, with a title, over the shade.
    pub fn dialog(&mut self, size: Vec2, title: &str) {
        self.commands.spawn(panel(
            size,
            theme::PANEL_LIT,
            theme::SELECT,
            18.0,
            Vec3::new(0.0, 0.0, self.layer + 1.0),
        ));
        self.text(
            txt(title).size(30.0).bold(),
            Vec2::new(0.0, size.y / 2.0 - 34.0),
        );
    }
}

/// Draw the screen again whenever the game changed.
pub fn draw(
    mut commands: Commands,
    assets: Res<AssetServer>,
    fonts: Res<Fonts>,
    game: Res<Game>,
    mut pointer: ResMut<Pointer>,
    old: Query<Entity, With<Drawn>>,
) {
    if !game.is_changed() {
        return;
    }
    old.iter().for_each(|e| commands.entity(e).despawn());
    pointer.away = None;
    pointer.back = None;
    pointer.keys.clear();
    let mut ctx = Ctx {
        commands: &mut commands,
        assets: &assets,
        fonts: &fonts,
        session: &game.0,
        pointer: &mut pointer,
        layer: 0.0,
    };
    match ctx.session.screen() {
        Screen::Title => title::draw(&mut ctx),
        Screen::NewRun => new_run::draw(&mut ctx),
        Screen::Combat => combat::draw(&mut ctx),
        Screen::Map => map::draw(&mut ctx),
        // Until each has a screen of its own, every other screen is its list of choices.
        Screen::Library
        | Screen::History
        | Screen::GameOver
        | Screen::Victory
        | Screen::Ancient
        | Screen::Rewards
        | Screen::QuickPool
        | Screen::Rest
        | Screen::Shop
        | Screen::QuickShop
        | Screen::Event
        | Screen::ActComplete => menu::draw(&mut ctx),
    }
    if ctx.session.options.open {
        settings::draw(&mut ctx);
    }
}
