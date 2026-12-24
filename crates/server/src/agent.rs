//! Narzędzia MCP. Agent może nimi grać, prowadzić wrogów, pisać misje i mistrzować na żywo.

use crate::table::{Play, Table};
use krypta_core::{
    Action, Command, Controller, Effect, Game, Kind, Mission, Outcome, Perspective, Side, UnitView, validate,
};
use rmcp::handler::server::{router::tool::ToolRouter, wrapper::Parameters};
use rmcp::model::{Implementation, ServerCapabilities, ServerConfig};
use rmcp::{ServerHandler, schemars, tool, tool_handler, tool_router};
use serde::Deserialize;
use std::fmt::Write;
use std::sync::Arc;
use std::time::Duration;

const SIMULATIONS: u32 = 200;

const INSTRUCTIONS: &str =
    "Krypta to taktyczna gra turowa na zasadach SRD 5.2.1. Ludzie widzą ten sam stół w przeglądarce.

Granie: `get_state` pokazuje mapę i dozwolone czynności, `act` wykonuje jedną z nich. Turę kończy `end_turn`.
Kości i obrażenia liczy gra; nie wymyślaj wyników.

Pisanie misji: `mission_guide`, potem `check_mission` aż do `ok: true`, potem `save_mission` i `start_mission`.

Mistrz gry na żywo: `get_state` z `perspective: director`, `direct` do dialogów, posiłków i celów,
`wait_for_change` do czekania na ruch gracza, `control_enemies` do przejęcia wrogów.

Pola to `[x, y]` od lewego górnego rogu, liczone od 0.";

const GUIDE: &str = "Dobra misja ma jeden pomysł, dwa lub trzy pomieszczenia i decyzję taktyczną.

- Mapa: obrysuj ją ścianami `#`. Przejścia niech mają 1-2 pola. Skrzynie `o` stawiaj tam, skąd ktoś strzela.
- Bohaterowie zaczynają obok siebie, poza wzrokiem wrogów. Wrogowie są bierni, dopóki kogoś nie zobaczą.
- Trudność dla drużyny `fighter` + `wizard`: zagrożenie 3-4 to zwykła walka, 5-6 trudna. Reszta wyniku zależy od mapy.
- Wzrok jest nieograniczony, ale blokują go ściany. Długie proste korytarze faworyzują łuczników.
- Wyzwalacze budują historię: krótkie kwestie (1-2 zdania), posiłki, zmiana celu po zwrocie akcji.
- `spawn` w wyzwalaczu może pojawić się na oczach drużyny; `direct` na żywo tylko poza jej wzrokiem.
- `director_budget` 2-4 zostawia miejsce na reakcje w trakcie gry.
- Pisz po polsku. Czary i statystyki są stałe, nie obiecuj w dialogach czegoś, czego gra nie robi.";

type Reply = Result<String, String>;

#[derive(Clone)]
pub struct Agent {
    table: Arc<Table>,
    tool_router: ToolRouter<Self>,
}

#[derive(Clone, Copy, Default, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "snake_case")]
enum View {
    /// Tylko to, co widzi drużyna. Używaj, gdy grasz bohaterami.
    #[default]
    Party,
    /// Cała mapa i wszyscy wrogowie. Dla mistrza gry.
    Director,
}

impl From<View> for Perspective {
    fn from(view: View) -> Self {
        match view {
            View::Party => Perspective::Party,
            View::Director => Perspective::Director,
        }
    }
}

#[derive(Deserialize, schemars::JsonSchema)]
struct StateArgs {
    #[serde(default)]
    perspective: View,
}

#[derive(Deserialize, schemars::JsonSchema)]
struct ActArgs {
    action: Action,
}

#[derive(Deserialize, schemars::JsonSchema)]
struct DirectArgs {
    /// Wykonywane po kolei. Błąd w jednym cofa wszystkie.
    effects: Vec<Effect>,
}

#[derive(Deserialize, schemars::JsonSchema)]
struct ControlArgs {
    /// `external`: wrogami grasz ty przez `act`. `bot`: wraca wbudowany bot.
    controller: Controller,
}

