//! Stan rozgrywki i zasady. Każda zmiana przechodzi przez [`Game::apply`].

use crate::catalog::{Attack, Side, Spell, Stats};
use crate::grid::{Grid, Pos};
use crate::rng::Rng;
use crate::{Effect, Goal, Kind, Mission, Objective, Spawn, When, bot};
use serde::{Deserialize, Serialize};
use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::sync::Arc;

/// Z tylu pól bierny wróg zauważa bohatera.
const NOTICE_RANGE: i32 = 12;
/// Z tylu pól zaalarmowany wróg budzi widocznych towarzyszy.
const ALARM_RANGE: i32 = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum Controller {
    /// Wbudowany bot.
    Bot,
    /// Gracz albo agent, przez komendy.
    External,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Ongoing,
    Victory,
    Defeat,
}

/// Czynność istoty, której trwa tura.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Action {
    /// Ruch najkrótszą drogą. Przerywa go zauważenie nowego wroga.
    Move {
        unit: String,
        to: Pos,
    },
    /// Zużywa akcję.
    Attack {
        unit: String,
        attack: String,
        target: String,
    },
    /// Czar obszarowy wycentrowany na polu `at`. Zużywa akcję i komórkę. Rani też sojuszników.
    Cast {
        unit: String,
        at: Pos,
    },
    /// Zużywa akcję, dodaje ruch równy szybkości.
    Dash {
        unit: String,
    },
    EndTurn {
        unit: String,
    },
}

impl Action {
    pub fn unit(&self) -> &str {
        match self {
            Action::Move { unit, .. }
            | Action::Attack { unit, .. }
            | Action::Cast { unit, .. }
            | Action::Dash { unit }
            | Action::EndTurn { unit } => unit,
        }
    }
}

/// Jedyny sposób zmiany stanu z zewnątrz.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Command {
    Act {
        action: Action,
    },
    /// Ingerencja mistrza gry w trakcie misji.
    Direct {
        effects: Vec<Effect>,
    },
    ControlEnemies {
        controller: Controller,
    },
}

#[derive(Clone, Debug, Serialize)]
pub struct SpellHit {
    pub unit: String,
    pub save: i32,
    pub saved: bool,
    pub damage: i32,
    pub hp: i32,
}

#[derive(Clone, Debug, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Event {
    RoundStarted {
        round: u32,
    },
    TurnStarted {
        unit: String,
    },
    Step {
        unit: String,
        from: Pos,
        to: Pos,
    },
    /// Drużyna zobaczyła wroga.
    Spotted {
        unit: String,
        kind: Kind,
        name: String,
        at: Pos,
        hp: i32,
    },
    /// Drużyna straciła wroga z oczu.
    Vanished {
        unit: String,
    },
    Dashed {
        unit: String,
    },
    Attacked {
        unit: String,
        target: String,
        attack: &'static str,
        ranged: bool,
        reaction: bool,
        rolls: Vec<i32>,
        total: i32,
        ac: i32,
        hit: bool,
        crit: bool,
        damage: i32,
        hp: i32,
    },
    Cast {
        unit: String,
        spell: &'static str,
        at: Pos,
        hits: Vec<SpellHit>,
    },
    Downed {
        unit: String,
    },
    Said {
        speaker: String,
        text: String,
    },
    Spawned {
        unit: String,
    },
    ObjectiveAdded {
        objective: String,
    },
    ObjectiveRemoved {
        objective: String,
    },
    ObjectiveDone {
        objective: String,
    },
    EnemiesControlled {
        controller: Controller,
    },
    Finished {
        outcome: Outcome,
    },
}

/// Zdarzenie z opisem dla dziennika. `seen` mówi, czy drużyna je widziała.
#[derive(Clone, Debug, Serialize)]
pub struct Record {
    #[serde(flatten)]
    pub event: Event,
    pub seen: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub(crate) struct Unit {
    pub id: String,
    pub kind: Kind,
    pub name: String,
    pub pos: Pos,
    pub hp: i32,
    pub movement: i32,
    pub action: bool,
    pub reaction: bool,
    pub slots: u8,
    pub initiative: i32,
    /// Wróg wie o drużynie i bierze udział w walce.
    pub alerted: bool,
    /// Drużyna widzi tę istotę.
    pub spotted: bool,
}

impl Unit {
    pub fn stats(&self) -> &'static Stats {
        self.kind.stats()
    }
    pub fn side(&self) -> Side {
        self.stats().side
    }
    pub fn alive(&self) -> bool {
        self.hp > 0
    }
}

#[derive(Clone, Debug, Serialize)]
pub(crate) struct Quest {
    pub objective: Objective,
    pub done: bool,
}

