use krypta_core::*;
use serde_json::{Value, json};

/// Pusta sala 12×8 z jednym bohaterem i jednym wrogiem; `edit` zmienia misję przed startem.
fn room(edit: impl FnOnce(&mut Value)) -> Mission {
    let mut mission = json!({
        "id": "test", "title": "Test", "intro": "",
        "map": [
            "############", "#..........#", "#..........#", "#..........#",
            "#..........#", "#..........#", "#..........#", "############"
        ],
        "heroes": [{ "id": "bran", "kind": "fighter", "at": [1, 1] }],
        "enemies": [{ "id": "kosc", "kind": "skeleton", "at": [10, 6] }],
        "objectives": [{ "id": "cel", "text": "Cel", "goal": { "type": "defeat_all" } }]
    });
    edit(&mut mission);
    serde_json::from_value(mission).unwrap()
}

/// Szuka ziarna, dla którego drużyna rusza pierwsza (bez żadnej tury wroga).
fn hero_first(mission: &Mission) -> Game {
    (0..200)
        .map(|seed| Game::new(mission.clone(), seed).unwrap())
        .find(|(_, log)| !log.iter().any(|r| matches!(&r.event, Event::TurnStarted { unit } if unit == "kosc")))
        .expect("jakieś ziarno daje inicjatywę bohaterowi")
        .0
}

fn act(game: &mut Game, action: Value) -> Result<Vec<Record>, String> {
    game.apply(&serde_json::from_value(json!({ "type": "act", "action": action })).unwrap())
}

fn direct(game: &mut Game, effects: Value) -> Result<Vec<Record>, String> {
    game.apply(&serde_json::from_value(json!({ "type": "direct", "effects": effects })).unwrap())
}

fn unit(game: &Game, id: &str) -> UnitView {
    game.view(Perspective::Director).units.into_iter().find(|u| u.id == id).unwrap()
}

fn says(log: &[Record], what: &str) -> bool {
    log.iter().any(|r| matches!(&r.event, Event::Said { text, .. } if text == what))
}

#[test]
fn same_seed_and_commands_give_the_same_state() {
    let play = || {
        let mut game = hero_first(&room(|_| {}));
        act(&mut game, json!({ "type": "move", "unit": "bran", "to": [6, 3] })).unwrap();
        act(&mut game, json!({ "type": "end_turn", "unit": "bran" })).unwrap();
        game.checksum()
    };
    assert_eq!(play(), play());
}

#[test]
fn rejected_command_changes_nothing() {
    let mut game = hero_first(&room(|_| {}));
    let before = game.checksum();
    assert!(act(&mut game, json!({ "type": "move", "unit": "bran", "to": [0, 0] })).is_err());
    assert!(act(&mut game, json!({ "type": "move", "unit": "bran", "to": [-5, 99] })).is_err());
    assert!(act(&mut game, json!({ "type": "end_turn", "unit": "kosc" })).is_err());
    assert!(
        act(&mut game, json!({ "type": "attack", "unit": "bran", "attack": "longsword", "target": "kosc" })).is_err()
    );
    assert!(act(&mut game, json!({ "type": "cast", "unit": "bran", "at": [5, 5] })).is_err());
    assert!(direct(&mut game, json!([])).is_err());
    assert_eq!(before, game.checksum());
}

#[test]
fn movement_is_limited_and_rubble_costs_double() {
    let mut game = hero_first(&room(|m| m["map"][1] = json!("#.~~.......#")));
    let cost = |game: &Game, x, y| game.legal().unwrap().moves.iter().find(|m| m.to == Pos { x, y }).map(|m| m.cost);
    assert_eq!(cost(&game, 2, 1), Some(2));
    assert_eq!(cost(&game, 7, 1), Some(6), "omija gruz dołem");
    assert_eq!(cost(&game, 8, 1), None);
    act(&mut game, json!({ "type": "move", "unit": "bran", "to": [2, 1] })).unwrap();
    assert_eq!(unit(&game, "bran").movement, 4);
    act(&mut game, json!({ "type": "dash", "unit": "bran" })).unwrap();
    assert_eq!(unit(&game, "bran").movement, 10);
    assert!(act(&mut game, json!({ "type": "dash", "unit": "bran" })).is_err(), "akcja jest jedna na turę");
}

