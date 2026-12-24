//! Kontrola misji przed grą: najpierw poprawność, potem próbne rozgrywki botów.

use crate::catalog::Side;
use crate::grid::{Grid, Pos, Tile};
use crate::{Effect, Game, Goal, Mission, Outcome, Spawn, When};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

const MAX_ROUNDS: u32 = 30;

#[derive(Clone, Debug, Serialize)]
pub struct Report {
    /// Misję da się wczytać i wygrać.
    pub ok: bool,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub simulation: Option<SimStats>,
}

#[derive(Clone, Debug, Serialize)]
pub struct SimStats {
    pub games: u32,
    /// Procent wygranych, gdy drużyną gra bot. Człowiek zwykle radzi sobie lepiej.
    pub win_percent: u32,
    /// Procent gier nierozstrzygniętych po 30 rundach.
    pub timeout_percent: u32,
    pub average_rounds: f32,
    /// Średnia liczba bohaterów, którzy przeżyli wygrane gry.
    pub average_survivors: f32,
    /// W ilu procentach gier spełniono dany cel. Pokazuje, na czym misja się zacina.
    pub objectives: BTreeMap<String, u32>,
}

pub fn validate(mission: &Mission, games: u32) -> Report {
    let errors = check(mission);
    if !errors.is_empty() {
        return Report { ok: false, errors, warnings: Vec::new(), simulation: None };
    }
    let stats = simulate(mission, games);
    let (mut errors, mut warnings) = (Vec::new(), Vec::new());
    if stats.win_percent == 0 {
        let rarest = stats.objectives.iter().min_by_key(|(_, done)| **done);
        let hint =
            rarest.map(|(id, done)| format!(" Najrzadziej udaje się cel `{id}` ({done}% gier).")).unwrap_or_default();
        errors.push(format!("Boty nie wygrały ani razu: misja jest za trudna albo celu nie da się spełnić.{hint}"));
    } else if stats.win_percent < 40 {
        warnings.push(format!("Trudna misja: bot wygrywa {}% gier.", stats.win_percent));
    } else if stats.win_percent > 97 {
        warnings.push(format!("Bardzo łatwa misja: bot wygrywa {}% gier.", stats.win_percent));
    }
    if stats.timeout_percent > 10 {
        warnings.push(format!("{}% gier nie kończy się w {MAX_ROUNDS} rund.", stats.timeout_percent));
    }
    Report { ok: errors.is_empty(), errors, warnings, simulation: Some(stats) }
}

/// Rozgrywa misję botami. Wymaga misji bez błędów z [`check`].
pub fn simulate(mission: &Mission, games: u32) -> SimStats {
    let grid = Arc::new(Grid::parse(&mission.map).expect("mapa sprawdzona wcześniej"));
    let mission = Arc::new(mission.clone());
    let games = games.max(1);
    let (mut wins, mut timeouts, mut rounds, mut survivors) = (0, 0, 0, 0);
    let mut objectives = BTreeMap::<String, u32>::new();
    for seed in 0..games {
        let game = Game::autoplay(&mission, &grid, seed, MAX_ROUNDS);
        rounds += game.round;
        for quest in &game.quests {
            *objectives.entry(quest.objective.id.clone()).or_default() += u32::from(quest.done);
        }
        match game.outcome {
            Outcome::Victory => {
                wins += 1;
                survivors += game.heroes().count() as u32;
            }
            Outcome::Ongoing => timeouts += 1,
            Outcome::Defeat => {}
        }
    }
    SimStats {
        games,
        win_percent: wins * 100 / games,
        timeout_percent: timeouts * 100 / games,
        average_rounds: rounds as f32 / games as f32,
        average_survivors: survivors as f32 / wins.max(1) as f32,
        objectives: objectives.into_iter().map(|(id, done)| (id, done * 100 / games)).collect(),
    }
}