#[derive(Clone, Debug)]
pub struct Game {
    pub(crate) mission: Arc<Mission>,
    pub(crate) grid: Arc<Grid>,
    rng: Rng,
    pub(crate) units: Vec<Unit>,
    pub(crate) order: Vec<usize>,
    turn: usize,
    /// Trwa tura istoty `order[turn]`.
    acting: bool,
    pub(crate) round: u32,
    pub(crate) quests: Vec<Quest>,
    fired: Vec<bool>,
    pub(crate) explored: Vec<bool>,
    pub(crate) budget: u32,
    pub(crate) enemies: Controller,
    party: Controller,
    pub(crate) outcome: Outcome,
    log: Vec<Record>,
}

/// Pola osiągalne z danego miejsca wraz z kosztem i liczbą sprowokowanych ataków.
pub(crate) struct Reach {
    pub cost: Vec<i32>,
    pub provokes: Vec<i32>,
    prev: Vec<usize>,
}

impl Reach {
    pub const NONE: i32 = i32::MAX;

    /// Indeksy pól od startu (bez niego) do celu.
    pub fn path(&self, to: usize) -> Vec<usize> {
        let mut path = Vec::new();
        let mut at = to;
        while self.prev[at] != at {
            path.push(at);
            at = self.prev[at];
        }
        path.reverse();
        path
    }
}

impl Game {
    /// Rozpoczyna misję, która przeszła [`crate::validate`].
    pub fn new(mission: Mission, seed: u32) -> Result<(Self, Vec<Record>), String> {
        let errors = crate::validate::check(&mission);
        if !errors.is_empty() {
            return Err(errors.join("\n"));
        }
        let grid = Grid::parse(&mission.map).ok_or("Niepoprawna mapa")?;
        let mut game = Self::prepare(Arc::new(mission), Arc::new(grid), seed, Controller::External);
        game.start();
        game.run_bots();
        let log = std::mem::take(&mut game.log);
        Ok((game, log))
    }

    fn prepare(mission: Arc<Mission>, grid: Arc<Grid>, seed: u32, party: Controller) -> Self {
        let mut game = Self {
            rng: Rng::new(seed),
            units: Vec::new(),
            order: Vec::new(),
            turn: 0,
            acting: false,
            round: 1,
            quests: mission.objectives.iter().map(|o| Quest { objective: o.clone(), done: false }).collect(),
            fired: vec![false; mission.triggers.len()],
            explored: vec![false; grid.len()],
            budget: mission.director_budget,
            enemies: Controller::Bot,
            party,
            outcome: Outcome::Ongoing,
            log: Vec::new(),
            mission: mission.clone(),
            grid,
        };
        for spawn in mission.heroes.iter().chain(&mission.enemies) {
            game.add_unit(spawn, spawn.at, false);
        }
        game
    }

    fn start(&mut self) {
        self.refresh();
        self.fire(&When::MissionStart {});
        self.fire(&When::Round { round: 1 });
        self.check_progress();
        self.begin_turn();
    }

    /// Rozgrywa całą misję botami po obu stronach.
    pub(crate) fn autoplay(mission: &Arc<Mission>, grid: &Arc<Grid>, seed: u32, max_rounds: u32) -> Self {
        let mut game = Self::prepare(mission.clone(), grid.clone(), seed, Controller::Bot);
        game.start();
        while game.outcome == Outcome::Ongoing && game.round <= max_rounds {
            game.bot_step();
            game.log.clear();
        }
        game
    }

    /// Wykonuje komendę i tury botów po niej. Przy błędzie stan się nie zmienia.
    pub fn apply(&mut self, command: &Command) -> Result<Vec<Record>, String> {
        let mut next = self.clone();
        match command {
            Command::Act { action } => next.act(action)?,
            Command::Direct { effects } => next.direct(effects)?,
            Command::ControlEnemies { controller } => {
                next.enemies = *controller;
                next.emit(Event::EnemiesControlled { controller: *controller }, true, None);
            }
        }
        next.run_bots();
        let log = std::mem::take(&mut next.log);
        *self = next;
        Ok(log)
    }

    pub fn mission(&self) -> &Mission {
        &self.mission
    }

    pub fn outcome(&self) -> Outcome {
        self.outcome
    }