#[test]
fn leaving_reach_provokes_exactly_one_attack() {
    let mission = room(|m| m["enemies"][0]["at"] = json!([2, 1]));
    let mut game = hero_first(&mission);
    let log = act(&mut game, json!({ "type": "move", "unit": "bran", "to": [1, 5] })).unwrap();
    let reactions = log.iter().filter(|r| matches!(r.event, Event::Attacked { reaction: true, .. })).count();
    assert_eq!(reactions, 1);

    let mut game = hero_first(&mission);
    let log = act(&mut game, json!({ "type": "move", "unit": "bran", "to": [2, 2] })).unwrap();
    assert!(!log.iter().any(|r| matches!(r.event, Event::Attacked { .. })), "ruch w zasięgu wroga jest bezpieczny");
}

#[test]
fn spotting_an_enemy_interrupts_movement() {
    // Ściana z przejściem na dole zasłania wroga stojącego po drugiej stronie.
    let mission = room(|m| {
        for y in 1..=5 {
            m["map"][y] = json!("#...#......#");
        }
        m["enemies"][0]["at"] = json!([9, 1]);
    });
    let (mut game, _) = Game::new(mission, 1).unwrap();
    assert_eq!(game.view(Perspective::Party).units.len(), 1);
    assert_eq!(game.view(Perspective::Director).units.len(), 2);
    assert!(!unit(&game, "kosc").alerted);
    assert!(!game.ascii(Perspective::Party).contains("kosc"));

    let mut spotted = false;
    for to in [[3, 6], [7, 6]] {
        let log = act(&mut game, json!({ "type": "move", "unit": "bran", "to": to })).unwrap();
        spotted |= log.iter().any(|r| matches!(&r.event, Event::Spotted { unit, .. } if unit == "kosc"));
        if spotted {
            break;
        }
        act(&mut game, json!({ "type": "end_turn", "unit": "bran" })).unwrap();
    }
    assert!(spotted);
    let bran = unit(&game, "bran");
    assert!(bran.movement > 0 && bran.at != Pos { x: 7, y: 6 }, "ruch zatrzymał się wcześniej: {}", bran.at);
}

#[test]
fn party_moves_do_not_reveal_unexplored_tiles() {
    let mission = room(|m| {
        for y in 1..=5 {
            m["map"][y] = json!("#...#......#");
        }
        m["heroes"][0]["at"] = json!([3, 4]);
        m["enemies"][0]["at"] = json!([9, 1]);
    });
    let game = Game::new(mission, 1).unwrap().0;
    let fog = game.fog();
    let moves = game.legal().unwrap().moves;
    assert!(!moves.is_empty());
    for m in moves {
        assert_ne!(fog[m.to.y as usize].as_bytes()[m.to.x as usize], b'0', "nieodkryte pole {}", m.to);
    }
}

#[test]
fn cover_and_adjacent_enemy_lower_ranged_odds() {
    let odds = |edit: &dyn Fn(&mut Value)| {
        let game = hero_first(&room(|m| {
            m["heroes"][0] = json!({ "id": "bran", "kind": "wizard", "at": [1, 1] });
            m["enemies"][0]["at"] = json!([5, 1]);
            edit(m);
        }));
        let here = unit(&game, "bran").at;
        let options = game.legal().unwrap().attacks;
        let bolt = options.iter().find(|a| a.attack == "fire_bolt" && a.target == "kosc").unwrap();
        assert_eq!(bolt.from, here);
        bolt.hit_percent
    };
    assert_eq!(odds(&|_| {}), 60, "+5 na KP 14");
    assert_eq!(odds(&|m| m["map"][1] = json!("#..o.......#")), 50, "osłona +2 KP");
    // Najtańsze pole do strzału to obecne, więc zostaje utrudnienie.
    assert_eq!(odds(&|m| m["enemies"][0]["at"] = json!([2, 1])), 36, "utrudnienie: 12² / 400");
}

