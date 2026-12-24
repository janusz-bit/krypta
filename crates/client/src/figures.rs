//! Figurki: modele, animacje i kolorowe podstawki.

use crate::board::world;
use crate::desk::Desk;
use crate::theme;
use bevy::animation::{RepeatAnimation, transition::AnimationTransitions};
use bevy::camera::visibility::NoFrustumCulling;
use bevy::gltf::Gltf;
use bevy::prelude::*;
use bevy::world_serialization::{WorldAsset, WorldInstanceReady};
use krypta_core::{Kind, Pos, Side};
use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clip {
    Idle,
    Run,
    Melee,
    Shoot,
    Cast,
    Hit,
    Death,
    Spawn,
}

const CLIPS: [&str; 8] = ["idle", "run", "melee", "shoot", "cast", "hit", "death", "spawn"];

struct Model {
    scene: Handle<WorldAsset>,
    graph: Handle<AnimationGraph>,
    /// Węzeł grafu i długość w sekundach. Bohaterowie nie mają klipu `spawn`.
    clips: [Option<(AnimationNodeIndex, f32)>; CLIPS.len()],
}

/// Wczytane modele wszystkich rodzajów istot.
#[derive(Resource)]
pub struct Troupe {
    sources: Vec<Handle<Gltf>>,
    models: Vec<Model>,
    base: Handle<Mesh>,
    paint: [Handle<StandardMaterial>; 3],
    pub bolt: Handle<Mesh>,
    pub arrow: Handle<Mesh>,
    pub wave: Handle<Mesh>,
}

impl FromWorld for Troupe {
    fn from_world(world: &mut World) -> Self {
        let assets = world.resource::<AssetServer>();
        let name =
            |k: Kind| serde_json::to_value(k).ok().and_then(|v| v.as_str().map(String::from)).unwrap_or_default();
        let sources = Kind::ALL.iter().map(|k| assets.load(format!("models/{}.glb", name(*k)))).collect();
        let mut meshes = world.resource_mut::<Assets<Mesh>>();
        let base = meshes.add(Cylinder::new(0.78, 0.12).mesh().resolution(40));
        let bolt = meshes.add(Sphere::new(0.17));
        let arrow = meshes.add(Cylinder::new(0.035, 1.0));
        let wave = meshes.add(Annulus::new(0.82, 1.0).mesh().resolution(48));
        let mut materials = world.resource_mut::<Assets<StandardMaterial>>();
        let paint = [theme::VERDIGRIS, theme::OXBLOOD, theme::CANDLE].map(|c| {
            materials.add(StandardMaterial {
                base_color: c,
                emissive: c.to_linear() * 0.25,
                perceptual_roughness: 1.0,
                reflectance: 0.1,
                ..default()
            })
        });
        Self { sources, models: Vec::new(), base, paint, bolt, arrow, wave }
    }
}

impl Troupe {
    pub fn handles(&self) -> impl Iterator<Item = UntypedHandle> + '_ {
        self.sources.iter().map(|s| s.clone().untyped())
    }

    /// Wywoływane raz, gdy modele są już wczytane.
    pub fn unpack(
        &mut self,
        gltfs: &Assets<Gltf>,
        animations: &Assets<AnimationClip>,
        graphs: &mut Assets<AnimationGraph>,
    ) {
        for source in &self.sources {
            let gltf = gltfs.get(source).expect("model jest wczytany");
            let mut graph = AnimationGraph::new();
            let clips = CLIPS.map(|name| {
                let clip = gltf.named_animations.get(name)?;
                let length = animations.get(clip)?.duration();
                Some((graph.add_clip(clip.clone(), 1.0, graph.root), length))
            });
            let scene = gltf.default_scene.clone().expect("model ma scenę");
            self.models.push(Model { scene, graph: graphs.add(graph), clips });
        }
    }

    pub fn length(&self, kind: Kind, clip: Clip) -> f32 {
        self.models[kind as usize].clips[clip as usize].map_or(0.5, |(_, length)| length)
    }

    pub fn spawn(&self, commands: &mut Commands, id: &str, kind: Kind, name: &str, hp: i32, at: Pos, clip: Clip) {
        let stats = kind.stats();
        let facing = if stats.side == Side::Party { std::f32::consts::PI } else { 0.0 };
        commands.spawn((
            Figure {
                id: id.into(),
                kind,
                name: name.into(),
                hp,
                cell: at,
                facing,
                alive: true,
                clip,
                speed: 1.0,
                restart: true,
                rig: None,
            },
            Transform::from_translation(world(at)).with_rotation(Quat::from_rotation_y(facing)),
            Visibility::default(),
            children![
                WorldAssetRoot(self.models[kind as usize].scene.clone()),
                (
                    Base,
                    Mesh3d(self.base.clone()),
                    MeshMaterial3d(self.paint[stats.side as usize].clone()),
                    Transform::from_xyz(0.0, 0.09, 0.0),
                ),
            ],
        ));
    }
}

#[derive(Component)]
pub struct Base;

