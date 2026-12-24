//! Mysz, dotyk, klawiatura i kamera.

use crate::board::{TILE, world};
use crate::desk::{Choice, Desk, Screen};
use crate::hud;
use crate::playback::Playback;
use bevy::input::mouse::MouseScrollUnit;
use bevy::picking::pointer::PointerId;
use bevy::prelude::*;
use krypta_core::Pos;

/// Kamera sceny.
#[derive(Component)]
pub struct Eye;

/// Kamera krążąca wokół punktu na planszy.
#[derive(Resource)]
pub struct Rig {
    yaw: f32,
    pitch: f32,
    radius: f32,
    target: Vec3,
    /// Dokąd kamera sama płynie. Przesunięcie przez gracza to przerywa.
    goal: Option<Vec3>,
    pressed: Vec2,
    pinch: Option<(f32, Vec2)>,
}

impl Default for Rig {
    fn default() -> Self {
        Self { yaw: 0.42, pitch: 0.88, radius: 26.0, target: Vec3::ZERO, goal: None, pressed: Vec2::ZERO, pinch: None }
    }
}

impl Rig {
    pub fn jump(&mut self, to: Vec3) {
        (self.target, self.goal) = (to, None);
    }

    pub fn glide(&mut self, to: Vec3) {
        self.goal = Some(to);
    }

    fn turn(&mut self, delta: Vec2) {
        self.yaw -= delta.x * 0.006;
        self.pitch = (self.pitch + delta.y * 0.005).clamp(0.4, 1.35);
    }

    fn zoom(&mut self, factor: f32) {
        self.radius = (self.radius * factor).clamp(11.0, 48.0);
    }

    /// Przesunięcie względem ekranu, nie osi mapy.
    fn pan(&mut self, right: f32, down: f32) {
        self.goal = None;
        let (sin, cos) = self.yaw.sin_cos();
        self.target += Vec3::new(right * cos + down * sin, 0.0, down * cos - right * sin);
    }

    fn drag(&mut self, delta: Vec2) {
        let scale = self.radius * 0.0012;
        self.pan(-delta.x * scale, -delta.y * scale);
    }
}

pub fn look(
    time: Res<Time>,
    window: Single<&Window>,
    desk: Res<Desk>,
    mut rig: ResMut<Rig>,
    mut eye: Single<&mut Transform, With<Eye>>,
) {
    if let Some(goal) = rig.goal {
        let rate = 1.0 - (-time.delta_secs() * 4.5).exp();
        rig.target = rig.target.lerp(goal, rate);
        if rig.target.distance_squared(goal) < 0.01 {
            rig.goal = None;
        }
    }
    if let Some(map) = desk.view.as_ref().and(desk.board) {
        rig.target = rig.target.clamp(Vec3::ZERO, Vec3::new(map.x as f32 * TILE, 0.0, map.y as f32 * TILE));
    }
    // Wąski ekran widzi mniej planszy, więc kamera się cofa.
    let aspect = window.width() / window.height().max(1.0);
    let radius = rig.radius * (1.0 / aspect.max(0.45)).clamp(1.0, 1.45);
    let offset = Quat::from_rotation_y(rig.yaw) * Quat::from_rotation_x(-rig.pitch) * Vec3::Z * radius;
    **eye = Transform::from_translation(rig.target + offset).looking_at(rig.target, Vec3::Y);
}

/// Pole planszy pod punktem ekranu.
fn pick(eye: (&Camera, &GlobalTransform), at: Vec2) -> Option<Pos> {
    let ray = eye.0.viewport_to_world(eye.1, at).ok()?;
    let point = ray.plane_intersection_point(Vec3::Y * 0.05, InfinitePlane3d::new(Vec3::Y))?;
    Some(Pos { x: (point.x / TILE).round() as i32, y: (point.z / TILE).round() as i32 })
}

type EyeQuery<'w, 's> = Single<'w, 's, (&'static Camera, &'static GlobalTransform), With<Eye>>;

// Zdarzenia wskaźnika wędrują z przycisków do okna. Plansza obsługuje tylko te,
// które zaczęły się w oknie, czyli poza interfejsem.

pub fn on_press(press: On<PointerPress>, windows: Query<(), With<Window>>, mut rig: ResMut<Rig>) {
    if windows.contains(press.original_event_target()) {
        rig.pressed = press.pointer.position;
    }
}

pub fn on_move(
    moved: On<PointerMove>,
    windows: Query<(), With<Window>>,
    buttons: Res<ButtonInput<MouseButton>>,
    eye: EyeQuery,
    mut desk: ResMut<Desk>,
) {
    if moved.entity != moved.original_event_target()
        || moved.pointer.id != PointerId::Mouse
        || buttons.get_pressed().len() > 0
    {
        return;
    }
    let over_board = windows.contains(moved.entity);
    let cell = over_board.then(|| pick(*eye, moved.pointer.position)).flatten();
    if desk.hover != cell {
        desk.hover = cell;
        desk.reaim = true;
    }
}