#[derive(Deserialize, schemars::JsonSchema)]
struct WaitArgs {
    /// Numer wersji z poprzedniej odpowiedzi.
    after: u64,
    /// 1-50, domyślnie 30.
    #[serde(default)]
    timeout_seconds: Option<u64>,
    #[serde(default)]
    perspective: View,
}

#[derive(Deserialize, schemars::JsonSchema)]
struct MissionArgs {
    mission: Mission,
}

#[derive(Deserialize, schemars::JsonSchema)]
struct SaveArgs {
    mission: Mission,
    /// Zastąp istniejącą misję o tym samym `id`.
    #[serde(default)]
    overwrite: bool,
}

#[derive(Deserialize, schemars::JsonSchema)]
struct StartArgs {
    /// Identyfikator zapisanej misji z `list_missions`.
    id: String,
    /// To samo ziarno daje te same rzuty. Domyślnie losowe.
    #[serde(default)]
    seed: Option<u32>,
}

#[tool_router]
impl Agent {
    pub fn new(table: Arc<Table>) -> Self {
        Self { table, tool_router: Self::tool_router() }
    }

    #[tool(description = "Mapa, istoty, cele i dozwolone czynności bieżącej tury", annotations(read_only_hint = true))]
    fn get_state(&self, Parameters(args): Parameters<StateArgs>) -> String {
        describe(&self.table.play(), args.perspective.into())
    }

    #[tool(description = "Wykonuje jedną czynność istoty, której trwa tura. Zwraca przebieg i nowy stan. \
                       Zauważenie nowego wroga przerywa `move`; resztę ruchu można wtedy wykorzystać od nowa")]
    fn act(&self, Parameters(args): Parameters<ActArgs>) -> Reply {
        let enemy = {
            let play = self.table.play();
            let units = play.game.view(Perspective::Director).units;
            units.iter().any(|u| u.id == args.action.unit() && u.side == Side::Enemies)
        };
        let perspective = if enemy { Perspective::Director } else { Perspective::Party };
        self.command(Command::Act { action: args.action }, perspective)
    }

