//! Kolory, kroje i ikony. Motyw: krypta oświetlona świecami.

use bevy::prelude::*;
use bevy::text::{FontSize, FontSource};
use krypta_core::{Kind, Side};

pub const NIGHT: Color = Color::srgb_u8(0x11, 0x18, 0x1a);
pub const STONE: Color = Color::srgb_u8(0x1c, 0x26, 0x28);
pub const STONE_HIGH: Color = Color::srgb_u8(0x27, 0x33, 0x36);
pub const STONE_LIT: Color = Color::srgb_u8(0x34, 0x43, 0x46);
pub const SEAM: Color = Color::srgb_u8(0x3b, 0x49, 0x4b);
pub const BONE: Color = Color::srgb_u8(0xea, 0xdf, 0xc8);
pub const DUST: Color = Color::srgb_u8(0xa9, 0xa3, 0x92);
pub const ASH: Color = Color::srgb_u8(0x74, 0x75, 0x6d);
pub const CANDLE: Color = Color::srgb_u8(0xe2, 0xa2, 0x4c);
pub const CANDLE_LIT: Color = Color::srgb_u8(0xef, 0xb3, 0x64);
pub const CANDLE_OUT: Color = Color::srgb_u8(0x6b, 0x54, 0x31);
pub const VERDIGRIS: Color = Color::srgb_u8(0x6f, 0xa7, 0x96);
pub const OXBLOOD: Color = Color::srgb_u8(0xb9, 0x52, 0x3f);
pub const WOUND: Color = Color::srgb_u8(0xf0, 0xb7, 0xa4);
pub const INK: Color = Color::srgb_u8(0x24, 0x1a, 0x0c);

/// Jeden promień zaokrąglenia dla paneli i przycisków.
pub const RADIUS: Val = Val::Px(6.0);

pub fn side_color(side: Side) -> Color {
    match side {
        Side::Party => VERDIGRIS,
        Side::Enemies => OXBLOOD,
    }
}

#[derive(Clone, Copy)]
pub enum Face {
    Regular,
    Bold,
    Title,
}

const ICONS: [&str; 10] =
    ["longsword", "javelin", "fire_bolt", "quarterstaff", "shatter", "dash", "end_turn", "missions", "log", "flame"];

const PORTRAITS: [&str; 6] = ["fighter", "wizard", "skeleton", "skeleton_archer", "skeleton_mage", "skeleton_captain"];

#[derive(Resource)]
pub struct Theme {
    fonts: [Handle<Font>; 3],
    icons: Vec<Handle<Image>>,
    portraits: Vec<Handle<Image>>,
}

impl FromWorld for Theme {
    fn from_world(world: &mut World) -> Self {
        let assets = world.resource::<AssetServer>();
        let image = |name: &&str| assets.load(format!("ui/{name}.png"));
        Self {
            fonts: ["AlegreyaSans-Regular", "AlegreyaSans-Bold", "AlegreyaSansSC-ExtraBold"]
                .map(|f| assets.load(format!("fonts/{f}.ttf"))),
            icons: ICONS.iter().map(image).collect(),
            portraits: PORTRAITS.iter().map(image).collect(),
        }
    }
}

impl Theme {
    pub fn handles(&self) -> impl Iterator<Item = UntypedHandle> + '_ {
        let images = self.icons.iter().chain(&self.portraits).map(|i| i.clone().untyped());
        self.fonts.iter().map(|f| f.clone().untyped()).chain(images)
    }

    pub fn icon(&self, name: &str) -> Handle<Image> {
        let i = ICONS.iter().position(|i| *i == name).unwrap_or(0);
        self.icons[i].clone()
    }

    pub fn portrait(&self, kind: Kind) -> Handle<Image> {
        self.portraits[kind as usize].clone()
    }

    /// Tekst, który nie przechwytuje wskaźnika.
    pub fn text<T: Into<String>>(&self, text: T, face: Face, size: f32, color: Color) -> impl Bundle + use<T> {
        let font = FontSource::Handle(self.fonts[face as usize].clone());
        (
            Text::new(text),
            TextFont { font, font_size: FontSize::Px(size), ..default() },
            TextColor(color),
            Pickable::IGNORE,
        )
    }
}
