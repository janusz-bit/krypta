//! Odczyt stanu dla interfejsu i agentów. Niczego nie zmienia.

use crate::catalog::{Attack, Side, Spell};
use crate::game::{Game, Reach};
use crate::{Controller, Kind, Objective, Outcome, Pos};
use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Perspective {
    /// Tylko to, co widzi drużyna.
    Party,
    /// Wszystko: dla mistrza gry i gracza sterującego wrogami.
    Director,
}

#[derive(Clone, Debug, Serialize)]
pub struct View {
    pub mission: String,
    pub title: String,
    pub round: u32,
    pub outcome: Outcome,
    /// Istota, której trwa tura. `null`, gdy drużyna jej nie widzi.
    pub current: Option<String>,
    /// Kolejność inicjatywy.
    pub order: Vec<String>,
    pub units: Vec<UnitView>,
    pub objectives: Vec<ObjectiveView>,
    pub enemies_controlled_by: Controller,
    pub director_budget: u32,
}

#[derive(Clone, Debug, Serialize)]
pub struct ObjectiveView {
    #[serde(flatten)]
    pub objective: Objective,
    pub done: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct UnitView {
    pub id: String,
    pub kind: Kind,
    pub name: String,
    pub side: Side,
    pub at: Pos,
    pub hp: i32,
    pub max_hp: i32,
    pub ac: i32,
    pub movement: i32,
    pub speed: i32,
    pub action: bool,
    pub reaction: bool,
    pub alerted: bool,
    pub attacks: &'static [Attack],
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spell: Option<&'static Spell>,
    pub slots: u8,
}

/// Dozwolone czynności istoty, której trwa tura.
#[derive(Clone, Debug, Serialize)]
pub struct Legal {
    pub unit: String,
    pub moves: Vec<MoveOption>,
    pub attacks: Vec<AttackOption>,
    /// Pola, na które można rzucić czar.
    pub spell_targets: Vec<Pos>,
    pub dash: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct MoveOption {
    pub to: Pos,
    pub cost: i32,
    /// Ilu wrogów wykona okazyjny atak.
    pub provokes: i32,
}

#[derive(Clone, Debug, Serialize)]
pub struct AttackOption {
    pub attack: &'static str,
    pub target: String,
    /// Skąd atakować. Jeśli to inne pole niż obecne, najpierw trzeba tam dojść.
    pub from: Pos,
    pub hit_percent: i32,
    pub average_damage: i32,
}

impl Game {
    pub fn view(&self, perspective: Perspective) -> View {
        let shown = |i: &usize| perspective == Perspective::Director || self.units[*i].spotted;
        let current = self.current();
        View {
            mission: self.mission.id.clone(),
            title: self.mission.title.clone(),
            round: self.round,
            outcome: self.outcome,
            current: shown(&current).then(|| self.units[current].id.clone()),
            order: self
                .order
                .iter()
                .filter(|i| shown(i) && self.units[**i].alive())
                .map(|i| self.units[*i].id.clone())
                .collect(),
            units: (0..self.units.len()).filter(shown).map(|i| self.unit_view(i)).collect(),
            objectives: self
                .quests
                .iter()
                .map(|q| ObjectiveView { objective: q.objective.clone(), done: q.done })
                .collect(),
            enemies_controlled_by: self.enemies,
            director_budget: self.budget,
        }
    }

    fn unit_view(&self, i: usize) -> UnitView {
        let (unit, stats) = (&self.units[i], self.units[i].stats());
        UnitView {
            id: unit.id.clone(),
            kind: unit.kind,
            name: unit.name.clone(),
            side: stats.side,
            at: unit.pos,
            hp: unit.hp,
            max_hp: stats.hp,
            ac: stats.ac,
            movement: unit.movement,
            speed: stats.speed,
            action: unit.action,
            reaction: unit.reaction,
            alerted: unit.alerted,
            attacks: stats.attacks,
            spell: stats.spell,
            slots: unit.slots,
        }
    }

    /// Wiersze mapy: `0` nieodkryte, `1` znane, `2` widoczne teraz.
    pub fn fog(&self) -> Vec<String> {
        let shade = |p: Pos| match (self.party_sees(p), self.explored[self.grid.index(p)]) {
            (true, _) => '2',
            (_, true) => '1',
            _ => '0',
        };
        self.rows(shade)
    }

