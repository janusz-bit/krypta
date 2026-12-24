//! Interfejs nad sceną. Panele powstają od nowa przy każdej zmianie stanu,
//! a etykiety figurek żyją osobno i podążają za kamerą.

use crate::desk::{Choice, Cover, Desk, Mode, Screen};
use crate::figures::Figure;
use crate::input::Eye;
use crate::playback::Playback;
use crate::table::Table;
use crate::theme::{self, Face, RADIUS, Theme};
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::text::LineHeight;
use bevy::ui::{ColorStop, InteractionDisabled, LinearGradient};
use krypta_core::{Kind, Outcome, Side, UnitView, View};

#[derive(Component)]
pub struct Panels;

/// Decyzja, którą podejmuje przycisk.
#[derive(Component)]
pub struct Does(Choice);

/// Tło przycisku w spoczynku i pod wskaźnikiem.
#[derive(Component)]
pub struct Look(Color, Color);

type Parent<'a> = ChildSpawnerCommands<'a>;

pub fn on_click(
    click: On<PointerClick>,
    buttons: Query<&Does, Without<InteractionDisabled>>,
    mut choices: MessageWriter<Choice>,
) {
    if click.button == PointerButton::Primary
        && let Ok(button) = buttons.get(click.entity)
    {
        choices.write(button.0.clone());
    }
}

pub fn style_buttons(mut buttons: Query<(&Look, &Hovered, Has<InteractionDisabled>, &mut BackgroundColor)>) {
    for (look, hovered, disabled, mut color) in &mut buttons {
        let lit = hovered.get() && !disabled;
        color.set_if_neq(BackgroundColor(if lit { look.1 } else { look.0 }));
    }
}

// --- Czynności ---------------------------------------------------------------------

pub struct ActionButton {
    icon: &'static str,
    label: String,
    pub choice: Choice,
    pub enabled: bool,
    chosen: bool,
    /// Pozostałe i wszystkie komórki czaru.
    slots: Option<(u8, u8)>,
}

/// Przyciski bohatera w kolejności klawiszy 1-6. Puste poza turą drużyny.
pub fn actions(desk: &Desk, playback: &Playback) -> Vec<ActionButton> {
    let Some(unit) = desk.turn.as_ref().and_then(|t| desk.unit(t)).filter(|u| u.side == Side::Party) else {
        return Vec::new();
    };
    let legal = desk.hero(playback).map(|(_, legal)| legal);
    let button = |icon, label: String, choice, enabled| ActionButton {
        icon,
        label,
        choice,
        enabled,
        chosen: false,
        slots: None,
    };
    let mut list: Vec<ActionButton> = unit
        .attacks
        .iter()
        .map(|a| {
            let reaches = legal.is_some_and(|l| l.attacks.iter().any(|o| o.attack == a.id));
            let mode = Mode::Attack(a.id);
            ActionButton { chosen: desk.mode == mode, ..button(a.id, capital(a.name), Choice::Mode(mode), reaches) }
        })
        .collect();
    if let Some(spell) = unit.spell {
        let ready = legal.is_some_and(|l| !l.spell_targets.is_empty());
        list.push(ActionButton {
            chosen: desk.mode == Mode::Spell,
            slots: Some((unit.slots, spell.slots)),
            ..button(spell.id, spell.name.into(), Choice::Mode(Mode::Spell), ready)
        });
    }
    list.push(button("dash", "Sprint".into(), Choice::Dash, legal.is_some_and(|l| l.dash)));
    list.push(button("end_turn", "Zakończ turę".into(), Choice::EndTurn, legal.is_some()));
    list
}

fn capital(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map(|c| c.to_uppercase().collect::<String>() + chars.as_str()).unwrap_or_default()
}

// --- Panele --------------------------------------------------------------------------

/// Szerokości, przy których zmienia się układ.
struct Width {
    /// Panel tury zajmuje cały dół ekranu.
    stacked: bool,
    phone: bool,
}

impl Width {
    /// Wysokość nad panelem tury, od której zaczynają się dialog i dziennik.
    fn shelf(&self) -> f32 {
        if self.stacked { 248.0 } else { 134.0 }
    }
}