    /// Skrót stanu. Równy skrót u klienta i serwera oznacza zgodny stan.
    pub fn checksum(&self) -> String {
        let state = (
            (&self.rng, &self.units, &self.order, self.turn, self.acting, self.round),
            (&self.quests, &self.fired, &self.explored, self.budget, self.enemies, self.outcome),
        );
        let bytes = serde_json::to_vec(&state).expect("stan składa się z typów serializowalnych");
        let hash =
            bytes.iter().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| (h ^ u64::from(*b)).wrapping_mul(0x100_0000_01b3));
        format!("{hash:016x}")
    }

    // --- Tury -----------------------------------------------------------------

    pub(crate) fn current(&self) -> usize {
        self.order[self.turn]
    }

    fn run_bots(&mut self) {
        while self.outcome == Outcome::Ongoing {
            let controller = match self.units[self.current()].side() {
                Side::Party => self.party,
                Side::Enemies => self.enemies,
            };
            if controller == Controller::External {
                break;
            }
            self.bot_step();
        }
    }

    fn bot_step(&mut self) {
        let action = bot::choose(self);
        if let Err(error) = self.act(&action) {
            debug_assert!(false, "bot wybrał niedozwolone {action:?}: {error}");
            self.next_turn();
        }
    }

    fn begin_turn(&mut self) {
        if self.outcome != Outcome::Ongoing {
            return;
        }
        let i = self.current();
        if !self.units[i].alive() || !self.units[i].alerted {
            return self.next_turn();
        }
        self.acting = true;
        let unit = &mut self.units[i];
        unit.movement = unit.stats().speed;
        unit.action = true;
        unit.reaction = true;
        let (id, seen) = (unit.id.clone(), unit.spotted);
        self.emit(Event::TurnStarted { unit: id }, seen, None);
    }

    fn next_turn(&mut self) {
        self.acting = false;
        // Pętla zamiast rekurencji: bierni i pokonani tylko oddają kolejkę.
        while self.outcome == Outcome::Ongoing {
            self.turn += 1;
            if self.turn >= self.order.len() {
                self.turn = 0;
                self.round += 1;
                self.emit(Event::RoundStarted { round: self.round }, true, Some(format!("Runda {}", self.round)));
                self.fire(&When::Round { round: self.round });
                self.check_progress();
            }
            let unit = &self.units[self.current()];
            if unit.alive() && unit.alerted {
                return self.begin_turn();
            }
        }
    }

    // --- Czynności ------------------------------------------------------------

    fn act(&mut self, action: &Action) -> Result<(), String> {
        if self.outcome != Outcome::Ongoing {
            return Err("Misja jest już zakończona.".into());
        }
        let u = self.current();
        let unit = &self.units[u];
        if unit.id != action.unit() {
            return Err(format!("Teraz trwa tura istoty `{}`, nie `{}`.", unit.id, action.unit()));
        }
        match action {
            Action::Move { to, .. } => {
                if !self.grid.contains(*to) {
                    return Err(format!("Pole {to} jest poza mapą."));
                }
                let reach = self.reach(u, unit.pos, unit.movement);
                let goal = self.grid.index(*to);
                if reach.cost[goal] == Reach::NONE || !self.can_stop(u, *to) {
                    return Err(format!("Nie da się dojść na {to}; pozostały ruch: {}.", unit.movement));
                }
                self.walk(u, &reach.path(goal));
            }
            Action::Attack { attack, target, .. } => {
                self.require_action(u)?;
                let attacks = unit.stats().attacks;
                let attack = attacks.iter().find(|a| a.id == attack).ok_or_else(|| {
                    let known: Vec<_> = attacks.iter().map(|a| a.id).collect();
                    format!("`{}` nie zna ataku `{attack}`. Dostępne: {}.", unit.id, known.join(", "))
                })?;
                let t = self
                    .foes(u)
                    .find(|t| self.units[*t].id == *target)
                    .ok_or_else(|| format!("Nie widać żywego przeciwnika `{target}`."))?;
                if !self.in_range(unit.pos, attack, self.units[t].pos) {
                    return Err(format!("`{target}` jest poza zasięgiem lub poza linią wzroku ataku `{}`.", attack.id));
                }
                self.units[u].action = false;
                self.strike(u, t, attack, false);
            }
            Action::Cast { at, .. } => {
                self.require_action(u)?;
                let spell = unit.stats().spell.ok_or_else(|| format!("`{}` nie zna czarów.", unit.id))?;
                if unit.slots == 0 {
                    return Err("Brak komórek czarów.".into());
                }
                if !self.can_target(unit.pos, spell, *at) {
                    return Err(format!("Pole {at} jest poza zasięgiem lub poza linią wzroku."));
                }
                self.units[u].action = false;
                self.units[u].slots -= 1;
                self.cast(u, spell, *at);
            }
            Action::Dash { .. } => {
                self.require_action(u)?;
                let unit = &mut self.units[u];
                unit.action = false;
                unit.movement += unit.stats().speed;
                let (id, seen, line) = (unit.id.clone(), unit.spotted, format!("{}: sprint", unit.name));
                self.emit(Event::Dashed { unit: id }, seen, Some(line));
            }
            Action::EndTurn { .. } => {
                self.next_turn();
                return Ok(());
            }
        }
        self.check_progress();
        if !self.units[u].alive() {
            self.next_turn();
        }
        Ok(())
    }

    fn require_action(&self, u: usize) -> Result<(), String> {
        if self.units[u].action { Ok(()) } else { Err("Akcja w tej turze jest już zużyta.".into()) }
    }

    fn walk(&mut self, u: usize, path: &[usize]) {
        let mut safe = self.units[u].pos;
        for &tile in path {
            let (from, to) = (self.units[u].pos, self.grid.pos(tile));
            // Drogę może zająć wróg, którego nie było widać przy planowaniu.
            if self.living().any(|o| self.units[o].pos == to && self.units[o].side() != self.units[u].side()) {
                break;
            }
            for foe in self
                .reactors(u)
                .filter(|(_, p)| p.dist(from) == 1 && p.dist(to) > 1)
                .map(|(i, _)| i)
                .collect::<Vec<_>>()
            {
                let Some(attack) = self.units[foe].stats().attacks.iter().find(|a| !a.ranged) else { continue };
                self.units[foe].reaction = false;
                self.strike(foe, u, attack, true);
                if !self.units[u].alive() {
                    return;
                }
            }
            let unit = &mut self.units[u];
            unit.pos = to;
            unit.movement -= self.grid.tile(to).cost();
            let (id, seen) = (unit.id.clone(), unit.spotted);
            self.emit(Event::Step { unit: id, from, to }, seen, None);
            let revealed = self.refresh();
            if self.units[u].side() == Side::Party {
                let zones: Vec<_> =
                    self.mission.zones.iter().filter(|z| z.contains(to)).map(|z| z.id.clone()).collect();
                for zone in zones {
                    self.fire(&When::ZoneEntered { zone });
                }
            }
            if self.can_stop(u, to) {
                safe = to;
                if revealed && self.units[u].side() == Side::Party {
                    break;
                }
            }
        }
        // Przerwany ruch nie może skończyć się na polu sojusznika.
        let from = self.units[u].pos;
        if from != safe {
            self.units[u].pos = safe;
            let (id, seen) = (self.units[u].id.clone(), self.units[u].spotted);
            self.emit(Event::Step { unit: id, from, to: safe }, seen, None);
            self.refresh();
        }
    }

    fn strike(&mut self, u: usize, t: usize, attack: &'static Attack, reaction: bool) {
        let (from, stats) = (self.units[u].pos, self.units[t].stats());
        let edge = self.edge(u, from, t, attack);
        let ac = self.armour(from, t, attack);
        let rolls: Vec<i32> = (0..if edge == 0 { 1 } else { 2 }).map(|_| self.rng.die(20)).collect();
        let roll = if edge < 0 { *rolls.iter().min().unwrap() } else { *rolls.iter().max().unwrap() };
        let total = roll + attack.bonus;
        let crit = roll == 20;
        let hit = crit || (roll != 1 && total >= ac);
        let mut damage = 0;
        if hit {
            let (count, sides, bonus) = attack.dice;
            damage = self.rng.dice(if crit { count * 2 } else { count }, sides) + bonus;
            if stats.vulnerable == Some(attack.damage) {
                damage *= 2;
            }
        }
        let (attacker, target) = (&self.units[u], &self.units[t]);
        let mut line = format!("{} → {} ({}): ", attacker.name, target.name, attack.name);
        if reaction {
            line = format!("Okazyjny atak! {line}");
        }
        line += &format!("{total} na KP {ac}, ");
        line += &match (hit, crit) {
            (false, _) => "pudło".into(),
            (true, false) => format!("{damage} obr."),
            (true, true) => format!("trafienie krytyczne, {damage} obr."),
        };
        let event = Event::Attacked {
            unit: attacker.id.clone(),
            target: target.id.clone(),
            attack: attack.id,
            ranged: attack.ranged,
            reaction,
            rolls,
            total,
            ac,
            hit,
            crit,
            damage,
            hp: (target.hp - damage).max(0),
        };
        let seen = attacker.spotted || target.spotted;
        self.emit(event, seen, Some(line));
        self.hurt(t, damage);
    }

    fn cast(&mut self, u: usize, spell: &'static Spell, at: Pos) {
        let rolled = self.rng.dice(spell.dice.0, spell.dice.1);
        let mut hits = Vec::new();
        let mut parts = Vec::new();
        for t in self.living().filter(|t| self.in_area(spell, at, self.units[*t].pos)).collect::<Vec<_>>() {
            let save = self.rng.die(20) + self.units[t].stats().con_save;
            let saved = save >= spell.dc;
            let damage = if saved { rolled / 2 } else { rolled };
            let target = &self.units[t];
            parts.push(format!("{} {damage}{}", target.name, if saved { " (obrona)" } else { "" }));
            hits.push((t, SpellHit { unit: target.id.clone(), save, saved, damage, hp: (target.hp - damage).max(0) }));
        }
        let caster = &self.units[u];
        let effect =
            if parts.is_empty() { "nikogo nie sięga".into() } else { format!("obrażenia: {}", parts.join(", ")) };
        let line = format!("{} rzuca {}: {effect}", caster.name, spell.name);
        let event = Event::Cast {
            unit: caster.id.clone(),
            spell: spell.id,
            at,
            hits: hits.iter().map(|h| h.1.clone()).collect(),
        };
        self.emit(event, true, Some(line));
        for (t, hit) in hits {
            self.hurt(t, hit.damage);
        }
    }

    fn hurt(&mut self, t: usize, damage: i32) {
        let unit = &mut self.units[t];
        unit.hp = (unit.hp - damage).max(0);
        unit.alerted |= damage > 0;
        if !unit.alive() {
            let (id, seen, line) = (unit.id.clone(), unit.spotted, format!("{} pada!", unit.name));
            self.emit(Event::Downed { unit: id.clone() }, seen, Some(line));
            self.refresh();
            self.fire(&When::UnitDown { unit: id });
        } else {
            self.refresh();
        }
    }

    // --- Pytania o stan -------------------------------------------------------

    pub(crate) fn find(&self, id: &str) -> Option<usize> {
        self.units.iter().position(|u| u.id == id)
    }

    pub(crate) fn living(&self) -> impl Iterator<Item = usize> + '_ {
        (0..self.units.len()).filter(|i| self.units[*i].alive())
    }

    pub(crate) fn heroes(&self) -> impl Iterator<Item = usize> + '_ {
        self.living().filter(|i| self.units[*i].side() == Side::Party)
    }

    /// Żywi przeciwnicy, o których istota wie. Drużyna zna tylko tych, których widzi.
    pub(crate) fn foes(&self, u: usize) -> impl Iterator<Item = usize> + '_ {
        let side = self.units[u].side();
        self.living().filter(move |i| self.units[*i].side() != side && self.units[*i].spotted)
    }

    /// Przeciwnicy, którzy mogą wykonać okazyjny atak na istotę `u`.
    fn reactors(&self, u: usize) -> impl Iterator<Item = (usize, Pos)> + '_ {
        self.foes(u).filter(|i| self.units[*i].reaction && self.units[*i].alerted).map(|i| (i, self.units[i].pos))
    }

    pub(crate) fn party_sees(&self, p: Pos) -> bool {
        self.heroes().any(|h| self.grid.sees(self.units[h].pos, p))
    }

    /// Czy istota może zakończyć ruch na polu. Niewidocznego wroga gracz się nie domyśli.
    pub(crate) fn can_stop(&self, u: usize, p: Pos) -> bool {
        self.living()
            .all(|o| o == u || self.units[o].pos != p || !self.units[o].spotted && self.units[u].side() == Side::Party)
    }

    pub(crate) fn in_range(&self, from: Pos, attack: &Attack, to: Pos) -> bool {
        from.dist(to) <= attack.long && self.grid.sees(from, to)
    }

    pub(crate) fn can_target(&self, from: Pos, spell: &Spell, at: Pos) -> bool {
        from.dist(at) <= spell.range && self.grid.tile(at) != crate::grid::Tile::Wall && self.grid.sees(from, at)
    }

    pub(crate) fn in_area(&self, spell: &Spell, at: Pos, p: Pos) -> bool {
        at.dist_sq(p) <= spell.radius_sq && self.grid.sees(at, p)
    }

    /// Ułatwienie (1), utrudnienie (-1) albo zwykły rzut (0).
    pub(crate) fn edge(&self, u: usize, from: Pos, t: usize, attack: &Attack) -> i32 {
        let target = &self.units[t];
        let mut edge = i32::from(!target.alerted);
        let pressed = self.foes(u).any(|f| self.units[f].alerted && self.units[f].pos.dist(from) == 1);
        if attack.ranged && (pressed || from.dist(target.pos) > attack.range) {
            edge -= 1;
        }
        edge
    }

    pub(crate) fn armour(&self, from: Pos, t: usize, attack: &Attack) -> i32 {
        let target = &self.units[t];
        target.stats().ac + if attack.ranged && self.grid.covered(from, target.pos) { 2 } else { 0 }
    }

    /// Szansa trafienia w procentach.
    pub(crate) fn odds(&self, u: usize, from: Pos, t: usize, attack: &Attack) -> i32 {
        let faces = (21 - self.armour(from, t, attack) + attack.bonus).clamp(1, 19);
        match self.edge(u, from, t, attack) {
            0 => faces * 5,
            e if e > 0 => (400 - (20 - faces).pow(2)) / 4,
            _ => faces.pow(2) / 4,
        }
    }

    /// Dijkstra; przy równym koszcie wybiera drogę z mniejszą liczbą okazyjnych ataków.
    pub(crate) fn reach(&self, u: usize, from: Pos, budget: i32) -> Reach {
        let n = self.grid.len();
        let start = self.grid.index(from);
        let mut reach = Reach { cost: vec![Reach::NONE; n], provokes: vec![0; n], prev: (0..n).collect() };
        let blocked: Vec<Pos> = self.foes(u).map(|f| self.units[f].pos).collect();
        let reactors: Vec<Pos> = self.reactors(u).map(|(_, p)| p).collect();
        // Gracz nie może planować drogi przez pola, których nie zna. Boty w symulacjach znają mapę.
        let fogged = self.units[u].side() == Side::Party && self.party == Controller::External;
        reach.cost[start] = 0;
        let mut queue = BinaryHeap::from([Reverse((0, 0, start))]);
        while let Some(Reverse((cost, provokes, i))) = queue.pop() {
            if (cost, provokes) > (reach.cost[i], reach.provokes[i]) {
                continue;
            }
            let p = self.grid.pos(i);
            for q in p.neighbours() {
                if !self.grid.can_step(p, q) || blocked.contains(&q) || fogged && !self.explored[self.grid.index(q)] {
                    continue;
                }
                let next = (
                    cost + self.grid.tile(q).cost(),
                    provokes + reactors.iter().filter(|r| r.dist(p) == 1 && r.dist(q) > 1).count() as i32,
                );
                let j = self.grid.index(q);
                if next.0 <= budget && next < (reach.cost[j], reach.provokes[j]) {
                    (reach.cost[j], reach.provokes[j]) = next;
                    reach.prev[j] = i;
                    queue.push(Reverse((next.0, next.1, j)));
                }
            }
        }
        reach
    }

    // --- Świat: wzrok, cele, wyzwalacze ----------------------------------------

    fn emit(&mut self, event: Event, seen: bool, line: Option<String>) {
        self.log.push(Record { event, seen, line });
    }

    fn add_unit(&mut self, spawn: &Spawn, at: Pos, alerted: bool) -> usize {
        let stats = spawn.kind.stats();
        let initiative = self.rng.die(20) + stats.initiative;
        let hero = stats.side == Side::Party;
        self.units.push(Unit {
            id: spawn.id.clone(),
            kind: spawn.kind,
            name: spawn.name.clone().unwrap_or_else(|| stats.name.into()),
            pos: at,
            hp: stats.hp,
            movement: 0,
            action: false,
            reaction: true,
            slots: stats.spell.map_or(0, |s| s.slots),
            initiative,
            alerted: hero || alerted,
            spotted: hero,
        });
        let new = self.units.len() - 1;
        let place = self.order.iter().position(|o| self.units[*o].initiative < initiative).unwrap_or(self.order.len());
        // Dołączenie w środku czyjejś tury nie może oddać jej komuś innemu.
        if self.acting && place <= self.turn {
            self.turn += 1;
        }
        self.order.insert(place, new);
        new
    }

    /// Aktualizuje mgłę, alarm i widoczność wrogów. Zwraca `true`, gdy odsłonił się nowy wróg.
    fn refresh(&mut self) -> bool {
        let eyes: Vec<Pos> = self.heroes().map(|h| self.units[h].pos).collect();
        let grid = self.grid.clone();
        for (i, explored) in self.explored.iter_mut().enumerate() {
            *explored = *explored || eyes.iter().any(|e| grid.sees(*e, grid.pos(i)));
        }

        let mut woken: Vec<usize> = Vec::new();
        for i in 0..self.units.len() {
            let unit = &mut self.units[i];
            if unit.side() == Side::Enemies && unit.alive() {
                unit.alerted |= eyes.iter().any(|e| e.dist(unit.pos) <= NOTICE_RANGE && grid.sees(*e, unit.pos));
                if unit.alerted {
                    woken.push(i);
                }
            }
        }
        while let Some(i) = woken.pop() {
            let from = self.units[i].pos;
            for (j, unit) in self.units.iter_mut().enumerate() {
                if !unit.alerted && unit.alive() && unit.pos.dist(from) <= ALARM_RANGE && grid.sees(from, unit.pos) {
                    unit.alerted = true;
                    woken.push(j);
                }
            }
        }

        let mut revealed = false;
        for i in 0..self.units.len() {
            let unit = &self.units[i];
            if unit.side() == Side::Party || !unit.alive() {
                continue;
            }
            let visible = eyes.iter().any(|e| grid.sees(*e, unit.pos));
            if visible == unit.spotted {
                continue;
            }
            let id = unit.id.clone();
            if visible {
                revealed = true;
                let line = format!("Widać: {}", unit.name);
                let event =
                    Event::Spotted { unit: id, kind: unit.kind, name: unit.name.clone(), at: unit.pos, hp: unit.hp };
                self.emit(event, true, Some(line));
            } else {
                self.emit(Event::Vanished { unit: id }, true, None);
            }
            self.units[i].spotted = visible;
        }
        revealed
    }

    fn check_progress(&mut self) {
        if self.outcome != Outcome::Ongoing {
            return;
        }
        if self.heroes().next().is_none() {
            return self.finish(Outcome::Defeat);
        }
        while let Some(i) =
            (0..self.quests.len()).find(|i| !self.quests[*i].done && self.achieved(&self.quests[*i].objective.goal))
        {
            self.quests[i].done = true;
            let Objective { id, text, .. } = self.quests[i].objective.clone();
            self.emit(Event::ObjectiveDone { objective: id.clone() }, true, Some(format!("Cel spełniony: {text}")));
            self.fire(&When::ObjectiveDone { objective: id });
        }
        if self.quests.iter().all(|q| q.done) {
            self.finish(Outcome::Victory);
        }
    }

    fn achieved(&self, goal: &Goal) -> bool {
        match goal {
            Goal::DefeatAll {} => self.living().all(|i| self.units[i].side() == Side::Party),
            // Cel może wskazywać wroga, który pojawi się dopiero później.
            Goal::DefeatUnit { unit } => self.find(unit).is_some_and(|i| !self.units[i].alive()),
            Goal::Reach { zone } => {
                let zone = self.mission.zones.iter().find(|z| z.id == *zone);
                zone.is_some_and(|z| self.heroes().all(|h| z.contains(self.units[h].pos)))
            }
            Goal::Survive { rounds } => self.round > *rounds,
        }
    }

    fn finish(&mut self, outcome: Outcome) {
        self.outcome = outcome;
        let line = if outcome == Outcome::Victory { "Zwycięstwo!" } else { "Drużyna poległa." };
        self.emit(Event::Finished { outcome }, true, Some(line.into()));
    }

    fn fire(&mut self, when: &When) {
        let mission = self.mission.clone();
        for (i, trigger) in mission.triggers.iter().enumerate() {
            if !self.fired[i] && trigger.when == *when {
                self.fired[i] = true;
                for effect in &trigger.effects {
                    self.affect(effect);
                }
            }
        }
    }

    fn affect(&mut self, effect: &Effect) {
        match effect {
            Effect::Say { speaker, text } => {
                let name = self.find(speaker).map_or(speaker.clone(), |i| self.units[i].name.clone());
                let line = format!("{name}: „{text}”");
                self.emit(Event::Said { speaker: name, text: text.clone() }, true, Some(line));
            }
            Effect::Spawn { unit } => {
                let Some(at) = self.free_near(unit.at) else { return };
                let mut unit = unit.clone();
                for n in 2.. {
                    if self.find(&unit.id).is_none() {
                        break;
                    }
                    unit.id = format!("{}-{n}", unit.id);
                }
                let i = self.add_unit(&unit, at, true);
                let seen = self.party_sees(at);
                // Gdy drużyna to widzi, `refresh` i tak dopisze „Widać”.
                let line = (!seen).then(|| format!("Pojawia się: {} {at}", self.units[i].name));
                self.emit(Event::Spawned { unit: unit.id }, seen, line);
                self.refresh();
            }
            Effect::AddObjective { objective } => {
                self.quests.push(Quest { objective: objective.clone(), done: false });
                let line = format!("Nowy cel: {}", objective.text);
                self.emit(Event::ObjectiveAdded { objective: objective.id.clone() }, true, Some(line));
            }
            Effect::RemoveObjective { objective } => {
                let open = self.quests.iter().filter(|q| !q.done).count();
                let Some(i) = self.quests.iter().position(|q| q.objective.id == *objective && !q.done) else { return };
                if open > 1 {
                    let quest = self.quests.remove(i);
                    let line = format!("Cel nieaktualny: {}", quest.objective.text);
                    self.emit(Event::ObjectiveRemoved { objective: objective.clone() }, true, Some(line));
                }
            }
        }
    }

    /// Najbliższe wolne pole połączone z `at`.
    fn free_near(&self, at: Pos) -> Option<Pos> {
        let mut seen = vec![false; self.grid.len()];
        let mut queue = std::collections::VecDeque::from([at]);
        while let Some(p) = queue.pop_front() {
            if self.living().all(|i| self.units[i].pos != p) {
                return Some(p);
            }
            for q in p.neighbours().filter(|q| self.grid.can_step(p, *q)) {
                if !std::mem::replace(&mut seen[self.grid.index(q)], true) {
                    queue.push_back(q);
                }
            }
        }
        None
    }

    // --- Mistrz gry -----------------------------------------------------------

    fn direct(&mut self, effects: &[Effect]) -> Result<(), String> {
        if self.outcome != Outcome::Ongoing {
            return Err("Misja jest już zakończona.".into());
        }
        if effects.is_empty() {
            return Err("Podaj co najmniej jeden efekt.".into());
        }
        // Sprawdzane po kolei: efekt może odwoływać się do wyniku poprzedniego.
        for effect in effects {
            self.check_effect(effect)?;
            if let Effect::Spawn { unit } = effect {
                self.budget -= unit.kind.stats().threat;
            }
            self.affect(effect);
        }
        self.check_progress();
        Ok(())
    }

    fn check_effect(&self, effect: &Effect) -> Result<(), String> {
        match effect {
            Effect::Say { text, .. } if text.chars().count() > 400 => {
                Err("Kwestia może mieć najwyżej 400 znaków.".into())
            }
            Effect::Say { .. } => Ok(()),
            Effect::Spawn { unit } => {
                let (stats, at) = (unit.kind.stats(), unit.at);
                if stats.side == Side::Party {
                    return Err("Mistrz gry może dodawać tylko wrogów.".into());
                }
                if stats.threat > self.budget {
                    return Err(format!(
                        "Za mały budżet: {} kosztuje {}, zostało {}.",
                        stats.name, stats.threat, self.budget
                    ));
                }
                if self.find(&unit.id).is_some() {
                    return Err(format!("Identyfikator `{}` jest już zajęty.", unit.id));
                }
                if !self.grid.tile(at).walkable() || self.living().any(|i| self.units[i].pos == at) {
                    return Err(format!("Pole {at} jest zajęte albo niedostępne."));
                }
                if self.party_sees(at) {
                    return Err(format!("Drużyna widzi pole {at}. Wybierz pole poza jej wzrokiem."));
                }
                let hero = self.units[self.heroes().next().expect("trwająca misja ma żywego bohatera")].pos;
                if !crate::validate::connected(&self.grid, hero)[self.grid.index(at)] {
                    return Err(format!("Z pola {at} nie da się dojść do drużyny."));
                }
                Ok(())
            }
            Effect::AddObjective { objective } => {
                if self.quests.iter().any(|q| q.objective.id == objective.id) {
                    return Err(format!("Cel `{}` już istnieje.", objective.id));
                }
                match &objective.goal {
                    Goal::DefeatUnit { unit }
                        if self.find(unit).is_none_or(|i| self.units[i].side() == Side::Party) =>
                    {
                        Err(format!("Nie ma wroga `{unit}`."))
                    }
                    Goal::Reach { zone } if self.mission.zones.iter().all(|z| z.id != *zone) => {
                        Err(format!("Nie ma strefy `{zone}`."))
                    }
                    _ if self.achieved(&objective.goal) => Err("Ten cel jest już spełniony.".into()),
                    _ => Ok(()),
                }
            }
            Effect::RemoveObjective { objective } => {
                if !self.quests.iter().any(|q| q.objective.id == *objective && !q.done) {
                    return Err(format!("Nie ma niespełnionego celu `{objective}`."));
                }
                if self.quests.iter().filter(|q| !q.done).count() < 2 {
                    return Err("Nie można usunąć ostatniego celu. Najpierw dodaj nowy.".into());
                }
                Ok(())
            }
        }
    }
}

/// Dziennik dla ludzi i agentów: kolejne kroki jednej istoty łączy w jeden wiersz.
pub fn summarize<'a>(records: impl IntoIterator<Item = &'a Record>) -> Vec<String> {
    let mut lines = Vec::new();
    let mut walk: Option<(&str, Pos, Pos)> = None;
    for record in records {
        if let Event::Step { unit, from, to } = &record.event {
            walk = match walk.take() {
                Some((id, start, _)) if id == unit => Some((id, start, *to)),
                other => {
                    lines.extend(other.map(|(id, a, b)| format!("`{id}` idzie {a} → {b}")));
                    Some((unit, *from, *to))
                }
            };
            continue;
        }
        if let Some(line) = &record.line {
            lines.extend(walk.take().map(|(id, a, b)| format!("`{id}` idzie {a} → {b}")));
            lines.push(line.clone());
        }
    }
    lines.extend(walk.map(|(id, a, b)| format!("`{id}` idzie {a} → {b}")));
    lines
}