#[derive(Component)]
pub struct Figure {
    pub id: String,
    pub kind: Kind,
    pub name: String,
    pub hp: i32,
    pub cell: Pos,
    /// Docelowy obrót; figurka obraca się do niego płynnie.
    pub facing: f32,
    pub alive: bool,
    clip: Clip,
    speed: f32,
    restart: bool,
    /// Węzeł modelu z odtwarzaczem animacji. Pojawia się chwilę po figurce.
    rig: Option<Entity>,
}

impl Figure {
    pub fn side(&self) -> Side {
        self.kind.stats().side
    }

    pub fn play(&mut self, clip: Clip, speed: f32) {
        if clip == self.clip && matches!(clip, Clip::Idle | Clip::Run) {
            return;
        }
        (self.clip, self.speed, self.restart) = (clip, speed, true);
    }

    pub fn face(&mut self, to: Pos) {
        let (dx, dy) = (to.x - self.cell.x, to.y - self.cell.y);
        if (dx, dy) != (0, 0) {
            self.facing = (dx as f32).atan2(dy as f32);
        }
    }

    pub fn fall(&mut self) {
        self.alive = false;
        self.play(Clip::Death, 1.4);
    }
}

/// Model się pojawił: podłączam graf animacji.
pub fn rigged(
    ready: On<WorldInstanceReady>,
    troupe: Res<Troupe>,
    parents: Query<&ChildOf>,
    children: Query<&Children>,
    players: Query<(), With<AnimationPlayer>>,
    skins: Query<(), With<Mesh3d>>,
    mut figures: Query<&mut Figure>,
    mut commands: Commands,
) {
    let Ok(mut figure) = parents.get(ready.entity).and_then(|p| figures.get_mut(p.parent())) else { return };
    for node in children.iter_descendants(ready.entity) {
        if players.contains(node) {
            let graph = troupe.models[figure.kind as usize].graph.clone();
            commands.entity(node).insert((AnimationGraphHandle(graph), AnimationTransitions::new()));
            (figure.rig, figure.restart) = (Some(node), true);
        }
        // Granice siatki nie nadążają za animacją, więc leżące postacie potrafiły znikać.
        if skins.contains(node) {
            commands.entity(node).insert(NoFrustumCulling);
        }
    }
}

pub fn animate(
    time: Res<Time>,
    troupe: Res<Troupe>,
    mut figures: Query<(&mut Figure, &mut Transform)>,
    mut rigs: Query<(&mut AnimationPlayer, &mut AnimationTransitions)>,
) {
    for (mut figure, mut transform) in &mut figures {
        let turn = Quat::from_rotation_y(figure.facing);
        transform.rotation = transform.rotation.slerp(turn, 1.0 - (-time.delta_secs() * 16.0).exp());

        let Some((mut player, mut transitions)) = figure.rig.and_then(|r| rigs.get_mut(r).ok()) else { continue };
        let node = |clip: Clip| troupe.models[figure.kind as usize].clips[clip as usize].map(|(n, _)| n);
        let Some(current) = node(figure.clip) else { continue };
        if figure.restart {
            let looped = matches!(figure.clip, Clip::Idle | Clip::Run);
            let repeat = if looped { RepeatAnimation::Forever } else { RepeatAnimation::Never };
            transitions
                .play(&mut player, current, Duration::from_millis(120))
                .set_repeat(repeat)
                .set_speed(figure.speed);
            figure.restart = false;
        } else if player.animation(current).is_some_and(|a| a.is_finished()) && figure.clip != Clip::Death {
            figure.play(Clip::Idle, 1.0);
        }
    }
}

/// Podstawka istoty, której trwa tura, ma kolor świecy.
pub fn paint_bases(
    desk: Res<Desk>,
    troupe: Res<Troupe>,
    figures: Query<&Figure>,
    mut bases: Query<(&ChildOf, &mut MeshMaterial3d<StandardMaterial>, &mut Visibility), With<Base>>,
) {
    for (parent, mut material, mut visibility) in &mut bases {
        let Ok(figure) = figures.get(parent.parent()) else { continue };
        let active = desk.turn.as_ref() == Some(&figure.id);
        let paint = &troupe.paint[if active { 2 } else { figure.side() as usize }];
        material.set_if_neq(MeshMaterial3d(paint.clone()));
        visibility.set_if_neq(if figure.alive { Visibility::Inherited } else { Visibility::Hidden });
    }
}

/// Światło niesione przez drużynę.
#[derive(Component)]
pub struct Lantern;

pub fn carry_light(
    time: Res<Time>,
    desk: Res<Desk>,
    figures: Query<(&Figure, &Transform), Without<Lantern>>,
    mut lantern: Single<(&mut PointLight, &mut Transform), With<Lantern>>,
) {
    let heroes = || figures.iter().filter(|(f, _)| f.alive && f.side() == Side::Party);
    let bearer = heroes().find(|(f, _)| desk.turn.as_ref() == Some(&f.id)).or_else(|| heroes().next());
    let (light, transform) = &mut *lantern;
    if let Some((_, at)) = bearer {
        let goal = at.translation + Vec3::new(0.0, 3.4, 0.6);
        transform.translation = transform.translation.lerp(goal, 1.0 - (-time.delta_secs() * 8.0).exp());
    }
    let t = time.elapsed_secs();
    light.intensity = 420_000.0 * (1.0 + (t * 11.0).sin() * 0.03 + (t * 27.0).sin() * 0.02);
}