pub fn draw(
    window: Single<Ref<Window>>,
    theme: Res<Theme>,
    playback: Res<Playback>,
    table: Res<Table>,
    mut desk: ResMut<Desk>,
    mut size: Local<Vec2>,
    old: Query<Entity, With<Panels>>,
    mut commands: Commands,
) {
    let resized = *size != window.size();
    *size = window.size();
    if !std::mem::take(&mut desk.redraw) && !resized {
        return;
    }
    for panels in &old {
        commands.entity(panels).despawn();
    }
    if desk.screen == Screen::Loading {
        return;
    }
    let width = Width { stacked: size.x < 860.0, phone: size.x < 600.0 };
    let full = Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() };
    commands.spawn((Panels, full, Pickable::IGNORE)).with_children(|p| {
        let Some(view) = &desk.view else { return };
        match desk.screen {
            Screen::Cover(cover) => draw_cover(p, &theme, &table, view, cover, &width, *size),
            _ => {
                draw_turns(p, &theme, &desk, view, &width);
                draw_goals(p, &theme, view, &width);
                draw_tools(p, &theme, &desk, *size);
                draw_turn(p, &theme, &desk, &playback, &width);
                draw_speech(p, &theme, &desk, &width);
                if desk.log_open {
                    draw_log(p, &theme, &desk, &width, *size);
                }
            }
        }
        if let Some((text, _)) = &desk.toast {
            p.spawn(row(Node { top: px(if width.phone { 120 } else { 92 }), ..default() })).with_children(|p| {
                let node = Node {
                    padding: UiRect::axes(px(16), px(10)),
                    margin: UiRect::horizontal(px(16)),
                    border_radius: BorderRadius::all(RADIUS),
                    ..default()
                };
                p.spawn((node, BackgroundColor(theme::OXBLOOD), Pickable::IGNORE)).with_child(theme.text(
                    text,
                    Face::Bold,
                    17.0,
                    Color::WHITE,
                ));
            });
        }
    });
}

/// Pas na całą szerokość, który wyśrodkowuje zawartość i przepuszcza wskaźnik.
fn row(node: Node) -> impl Bundle {
    let node = Node {
        position_type: PositionType::Absolute,
        left: px(0),
        right: px(0),
        justify_content: JustifyContent::Center,
        ..node
    };
    (node, Pickable::IGNORE)
}

fn panel(node: Node) -> impl Bundle {
    let node = Node { border: UiRect::all(px(1)), border_radius: BorderRadius::all(RADIUS), ..node };
    (node, BackgroundColor(theme::STONE), BorderColor::all(theme::SEAM))
}

enum Style {
    Primary,
    Plain,
    /// Sam tekst, na liście misji.
    Quiet,
}

fn button(
    p: &mut Parent,
    style: Style,
    choice: Choice,
    enabled: bool,
    chosen: bool,
    node: Node,
    content: impl FnOnce(&mut Parent, Color),
) {
    let (rest, lit, ink) = match (&style, enabled, chosen) {
        (_, _, true) => (theme::BONE, theme::BONE, theme::NIGHT),
        (Style::Primary, true, _) => (theme::CANDLE, theme::CANDLE_LIT, theme::INK),
        (Style::Primary, false, _) => (theme::CANDLE_OUT, theme::CANDLE_OUT, theme::NIGHT),
        (Style::Plain, true, _) => (theme::STONE_HIGH, theme::STONE_LIT, theme::BONE),
        (Style::Plain, false, _) => (theme::STONE_HIGH, theme::STONE_HIGH, theme::ASH),
        (Style::Quiet, ..) => (Color::NONE, theme::STONE_HIGH, theme::DUST),
    };
    let border = if matches!(style, Style::Quiet) {
        Color::NONE
    } else if matches!(style, Style::Primary) || chosen {
        rest
    } else {
        theme::SEAM
    };
    let node = Node {
        min_height: px(44),
        border: UiRect::all(px(1)),
        border_radius: BorderRadius::all(RADIUS),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..node
    };
    let mut entity = p.spawn((
        Hovered::default(),
        Does(choice),
        Look(rest, lit),
        node,
        BackgroundColor(rest),
        BorderColor::all(border),
    ));
    if !enabled {
        entity.insert(InteractionDisabled);
    }
    entity.with_children(|p| content(p, ink));
}

