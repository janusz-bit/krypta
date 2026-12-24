//! Stan ekranu: czyja tura, co gracz wybrał i co można zrobić.

use crate::board::{self, BoardPart, Fog, Kit, Region};
use crate::effects::Fleeting;
use crate::figures::{Clip, Figure, Troupe};
use crate::input::Rig;
use crate::playback::Playback;
use crate::table::{Ask, News, Table};
use bevy::prelude::*;
use krypta_core::{Action, AttackOption, Command, Game, Kind, Legal, Outcome, Perspective, Pos, Side, UnitView, View};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cover {
    /// Wprowadzenie nowej misji.
    Intro,
    /// Menu otwarte w trakcie gry.
    Menu,
    Ending,
    /// Autorzy i licencje, których wymagają użyte materiały.
    Credits,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Screen {
    Loading,
    Cover(Cover),
    Play,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    /// Ruch, a po wskazaniu wroga najlepszy atak.
    Free,
    Attack(&'static str),
    Spell,
}

pub struct Speech {
    pub name: String,
    pub text: String,
    pub kind: Option<Kind>,
}

/// Decyzja z przycisku albo klawiatury.
#[derive(Message, Clone, PartialEq, Debug)]
pub enum Choice {
    Mode(Mode),
    Dash,
    EndTurn,
    /// Kliknięte pole planszy.
    Cell(Pos),
    Skip,
    ToggleLog,
    Menu,
    Credits,
    Begin,
    Resume,
    Restart,
    Load(String),
}

#[derive(Resource)]
pub struct Desk {
    pub screen: Screen,
    pub view: Option<View>,
    /// Szerokość i wysokość mapy w polach.
    pub board: Option<Pos>,
    pub legal: Option<Legal>,
    pub mode: Mode,
    /// Istota, której turę widać na ekranie. W trakcie animacji bywa inna niż w `view`.
    pub turn: Option<String>,
    pub hover: Option<Pos>,
    /// Na ekranie dotykowym pierwsze dotknięcie pokazuje skutek, drugie zatwierdza.
    pub armed: Option<Pos>,
    pub log: Vec<String>,
    pub log_open: bool,
    pub speech: Option<Speech>,
    pub toast: Option<(String, f32)>,
    /// Nikt jeszcze nie widział początku misji.
    unopened: bool,
    /// Komenda wysłana, a odpowiedź jeszcze nie przyszła.
    waiting: bool,
    /// Atak do wykonania po dojściu na miejsce.
    plan: Option<AttackOption>,
    /// Animacje dobiegły końca i trzeba wyrównać scenę ze stanem gry.
    pub settle: bool,
    pub redraw: bool,
    pub reaim: bool,
}

impl Default for Desk {
    fn default() -> Self {
        Self {
            screen: Screen::Loading,
            view: None,
            board: None,
            legal: None,
            mode: Mode::Free,
            turn: None,
            hover: None,
            armed: None,
            log: Vec::new(),
            log_open: false,
            speech: None,
            toast: None,
            unopened: false,
            waiting: false,
            plan: None,
            settle: false,
            redraw: true,
            reaim: true,
        }
    }
}

impl Desk {
    fn refresh(&mut self, game: &Game) {
        let view = game.view(Perspective::Party);
        self.turn = view.current.clone().filter(|_| view.outcome == Outcome::Ongoing);
        self.view = Some(view);
        self.legal = game.legal();
        self.changed();
    }

    pub fn changed(&mut self) {
        (self.redraw, self.reaim) = (true, true);
    }

    pub fn unit(&self, id: &str) -> Option<&UnitView> {
        self.view.as_ref()?.units.iter().find(|u| u.id == id)
    }

    /// Bohater, którym gracz może teraz działać.
    pub fn hero(&self, playback: &Playback) -> Option<(&UnitView, &Legal)> {
        if self.screen != Screen::Play || self.waiting || playback.busy() {
            return None;
        }
        let legal = self.legal.as_ref()?;
        let unit = self.unit(&legal.unit)?;
        (unit.side == Side::Party).then_some((unit, legal))
    }

    pub fn foe_at(&self, cell: Pos) -> Option<&UnitView> {
        self.view.as_ref()?.units.iter().find(|u| u.side == Side::Enemies && u.hp > 0 && u.at == cell)
    }

    /// Atak na wroga: wybrany przyciskiem albo dający najwięcej obrażeń.
    pub fn attack_on(&self, target: &str) -> Option<&AttackOption> {
        let options = self.legal.as_ref()?.attacks.iter().filter(|a| a.target == target);
        let allowed = options.filter(|a| match self.mode {
            Mode::Attack(id) => a.attack == id,
            _ => true,
        });
        // Remis rozstrzyga kolejność ataków istoty, a `max_by_key` bierze ostatni.
        allowed.rev().max_by_key(|a| a.hit_percent * a.average_damage)
    }

    pub fn say(&mut self, text: impl Into<String>, seconds: f32) {
        self.toast = Some((text.into(), seconds));
        self.redraw = true;
    }
}

/// Przyjmuje wieści od stołu.
pub fn receive(
    mut news: MessageReader<News>,
    mut desk: ResMut<Desk>,
    mut playback: ResMut<Playback>,
    mut fog: ResMut<Fog>,
    mut rig: ResMut<Rig>,
    table: Res<Table>,
    kit: Res<Kit>,
    old: Query<Entity, Or<(With<BoardPart>, With<Figure>, With<Fleeting>)>>,
    mut commands: Commands,
) {
    for item in news.read() {
        match item {
            News::Started { fresh } => {
                let Some(game) = &table.game else { continue };
                for entity in &old {
                    commands.entity(entity).despawn();
                }
                playback.clear();
                let map = &game.mission().map;
                let board = Pos { x: map[0].len() as i32, y: map.len() as i32 };
                *desk = Desk { unopened: *fresh, board: Some(board), ..default() };
                board::build(&mut commands, &kit, &mut fog, map);
                desk.refresh(game);
                desk.settle = true;
                desk.screen = if *fresh { Screen::Cover(Cover::Intro) } else { Screen::Play };
                let hero = desk.view.as_ref().and_then(|v| v.units.first()).map(|u| u.at);
                rig.jump(board::world(hero.unwrap_or_default()));
            }
            News::Played(records) => {
                desk.waiting = false;
                let Some(game) = &table.game else { continue };
                // Agent zaczął grać, zanim ktoś kliknął start.
                if desk.unopened {
                    begin(&mut desk, &mut playback, &table);
                }
                playback.push(records);
                // Mgła ustępuje od razu, więc bohater idzie w światło, a nie w ciemność.
                fog.set(&game.fog());
                desk.changed();
            }
            News::Rejected(reason) => {
                (desk.waiting, desk.plan) = (false, None);
                desk.say(reason.clone(), 3.5);
                desk.settle |= desk.view.is_some();
            }
            News::Connected(true) => {
                desk.toast = None;
                desk.redraw = true;
            }
            News::Connected(false) => desk.say("Utracono połączenie. Łączę ponownie…", f32::INFINITY),
        }
    }
}

fn begin(desk: &mut Desk, playback: &mut Playback, table: &Table) {
    desk.unopened = false;
    desk.screen = Screen::Play;
    playback.push(&table.opening);
    desk.changed();
}

/// Animacje się skończyły: scena ma pokazać dokładnie to, co mówi rdzeń.
pub fn settle(
    mut desk: ResMut<Desk>,
    mut fog: ResMut<Fog>,
    mut figures: Query<(Entity, &mut Figure, &mut Transform)>,
    mut asks: MessageWriter<Ask>,
    table: Res<Table>,
    troupe: Res<Troupe>,
    playback: Res<Playback>,
    mut commands: Commands,
) {
    if !desk.settle || playback.busy() {
        return;
    }
    desk.settle = false;
    let Some(game) = &table.game else { return };
    desk.refresh(game);
    fog.set(&game.fog());
    let units = desk.view.as_ref().map(|v| v.units.clone()).unwrap_or_default();
    for (entity, figure, _) in &figures {
        if !units.iter().any(|u| u.id == figure.id) {
            commands.entity(entity).despawn();
        }
    }
    for unit in &units {
        if let Some((_, mut figure, mut transform)) = figures.iter_mut().find(|(_, f, _)| f.id == unit.id) {
            (figure.cell, figure.hp) = (unit.at, unit.hp);
            transform.translation = board::world(unit.at);
            transform.scale = Vec3::ONE;
            if unit.hp == 0 && figure.alive {
                figure.fall();
            }
        } else if unit.hp > 0 {
            troupe.spawn(&mut commands, &unit.id, unit.kind, &unit.name, unit.hp, unit.at, Clip::Idle);
        }
    }

    let plan = desk.plan.take();
    if desk.view.as_ref().is_some_and(|v| v.outcome != Outcome::Ongoing) {
        if !desk.unopened {
            desk.screen = Screen::Cover(Cover::Ending);
        }
        return;
    }
    let ready = desk.hero(&playback).map(|(unit, legal)| (unit.id.clone(), unit.at, legal.clone()));
    let Some((unit, at, legal)) = ready else { return };
    // Ruch mógł przerwać nowy wróg; wtedy decyzja wraca do gracza.
    if let Some(plan) = plan.filter(|p| p.from == at)
        && legal.attacks.iter().any(|a| a.attack == plan.attack && a.target == plan.target && a.from == at)
    {
        act(&mut desk, &mut asks, Action::Attack { unit, attack: plan.attack.into(), target: plan.target });
        return;
    }
    let possible = match desk.mode {
        Mode::Free => true,
        Mode::Attack(id) => legal.attacks.iter().any(|a| a.attack == id),
        Mode::Spell => !legal.spell_targets.is_empty(),
    };
    if !possible {
        desk.mode = Mode::Free;
    }
}

fn act(desk: &mut Desk, asks: &mut MessageWriter<Ask>, action: Action) {
    desk.waiting = true;
    desk.mode = Mode::Free;
    desk.armed = None;
    desk.changed();
    asks.write(Ask::Command(Command::Act { action }));
}

/// Wykonuje decyzje gracza.
pub fn decide(
    mut choices: MessageReader<Choice>,
    mut desk: ResMut<Desk>,
    mut playback: ResMut<Playback>,
    mut asks: MessageWriter<Ask>,
    table: Res<Table>,
) {
    for choice in choices.read() {
        match choice {
            Choice::Skip => playback.skip_speech(),
            Choice::ToggleLog => {
                desk.log_open = !desk.log_open;
                desk.redraw = true;
            }
            Choice::Menu => {
                let over = desk.view.as_ref().is_some_and(|v| v.outcome != Outcome::Ongoing);
                desk.screen = Screen::Cover(match (desk.unopened, over) {
                    (true, _) => Cover::Intro,
                    (_, true) => Cover::Ending,
                    _ => Cover::Menu,
                });
                desk.changed();
            }
            Choice::Credits => {
                desk.screen = Screen::Cover(Cover::Credits);
                desk.redraw = true;
            }
            Choice::Begin => begin(&mut desk, &mut playback, &table),
            Choice::Resume => {
                desk.screen = Screen::Play;
                desk.changed();
            }
            Choice::Restart => {
                asks.write(Ask::Restart);
            }
            Choice::Load(id) => {
                asks.write(Ask::Load(id.clone()));
            }
            Choice::Mode(_) | Choice::Dash | Choice::EndTurn | Choice::Cell(_) => {
                let Some((unit, _)) = desk.hero(&playback) else { continue };
                let (id, at) = (unit.id.clone(), unit.at);
                match choice {
                    Choice::Mode(mode) => {
                        desk.mode = if desk.mode == *mode { Mode::Free } else { *mode };
                        desk.armed = None;
                        desk.changed();
                    }
                    Choice::Dash => act(&mut desk, &mut asks, Action::Dash { unit: id }),
                    Choice::EndTurn => act(&mut desk, &mut asks, Action::EndTurn { unit: id }),
                    Choice::Cell(cell) => aim_and_fire(&mut desk, &mut asks, id, at, *cell),
                    _ => unreachable!("pozostałe decyzje obsłużone wyżej"),
                }
            }
        }
    }
}

fn aim_and_fire(desk: &mut Desk, asks: &mut MessageWriter<Ask>, unit: String, at: Pos, cell: Pos) {
    let Some(legal) = &desk.legal else { return };
    if desk.mode == Mode::Spell {
        if legal.spell_targets.contains(&cell) {
            act(desk, asks, Action::Cast { unit, at: cell });
        }
    } else if let Some(foe) = desk.foe_at(cell) {
        let Some(option) = desk.attack_on(&foe.id).cloned() else { return };
        if option.from == at {
            act(desk, asks, Action::Attack { unit, attack: option.attack.into(), target: option.target });
        } else {
            let to = option.from;
            desk.plan = Some(option);
            act(desk, asks, Action::Move { unit, to });
        }
    } else if desk.mode == Mode::Free && legal.moves.iter().any(|m| m.to == cell) {
        act(desk, asks, Action::Move { unit, to: cell });
    }
}

/// Podświetla możliwości i skutek wskazania pola.
pub fn aim(
    mut desk: ResMut<Desk>,
    playback: Res<Playback>,
    table: Res<Table>,
    kit: Res<Kit>,
    marks: Query<Entity, With<Region>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut commands: Commands,
) {
    if !std::mem::take(&mut desk.reaim) {
        return;
    }
    for mark in &marks {
        commands.entity(mark).despawn();
    }
    let (Some((hero, legal)), Some(game)) = (desk.hero(&playback), &table.game) else { return };
    let mut mark = |region, cells: &[Pos]| board::mark(&mut commands, &kit, &mut meshes, region, cells);

    if desk.mode == Mode::Spell {
        mark(Region::Range, &legal.spell_targets);
        if let Some(cell) = desk.hover.filter(|h| legal.spell_targets.contains(h)) {
            let area = game.spell_area(cell);
            mark(Region::Area, &area);
            // Czar rani też swoich, więc pola sojuszników w obszarze są czerwone.
            let units = desk.view.iter().flat_map(|v| &v.units);
            let friends: Vec<Pos> =
                units.filter(|u| u.side == Side::Party && u.hp > 0 && area.contains(&u.at)).map(|u| u.at).collect();
            mark(Region::Friend, &friends);
        }
        return;
    }
    if desk.mode == Mode::Free && !legal.moves.is_empty() {
        let reach: Vec<Pos> = legal.moves.iter().map(|m| m.to).chain([hero.at]).collect();
        mark(Region::Move, &reach);
    }
    let within: Vec<Pos> = legal
        .attacks
        .iter()
        .filter(|a| !matches!(desk.mode, Mode::Attack(id) if id != a.attack))
        .filter_map(|a| desk.unit(&a.target))
        .map(|u| u.at)
        .collect();
    mark(Region::Danger, &within);
    let Some(hover) = desk.hover else { return };
    let goal = match desk.foe_at(hover) {
        Some(foe) => desk.attack_on(&foe.id).map(|a| a.from).filter(|from| *from != hero.at),
        None => Some(hover).filter(|h| desk.mode == Mode::Free && legal.moves.iter().any(|m| m.to == *h)),
    };
    if let Some(goal) = goal {
        mark(Region::Path, game.path(goal).get(1..).unwrap_or_default());
    }
}

/// Odlicza komunikaty.
pub fn expire_toast(time: Res<Time>, mut desk: ResMut<Desk>) {
    let over = desk.bypass_change_detection().toast.as_mut().is_some_and(|(_, left)| {
        *left -= time.delta_secs();
        *left <= 0.0
    });
    if over {
        desk.toast = None;
        desk.redraw = true;
    }
}
