//! Zamienia zdarzenia z rdzenia na animacje, jedno po drugim.

use crate::board::{TILE, world};
use crate::desk::{Desk, Speech};
use crate::effects;
use crate::figures::{Clip, Figure, Troupe};
use crate::input::Rig;
use crate::theme::Theme;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use krypta_core::{Event, Kind, Record};
use std::collections::VecDeque;

/// Przy takiej zaległości (np. po powrocie do karty) animacje są pomijane.
const BACKLOG: usize = 80;
const LOG_LINES: usize = 60;

#[derive(Resource, Default)]
pub struct Playback {
    queue: VecDeque<Record>,
    current: Option<Beat>,
    /// Istota, która właśnie wyszła spod ziemi, a nie zza rogu.
    arrival: Option<String>,
}

/// Zdarzenie w trakcie odgrywania.
struct Beat {
    event: Event,
    age: f32,
    length: f32,
    /// Chwila trafienia, a przed nią wystrzału.
    impact: f32,
    release: f32,
}

impl Playback {
    pub fn busy(&self) -> bool {
        self.current.is_some() || !self.queue.is_empty()
    }

    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn push(&mut self, records: &[Record]) {
        self.queue.extend(records.iter().filter(|r| r.seen).cloned());
    }

    pub fn skip_speech(&mut self) {
        if let Some(beat) = &mut self.current
            && matches!(beat.event, Event::Said { .. })
        {
            beat.age = beat.length;
        }
    }
}

/// Wszystko, na co wpływa odgrywane zdarzenie.
#[derive(SystemParam)]
pub struct Scene<'w, 's> {
    commands: Commands<'w, 's>,
    figures: Query<'w, 's, (Entity, &'static mut Figure, &'static mut Transform)>,
    materials: ResMut<'w, Assets<StandardMaterial>>,
    desk: ResMut<'w, Desk>,
    rig: ResMut<'w, Rig>,
    troupe: Res<'w, Troupe>,
    theme: Res<'w, Theme>,
}

impl Scene<'_, '_> {
    fn figure(&mut self, id: &str) -> Option<(Entity, Mut<'_, Figure>, Mut<'_, Transform>)> {
        self.figures.iter_mut().find(|(_, f, _)| f.id == id)
    }

    fn cell(&self, id: &str) -> Option<krypta_core::Pos> {
        self.figures.iter().find(|(_, f, _)| f.id == id).map(|(_, f, _)| f.cell)
    }

    fn log(&mut self, line: String) {
        let log = &mut self.desk.log;
        log.push(line);
        let extra = log.len().saturating_sub(LOG_LINES);
        log.drain(..extra);
        self.desk.redraw = true;
    }

    fn wound(&mut self, id: &str, damage: Option<(i32, bool)>, hp: i32) {
        let Some((_, mut figure, _)) = self.figure(id) else { return };
        figure.hp = hp;
        let at = world(figure.cell) + Vec3::Y * 2.9;
        if damage.is_some() && hp > 0 {
            figure.play(Clip::Hit, 1.5);
        }
        let text = match damage {
            Some((n, true)) => format!("{n}!"),
            Some((n, false)) => n.to_string(),
            None => "pudło".into(),
        };
        effects::float(&mut self.commands, &self.theme, at, &text, damage.is_some());
    }
}

pub fn play(time: Res<Time>, mut playback: ResMut<Playback>, mut scene: Scene) {
    if !playback.busy() {
        return;
    }
    if playback.queue.len() > BACKLOG {
        for record in std::mem::take(&mut playback.queue) {
            scene.log_line(&record);
        }
        playback.current = None;
    }

    let mut spare = time.delta_secs();
    loop {
        if playback.current.is_none() {
            let Some(record) = playback.queue.pop_front() else { break };
            scene.log_line(&record);
            let rises = matches!(&record.event, Event::Spotted { unit, .. } if playback.arrival.as_ref() == Some(unit));
            playback.arrival = if let Event::Spawned { unit } = &record.event { Some(unit.clone()) } else { None };
            playback.current = scene.begin(record.event, rises);
        }
        let next = playback.queue.front().map(|r| r.event.clone());
        let Some(beat) = &mut playback.current else { continue };
        let before = beat.age;
        beat.age += spare;
        scene.advance(beat, before);
        if beat.age < beat.length {
            return;
        }
        // Nadwyżka czasu przechodzi na następny krok, więc chód nie szarpie.
        spare = beat.age - beat.length;
        scene.finish(&beat.event, next.as_ref());
        playback.current = None;
    }
    scene.desk.settle = true;
}

impl Scene<'_, '_> {
    fn log_line(&mut self, record: &Record) {
        if let Some(line) = &record.line {
            self.log(line.clone());
        }
    }