fn icon(p: &mut Parent, theme: &Theme, name: &str, size: f32, color: Color) {
    p.spawn((
        ImageNode::new(theme.icon(name)).with_color(color),
        Node { width: px(size), height: px(size), ..default() },
        Pickable::IGNORE,
    ));
}

/// Portret we wnęce: łuk to motyw całego interfejsu.
fn niche(p: &mut Parent, theme: &Theme, kind: Kind, width: f32, border: Color) {
    let arch = BorderRadius::px(width / 2.0, width / 2.0, 3.0, 3.0);
    let node = Node {
        width: px(width),
        height: px(width * 1.2),
        border: UiRect::all(px(2)),
        border_radius: arch,
        flex_shrink: 0.0,
        ..default()
    };
    p.spawn((ImageNode::new(theme.portrait(kind)), node, BorderColor::all(border), Pickable::IGNORE));
}

fn health(p: &mut Parent, share: f32, side: Side) {
    let track = Node { width: percent(100), height: px(5), border_radius: BorderRadius::all(px(2)), ..default() };
    p.spawn((track, BackgroundColor(theme::NIGHT), Pickable::IGNORE)).with_child((
        Node {
            width: percent(100.0 * share),
            height: percent(100),
            border_radius: BorderRadius::all(px(2)),
            ..default()
        },
        BackgroundColor(theme::side_color(side)),
        Pickable::IGNORE,
    ));
}

fn share(unit: &UnitView) -> f32 {
    unit.hp as f32 / unit.max_hp as f32
}

fn draw_turns(p: &mut Parent, theme: &Theme, desk: &Desk, view: &View, width: &Width) {
    let (top, justify) = if width.phone { (62, JustifyContent::Start) } else { (10, JustifyContent::Center) };
    let size = if width.phone { 34.0 } else { 40.0 };
    let strip = Node {
        position_type: PositionType::Absolute,
        top: px(top),
        left: px(16),
        right: px(16),
        justify_content: justify,
        column_gap: px(8),
        ..default()
    };
    p.spawn((strip, Pickable::IGNORE)).with_children(|p| {
        for unit in view.order.iter().filter_map(|id| desk.unit(id)) {
            let current = desk.turn.as_ref() == Some(&unit.id);
            let column = Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(3),
                width: px(size),
                ..default()
            };
            p.spawn((column, Pickable::IGNORE)).with_children(|p| {
                // Płomień nad tym, kto ma turę. Miejsce jest zawsze, żeby pasek nie skakał.
                let flame =
                    ImageNode::new(theme.icon("flame")).with_color(if current { theme::CANDLE } else { Color::NONE });
                p.spawn((flame, Node { width: px(9), height: px(14), ..default() }, Pickable::IGNORE));
                niche(p, theme, unit.kind, size, if current { theme::CANDLE } else { theme::side_color(unit.side) });
                health(p, share(unit), unit.side);
            });
        }
    });
}

fn draw_goals(p: &mut Parent, theme: &Theme, view: &View, width: &Width) {
    let node = Node {
        position_type: PositionType::Absolute,
        top: px(14),
        left: px(16),
        max_width: if width.phone { percent(62) } else { px(230) },
        flex_direction: FlexDirection::Column,
        ..default()
    };
    p.spawn((node, Pickable::IGNORE)).with_children(|p| {
        p.spawn(theme.text(format!("Runda {}", view.round), Face::Title, 20.0, theme::BONE));
        for goal in &view.objectives {
            let color = if goal.done { theme::VERDIGRIS } else { theme::BONE };
            p.spawn((
                theme.text(&goal.objective.text, Face::Regular, 17.0, color),
                TextShadow { offset: Vec2::ONE, color: theme::NIGHT },
            ));
        }
    });
}

fn draw_tools(p: &mut Parent, theme: &Theme, desk: &Desk, size: Vec2) {
    let node =
        Node { position_type: PositionType::Absolute, top: px(12), right: px(16), column_gap: px(8), ..default() };
    p.spawn((node, Pickable::IGNORE)).with_children(|p| {
        for (name, label, choice, chosen) in
            [("log", "Dziennik", Choice::ToggleLog, desk.log_open), ("missions", "Misje", Choice::Menu, false)]
        {
            let node = Node { padding: UiRect::axes(px(12), px(8)), column_gap: px(8), ..default() };
            button(p, Style::Plain, choice, true, chosen, node, |p, ink| {
                icon(p, theme, name, 22.0, ink);
                if size.x >= 1100.0 {
                    p.spawn(theme.text(label, Face::Bold, 17.0, ink));
                }
            });
        }
    });
}