#[test]
fn burst_hits_friends_and_foes_but_not_through_walls() {
    let mut game = hero_first(&room(|m| {
        m["map"][2] = json!("#.....####.#");
        m["map"][1] = json!("#.....#....#");
        m["heroes"] = json!([
            { "id": "ilsa", "kind": "wizard", "at": [1, 6] },
            { "id": "bran", "kind": "fighter", "at": [5, 2] }
        ]);
        m["enemies"] = json!([
            { "id": "kosc", "kind": "skeleton", "at": [4, 1] },
            { "id": "za-sciana", "kind": "skeleton", "at": [7, 1] }
        ]);
    }));
    while game.view(Perspective::Party).current.as_deref() != Some("ilsa") {
        let id = game.legal().unwrap().unit;
        act(&mut game, json!({ "type": "end_turn", "unit": id })).unwrap();
    }
    let at = unit(&game, "bran").at;
    let log = act(&mut game, json!({ "type": "cast", "unit": "ilsa", "at": at })).unwrap();
    let hits = log
        .iter()
        .find_map(|r| if let Event::Cast { hits, .. } = &r.event { Some(hits.clone()) } else { None })
        .unwrap();
    assert!(hits.iter().any(|h| h.unit == "bran"));
    assert!(!hits.iter().any(|h| h.unit == "za-sciana"));
    assert_eq!(unit(&game, "ilsa").slots, 1);
}

#[test]
fn triggers_fire_once_and_can_change_objectives() {
    let mut game = hero_first(&room(|m| {
        m["enemies"][0]["at"] = json!([10, 6]);
        m["zones"] = json!([{ "id": "srodek", "at": [3, 1], "size": [2, 6] }]);
        m["objectives"] = json!([{ "id": "idz", "text": "Dojdź", "goal": { "type": "reach", "zone": "srodek" } }]);
        m["triggers"] = json!([
            { "when": { "type": "zone_entered", "zone": "srodek" }, "effects": [{ "type": "say", "speaker": "bran", "text": "Jestem" }] },
            { "when": { "type": "objective_done", "objective": "idz" }, "effects": [
                { "type": "add_objective", "objective": { "id": "trwaj", "text": "Wytrwaj", "goal": { "type": "survive", "rounds": 2 } } },
                { "type": "spawn", "unit": { "id": "nowy", "kind": "skeleton", "at": [10, 6] } }
            ] }
        ]);
    }));
    let log = act(&mut game, json!({ "type": "move", "unit": "bran", "to": [4, 1] })).unwrap();
    assert_eq!(log.iter().filter(|r| matches!(r.event, Event::Said { .. })).count(), 1);
    assert!(says(&log, "Jestem"));
    assert_eq!(game.outcome(), Outcome::Ongoing, "nowy cel przedłuża misję");
    let view = game.view(Perspective::Director);
    assert_eq!(view.objectives.iter().map(|o| o.done).collect::<Vec<_>>(), [true, false]);
    assert!(view.units.iter().any(|u| u.id == "nowy" && u.at != Pos { x: 10, y: 6 }), "zajęte pole przesuwa przybysza");
}

#[test]
fn director_is_bound_by_budget_sight_and_turn_order() {
    let mut game = hero_first(&room(|m| {
        for y in 1..=5 {
            m["map"][y] = json!("#...#......#");
        }
        m["director_budget"] = json!(3);
    }));
    let current = game.legal().unwrap().unit;
    let spawn =
        |id: &str, kind: &str, at: [i32; 2]| json!([{ "type": "spawn", "unit": { "id": id, "kind": kind, "at": at } }]);
    assert!(direct(&mut game, spawn("a", "skeleton", [2, 2])).unwrap_err().contains("widzi"));
    assert!(direct(&mut game, spawn("a", "skeleton", [4, 1])).is_err(), "ściana");
    assert!(direct(&mut game, spawn("kosc", "skeleton", [9, 1])).unwrap_err().contains("zajęty"));
    assert!(direct(&mut game, spawn("a", "fighter", [9, 1])).is_err());
    direct(&mut game, spawn("a", "skeleton_mage", [9, 1])).unwrap();
    assert_eq!(game.legal().unwrap().unit, current, "posiłki nie zabierają trwającej tury");
    assert!(direct(&mut game, spawn("b", "skeleton_mage", [9, 2])).unwrap_err().contains("budżet"));

    let remove = json!([{ "type": "remove_objective", "objective": "cel" }]);
    assert!(direct(&mut game, remove.clone()).unwrap_err().contains("ostatniego"));
    let add = json!({ "type": "add_objective", "objective": { "id": "trwaj", "text": "Wytrwaj", "goal": { "type": "survive", "rounds": 4 } } });
    direct(&mut game, json!([add, remove[0]])).unwrap();
    let open: Vec<_> = game.view(Perspective::Party).objectives.into_iter().map(|o| o.objective.id).collect();
    assert_eq!(open, ["trwaj"]);
}

