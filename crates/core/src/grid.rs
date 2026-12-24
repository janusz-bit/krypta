use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(from = "[i32; 2]", into = "[i32; 2]")]
pub struct Pos {
    pub x: i32,
    pub y: i32,
}

impl From<[i32; 2]> for Pos {
    fn from([x, y]: [i32; 2]) -> Self {
        Self { x, y }
    }
}

impl From<Pos> for [i32; 2] {
    fn from(p: Pos) -> Self {
        [p.x, p.y]
    }
}

#[cfg(feature = "schema")]
impl schemars::JsonSchema for Pos {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "Pos".into()
    }
    fn inline_schema() -> bool {
        true
    }
    fn json_schema(generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
        <[i32; 2]>::json_schema(generator)
    }
}

impl std::fmt::Display for Pos {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[{}, {}]", self.x, self.y)
    }
}

impl Pos {
    /// Odległość w polach; skos liczy się jak jedno pole.
    pub fn dist(self, o: Pos) -> i32 {
        (self.x - o.x).abs().max((self.y - o.y).abs())
    }

    pub fn dist_sq(self, o: Pos) -> i32 {
        (self.x - o.x).pow(2) + (self.y - o.y).pow(2)
    }

    pub fn neighbours(self) -> impl Iterator<Item = Pos> {
        // Najpierw kierunki proste: przy równym koszcie ścieżka wychodzi prostsza.
        [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)]
            .into_iter()
            .map(move |(dx, dy)| Pos { x: self.x + dx, y: self.y + dy })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tile {
    Wall,
    Floor,
    Rubble,
    Crate,
}

impl Tile {
    pub fn from_char(c: char) -> Option<Self> {
        Some(match c {
            '#' => Tile::Wall,
            '.' => Tile::Floor,
            '~' => Tile::Rubble,
            'o' => Tile::Crate,
            _ => return None,
        })
    }

    pub fn walkable(self) -> bool {
        matches!(self, Tile::Floor | Tile::Rubble)
    }

    pub fn cost(self) -> i32 {
        if self == Tile::Rubble { 2 } else { 1 }
    }
}

#[derive(Debug)]
pub struct Grid {
    pub w: i32,
    pub h: i32,
    tiles: Vec<Tile>,
    /// Tablica widoczności pole × pole, policzona raz: boty pytają o nią bez przerwy.
    sight: Vec<bool>,
}

impl Grid {
    /// `None`, gdy wiersze są nierówne albo zawierają nieznany znak.
    pub fn parse(rows: &[String]) -> Option<Self> {
        let w = rows.first()?.chars().count();
        let mut tiles = Vec::new();
        for row in rows {
            let before = tiles.len();
            for c in row.chars() {
                tiles.push(Tile::from_char(c)?);
            }
            if tiles.len() - before != w {
                return None;
            }
        }
        let mut grid = Self { w: w as i32, h: rows.len() as i32, tiles, sight: Vec::new() };
        let n = grid.len();
        let mut sight = vec![false; n * n];
        for a in 0..n {
            for b in a..n {
                let (p, q) = (grid.pos(a), grid.pos(b));
                let clear = |a, b| line(a, b).all(|p| grid.tile(p) != Tile::Wall);
                // Linia tam i z powrotem może iść innymi polami; wystarczy, że jedna jest czysta.
                let sees = clear(p, q) || clear(q, p);
                sight[a * n + b] = sees;
                sight[b * n + a] = sees;
            }
        }
        grid.sight = sight;
        Some(grid)
    }

    pub fn len(&self) -> usize {
        (self.w * self.h) as usize
    }

    pub fn contains(&self, p: Pos) -> bool {
        (0..self.w).contains(&p.x) && (0..self.h).contains(&p.y)
    }

    pub fn index(&self, p: Pos) -> usize {
        (p.y * self.w + p.x) as usize
    }

    pub fn pos(&self, i: usize) -> Pos {
        Pos { x: i as i32 % self.w, y: i as i32 / self.w }
    }

    /// Poza mapą są ściany.
    pub fn tile(&self, p: Pos) -> Tile {
        if self.contains(p) { self.tiles[self.index(p)] } else { Tile::Wall }
    }

    pub fn sees(&self, a: Pos, b: Pos) -> bool {
        self.contains(a) && self.contains(b) && self.sight[self.index(a) * self.len() + self.index(b)]
    }

    /// Skrzynie między strzelcem a celem.
    pub fn covered(&self, a: Pos, b: Pos) -> bool {
        line(a.min(b), a.max(b)).any(|p| self.tile(p) == Tile::Crate)
    }

    /// Czy można zrobić krok na sąsiednie pole (bez ścinania narożników).
    pub fn can_step(&self, from: Pos, to: Pos) -> bool {
        self.tile(to).walkable()
            && self.tile(Pos { x: to.x, y: from.y }).walkable()
            && self.tile(Pos { x: from.x, y: to.y }).walkable()
    }
}

/// Pola między `a` i `b` bez obu końców (algorytm Bresenhama).
fn line(a: Pos, b: Pos) -> impl Iterator<Item = Pos> {
    let (dx, dy) = ((b.x - a.x).abs(), -(b.y - a.y).abs());
    let (sx, sy) = ((b.x - a.x).signum(), (b.y - a.y).signum());
    let (mut p, mut err) = (a, dx + dy);
    std::iter::from_fn(move || {
        if p == b {
            return None;
        }
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            p.x += sx;
        }
        if e2 <= dx {
            err += dx;
            p.y += sy;
        }
        (p != b).then_some(p)
    })
}