fn draw_turn(p: &mut Parent, theme: &Theme, desk: &Desk, playback: &Playback, width: &Width) {
    let Some(unit) = desk.turn.as_ref().and_then(|t| desk.unit(t)) else { return };
    let (outer, node) = if width.stacked {
        let node = Node {
            width: percent(100),
            flex_direction: FlexDirection::Column,
            row_gap: px(10),
            padding: UiRect::all(px(12)),
            ..default()
        };
        (Node { bottom: px(0), ..default() }, node)
    } else {
        (Node { bottom: px(16), ..default() }, Node { column_gap: px(20), padding: UiRect::all(px(12)), ..default() })
    };
    p.spawn(row(outer)).with_children(|p| {
        p.spawn(panel(node)).with_children(|p| {
            p.spawn(Node { align_items: AlignItems::Center, column_gap: px(12), ..default() }).with_children(|p| {
                niche(p, theme, unit.kind, 50.0, theme::side_color(unit.side));
                p.spawn(Node { flex_direction: FlexDirection::Column, min_width: px(84), ..default() }).with_children(
                    |p| {
                        p.spawn(theme.text(&unit.name, Face::Bold, 19.0, theme::BONE));
                        p.spawn(theme.text(
                            format!("{}/{} PW", unit.hp, unit.max_hp),
                            Face::Regular,
                            16.0,
                            theme::DUST,
                        ));
                        p.spawn(theme.text(format!("KP {}", unit.ac), Face::Regular, 16.0, theme::DUST));
                    },
                );
                if unit.side == Side::Party {
                    draw_candle(p, theme, unit);
                }
            });
            let actions = actions(desk, playback);
            if actions.is_empty() {
                return;
            }
            let last = actions.len() - 1;
            let grid = if width.stacked {
                Node { flex_wrap: FlexWrap::Wrap, column_gap: px(8), row_gap: px(8), ..default() }
            } else {
                Node { column_gap: px(8), ..default() }
            };
            p.spawn(grid).with_children(|p| {
                for (i, action) in actions.into_iter().enumerate() {
                    let node = Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: px(4),
                        width: if width.stacked { Val::Auto } else { px(108) },
                        // Trzy przyciski w rzędzie na telefonie.
                        flex_basis: if width.stacked { percent(30) } else { Val::Auto },
                        flex_grow: if width.stacked { 1.0 } else { 0.0 },
                        padding: UiRect::axes(px(6), px(8)),
                        ..default()
                    };
                    let style = if i == last { Style::Primary } else { Style::Plain };
                    button(p, style, action.choice.clone(), action.enabled, action.chosen, node, |p, ink| {
                        icon(p, theme, action.icon, 24.0, ink);
                        p.spawn((
                            theme.text(&action.label, Face::Bold, 15.0, ink),
                            TextLayout::justify(Justify::Center),
                        ));
                        if let Some((left, all)) = action.slots {
                            draw_slots(p, left, all, ink);
                        }
                    });
                }
            });
        });
    });
}

/// Komórki czaru jako małe wnęki w rogu przycisku.
fn draw_slots(p: &mut Parent, left: u8, all: u8, ink: Color) {
    let node = Node { position_type: PositionType::Absolute, top: px(7), right: px(7), column_gap: px(3), ..default() };
    p.spawn((node, Pickable::IGNORE)).with_children(|p| {
        for i in 0..all {
            let arch = BorderRadius::px(4.0, 4.0, 1.0, 1.0);
            let fill = if i < left { theme::CANDLE } else { Color::NONE };
            let node =
                Node { width: px(8), height: px(11), border: UiRect::all(px(1)), border_radius: arch, ..default() };
            p.spawn((
                node,
                BackgroundColor(fill),
                BorderColor::all(if i < left { theme::CANDLE } else { ink }),
                Pickable::IGNORE,
            ));
        }
    });
}

