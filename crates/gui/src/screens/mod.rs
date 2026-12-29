//! One module per screen, and the router that picks the one to draw.
//!
//! The router matches on every `Screen` with no catch-all arm, so a screen added to the game
//! does not compile here until it has a place.

mod combat;
mod menu;
mod title;

use crate::app::{Game, Pointer};
use crate::ui::{Drawn, Fonts};
use bevy::prelude::*;
use gloam_middle::session::{Screen, Session};

/// What a screen is drawn with.
pub struct Ctx<'a, 'w, 's> {
    pub commands: &'a mut Commands<'w, 's>,
    pub assets: &'a AssetServer,
    pub fonts: &'a Fonts,
    pub session: &'a Session,
    pub pointer: &'a mut Pointer,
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
    let mut ctx = Ctx {
        commands: &mut commands,
        assets: &assets,
        fonts: &fonts,
        session: &game.0,
        pointer: &mut pointer,
    };
    match ctx.session.screen() {
        Screen::Title => title::draw(&mut ctx),
        Screen::Combat => combat::draw(&mut ctx),
        // Until each has a screen of its own, every other screen is its list of choices.
        Screen::NewRun
        | Screen::Library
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
        | Screen::ActComplete
        | Screen::Map => menu::draw(&mut ctx),
    }
}