    /// Zaczyna zdarzenie. `None`, gdy nie ma czego pokazywać.
    fn begin(&mut self, event: Event, rises: bool) -> Option<Beat> {
        let mut length;
        let (mut impact, mut release) = (f32::INFINITY, f32::INFINITY);
        match &event {
            Event::TurnStarted { unit } => {
                let cell = self.cell(unit)?;
                self.desk.turn = Some(unit.clone());
                self.desk.redraw = true;
                self.rig.glide(world(cell));
                length = 0.28;
            }
            Event::Step { unit, from, to } => {
                let (_, mut figure, _) = self.figure(unit)?;
                figure.face(*to);
                figure.play(Clip::Run, 1.15);
                self.rig.glide(world(*to));
                length = world(*from).distance(world(*to)) * 0.105;
            }
            Event::Spotted { unit, kind, name, at, hp } => {
                if self.figure(unit).is_none() {
                    let clip = if rises { Clip::Spawn } else { Clip::Idle };
                    self.troupe.spawn(&mut self.commands, unit, *kind, name, *hp, *at, clip);
                }
                self.desk.redraw = true;
                // Bez tego gracz nie wie, czemu ruch się urwał: nowy wróg bywa poza ekranem.
                self.rig.glide(world(*at));
                length = if rises { self.troupe.length(*kind, Clip::Spawn) } else { 0.8 };
            }
            Event::Vanished { .. } => length = 0.18,
            Event::Attacked { unit, target, ranged, .. } => {
                let (from, to) = (self.cell(unit)?, self.cell(target)?);
                let (_, mut figure, _) = self.figure(unit)?;
                let clip = if *ranged { Clip::Shoot } else { Clip::Melee };
                figure.face(to);
                figure.play(clip, 1.35);
                let kind = figure.kind;
                length = self.troupe.length(kind, clip) / 1.35;
                impact = length * 0.45;
                if *ranged {
                    release = impact;
                    impact += (world(from).distance(world(to)) * 0.024).max(0.13);
                    length = length.max(impact + 0.2);
                }
            }
            Event::Cast { unit, at, .. } => {
                let (_, mut figure, _) = self.figure(unit)?;
                figure.face(*at);
                figure.play(Clip::Cast, 1.3);
                let kind = figure.kind;
                self.rig.glide(world(*at));
                length = self.troupe.length(kind, Clip::Cast) / 1.3 + 0.2;
                impact = length * 0.5;
            }
            Event::Downed { unit } => {
                let (_, mut figure, _) = self.figure(unit)?;
                figure.fall();
                length = 0.65;
            }
            Event::Said { speaker, text } => {
                let kind = self.figures.iter().find(|(_, f, _)| f.name == *speaker).map(|(_, f, _)| f.kind);
                self.desk.speech = Some(Speech { name: speaker.clone(), text: text.clone(), kind });
                self.desk.redraw = true;
                length = 1.6 + text.chars().count() as f32 * 0.048;
            }
            Event::Finished { .. } => length = 0.9,
            _ => return None,
        }
        Some(Beat { event, age: 0.0, length, impact, release })
    }

    fn advance(&mut self, beat: &Beat, before: f32) {
        let t = (beat.age / beat.length).min(1.0);
        let passed = |moment: f32| before < moment && beat.age >= moment;
        match &beat.event {
            Event::Step { unit, from, to } => {
                if let Some((_, _, mut transform)) = self.figure(unit) {
                    transform.translation = world(*from).lerp(world(*to), t);
                }
            }
            Event::Spotted { unit, .. } => {
                if let Some((_, _, mut transform)) = self.figure(unit) {
                    transform.scale = Vec3::splat((0.6 + beat.age * 1.6).min(1.0));
                }
            }
            Event::Vanished { unit } => {
                if let Some((_, _, mut transform)) = self.figure(unit) {
                    transform.scale = Vec3::splat(1.0 - 0.6 * t);
                }
            }
            Event::Attacked { unit, target, hit, crit, damage, hp, .. } => {
                if passed(beat.release) {
                    self.launch(unit, target);
                }
                if passed(beat.impact) {
                    self.wound(target, hit.then_some((*damage, *crit)), *hp);
                }
            }
            Event::Cast { at, hits, .. } if passed(beat.impact) => {
                effects::burst(&mut self.commands, &self.troupe, &mut self.materials, world(*at), 2.5 * TILE);
                for hit in hits {
                    self.wound(&hit.unit, Some((hit.damage, false)), hit.hp);
                }
            }
            _ => {}
        }
    }

    fn launch(&mut self, unit: &str, target: &str) {
        let Some((from, to)) = self.cell(unit).zip(self.cell(target)) else { return };
        let Some((_, figure, _)) = self.figure(unit) else { return };
        let magic = match figure.kind {
            Kind::Wizard => Some(Color::srgb_u8(0xff, 0xb0, 0x66)),
            Kind::SkeletonMage => Some(Color::srgb_u8(0x9f, 0xd0, 0xc0)),
            _ => None,
        };
        effects::shoot(&mut self.commands, &self.troupe, &mut self.materials, world(from), world(to), magic);
    }

    fn finish(&mut self, event: &Event, next: Option<&Event>) {
        match event {
            Event::Step { unit, to, .. } => {
                let walks_on = matches!(next, Some(Event::Step { unit: id, .. }) if id == unit);
                if let Some((_, mut figure, mut transform)) = self.figure(unit) {
                    figure.cell = *to;
                    transform.translation = world(*to);
                    if !walks_on {
                        figure.play(Clip::Idle, 1.0);
                    }
                }
            }
            Event::Spotted { .. } if !matches!(next, Some(Event::Spotted { .. })) => {
                if let Some(cell) = self.desk.turn.clone().and_then(|t| self.cell(&t)) {
                    self.rig.glide(world(cell));
                }
            }
            Event::Vanished { unit } => {
                if let Some((entity, ..)) = self.figure(unit) {
                    self.commands.entity(entity).despawn();
                }
            }
            Event::Said { .. } => {
                self.desk.speech = None;
                self.desk.redraw = true;
            }
            _ => {}
        }
    }
}
