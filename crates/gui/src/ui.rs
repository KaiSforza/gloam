//! What screens are made of: text, panels, buttons, and what the pointer can do to them.
//!
//! Everything here is a Bevy bundle in view units (the view is at least 1280 by 720, with
//! the origin at its centre and up positive). A screen is drawn again from the `Session` after
//! every command, so nothing here keeps state of its own.

use crate::theme::{self, Rgb};
use bevy::prelude::*;
use bevy_vello::prelude::*;
use gloam_middle::command::Command;

/// The view is never smaller than this; a wider or taller window shows more around it.
pub const VIEW_W: f32 = 1280.0;
pub const VIEW_H: f32 = 720.0;

/// The fonts of the game.
#[derive(Resource, Clone)]
pub struct Fonts {
    pub regular: Handle<VelloFont>,
    pub bold: Handle<VelloFont>,
}

/// Everything a screen draws, so that all of it can be cleared and drawn again.
#[derive(Component)]
pub struct Drawn;

/// A click here does this.
#[derive(Component, Clone, Copy)]
pub struct Click(pub Command);

/// Pointing here does this (once, when the pointer arrives).
#[derive(Component, Clone, Copy)]
pub struct Hover(pub Command);

/// Half the size of what the pointer can act on, around its position.
#[derive(Component, Clone, Copy)]
pub struct Reach(pub Vec2);

/// A piece of text. Built up, then turned into a bundle with [`Txt::build`].
#[derive(Clone)]
pub struct Txt {
    value: String,
    size: f32,
    color: Rgb,
    bold: bool,
    width: Option<f32>,
    at: Vec2,
    left: bool,
}

pub fn txt(value: impl Into<String>) -> Txt {
    Txt {
        value: value.into(),
        size: 22.0,
        color: theme::TEXT,
        bold: false,
        width: None,
        at: Vec2::ZERO,
        left: false,
    }
}

impl Txt {
    pub fn size(mut self, size: f32) -> Txt {
        self.size = size;
        self
    }

    pub fn color(mut self, color: Rgb) -> Txt {
        self.color = color;
        self
    }

    pub fn bold(mut self) -> Txt {
        self.bold = true;
        self
    }

    /// Wrap at this width.
    pub fn wrap(mut self, width: f32) -> Txt {
        self.width = Some(width);
        self
    }

    /// Start here and run to the right, instead of being centred on it.
    pub fn left(mut self) -> Txt {
        self.left = true;
        self
    }

    /// Centred here, from the parent's centre.
    pub fn at(mut self, x: f32, y: f32) -> Txt {
        self.at = Vec2::new(x, y);
        self
    }

    pub fn build(self, fonts: &Fonts) -> impl Bundle {
        let font = if self.bold {
            fonts.bold.clone()
        } else {
            fonts.regular.clone()
        };
        (
            VelloText2d {
                value: self.value,
                style: VelloTextStyle {
                    font,
                    brush: peniko::Brush::Solid(theme::vello(self.color)),
                    font_size: self.size,
                    ..default()
                },
                max_advance: self.width,
                text_align: VelloTextAlign::Start,
            },
            if self.left {
                VelloTextAnchor::Left
            } else {
                VelloTextAnchor::Center
            },
            Transform::from_xyz(self.at.x, self.at.y, 1.0),
        )
    }
}

/// A rounded rectangle `size` big, centred at `at`, filled and edged.
pub fn panel(size: Vec2, fill: Rgb, edge: Rgb, radius: f64, at: Vec3) -> impl Bundle {
    let mut scene = VelloScene2d::new();
    let (w, h) = (size.x as f64 / 2.0, size.y as f64 / 2.0);
    let shape = kurbo::RoundedRect::new(-w, -h, w, h, radius);
    scene.fill(
        peniko::Fill::NonZero,
        kurbo::Affine::IDENTITY,
        theme::vello(fill),
        None,
        &shape,
    );
    scene.stroke(
        &kurbo::Stroke::new(3.0),
        kurbo::Affine::IDENTITY,
        theme::vello(edge),
        None,
        &shape,
    );
    (Drawn, scene, Transform::from_translation(at))
}

/// A vector picture from the assets, centred at `at`, `scale` times its own size.
pub fn picture(assets: &AssetServer, file: &'static str, at: Vec3, scale: f32) -> impl Bundle {
    (
        Drawn,
        VelloSvg2d(assets.load(file)),
        VelloSvgAnchor::Center,
        Transform::from_translation(at).with_scale(Vec3::splat(scale)),
    )
}
