//! Plansza: krypta przecięta jak makieta, mgła odkrywania i podświetlenia pól.

use crate::theme;
use bevy::asset::RenderAssetUsages;
use bevy::gltf::{Gltf, GltfMesh};
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use krypta_core::Pos;
use std::collections::BTreeSet;
use std::f32::consts::{FRAC_PI_2, PI};

/// Bok pola w jednostkach sceny; tyle mają kafle KayKit.
pub const TILE: f32 = 2.0;
/// Wysokość ścian, ta sama co `CUT` w tools/assets.mjs.
const WALL: f32 = 1.25;
/// Liczba odcieni między ciemnością a pełnym światłem.
const SHADES: usize = 8;
const REMEMBERED: f32 = 0.32;

pub fn world(p: Pos) -> Vec3 {
    Vec3::new(p.x as f32 * TILE, 0.0, p.y as f32 * TILE)
}

/// Stała „losowość” z pozycji: plansza wygląda tak samo przy każdym wczytaniu.
fn noise(x: i32, y: i32, salt: i32) -> f32 {
    let mut n = (x.wrapping_mul(374_761_393) ^ y.wrapping_mul(668_265_263) ^ salt.wrapping_mul(1_274_126_177)) as u32;
    n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
    ((n ^ (n >> 16)) % 1000) as f32 / 1000.0
}

/// Siatki i materiały planszy.
#[derive(Resource)]
pub struct Kit {
    source: Handle<Gltf>,
    texture: Handle<Image>,
    meshes: HashMap<String, Handle<Mesh>>,
    painted: Vec<Handle<StandardMaterial>>,
    stone: Vec<Handle<StandardMaterial>>,
    ink: Handle<StandardMaterial>,
    core: Handle<Mesh>,
}

impl FromWorld for Kit {
    fn from_world(world: &mut World) -> Self {
        let assets = world.resource::<AssetServer>();
        Self {
            source: assets.load("models/dungeon.glb"),
            texture: assets.load("models/dungeon.png"),
            meshes: HashMap::default(),
            painted: Vec::new(),
            stone: Vec::new(),
            ink: Handle::default(),
            core: Handle::default(),
        }
    }
}

impl Kit {
    pub fn handles(&self) -> [UntypedHandle; 2] {
        [self.source.clone().untyped(), self.texture.clone().untyped()]
    }

    /// Wywoływane raz, gdy pliki są już wczytane.
    pub fn unpack(
        &mut self,
        gltfs: &Assets<Gltf>,
        parts: &Assets<GltfMesh>,
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<StandardMaterial>,
    ) {
        let gltf = gltfs.get(&self.source).expect("plansza jest wczytana");
        for (name, part) in &gltf.named_meshes {
            let part = parts.get(part).expect("siatki wczytują się razem z plikiem");
            self.meshes.insert(name.to_string(), part.primitives[0].mesh.clone());
        }
        let matte = |color: Color, texture: Option<Handle<Image>>| StandardMaterial {
            base_color: color,
            base_color_texture: texture,
            perceptual_roughness: 1.0,
            reflectance: 0.1,
            ..default()
        };
        let stone = Color::srgb_u8(0x63, 0x73, 0x74).to_linear();
        for i in 1..=SHADES {
            let s = i as f32 / SHADES as f32;
            self.painted.push(materials.add(matte(Color::linear_rgb(s, s, s), Some(self.texture.clone()))));
            self.stone.push(materials.add(matte((stone * s).with_alpha(1.0).into(), None)));
        }
        // Rdzeń jest minimalnie mniejszy od pola, żeby cegły na licu nie migotały.
        self.core = meshes.add(Cuboid::new(TILE * 0.985, WALL, TILE * 0.985));
        self.ink =
            materials.add(StandardMaterial { unlit: true, alpha_mode: AlphaMode::Blend, cull_mode: None, ..default() });
    }
}

#[derive(Component)]
pub struct BoardPart;

#[derive(Clone, Copy, PartialEq)]
enum Coat {
    Painted,
    Stone,
}

/// Element planszy, który ciemnieje w mgle.
#[derive(Component)]
pub struct Fogged {
    cell: usize,
    level: f32,
    coat: Coat,
}

#[derive(Component)]
pub struct Torch {
    cell: usize,
}

/// Cel mgły dla każdego pola: 0 nieodkryte, 1 widoczne.
#[derive(Resource, Default)]
pub struct Fog {
    width: usize,
    goal: Vec<f32>,
    /// Przy nowej planszy mgła nie płynie od zera.
    snap: bool,
}

