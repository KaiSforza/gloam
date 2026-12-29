//! One module per screen, and the router that picks the one to draw.
//!
//! The router matches on every `Screen` with no catch-all arm, so a screen added to the game
//! does not compile here until it has a place.

mod combat;
pub use combat::{CARD_SCALE, enemy_spot, hand_spot};
mod history;
mod hud;
mod library;
mod map;
mod menu;
mod new_run;
mod popup;
mod settings;
mod title;
mod viewer;

use crate::app::{Game, Pointer};
use crate::theme::{self, Rgb};
use crate::ui::{Click, Drawn, Fonts, Hover, Reach, Txt, panel, picture, txt};
use bevy::ecs::system::EntityCommands;
use bevy::prelude::*;
use bevy_vello::prelude::*;
use gloam_middle::command::Command;
use gloam_middle::session::{Mode, Screen, Session, Tip};

/// The key of the digit `i` (from 0): 1 to 9.
pub fn digit(i: usize) -> KeyCode {
    [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
        KeyCode::Digit5,
        KeyCode::Digit6,
        KeyCode::Digit7,
        KeyCode::Digit8,
        KeyCode::Digit9,
    ][i]
}

/// The color of a card's name: what kind of card it is.
pub fn card_tint(kind: gloam_core::card::CardKind) -> Rgb {
    use gloam_core::card::CardKind;
    match kind {
        CardKind::Attack => theme::ATTACK,
        CardKind::Skill => theme::SKILL,
        CardKind::Power => theme::POWER,
        CardKind::StatusCard => theme::STATUS,
        CardKind::Curse => theme::CURSE,
    }
}

/// What a card shows.
pub struct Face {
    pub name: String,
    pub cost: String,
    pub rules: String,
    /// The color of its name: its kind.
    pub tint: Rgb,
    /// It can be played now; a card that cannot is dimmed.
    pub usable: bool,
    /// The card whose picture goes in the window, if it is one.
    pub art: Option<gloam_core::card::CardRef>,
}

/// A card face, `scale` times its own size, at `at`.
pub fn spawn_card<'a>(
    commands: &'a mut Commands,
    assets: &AssetServer,
    fonts: &Fonts,
    face: &Face,
    at: Vec3,
    scale: f32,
) -> EntityCommands<'a> {
    let (name_color, cost_color, text_color) = if face.usable {
        (face.tint, theme::ENERGY, theme::TEXT)
    } else {
        (theme::DIM, theme::DIM, theme::DIM)
    };
    let mut e = commands.spawn(picture(assets, "card.svg", at, scale));
    e.with_children(|p| {
        if let Some(card) = face.art {
            p.spawn((
                crate::art::card_art(card),
                Transform::from_xyz(crate::art::WINDOW_AT.x, crate::art::WINDOW_AT.y, 0.5),
            ));
        }
        p.spawn(
            txt(face.name.clone())
                .size(24.0)
                .bold()
                .color(name_color)
                .at(24.0, 126.0)
                .build(fonts),
        );
        p.spawn(
            txt(face.cost.clone())
                .size(34.0)
                .bold()
                .color(cost_color)
                .at(-80.0, 130.0)
                .build(fonts),
        );
        p.spawn(
            txt(face.rules.clone())
                .size(20.0)
                .color(text_color)
                .wrap(200.0)
                .at(0.0, -50.0)
                .build(fonts),
        );
    });
    e
}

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
    pub fn button(
        &mut self,
        label: &str,
        at: Vec2,
        size: Vec2,
        edge: Rgb,
        cmd: impl Into<Option<Command>>,
    ) {
        self.row(label, "", at, size, edge, cmd.into());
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
    ) -> Entity {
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
                let fs = if size.y <= 44.0 { 18.0 } else { 28.0 };
                p.spawn(txt(title).size(fs).wrap(size.x - 20.0).build(fonts));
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
        e.id()
    }

    /// A button that also says what it is when the pointer rests on it.
    pub fn button_tip(
        &mut self,
        label: &str,
        (at, size, edge): (Vec2, Vec2, Rgb),
        cmd: Option<Command>,
        tip: Tip,
    ) {
        let id = self.row(label, "", at, size, edge, cmd);
        self.commands
            .entity(id)
            .insert(Hover(Command::Tip(Some(tip))));
    }

    /// A card face at `at` (its z is the layer), `scale` times its own size. The caller
    /// says what a click and the pointer do.
    pub fn card(&mut self, face: &Face, at: Vec3, scale: f32) -> EntityCommands<'_> {
        let mut e = spawn_card(self.commands, self.assets, self.fonts, face, at, scale);
        e.insert(Reach(Vec2::new(240.0, 340.0) / 2.0 * scale));
        e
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
    pointer.away = Some(Command::Tip(None));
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
    if ctx.session.mode == Mode::Run {
        hud::draw(&mut ctx);
    }
    match ctx.session.screen() {
        Screen::Title => title::draw(&mut ctx),
        Screen::NewRun => new_run::draw(&mut ctx),
        Screen::Combat => combat::draw(&mut ctx),
        Screen::Map => map::draw(&mut ctx),
        // Until each has a screen of its own, every other screen is its list of choices.
        Screen::History => history::draw(&mut ctx),
        Screen::Library => library::draw(&mut ctx),
        Screen::GameOver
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
    if ctx.session.mode == Mode::Run {
        viewer::open_keys(&mut ctx);
    }
    viewer::draw(&mut ctx);
    if ctx.session.viewer.open.is_none() {
        popup::tip(&mut ctx);
        popup::incense_menu(&mut ctx);
    }
    if let Some(n) = &ctx.session.notice {
        let line = txt(n.clone()).size(20.0).color(theme::BAD);
        ctx.text(line, Vec2::new(0.0, 312.0));
    }
    if ctx.session.options.open {
        settings::draw(&mut ctx);
    }
}