    #[tool(
        description = "Ingerencja mistrza gry: dialog, posiłki w ramach budżetu i poza wzrokiem drużyny, nowe lub usunięte cele"
    )]
    fn direct(&self, Parameters(args): Parameters<DirectArgs>) -> Reply {
        self.command(Command::Direct { effects: args.effects }, Perspective::Director)
    }

    #[tool(description = "Wybiera, kto gra wrogami: ty (`external`) czy wbudowany bot (`bot`)")]
    fn control_enemies(&self, Parameters(args): Parameters<ControlArgs>) -> Reply {
        self.command(Command::ControlEnemies { controller: args.controller }, Perspective::Director)
    }

    #[tool(
        description = "Czeka, aż ktoś inny zmieni stan gry, i opisuje, co się stało. Używaj zamiast odpytywania `get_state`",
        annotations(read_only_hint = true)
    )]
    async fn wait_for_change(&self, Parameters(args): Parameters<WaitArgs>) -> String {
        let mut version = self.table.version.subscribe();
        let limit = Duration::from_secs(args.timeout_seconds.unwrap_or(30).clamp(1, 50));
        let changed = tokio::time::timeout(limit, version.wait_for(|v| *v > args.after)).await.is_ok();
        let play = self.table.play();
        if !changed {
            return format!("Bez zmian (wersja {}).", play.version);
        }
        let perspective = args.perspective.into();
        format!("{}\n\n{}", play.log_since(args.after, perspective).join("\n"), describe(&play, perspective))
    }

    #[tool(description = "Zapisane misje", annotations(read_only_hint = true))]
    fn list_missions(&self) -> String {
        let lines = self.table.list().into_iter().map(|m| format!("`{}`: {}. {}", m.id, m.title, m.intro));
        lines.collect::<Vec<_>>().join("\n")
    }

    #[tool(
        description = "Zasady pisania misji, statystyki istot i przykład. Przeczytaj przed `check_mission`",
        annotations(read_only_hint = true)
    )]
    fn mission_guide(&self) -> Reply {
        let mut text = format!("{GUIDE}\n\nIstoty:\n");
        for kind in Kind::ALL {
            let s = kind.stats();
            let id = serde_json::to_value(kind).map_err(|e| e.to_string())?;
            let attacks: Vec<_> = s
                .attacks
                .iter()
                .map(|a| {
                    format!(
                        "{} +{} {}k{}+{} zasięg {}/{}",
                        a.name, a.bonus, a.dice.0, a.dice.1, a.dice.2, a.range, a.long
                    )
                })
                .collect();
            let _ = write!(text, "- {id} {}: KP {}, PW {}, ruch {}", s.name, s.ac, s.hp, s.speed);
            if s.side == Side::Enemies {
                let _ = write!(text, ", zagrożenie {}", s.threat);
            }
            let _ = write!(text, "; {}", attacks.join("; "));
            if let Some(spell) = s.spell {
                let _ = write!(
                    text,
                    "; czar {} ×{}: {}k{} w promieniu 2, zasięg {}",
                    spell.name, spell.slots, spell.dice.0, spell.dice.1, spell.range
                );
            }
            text.push('\n');
        }
        if let Some(example) = self.table.list().first() {
            let mission = self.table.load(&example.id)?;
            let _ = write!(text, "\nPrzykład:\n{}", serde_json::to_string(&mission).map_err(|e| e.to_string())?);
        }
        Ok(text)
    }

    #[tool(
        description = "Sprawdza misję i rozgrywa 200 próbnych gier botami. Niczego nie zapisuje",
        annotations(read_only_hint = true)
    )]
    async fn check_mission(&self, Parameters(args): Parameters<MissionArgs>) -> Reply {
        let report = check(args.mission).await?.1;
        serde_json::to_string_pretty(&report).map_err(|e| e.to_string())
    }

    #[tool(description = "Zapisuje misję, jeśli przejdzie `check_mission`. Od razu widać ją w menu gry")]
    async fn save_mission(&self, Parameters(args): Parameters<SaveArgs>) -> Reply {
        let (mission, report) = check(args.mission).await?;
        if !report.ok {
            return Err(format!("Misja nie przeszła kontroli:\n{}", report.errors.join("\n")));
        }
        let path = self.table.save(&mission, args.overwrite)?;
        Ok(format!("Zapisano {}. Uruchom ją przez `start_mission`.", path.display()))
    }

    #[tool(
        description = "Rozpoczyna zapisaną misję na wspólnym stole. Przerywa obecną rozgrywkę wszystkim graczom",
        annotations(destructive_hint = true)
    )]
    fn start_mission(&self, Parameters(args): Parameters<StartArgs>) -> Reply {
        let mission = self.table.load(&args.id)?;
        let intro = mission.intro.clone();
        self.table.start(mission, args.seed)?;
        let play = self.table.play();
        Ok(format!(
            "{intro}\n\n{}\n\n{}",
            play.log_since(0, Perspective::Party).join("\n"),
            describe(&play, Perspective::Party)
        ))
    }

    fn command(&self, command: Command, perspective: Perspective) -> Reply {
        let version = self.table.apply(command)?;
        let play = self.table.play();
        Ok(format!("{}\n\n{}", play.log_since(version - 1, perspective).join("\n"), describe(&play, perspective)))
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for Agent {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new("krypta", env!("CARGO_PKG_VERSION")))
            .with_instructions(INSTRUCTIONS)
    }
}

/// Symulacje zajmują procesor, więc nie mogą blokować wątku obsługi sieci.
async fn check(mission: Mission) -> Result<(Mission, krypta_core::Report), String> {
    tokio::task::spawn_blocking(move || {
        let report = validate(&mission, SIMULATIONS);
        (mission, report)
    })
    .await
    .map_err(|e| format!("Kontrola misji przerwana: {e}"))
}