impl Fog {
    pub fn set(&mut self, rows: &[String]) {
        self.goal = rows
            .iter()
            .flat_map(|r| r.chars())
            .map(|c| match c {
                '2' => 1.0,
                '1' => REMEMBERED,
                _ => 0.0,
            })
            .collect();
    }
}

/// Stawia planszę misji.
pub fn build(commands: &mut Commands, kit: &Kit, fog: &mut Fog, map: &[String]) {
    let rows: Vec<Vec<char>> = map.iter().map(|r| r.chars().collect()).collect();
    let (w, h) = (rows[0].len() as i32, rows.len() as i32);
    let at =
        |x: i32, y: i32| if (0..w).contains(&x) && (0..h).contains(&y) { rows[y as usize][x as usize] } else { '#' };
    *fog = Fog { width: w as usize, goal: vec![0.0; (w * h) as usize], snap: true };
    let width = fog.width;

    let mut place = |name: &str, x: i32, y: i32, turn: f32, scale: f32, shift: Vec3| {
        let rotation = Quat::from_rotation_y(turn);
        let (mesh, coat) = match name {
            "core" => (kit.core.clone(), Coat::Stone),
            _ => (kit.meshes[name].clone(), Coat::Painted),
        };
        let material = if coat == Coat::Stone { &kit.stone[0] } else { &kit.painted[0] };
        commands.spawn((
            BoardPart,
            Fogged { cell: y as usize * width + x as usize, level: 0.0, coat },
            Mesh3d(mesh),
            MeshMaterial3d(material.clone()),
            Transform { translation: world(Pos { x, y }) + rotation * shift, rotation, scale: Vec3::splat(scale) },
            Visibility::Hidden,
        ));
    };

    let mut torches: Vec<(i32, i32)> = Vec::new();
    for y in 0..h {
        for x in 0..w {
            let n = noise(x, y, 0);
            let turn = (noise(x, y, 1) * 4.0).floor() * FRAC_PI_2;
            match at(x, y) {
                '#' => {
                    let open = |dx: i32, dy: i32| at(x + dx, y + dy) != '#';
                    if !(-1..=1).any(|dx| (-1..=1).any(|dy| open(dx, dy))) {
                        continue;
                    }
                    place("core", x, y, 0.0, 1.0, Vec3::Y * WALL / 2.0);
                    for (dx, dy, turn) in [(0, 1, 0.0), (1, 0, FRAC_PI_2), (0, -1, PI), (-1, 0, -FRAC_PI_2)] {
                        // Model zaczyna się w x=0 i ma grubość 1; przesuwam go tak, by lico leżało na krawędzi pola.
                        if open(dx, dy) {
                            place("wall", x, y, turn, 1.0, Vec3::new(-1.0, 0.0, 0.5));
                        }
                    }
                    // Pochodnie wiszą na ścianach zwróconych do kamery, w rozsądnych odstępach.
                    let spaced = torches.iter().all(|(a, b)| (a - x).abs() + (b - y).abs() > 6);
                    if at(x, y + 1) == '.' && n > 0.5 && spaced && torches.len() < 5 {
                        torches.push((x, y));
                        place("torch", x, y, 0.0, 1.0, Vec3::new(0.0, 0.6, 1.0));
                    }
                }
                '~' => place("rubble", x, y, turn, 0.5, Vec3::ZERO),
                tile => {
                    let floor = match n {
                        n if n < 0.7 => "floor",
                        n if n < 0.82 => "floor_worn",
                        n if n < 0.94 => "floor_cracked",
                        _ => "floor_weeds",
                    };
                    place(floor, x, y, turn, 1.0, Vec3::ZERO);
                    if tile == 'o' {
                        let kind = if n < 0.45 {
                            "crates"
                        } else if n < 0.75 {
                            "barrel"
                        } else {
                            "box"
                        };
                        place(kind, x, y, turn + (n - 0.5) * 0.3, 0.82, Vec3::ZERO);
                    }
                }
            }
        }
    }
    for (x, y) in torches {
        commands.spawn((
            BoardPart,
            Torch { cell: y as usize * width + x as usize },
            PointLight { color: Color::srgb_u8(0xff, 0x9a, 0x4a), intensity: 0.0, range: 11.0, ..default() },
            Transform::from_translation(world(Pos { x, y }) + Vec3::new(0.0, 2.0, 1.7)),
        ));
    }
}

