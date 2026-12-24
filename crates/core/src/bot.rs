//! Prosty, deterministyczny przeciwnik. Gra też za drużynę w symulacjach misji.

use crate::catalog::{Attack, Side};
use crate::game::{Action, Game, Reach};
use crate::{Goal, Pos};

/// Wybiera następną czynność istoty, której trwa tura.
pub(crate) fn choose(game: &Game) -> Action {
    let u = game.current();
    let unit = &game.units[u];
    let id = || unit.id.clone();
    let reach = game.reach(u, unit.pos, unit.movement);

    if unit.action {
        if let Some(at) = best_burst(game, u) {
            return Action::Cast { unit: id(), at };
        }
        if let Some((from, attack, target)) = best_attack(game, u, &reach) {
            return if from == unit.pos {
                Action::Attack { unit: id(), attack: attack.id.into(), target: game.units[target].id.clone() }
            } else {
                Action::Move { unit: id(), to: from }
            };
        }
    }
    // Po ataku zostaje na miejscu, chyba że drużyna musi dojść do celu.
    let fighting = !unit.action && game.foes(u).next().is_some();
    if !fighting && let Some(goals) = destination(game, u) {
        if let Some(to) = advance(game, u, &goals, &reach) {
            return Action::Move { unit: id(), to };
        }
        if unit.action && unit.movement == 0 {
            return Action::Dash { unit: id() };
        }
    }
    Action::EndTurn { unit: id() }
}

/// Środek czaru, który trafia co najmniej dwóch wrogów i żadnego sojusznika.
fn best_burst(game: &Game, u: usize) -> Option<Pos> {
    let unit = &game.units[u];
    let spell = unit.stats().spell.filter(|_| unit.slots > 0)?;
    let side = unit.side();
    let mut best = None;
    for foe in game.foes(u) {
        let centre = game.units[foe].pos;
        for at in centre.neighbours().chain([centre]) {
            if !game.can_target(unit.pos, spell, at) {
                continue;
            }
            let (mut foes, mut friends) = (0, 0);
            for t in game.living().filter(|t| game.in_area(spell, at, game.units[*t].pos)) {
                if game.units[t].side() == side {
                    friends += 1
                } else if game.units[t].spotted {
                    foes += 1
                }
            }
            if friends == 0 && foes >= 2 && best.is_none_or(|(n, _)| foes > n) {
                best = Some((foes, at));
            }
        }
    }
    best.map(|(_, at)| at)
}

fn best_attack(game: &Game, u: usize, reach: &Reach) -> Option<(Pos, &'static Attack, usize)> {
    let unit = &game.units[u];
    let stats = unit.stats();
    let foes: Vec<usize> = game.foes(u).collect();
    let mut best: Option<(i32, Pos, &Attack, usize)> = None;
    for (i, &cost) in reach.cost.iter().enumerate() {
        let from = game.grid.pos(i);
        if cost == Reach::NONE || !game.can_stop(u, from) {
            continue;
        }
        let nearest = foes.iter().map(|f| game.units[*f].pos.dist(from)).min().unwrap_or(0);
        for attack in stats.attacks {
            for &t in &foes {
                let target = &game.units[t];
                if !game.in_range(from, attack, target.pos) {
                    continue;
                }
                let damage = attack.average().min(target.hp);
                let mut score = game.odds(u, from, t, attack) * damage * 10;
                if attack.average() >= target.hp {
                    score += 1500;
                }
                score -= reach.provokes[i] * 2500 + cost * 5;
                if stats.keeps_distance {
                    score += nearest.min(6) * 60;
                }
                if best.is_none_or(|b| score > b.0) {
                    best = Some((score, from, attack, t));
                }
            }
        }
    }
    best.map(|(_, from, attack, t)| (from, attack, t))
}

/// Pola, do których warto iść, gdy nie ma kogo atakować. Do wroga wystarczy podejść,
/// więc jego pole zastępują sąsiednie, ale w strefie trzeba stanąć.
fn destination(game: &Game, u: usize) -> Option<Vec<Pos>> {
    let around = |targets: Vec<Pos>| targets.into_iter().flat_map(|p| p.neighbours()).collect();
    let unit = &game.units[u];
    if unit.side() == Side::Enemies {
        return Some(around(game.heroes().map(|h| game.units[h].pos).collect()));
    }
    let goals: Vec<&Goal> = game.quests.iter().filter(|q| !q.done).map(|q| &q.objective.goal).collect();
    let foes = |only: Option<&str>| -> Vec<Pos> {
        let all = game.living().map(|i| &game.units[i]).filter(|f| f.side() == Side::Enemies);
        all.filter(|f| only.is_none_or(|id| f.id == id)).map(|f| f.pos).collect()
    };
    // Najpierw walka, potem strefa, a przetrwanie nie wymaga ruchu.
    for goal in &goals {
        let targets = match goal {
            Goal::DefeatAll {} => foes(None),
            Goal::DefeatUnit { unit } => foes(Some(unit)),
            _ => continue,
        };
        if !targets.is_empty() {
            return Some(around(targets));
        }
    }
    for goal in goals {
        if let Goal::Reach { zone } = goal {
            let zone = game.mission.zones.iter().find(|z| z.id == *zone)?;
            if zone.contains(unit.pos) {
                return None;
            }
            let free =
                (0..game.grid.len()).map(|i| game.grid.pos(i)).filter(|p| zone.contains(*p) && game.can_stop(u, *p));
            return Some(free.collect());
        }
    }
    None
}

/// Najdalsze pole tej tury na drodze do najbliższego z celów.
fn advance(game: &Game, u: usize, goals: &[Pos], reach: &Reach) -> Option<Pos> {
    let start = game.units[u].pos;
    let far = game.reach(u, start, i32::MAX / 2);
    let goal = goals
        .iter()
        .copied()
        .filter(|p| game.grid.contains(*p) && far.cost[game.grid.index(*p)] != Reach::NONE)
        .min_by_key(|p| (far.cost[game.grid.index(*p)], *p))?;
    let path = far.path(game.grid.index(goal));
    let stop = path.into_iter().rev().find(|i| reach.cost[*i] != Reach::NONE && game.can_stop(u, game.grid.pos(*i)))?;
    Some(game.grid.pos(stop))
}
