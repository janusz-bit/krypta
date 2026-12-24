//! Klient gry w Bevy. Nie zna zasad: pokazuje stan z `krypta-core` i wysyła komendy.

mod board;
mod desk;
mod effects;
mod figures;
mod hud;
mod input;
mod playback;
mod table;
mod theme;

use bevy::asset::AssetMetaCheck;
use bevy::gltf::{Gltf, GltfMesh};
use bevy::light::{CascadeShadowConfigBuilder, DirectionalLightShadowMap};
use bevy::prelude::*;
use bevy::window::WindowResolution;
use desk::{Desk, Screen};

fn main() {
    // Ekrany telefonów mają nawet trzy piksele na punkt; dwa wystarczą i nie dławią GPU.
    let ratio = web_sys::window().map_or(1.0, |w| w.device_pixel_ratio()).min(2.0) as f32;
    let window = Window {
        title: "Krypta".into(),
        canvas: Some("#stage".into()),
        fit_canvas_to_parent: true,
        resolution: WindowResolution::default().with_scale_factor_override(ratio),
        ..default()
    };
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin { primary_window: Some(window), ..default() })
                .set(AssetPlugin { meta_check: AssetMetaCheck::Never, ..default() }),
        )
        .insert_resource(ClearColor(theme::NIGHT))
        .insert_resource(GlobalAmbientLight { color: Color::srgb_u8(0x9f, 0xb4, 0xbc), brightness: 420.0, ..default() })
        .insert_resource(DirectionalLightShadowMap { size: 2048 })
        .init_resource::<theme::Theme>()
        .init_resource::<board::Kit>()
        .init_resource::<board::Fog>()
        .init_resource::<figures::Troupe>()
        .init_resource::<desk::Desk>()
        .init_resource::<input::Rig>()
        .init_resource::<playback::Playback>()
        .init_resource::<table::Table>()
        .insert_non_send(table::Link::Offline)
        .add_message::<table::Ask>()
        .add_message::<table::News>()
        .add_message::<desk::Choice>()
        .add_observer(figures::rigged)
        .add_observer(hud::on_click)
        .add_observer(input::on_press)
        .add_observer(input::on_move)
        .add_observer(input::on_click)
        .add_observer(input::on_drag)
        .add_observer(input::on_scroll)
        .add_systems(Startup, (input::spawn_eye, light))
        .add_systems(Update, unpack.run_if(resource_exists::<Loading>))
        .add_systems(
            Update,
            (
                table::talk,
                desk::receive,
                playback::play,
                desk::settle,
                (input::keys, input::pinch),
                desk::decide,
                desk::expire_toast,
                desk::aim,
                hud::draw,
                hud::style_buttons,
                input::look,
                board::shade,
                announce,
            )
                .chain()
                .run_if(not(resource_exists::<Loading>)),
        )
        .add_systems(
            Update,
            (
                figures::animate,
                figures::paint_bases,
                figures::carry_light,
                effects::fly,
                effects::spread,
                hud::make_tags,
            )
                .run_if(not(resource_exists::<Loading>)),
        )
        // Etykiety potrzebują położenia kamery z tej samej klatki.
        .add_systems(PostUpdate, (hud::follow, effects::rise).before(bevy::ui::UiSystems::Layout))
        .insert_resource(Loading)
        .run();
}

/// Trwa wczytywanie modeli, krojów i ikon.
#[derive(Resource)]
struct Loading;

fn unpack(
    assets: Res<AssetServer>,
    theme: Res<theme::Theme>,
    mut kit: ResMut<board::Kit>,
    mut troupe: ResMut<figures::Troupe>,
    gltfs: Res<Assets<Gltf>>,
    parts: Res<Assets<GltfMesh>>,
    clips: Res<Assets<AnimationClip>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
    mut link: NonSendMut<table::Link>,
    mut commands: Commands,
) {
    let handles: Vec<_> = theme.handles().chain(kit.handles()).chain(troupe.handles()).collect();
    if let Some(broken) = handles.iter().find(|h| assets.load_state(h.id()).is_failed()) {
        page_says(&format!(
            "Nie udało się wczytać pliku {:?}.",
            broken.path().map(|p| p.to_string()).unwrap_or_default()
        ));
        commands.remove_resource::<Loading>();
        return;
    }
    if !handles.iter().all(|h| assets.is_loaded_with_dependencies(h.id())) {
        return;
    }
    kit.unpack(&gltfs, &parts, &mut meshes, &mut materials);
    troupe.unpack(&gltfs, &clips, &mut graphs);
    *link = table::Link::open();
    if matches!(*link, table::Link::Offline) {
        page_says("Nie udało się otworzyć stołu gry.");
    }
    commands.remove_resource::<Loading>();
}

/// Ekran wczytywania to zwykły HTML; znika przy pierwszej narysowanej misji.
fn page_says(text: &str) {
    if let Some(node) = web_sys::window().and_then(|w| w.document()).and_then(|d| d.get_element_by_id("status")) {
        node.set_text_content(Some(text));
    }
}

fn light(mut commands: Commands) {
    commands.spawn((
        DirectionalLight {
            color: Color::srgb_u8(0xcf, 0xda, 0xd6),
            illuminance: 4_200.0,
            shadow_maps_enabled: true,
            ..default()
        },
        // WebGL2 obsługuje jedną kaskadę cieni.
        CascadeShadowConfigBuilder { num_cascades: 1, maximum_distance: 75.0, ..default() }.build(),
        Transform::from_xyz(11.0, 20.0, 8.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((
        figures::Lantern,
        PointLight { color: Color::srgb_u8(0xff, 0xc2, 0x7a), intensity: 0.0, range: 14.0, ..default() },
        Transform::default(),
    ));
}

/// Pierwsza misja jest na ekranie: strona może schować napis o wczytywaniu.
fn announce(desk: Res<Desk>, mut done: Local<bool>) {
    if desk.screen == Screen::Loading || std::mem::replace(&mut *done, true) {
        return;
    }
    if let Some(body) = web_sys::window().and_then(|w| w.document()).and_then(|d| d.body()) {
        let _ = body.set_attribute("data-ready", "");
    }
}