#[test]
fn director_error_undoes_the_whole_command() {
    let mut game = hero_first(&room(|m| m["director_budget"] = json!(1)));
    let before = game.checksum();
    let effects = json!([
        { "type": "say", "speaker": "Narrator", "text": "Drży ziemia." },
        { "type": "spawn", "unit": { "id": "a", "kind": "skeleton_captain", "at": [9, 1] } }
    ]);
    assert!(direct(&mut game, effects).is_err());
    assert_eq!(before, game.checksum());
}

#[test]
fn external_control_hands_enemy_turns_to_the_agent() {
    let mut game = hero_first(&room(|_| {}));
    let take = json!({ "type": "control_enemies", "controller": "external" });
    game.apply(&serde_json::from_value(take).unwrap()).unwrap();
    act(&mut game, json!({ "type": "end_turn", "unit": "bran" })).unwrap();
    assert_eq!(game.legal().unwrap().unit, "kosc");
    act(&mut game, json!({ "type": "end_turn", "unit": "kosc" })).unwrap();
    assert_eq!(game.legal().unwrap().unit, "bran");
}

#[test]
fn validation_reports_all_problems_at_once() {
    let mission = room(|m| {
        m["heroes"][0]["at"] = json!([0, 0]);
        m["enemies"] = json!([{ "id": "bran", "kind": "wizard", "at": [40, 2] }]);
        m["objectives"][0]["goal"] = json!({ "type": "reach", "zone": "nie-ma" });
        m["triggers"] = json!([{ "when": { "type": "unit_down", "unit": "duch" }, "effects": [] }]);
    });
    let report = validate(&mission, 10);
    assert!(!report.ok && report.simulation.is_none());
    let all = report.errors.join("\n");
    for part in ["Powtórzony", "nie jest wrogiem", "[40, 2]", "[0, 0]", "nie-ma", "duch"] {
        assert!(all.contains(part), "brak „{part}” w:\n{all}");
    }
    assert!(Game::new(mission, 1).is_err());
}

#[test]
fn validation_finds_cut_off_and_malformed_maps() {
    let cut = room(|m| m["map"][5] = json!("############"));
    assert!(validate(&cut, 1).errors[0].contains("nie ma przejścia"));
    let uneven = room(|m| m["map"][5] = json!("#.....X#"));
    let errors = validate(&uneven, 1).errors.join("\n");
    assert!(errors.contains("`X`") && errors.contains("różne długości"));
    let unknown_field = serde_json::from_value::<Mission>(json!({ "id": "x", "loot": [] }));
    assert!(unknown_field.unwrap_err().to_string().contains("loot"));
}

#[test]
fn bots_walk_into_zones_instead_of_stopping_beside_them() {
    let mission = room(|m| {
        m["heroes"] = json!([
            { "id": "bran", "kind": "fighter", "at": [1, 1] },
            { "id": "ilsa", "kind": "wizard", "at": [1, 2] }
        ]);
        m["zones"] = json!([{ "id": "wyjscie", "at": [9, 1], "size": [2, 1] }]);
        m["objectives"] =
            json!([{ "id": "ucieczka", "text": "Wyjdź", "goal": { "type": "reach", "zone": "wyjscie" } }]);
    });
    let stats = validate(&mission, 100).simulation.unwrap();
    assert_eq!(stats.timeout_percent, 0);
    assert!(stats.win_percent > 80, "{stats:?}");
}

#[test]
fn hopeless_mission_is_rejected_by_simulation() {
    let mission = room(|m| {
        let captains: Vec<_> =
            (1..=6).map(|y| json!({ "id": format!("k{y}"), "kind": "skeleton_captain", "at": [10, y] })).collect();
        m["enemies"] = json!(captains);
    });
    let report = validate(&mission, 40);
    assert!(!report.ok, "{report:?}");
}

#[test]
fn shipped_missions_are_valid_and_winnable() {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../missions");
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        let mission: Mission = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(path.file_stem().unwrap().to_str(), Some(mission.id.as_str()));
        let report = validate(&mission, 200);
        println!("{}: {report:?}", mission.id);
        assert!(report.ok, "{}: {report:?}", mission.id);
        assert!(report.simulation.unwrap().timeout_percent <= 10);
    }
}