pub fn on_click(
    click: On<PointerClick>,
    windows: Query<(), With<Window>>,
    rig: Res<Rig>,
    eye: EyeQuery,
    mut desk: ResMut<Desk>,
    mut choices: MessageWriter<Choice>,
) {
    if !windows.contains(click.original_event_target()) || desk.screen != Screen::Play {
        return;
    }
    if click.button == PointerButton::Secondary {
        desk.mode = crate::desk::Mode::Free;
        desk.changed();
        return;
    }
    // Przeciągnięcie obraca kamerę i nie jest kliknięciem.
    if click.button != PointerButton::Primary || click.pointer.position.distance(rig.pressed) > 8.0 {
        return;
    }
    let Some(cell) = pick(*eye, click.pointer.position) else { return };
    if desk.hover != Some(cell) {
        desk.hover = Some(cell);
        desk.reaim = true;
    }
    if matches!(click.pointer.id, PointerId::Touch(_)) && desk.armed != Some(cell) {
        desk.armed = Some(cell);
        return;
    }
    choices.write(Choice::Cell(cell));
}

pub fn on_drag(drag: On<PointerDrag>, windows: Query<(), With<Window>>, touches: Res<Touches>, mut rig: ResMut<Rig>) {
    if !windows.contains(drag.original_event_target()) || touches.iter().count() > 1 {
        return;
    }
    match drag.button {
        PointerButton::Primary => rig.turn(drag.delta),
        _ => rig.drag(drag.delta),
    }
}

pub fn on_scroll(scroll: On<PointerScroll>, windows: Query<(), With<Window>>, mut rig: ResMut<Rig>) {
    if windows.contains(scroll.original_event_target()) {
        let lines = if scroll.unit == MouseScrollUnit::Pixel { scroll.y / 100.0 } else { scroll.y };
        rig.zoom((-lines * 0.12).clamp(-0.4, 0.4).exp());
    }
}

/// Dwa palce: przybliżanie i przesuwanie.
pub fn pinch(touches: Res<Touches>, mut rig: ResMut<Rig>) {
    let points: Vec<Vec2> = touches.iter().map(|t| t.position()).collect();
    let [a, b] = points[..] else {
        rig.pinch = None;
        return;
    };
    let now = (a.distance(b).max(1.0), (a + b) / 2.0);
    if let Some((spread, middle)) = rig.pinch.replace(now) {
        rig.zoom(spread / now.0);
        rig.drag(now.1 - middle);
    }
}

pub fn keys(
    time: Res<Time>,
    keyboard: Res<ButtonInput<KeyCode>>,
    playback: Res<Playback>,
    mut desk: ResMut<Desk>,
    mut rig: ResMut<Rig>,
    mut choices: MessageWriter<Choice>,
) {
    if desk.screen != Screen::Play {
        return;
    }
    let held = |codes: [KeyCode; 2]| f32::from(keyboard.any_pressed(codes));
    let right = held([KeyCode::KeyD, KeyCode::ArrowRight]) - held([KeyCode::KeyA, KeyCode::ArrowLeft]);
    let down = held([KeyCode::KeyS, KeyCode::ArrowDown]) - held([KeyCode::KeyW, KeyCode::ArrowUp]);
    if (right, down) != (0.0, 0.0) {
        let speed = time.delta_secs() * 16.0;
        rig.pan(right * speed, down * speed);
    }
    rig.yaw += (f32::from(keyboard.pressed(KeyCode::KeyE)) - f32::from(keyboard.pressed(KeyCode::KeyQ)))
        * time.delta_secs()
        * 1.8;

    if keyboard.just_pressed(KeyCode::Escape) {
        desk.mode = crate::desk::Mode::Free;
        desk.changed();
    }
    if keyboard.just_pressed(KeyCode::Space) {
        choices.write(if desk.speech.is_some() { Choice::Skip } else { Choice::EndTurn });
    }
    const DIGITS: [KeyCode; 6] =
        [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::Digit4, KeyCode::Digit5, KeyCode::Digit6];
    let actions = hud::actions(&desk, &playback);
    for (action, _) in actions.into_iter().zip(DIGITS).filter(|(a, key)| a.enabled && keyboard.just_pressed(*key)) {
        choices.write(action.choice);
    }
}

pub fn spawn_eye(mut commands: Commands) {
    commands.spawn((
        Eye,
        Camera3d::default(),
        // Bez tablicy barw, która powiększałaby pobierany plik.
        bevy::core_pipeline::tonemapping::Tonemapping::AcesFitted,
        Transform::from_translation(world(Pos { x: 0, y: 10 })),
    ));
}