/// Pola, do których da się dojść z `from`.
pub(crate) fn connected(grid: &Grid, from: Pos) -> Vec<bool> {
    let mut seen = vec![false; grid.len()];
    let mut stack = vec![from];
    seen[grid.index(from)] = true;
    while let Some(p) = stack.pop() {
        for q in p.neighbours().filter(|q| grid.can_step(p, *q)) {
            if !std::mem::replace(&mut seen[grid.index(q)], true) {
                stack.push(q);
            }
        }
    }
    seen
}

/// Lista błędów, pusta dla poprawnej misji. Zgłasza wszystkie naraz, żeby
/// autor (zwłaszcza AI) mógł poprawić misję w jednym podejściu.
pub(crate) fn check(m: &Mission) -> Vec<String> {
    let mut errors = Vec::new();
    let slug = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-';
    if m.id.is_empty() || m.id.len() > 60 || !m.id.chars().all(slug) {
        errors.push("`id` misji: 1-60 znaków a-z, 0-9 i `-`.".into());
    }
    if m.title.trim().is_empty() || m.title.chars().count() > 60 {
        errors.push("`title`: 1-60 znaków.".into());
    }
    if m.intro.chars().count() > 600 {
        errors.push("`intro`: najwyżej 600 znaków.".into());
    }
    if !(1..=4).contains(&m.heroes.len()) {
        errors.push("Potrzeba 1-4 bohaterów.".into());
    }
    if !(1..=16).contains(&m.enemies.len()) {
        errors.push("Potrzeba 1-16 wrogów.".into());
    }
    if m.objectives.is_empty() {
        errors.push("Potrzeba co najmniej jednego celu.".into());
    }

    for (y, row) in m.map.iter().enumerate() {
        if let Some(c) = row.chars().find(|c| Tile::from_char(*c).is_none()) {
            errors.push(format!("`map`, wiersz {y}: nieznany znak `{c}`. Dozwolone: `#`, `.`, `~`, `o`."));
        }
    }
    let widths: BTreeSet<usize> = m.map.iter().map(|r| r.chars().count()).collect();
    if widths.len() > 1 {
        let all: Vec<_> = m.map.iter().map(|r| r.chars().count().to_string()).collect();
        errors.push(format!("`map`: wiersze mają różne długości: {}.", all.join(", ")));
    }
    let sized = |n: usize| (8..=32).contains(&n);
    if !sized(m.map.len()) || !widths.iter().all(|w| sized(*w)) {
        errors.push("`map`: szerokość i wysokość muszą mieścić się w 8-32.".into());
    }
    if !errors.is_empty() {
        return errors;
    }
    let Some(grid) = Grid::parse(&m.map) else { return vec!["Niepoprawna mapa.".into()] };

    let effects = || m.triggers.iter().flat_map(|t| &t.effects);
    let later: Vec<&Spawn> =
        effects().filter_map(|e| if let Effect::Spawn { unit } = e { Some(unit) } else { None }).collect();
    let added: Vec<_> = effects()
        .filter_map(|e| if let Effect::AddObjective { objective } = e { Some(objective) } else { None })
        .collect();

    let mut ids = BTreeSet::new();
    for unit in m.heroes.iter().chain(&m.enemies).chain(later.iter().copied()) {
        if !ids.insert(unit.id.as_str()) {
            errors.push(format!("Powtórzony identyfikator istoty `{}`.", unit.id));
        }
    }
    for hero in m.heroes.iter().filter(|h| h.kind.stats().side != Side::Party) {
        errors.push(format!("`{}` w `heroes` nie jest bohaterem.", hero.id));
    }
    for enemy in m.enemies.iter().chain(later.iter().copied()).filter(|e| e.kind.stats().side != Side::Enemies) {
        errors.push(format!("`{}` nie jest wrogiem.", enemy.id));
    }

    // Wszystko, co ważne, musi leżeć w części mapy dostępnej dla drużyny.
    let start = m.heroes[0].at;
    let open = if grid.contains(start) && grid.tile(start).walkable() {
        connected(&grid, start)
    } else {
        vec![false; grid.len()]
    };
    let reachable = |p: Pos| grid.contains(p) && open[grid.index(p)];
    let mut taken = BTreeSet::new();
    for unit in m.heroes.iter().chain(&m.enemies) {
        if !taken.insert(unit.at) {
            errors.push(format!("Pole {} zajmuje więcej niż jedna istota.", unit.at));
        }
    }
    for unit in m.heroes.iter().chain(&m.enemies).chain(later.iter().copied()) {
        let at = unit.at;
        if !grid.contains(at) || !grid.tile(at).walkable() {
            errors.push(format!(
                "`{}` stoi na {at}, a to nie jest podłoga ani gruz (na mapie: `{}`).",
                unit.id,
                symbol(m, at)
            ));
        } else if !reachable(at) {
            errors.push(format!("Między `{}` {at} a pierwszym bohaterem nie ma przejścia.", unit.id));
        }
    }

    let mut zones = BTreeSet::new();
    for zone in &m.zones {
        if !zones.insert(zone.id.as_str()) {
            errors.push(format!("Powtórzona strefa `{}`.", zone.id));
        }
        let room = (0..grid.len()).filter(|i| zone.contains(grid.pos(*i)) && open[*i]).count();
        if room < m.heroes.len() {
            errors.push(format!("Strefa `{}` ma {room} dostępnych pól, a bohaterów jest {}.", zone.id, m.heroes.len()));
        }
    }

    let mut goals = BTreeSet::new();
    for objective in m.objectives.iter().chain(added) {
        if !goals.insert(objective.id.as_str()) {
            errors.push(format!("Powtórzony cel `{}`.", objective.id));
        }
        match &objective.goal {
            Goal::DefeatUnit { unit } if !m.enemies.iter().chain(later.iter().copied()).any(|e| e.id == *unit) => {
                errors.push(format!("Cel `{}` wskazuje nieznanego wroga `{unit}`.", objective.id));
            }
            Goal::Reach { zone } if !zones.contains(zone.as_str()) => {
                errors.push(format!("Cel `{}` wskazuje nieznaną strefę `{zone}`.", objective.id));
            }
            Goal::Survive { rounds } if !(1..=20).contains(rounds) => {
                errors.push(format!("Cel `{}`: `rounds` musi mieścić się w 1-20.", objective.id));
            }
            _ => {}
        }
    }
    for trigger in &m.triggers {
        match &trigger.when {
            When::UnitDown { unit } if !ids.contains(unit.as_str()) => {
                errors.push(format!("Wyzwalacz wskazuje nieznaną istotę `{unit}`."));
            }
            When::ZoneEntered { zone } if !zones.contains(zone.as_str()) => {
                errors.push(format!("Wyzwalacz wskazuje nieznaną strefę `{zone}`."));
            }
            When::ObjectiveDone { objective } if !goals.contains(objective.as_str()) => {
                errors.push(format!("Wyzwalacz wskazuje nieznany cel `{objective}`."));
            }
            _ => {}
        }
        for effect in &trigger.effects {
            match effect {
                Effect::RemoveObjective { objective } if !goals.contains(objective.as_str()) => {
                    errors.push(format!("Wyzwalacz usuwa nieznany cel `{objective}`."));
                }
                Effect::Say { text, .. } if text.chars().count() > 400 => {
                    errors.push(format!(
                        "Kwestia może mieć najwyżej 400 znaków: „{}…”",
                        text.chars().take(40).collect::<String>()
                    ));
                }
                _ => {}
            }
        }
    }
    errors
}

fn symbol(m: &Mission, p: Pos) -> char {
    let row = usize::try_from(p.y).ok().and_then(|y| m.map.get(y));
    row.and_then(|r| r.chars().nth(usize::try_from(p.x).ok()?)).unwrap_or(' ')
}