/// Ruch jako świeca, która wypala się z każdym polem.
fn draw_candle(p: &mut Parent, theme: &Theme, unit: &UnitView) {
    let share = (unit.movement as f32 / unit.speed as f32).clamp(0.0, 1.0);
    p.spawn(Node {
        height: px(60),
        align_items: AlignItems::End,
        column_gap: px(6),
        margin: UiRect::left(px(4)),
        ..default()
    })
    .with_children(|p| {
        let stand = Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            width: px(22),
            border: UiRect::bottom(px(3)),
            ..default()
        };
        p.spawn((stand, BorderColor::all(theme::SEAM))).with_children(|p| {
            if unit.movement > 0 {
                let flame = ImageNode::new(theme.icon("flame")).with_color(theme::CANDLE);
                p.spawn((flame, Node { width: px(9), height: px(14), margin: UiRect::bottom(px(1)), ..default() }));
            }
            let top = BorderRadius::px(3.0, 3.0, 0.0, 0.0);
            p.spawn((
                Node { width: px(14), height: px(6.0 + 34.0 * share), border_radius: top, ..default() },
                BackgroundColor(theme::BONE),
            ));
        });
        p.spawn(theme.text(unit.movement.to_string(), Face::Bold, 20.0, theme::BONE));
    });
}

fn draw_speech(p: &mut Parent, theme: &Theme, desk: &Desk, width: &Width) {
    let Some(speech) = &desk.speech else { return };
    p.spawn(row(Node { bottom: px(width.shelf()), ..default() })).with_children(|p| {
        let node = Node {
            max_width: px(620),
            margin: UiRect::horizontal(px(16)),
            padding: UiRect::axes(px(16), px(12)),
            column_gap: px(14),
            ..default()
        };
        button(p, Style::Plain, Choice::Skip, true, false, node, |p, _| {
            if let Some(kind) = speech.kind {
                niche(p, theme, kind, 46.0, theme::side_color(kind.stats().side));
            }
            p.spawn((Node { flex_direction: FlexDirection::Column, flex_shrink: 1.0, ..default() }, Pickable::IGNORE))
                .with_children(|p| {
                    p.spawn(theme.text(&speech.name, Face::Bold, 16.0, theme::CANDLE));
                    p.spawn(theme.text(&speech.text, Face::Regular, 20.0, theme::BONE));
                });
        });
    });
}

fn draw_log(p: &mut Parent, theme: &Theme, desk: &Desk, width: &Width, size: Vec2) {
    let node = Node {
        position_type: PositionType::Absolute,
        bottom: px(width.shelf()),
        right: px(16),
        max_height: px(size.y - width.shelf() - if width.phone { 156.0 } else { 68.0 }),
        width: if width.phone { Val::Auto } else { px(340) },
        left: if width.phone { px(16) } else { Val::Auto },
        flex_direction: FlexDirection::Column,
        // Najnowsze wpisy na dole; starsze chowają się u góry.
        justify_content: JustifyContent::End,
        overflow: Overflow::clip(),
        row_gap: px(5),
        padding: UiRect::all(px(14)),
        ..default()
    };
    p.spawn(panel(node)).with_children(|p| {
        for line in &desk.log {
            let (face, color) = match line {
                l if l.starts_with("Runda ") => (Face::Title, theme::CANDLE),
                l if l.contains('„') => (Face::Regular, theme::BONE),
                _ => (Face::Regular, theme::DUST),
            };
            p.spawn((theme.text(line, face, 16.0, color), Node { flex_shrink: 0.0, ..default() }));
        }
    });
}

/// Zdanie o SRD ma narzucone brzmienie, dlatego zostaje po angielsku.
const CREDITS: &str = "\
This work includes material from the System Reference Document 5.2.1 (“SRD 5.2.1”) by Wizards of the Coast LLC, \
available at https://www.dndbeyond.com/srd. The SRD 5.2.1 is licensed under the Creative Commons Attribution 4.0 \
International License, available at https://creativecommons.org/licenses/by/4.0/legalcode.

Modele i portrety: KayKit, Kay Lousberg (kaylousberg.com), CC0.

