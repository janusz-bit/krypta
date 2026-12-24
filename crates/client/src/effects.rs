//! Krótkie efekty, które same znikają: liczby obrażeń, pociski i fala czaru.

use crate::figures::Troupe;
use crate::hud::CEILING;
use crate::input::Eye;
use crate::theme::{self, Face, Theme};
use bevy::prelude::*;
use std::f32::consts::FRAC_PI_2;

/// Usuwane przy zmianie misji.
#[derive(Component)]
pub struct Fleeting;

#[derive(Component)]
pub struct Rise {
    at: Vec3,
    age: f32,
}

#[derive(Component)]
pub struct Flight {
    from: Vec3,
    to: Vec3,
    age: f32,
    length: f32,
    arc: f32,
}

#[derive(Component)]
pub struct Wave {
    age: f32,
    radius: f32,
}

const RISE_SECONDS: f32 = 0.95;
const WAVE_SECONDS: f32 = 0.42;

pub fn float(commands: &mut Commands, theme: &Theme, at: Vec3, text: &str, hurts: bool) {
    let (size, color) = if hurts { (34.0, theme::WOUND) } else { (24.0, theme::DUST) };
    commands.spawn((
        Fleeting,
        Rise { at, age: 0.0 },
        Node { position_type: PositionType::Absolute, ..default() },
        theme.text(text, Face::Title, size, color),
        TextShadow { offset: Vec2::splat(2.0), color: theme::NIGHT },
        GlobalZIndex(1),
        Visibility::Hidden,
    ));
}

/// Wystrzeliwuje pocisk i zwraca czas lotu.
pub fn shoot(
    commands: &mut Commands,
    troupe: &Troupe,
    materials: &mut Assets<StandardMaterial>,
    from: Vec3,
    to: Vec3,
    magic: Option<Color>,
) -> f32 {
    let (from, to) = (from + Vec3::Y * 1.35, to + Vec3::Y * 1.2);
    let length = (from.distance(to) * 0.024).max(0.13);
    let glow = StandardMaterial { base_color: magic.unwrap_or(theme::BONE), unlit: true, ..default() };
    commands.spawn((
        Fleeting,
        Flight { from, to, age: 0.0, length, arc: if magic.is_some() { 0.0 } else { 0.5 } },
        Mesh3d(if magic.is_some() { troupe.bolt.clone() } else { troupe.arrow.clone() }),
        MeshMaterial3d(materials.add(glow)),
        Transform::from_translation(from)
            .with_rotation(Quat::from_rotation_arc(Vec3::Y, (to - from).normalize_or(Vec3::Y))),
    ));
    length
}

pub fn burst(
    commands: &mut Commands,
    troupe: &Troupe,
    materials: &mut Assets<StandardMaterial>,
    at: Vec3,
    radius: f32,
) {
    let glow = StandardMaterial {
        base_color: theme::CANDLE,
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        cull_mode: None,
        ..default()
    };
    commands.spawn((
        Fleeting,
        Wave { age: 0.0, radius },
        Mesh3d(troupe.wave.clone()),
        MeshMaterial3d(materials.add(glow)),
        Transform::from_translation(at + Vec3::Y * 0.25)
            .with_rotation(Quat::from_rotation_x(-FRAC_PI_2))
            .with_scale(Vec3::splat(0.2)),
    ));
}

pub fn rise(
    time: Res<Time>,
    eye: Single<(&Camera, &GlobalTransform), With<Eye>>,
    mut floats: Query<(Entity, &mut Rise, &mut Node, &ComputedNode, &mut TextColor, &mut Visibility)>,
    mut commands: Commands,
) {
    let (camera, view) = *eye;
    for (entity, mut float, mut node, computed, mut color, mut visibility) in &mut floats {
        float.age += time.delta_secs();
        let t = float.age / RISE_SECONDS;
        if t >= 1.0 {
            commands.entity(entity).despawn();
            continue;
        }
        let Ok(p) = camera.world_to_viewport(view, float.at) else { continue };
        let size = computed.size() * computed.inverse_scale_factor();
        node.left = px(p.x - size.x / 2.0);
        node.top = px((p.y - size.y).max(CEILING + 34.0) - 34.0 * (1.0 - (1.0 - t).powi(2)));
        color.0.set_alpha(((1.0 - t) * 3.0).min(1.0));
        // Pierwsza klatka nie zna jeszcze rozmiaru tekstu.
        if size.x > 0.0 {
            visibility.set_if_neq(Visibility::Inherited);
        }
    }
}

pub fn fly(time: Res<Time>, mut flights: Query<(Entity, &mut Flight, &mut Transform)>, mut commands: Commands) {
    for (entity, mut flight, mut transform) in &mut flights {
        flight.age += time.delta_secs();
        let t = flight.age / flight.length;
        if t >= 1.0 {
            commands.entity(entity).despawn();
            continue;
        }
        let lift = Vec3::Y * (t * std::f32::consts::PI).sin() * flight.arc;
        transform.translation = flight.from.lerp(flight.to, t) + lift;
    }
}

pub fn spread(
    time: Res<Time>,
    mut waves: Query<(Entity, &mut Wave, &mut Transform, &MeshMaterial3d<StandardMaterial>)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut commands: Commands,
) {
    for (entity, mut wave, mut transform, material) in &mut waves {
        wave.age += time.delta_secs();
        let t = wave.age / WAVE_SECONDS;
        if t >= 1.0 {
            commands.entity(entity).despawn();
            continue;
        }
        transform.scale = Vec3::splat(0.2 + wave.radius * (1.0 - (1.0 - t).powi(3)));
        if let Some(mut material) = materials.get_mut(material) {
            material.base_color.set_alpha(0.85 * (1.0 - t));
        }
    }
}