    /// Mapa tekstowa dla modeli językowych. Istoty to litery opisane w legendzie.
    pub fn ascii(&self, perspective: Perspective) -> String {
        let shown: Vec<usize> =
            self.living().filter(|i| perspective == Perspective::Director || self.units[*i].spotted).collect();
        // Drużyna wielkimi literami, wrogowie małymi.
        let (mut party, mut enemies) = (b'A'..=b'Z', b'a'..=b'z');
        let marks: Vec<(usize, char)> = shown
            .iter()
            .filter_map(|&i| {
                let letters = if self.units[i].side() == Side::Party { &mut party } else { &mut enemies };
                // `o` oznacza skrzynie.
                letters.find(|c| *c != b'o').map(|c| (i, char::from(c)))
            })
            .collect();
        let rows = self.rows(|p| {
            if let Some((_, c)) = marks.iter().find(|(i, _)| self.units[*i].pos == p) {
                return *c;
            }
            if perspective == Perspective::Party && !self.explored[self.grid.index(p)] {
                return '?';
            }
            self.mission.map[p.y as usize].chars().nth(p.x as usize).unwrap_or('#')
        });
        let digits: String = (0..self.grid.w).map(|x| char::from(b'0' + (x % 10) as u8)).collect();
        let mut out = format!("   {digits}\n");
        for (y, row) in rows.iter().enumerate() {
            out += &format!("{y:2} {row}\n");
        }
        out += "# ściana, . podłoga, ~ gruz (koszt 2), o skrzynie (osłona), ? nieodkryte\n";
        for (i, c) in marks {
            let u = &self.units[i];
            out += &format!("{c} = {} ({}) {} PW {}/{}\n", u.id, u.name, u.pos, u.hp, u.stats().hp);
        }
        out
    }

    fn rows(&self, cell: impl Fn(Pos) -> char) -> Vec<String> {
        (0..self.grid.h).map(|y| (0..self.grid.w).map(|x| cell(Pos { x, y })).collect()).collect()
    }

    pub fn legal(&self) -> Option<Legal> {
        if self.outcome != Outcome::Ongoing {
            return None;
        }
        let u = self.current();
        let unit = &self.units[u];
        let stats = unit.stats();
        let reach = self.reach(u, unit.pos, unit.movement);
        let tiles = || (0..self.grid.len()).map(|i| (i, self.grid.pos(i)));
        let stops: Vec<(usize, Pos)> =
            tiles().filter(|(i, p)| reach.cost[*i] != Reach::NONE && self.can_stop(u, *p)).collect();

        let mut attacks = Vec::new();
        for attack in stats.attacks.iter().filter(|_| unit.action) {
            for t in self.foes(u) {
                let target = &self.units[t];
                // Najtańsze pole do ataku; przy remisie to z lepszą szansą trafienia.
                let from = stops
                    .iter()
                    .filter(|(_, p)| self.in_range(*p, attack, target.pos))
                    .min_by_key(|(i, p)| (reach.provokes[*i], reach.cost[*i], -self.odds(u, *p, t, attack)));
                if let Some(&(_, from)) = from {
                    attacks.push(AttackOption {
                        attack: attack.id,
                        target: target.id.clone(),
                        from,
                        hit_percent: self.odds(u, from, t, attack),
                        average_damage: attack.average()
                            * if target.stats().vulnerable == Some(attack.damage) { 2 } else { 1 },
                    });
                }
            }
        }
        let spell = stats.spell.filter(|_| unit.action && unit.slots > 0);
        Some(Legal {
            unit: unit.id.clone(),
            moves: stops
                .iter()
                .filter(|(_, p)| *p != unit.pos)
                .map(|&(i, to)| MoveOption { to, cost: reach.cost[i], provokes: reach.provokes[i] })
                .collect(),
            attacks,
            spell_targets: spell
                .map_or(Vec::new(), |s| tiles().map(|(_, p)| p).filter(|p| self.can_target(unit.pos, s, *p)).collect()),
            dash: unit.action,
        })
    }

    /// Droga bieżącej istoty na pole `to`, razem z początkiem. Pusta, gdy nie da się dojść.
    pub fn path(&self, to: Pos) -> Vec<Pos> {
        let u = self.current();
        let unit = &self.units[u];
        if !self.grid.contains(to) {
            return Vec::new();
        }
        let reach = self.reach(u, unit.pos, unit.movement);
        let goal = self.grid.index(to);
        if reach.cost[goal] == Reach::NONE {
            return Vec::new();
        }
        std::iter::once(unit.pos).chain(reach.path(goal).into_iter().map(|i| self.grid.pos(i))).collect()
    }

    /// Pola objęte czarem bieżącej istoty rzuconym na `at`.
    pub fn spell_area(&self, at: Pos) -> Vec<Pos> {
        let Some(spell) = self.units[self.current()].stats().spell else { return Vec::new() };
        let all = (0..self.grid.len()).map(|i| self.grid.pos(i));
        all.filter(|p| self.grid.tile(*p) != crate::grid::Tile::Wall && self.in_area(spell, at, *p)).collect()
    }
}