/// Płynnie przechodzi do nowej mgły. Odcień to materiał, dzięki czemu pola nadal rysują się grupami.
pub fn shade(
    time: Res<Time>,
    kit: Res<Kit>,
    mut fog: ResMut<Fog>,
    mut parts: Query<(&mut Fogged, &mut MeshMaterial3d<StandardMaterial>, &mut Visibility)>,
    mut torches: Query<(&Torch, &mut PointLight)>,
) {
    let rate = if fog.snap { 1.0 } else { 1.0 - (-time.delta_secs() * 6.0).exp() };
    for (mut part, mut material, mut visibility) in &mut parts {
        let goal = fog.goal[part.cell];
        if part.level == goal {
            continue;
        }
        part.level = if (goal - part.level).abs() < 0.02 { goal } else { part.level + (goal - part.level) * rate };
        let step = (part.level * SHADES as f32).round() as usize;
        visibility.set_if_neq(if step == 0 { Visibility::Hidden } else { Visibility::Inherited });
        if step > 0 {
            let shades = if part.coat == Coat::Stone { &kit.stone } else { &kit.painted };
            material.set_if_neq(MeshMaterial3d(shades[step - 1].clone()));
        }
    }
    let t = time.elapsed_secs();
    for (torch, mut light) in &mut torches {
        let flicker = 1.0 + (t * 11.0 + torch.cell as f32).sin() * 0.04 + (t * 27.0).sin() * 0.02;
        light.intensity = 330_000.0 * flicker * fog.goal[torch.cell];
    }
    fog.snap = false;
}

// --- Podświetlenia -----------------------------------------------------------------

#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Region {
    /// Skąd można wybierać cel czaru.
    Range,
    Move,
    /// Wrogowie, których można zaatakować.
    Danger,
    /// Obszar czaru.
    Area,
    /// Sojusznik w obszarze czaru.
    Friend,
    Path,
}

/// Rysuje obszar jednym obrysem, zamiast kratkować każde pole.
pub fn mark(commands: &mut Commands, kit: &Kit, meshes: &mut Assets<Mesh>, region: Region, cells: &[Pos]) {
    if cells.is_empty() {
        return;
    }
    let (color, fill, edge, lift) = match region {
        Region::Range => (theme::CANDLE, 0.05, 0.5, 0.07),
        Region::Move => (theme::BONE, 0.08, 0.7, 0.08),
        Region::Danger => (theme::OXBLOOD, 0.4, 0.0, 0.085),
        Region::Area => (theme::CANDLE, 0.38, 0.95, 0.1),
        Region::Friend => (theme::OXBLOOD, 0.7, 1.0, 0.105),
        Region::Path => (theme::BONE, 0.95, 0.0, 0.11),
    };
    let [r, g, b, _] = color.to_linear().to_f32_array();
    let (mut positions, mut colors, mut indices) = (Vec::new(), Vec::new(), Vec::new());
    let mut quad = |x0: f32, z0: f32, x1: f32, z1: f32, alpha: f32| {
        let i = positions.len() as u32;
        positions.extend([[x0, 0.0, z0], [x1, 0.0, z0], [x1, 0.0, z1], [x0, 0.0, z1]]);
        colors.extend([[r, g, b, alpha]; 4]);
        indices.extend([i, i + 2, i + 1, i, i + 3, i + 2]);
    };
    let inside: BTreeSet<Pos> = cells.iter().copied().collect();
    const LINE: f32 = 0.08;
    for p in &inside {
        let c = world(*p);
        if region == Region::Path {
            quad(c.x - 0.17, c.z - 0.17, c.x + 0.17, c.z + 0.17, fill);
            continue;
        }
        let (l, t, r, b) = (c.x - 1.0, c.z - 1.0, c.x + 1.0, c.z + 1.0);
        quad(l, t, r, b, fill);
        if edge == 0.0 {
            continue;
        }
        let outside = |dx: i32, dy: i32| !inside.contains(&Pos { x: p.x + dx, y: p.y + dy });
        if outside(-1, 0) {
            quad(l, t, l + LINE, b, edge);
        }
        if outside(1, 0) {
            quad(r - LINE, t, r, b, edge);
        }
        if outside(0, -1) {
            quad(l, t, r, t + LINE, edge);
        }
        if outside(0, 1) {
            quad(l, b - LINE, r, b, edge);
        }
    }
    let normals = vec![[0.0, 1.0, 0.0]; positions.len()];
    let mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
        .with_inserted_indices(Indices::U32(indices));
    commands.spawn((
        region,
        Mesh3d(meshes.add(mesh)),
        MeshMaterial3d(kit.ink.clone()),
        Transform::from_xyz(0.0, lift, 0.0),
    ));
}