/// Stan jako zwięzły tekst: model czyta mapę łatwiej niż listę współrzędnych.
fn describe(play: &Play, perspective: Perspective) -> String {
    let game = &play.game;
    let view = game.view(perspective);
    let mut text =
        format!("# {} · runda {} · wersja {}\n\n{}\n", view.title, view.round, play.version, game.ascii(perspective));
    for o in &view.objectives {
        let _ = writeln!(text, "[{}] {} (`{}`)", if o.done { 'x' } else { ' ' }, o.objective.text, o.objective.id);
    }
    if perspective == Perspective::Director {
        let zones: Vec<_> =
            game.mission().zones.iter().map(|z| format!("`{}` od {} rozmiar {}", z.id, z.at, z.size)).collect();
        let _ = writeln!(
            text,
            "Budżet mistrza gry: {}. Strefy: {}",
            view.director_budget,
            if zones.is_empty() { "brak".into() } else { zones.join(", ") }
        );
    }
    match view.outcome {
        Outcome::Victory => return text + "\nMisja zakończona zwycięstwem.",
        Outcome::Defeat => return text + "\nMisja zakończona porażką.",
        Outcome::Ongoing => {}
    }
    let _ = writeln!(text, "Kolejność tur: {}", view.order.join(", "));
    match view.units.iter().find(|u| Some(&u.id) == view.current.as_ref()) {
        Some(unit) => text + "\n" + &options(game, unit, &view.units),
        None => text + "\nTrwa tura wroga, którego drużyna nie widzi.",
    }
}

fn options(game: &Game, unit: &UnitView, units: &[UnitView]) -> String {
    let used = |free: bool| if free { "wolna" } else { "zużyta" };
    let mut text = format!(
        "Tura: `{}` ({}), KP {}, ruch {}, akcja {}, reakcja {}\n",
        unit.id,
        unit.name,
        unit.ac,
        unit.movement,
        used(unit.action),
        used(unit.reaction)
    );
    let Some(legal) = game.legal() else { return text };
    let list = |provoking: bool| -> String {
        let moves = legal.moves.iter().filter(|m| (m.provokes > 0) == provoking);
        moves.map(|m| format!("[{},{}]", m.to.x, m.to.y)).collect::<Vec<_>>().join(" ")
    };
    for (label, tiles) in [("move", list(false)), ("move z okazyjnym atakiem wroga", list(true))] {
        if !tiles.is_empty() {
            let _ = writeln!(text, "- {label}: {tiles}");
        }
    }
    for a in &legal.attacks {
        let walk = if a.from == unit.at { "z miejsca".into() } else { format!("najpierw move na {}", a.from) };
        let _ = writeln!(
            text,
            "- attack `{}` → `{}`: {}%, śr. {} obr., {walk}",
            a.attack, a.target, a.hit_percent, a.average_damage
        );
    }
    let foes = || units.iter().filter(|u| u.side != unit.side && u.hp > 0);
    if let (Some(spell), false) = (unit.spell, legal.spell_targets.is_empty()) {
        let near: Vec<_> =
            foes().filter(|f| legal.spell_targets.contains(&f.at)).map(|f| format!("`{}` {}", f.id, f.at)).collect();
        let _ = writeln!(
            text,
            "- cast {}: {}k{} w promieniu 2 pól (także sojusznicy), obrona na Kondycję ST {} to połowa, zasięg {}, komórki {}. W zasięgu z miejsca: {}",
            spell.name,
            spell.dice.0,
            spell.dice.1,
            spell.dc,
            spell.range,
            unit.slots,
            if near.is_empty() { "nikt".into() } else { near.join(", ") }
        );
    }
    if unit.action {
        let far: Vec<_> =
            foes().filter(|f| !legal.attacks.iter().any(|a| a.target == f.id)).map(|f| format!("`{}`", f.id)).collect();
        if !far.is_empty() {
            let _ = writeln!(text, "- poza zasięgiem ataków w tej turze: {}", far.join(", "));
        }
    }
    if legal.dash {
        text += "- dash\n";
    }
    text + "- end_turn"
}