Ikony: Lorc (game-icons.net), CC BY 3.0 (https://creativecommons.org/licenses/by/3.0), zamienione na PNG.

Kroje: Alegreya Sans i Alegreya Sans SC, Juan Pablo del Peral, SIL OFL 1.1.

Kod gry: github.com/janusz-bit/krypta, MIT.";

fn draw_cover(p: &mut Parent, theme: &Theme, table: &Table, view: &View, cover: Cover, width: &Width, size: Vec2) {
    let Some(mission) = table.game.as_ref().map(|g| g.mission()) else { return };
    let (title, text, buttons) = match cover {
        Cover::Intro => (mission.title.clone(), mission.intro.clone(), vec![("Zejdź do krypty", Choice::Begin)]),
        Cover::Menu => (
            mission.title.clone(),
            mission.intro.clone(),
            vec![("Wróć do gry", Choice::Resume), ("Od początku", Choice::Restart)],
        ),
        Cover::Ending if view.outcome == Outcome::Victory => {
            let goals: Vec<_> = view.objectives.iter().map(|o| format!("{}.", o.objective.text)).collect();
            ("Zwycięstwo".into(), goals.join(" "), vec![("Zagraj ponownie", Choice::Restart)])
        }
        Cover::Ending => {
            ("Drużyna poległa".into(), "Cisza wraca do krypty.".into(), vec![("Zagraj ponownie", Choice::Restart)])
        }
        Cover::Credits => ("Źródła".into(), CREDITS.into(), vec![("Wróć", Choice::Menu)]),
    };
    let credits = cover == Cover::Credits;
    let edge = (size.x * 0.055).clamp(20.0, 80.0);
    let node = Node {
        width: percent(100),
        height: percent(100),
        padding: UiRect::all(px(edge)),
        align_items: if width.stacked { AlignItems::Stretch } else { AlignItems::End },
        justify_content: if width.stacked { JustifyContent::End } else { JustifyContent::SpaceBetween },
        flex_direction: if width.stacked { FlexDirection::Column } else { FlexDirection::Row },
        column_gap: px(48),
        row_gap: px(28),
        ..default()
    };
    let shade = LinearGradient::to_top(vec![
        ColorStop::new(theme::NIGHT.with_alpha(0.96), percent(8)),
        // Długi tekst źródeł sięga wysoko, więc potrzebuje prawie pełnego tła.
        ColorStop::new(theme::NIGHT.with_alpha(if credits { 0.94 } else { 0.6 }), percent(48)),
        ColorStop::new(theme::NIGHT.with_alpha(if credits { 0.9 } else { 0.15 }), percent(100)),
    ]);
    p.spawn((node, BackgroundGradient::from(shade))).with_children(|p| {
        p.spawn(Node { flex_direction: FlexDirection::Column, max_width: px(620), ..default() }).with_children(|p| {
            p.spawn((
                theme.text(title, Face::Title, (size.x * 0.062).clamp(42.0, 80.0), theme::BONE),
                LineHeight::RelativeToFont(1.0),
            ));
            p.spawn((
                theme.text(text, Face::Regular, if credits { 17.0 } else { 21.0 }, theme::BONE),
                Node { margin: UiRect::vertical(px(20)), ..default() },
            ));
            p.spawn(Node { column_gap: px(10), row_gap: px(10), flex_wrap: FlexWrap::Wrap, ..default() })
                .with_children(|p| {
                    for (i, (label, choice)) in buttons.into_iter().enumerate() {
                        let node = Node { padding: UiRect::axes(px(24), px(12)), ..default() };
                        let style = if i == 0 { Style::Primary } else { Style::Plain };
                        button(p, style, choice, true, false, node, |p, ink| {
                            p.spawn(theme.text(label, Face::Bold, 20.0, ink));
                        });
                    }
                    if !credits {
                        let node = Node { padding: UiRect::axes(px(12), px(12)), ..default() };
                        button(p, Style::Quiet, Choice::Credits, true, false, node, |p, ink| {
                            p.spawn(theme.text("Źródła", Face::Regular, 19.0, ink));
                        });
                    }
                });
        });
        if credits {
            return;
        }
        let align = if width.stacked { AlignItems::Start } else { AlignItems::End };
        p.spawn(Node { flex_direction: FlexDirection::Column, align_items: align, flex_shrink: 0.0, ..default() })
            .with_children(|p| {
                for info in &table.missions {
                    let current = info.id == mission.id;
                    let node =
                        Node { padding: UiRect::axes(px(if width.stacked { 0 } else { 10 }), px(6)), ..default() };
                    button(p, Style::Quiet, Choice::Load(info.id.clone()), true, false, node, |p, ink| {
                        let (face, color) = if current { (Face::Bold, theme::BONE) } else { (Face::Regular, ink) };
                        p.spawn(theme.text(&info.title, face, 19.0, color));
                    });
                }
            });
    });
}

// --- Etykiety figurek -------------------------------------------------------------------

#[derive(Component)]
pub struct Tag {
    figure: Entity,
    bar: Entity,
    name: Entity,
    note: Entity,
}

#[derive(Component)]
pub struct Tagged;

const TAG_WIDTH: f32 = 46.0;

pub fn make_tags(theme: Res<Theme>, figures: Query<(Entity, &Figure), Without<Tagged>>, mut commands: Commands) {
    for (entity, figure) in &figures {
        let shadow = || TextShadow { offset: Vec2::splat(1.5), color: theme::NIGHT };
        let bar = commands
            .spawn((
                Node { height: percent(100), ..default() },
                BackgroundColor(theme::side_color(figure.side())),
                Pickable::IGNORE,
            ))
            .id();
        let track = commands
            .spawn((
                Node {
                    width: px(TAG_WIDTH),
                    height: px(7),
                    border: UiRect::all(px(1)),
                    border_radius: BorderRadius::all(px(3)),
                    ..default()
                },
                BackgroundColor(theme::NIGHT),
                BorderColor::all(theme::NIGHT),
                Pickable::IGNORE,
            ))
            .add_child(bar)
            .id();
        let note = commands.spawn((theme.text("", Face::Bold, 19.0, theme::CANDLE), shadow())).id();
        let name = commands.spawn((theme.text("", Face::Bold, 16.0, theme::BONE), shadow())).id();
        // Szeroka kolumna środkuje napisy dłuższe od paska.
        let node = Node {
            position_type: PositionType::Absolute,
            width: px(240),
            height: px(70),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::End,
            ..default()
        };
        commands
            .spawn((Tag { figure: entity, bar, name, note }, node, Pickable::IGNORE, GlobalZIndex(-1)))
            .add_children(&[note, name, track]);
        commands.entity(entity).insert(Tagged);
    }
}

/// Wysokość paska inicjatywy, pod którą etykiety nie wchodzą.
pub const CEILING: f32 = 92.0;

pub fn follow(
    desk: Res<Desk>,
    playback: Res<Playback>,
    eye: Single<(&Camera, &GlobalTransform), With<Eye>>,
    figures: Query<(&Figure, &Transform)>,
    mut tags: Query<(Entity, &Tag, &mut Node, &mut Visibility)>,
    mut bars: Query<&mut Node, Without<Tag>>,
    mut texts: Query<&mut Text>,
    mut commands: Commands,
) {
    let (camera, view) = *eye;
    let aimed = desk.hover.filter(|_| desk.hero(&playback).is_some()).and_then(|h| desk.foe_at(h)).map(|f| &f.id);
    for (entity, tag, mut node, mut visibility) in &mut tags {
        let Ok((figure, at)) = figures.get(tag.figure) else {
            commands.entity(entity).despawn();
            continue;
        };
        let shown = figure.alive && desk.screen == Screen::Play;
        visibility.set_if_neq(if shown { Visibility::Inherited } else { Visibility::Hidden });
        if let Ok(p) = camera.world_to_viewport(view, at.translation + Vec3::Y * 3.1) {
            (node.left, node.top) = (px(p.x - 120.0), px((p.y - 70.0).max(CEILING)));
        }
        if let Ok(mut bar) = bars.get_mut(tag.bar) {
            let width = percent(100.0 * figure.hp as f32 / figure.kind.stats().hp as f32);
            if bar.width != width {
                bar.width = width;
            }
        }
        let aimed = aimed == Some(&figure.id);
        let note = match desk.attack_on(&figure.id) {
            _ if !aimed || desk.mode == Mode::Spell => String::new(),
            Some(a) => format!("{}%, ok. {} obr.", a.hit_percent, a.average_damage),
            None if desk.legal.as_ref().is_some_and(|l| l.dash) => "poza zasięgiem".into(),
            None => String::new(),
        };
        for (id, value) in [(tag.note, note), (tag.name, if aimed { figure.name.clone() } else { String::new() })] {
            if let Ok(mut text) = texts.get_mut(id)
                && text.0 != value
            {
                text.0 = value;
            }
        }
    }
}
