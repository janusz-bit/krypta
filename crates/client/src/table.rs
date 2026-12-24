//! Stół gry. Z serwerem stan zatwierdza serwer i widzi go też agent.
//! Bez serwera (np. na statycznym hostingu) cała gra toczy się w przeglądarce.

use bevy::prelude::*;
use ewebsock::{WsEvent, WsMessage, WsReceiver, WsSender};
use include_dir::{Dir, include_dir};
use krypta_core::protocol::{MissionInfo, ToClient, ToServer};
use krypta_core::{Command, Game, Mission, Record};

static MISSIONS: Dir = include_dir!("$CARGO_MANIFEST_DIR/../../missions");
const FIRST_MISSION: &str = "krypta-strozow";
const RETRY_SECONDS: f32 = 1.5;

/// Prośba gracza. Odpowiedź przychodzi jako [`News`].
#[derive(Message, Clone, Debug)]
pub enum Ask {
    Command(Command),
    Load(String),
    Restart,
}

/// Co wydarzyło się przy stole.
#[derive(Message, Debug)]
pub enum News {
    /// Nowa rozgrywka. `fresh`: nikt jeszcze nie wykonał ruchu.
    Started {
        fresh: bool,
    },
    Played(Vec<Record>),
    Rejected(String),
    Connected(bool),
}

#[derive(Resource, Default)]
pub struct Table {
    pub game: Option<Game>,
    /// Zdarzenia sprzed pierwszej decyzji gracza.
    pub opening: Vec<Record>,
    pub missions: Vec<MissionInfo>,
}

impl Table {
    fn start(&mut self, mission: Mission, seed: u32, commands: &[Command]) -> Result<(), String> {
        let (mut game, opening) = Game::new(mission, seed)?;
        for command in commands {
            game.apply(command)?;
        }
        self.game = Some(game);
        self.opening = opening;
        Ok(())
    }
}

/// Połączenie trzyma obiekty JavaScriptu, więc musi zostać na głównym wątku.
pub enum Link {
    Connecting(WsSender, WsReceiver),
    Online(WsSender, WsReceiver),
    /// Połączenie padło w trakcie gry; próbuję ponownie.
    Lost(f32),
    Offline,
}

impl Link {
    pub fn open() -> Self {
        let Some(url) = address() else { return Link::Offline };
        match ewebsock::connect(url, ewebsock::Options::default()) {
            Ok((sender, receiver)) => Link::Connecting(sender, receiver),
            Err(_) => Link::Offline,
        }
    }
}

fn address() -> Option<String> {
    let location = web_sys::window()?.location();
    let scheme = if location.protocol().ok()? == "https:" { "wss" } else { "ws" };
    let path = location.pathname().ok()?;
    let folder = &path[..=path.rfind('/')?];
    Some(format!("{scheme}://{}{folder}ws", location.host().ok()?))
}

/// Odbiera wiadomości i wysyła prośby.
pub fn talk(
    mut link: NonSendMut<Link>,
    mut table: ResMut<Table>,
    mut asks: MessageReader<Ask>,
    mut news: MessageWriter<News>,
    time: Res<Time>,
    mut was_online: Local<bool>,
) {
    let mut events = Vec::new();
    if let Link::Connecting(_, receiver) | Link::Online(_, receiver) = &*link {
        events.extend(std::iter::from_fn(|| receiver.try_recv()));
    }
    for event in events {
        match event {
            WsEvent::Opened => {
                *link = match std::mem::replace(&mut *link, Link::Offline) {
                    Link::Connecting(s, r) => Link::Online(s, r),
                    other => other,
                };
                *was_online = true;
                news.write(News::Connected(true));
            }
            WsEvent::Message(WsMessage::Text(text)) => match serde_json::from_str(&text) {
                Ok(message) => hear(message, &mut link, &mut table, &mut news),
                Err(error) => error!("Niezrozumiała wiadomość serwera: {error}"),
            },
            WsEvent::Message(_) => {}
            WsEvent::Error(_) | WsEvent::Closed if *was_online => {
                if !matches!(*link, Link::Lost(_)) {
                    *link = Link::Lost(RETRY_SECONDS);
                    news.write(News::Connected(false));
                }
            }
            // Nigdy nie było serwera: gramy lokalnie.
            WsEvent::Error(_) | WsEvent::Closed => {
                *link = Link::Offline;
                deal(&mut table, None, &mut news);
            }
        }
    }
    if let Link::Lost(wait) = &mut *link {
        *wait -= time.delta_secs();
        if *wait <= 0.0 {
            *link = Link::open();
        }
    }

    for ask in asks.read() {
        match &mut *link {
            Link::Online(sender, _) => send(
                sender,
                match ask.clone() {
                    Ask::Command(command) => ToServer::Command { command },
                    Ask::Load(id) => ToServer::Load { id },
                    Ask::Restart => ToServer::Restart,
                },
            ),
            Link::Offline => match ask {
                Ask::Command(command) => {
                    let Some(game) = &mut table.game else { continue };
                    news.write(match game.apply(command) {
                        Ok(records) => News::Played(records),
                        Err(error) => News::Rejected(error),
                    });
                }
                Ask::Load(id) => deal(&mut table, Some(id), &mut news),
                Ask::Restart => {
                    let id = table.game.as_ref().map(|g| g.mission().id.clone());
                    deal(&mut table, id.as_deref(), &mut news);
                }
            },
            _ => {
                news.write(News::Rejected("Brak połączenia z serwerem.".into()));
            }
        }
    }
}

fn send(sender: &mut WsSender, message: ToServer) {
    let text = serde_json::to_string(&message).expect("wiadomości są serializowalne");
    sender.send(WsMessage::Text(text));
}

fn hear(message: ToClient, link: &mut Link, table: &mut Table, news: &mut MessageWriter<News>) {
    match message {
        ToClient::Missions { missions } => table.missions = missions,
        ToClient::Rejected { error } => {
            news.write(News::Rejected(error));
        }
        ToClient::Sync { mission, seed, commands, checksum } => {
            // Po krótkiej przerwie w połączeniu stan bywa ten sam; nie ma czego odtwarzać.
            if table.game.as_ref().is_some_and(|g| g.checksum() == checksum) {
                return;
            }
            let fresh = commands.is_empty();
            news.write(match table.start(*mission, seed, &commands) {
                Ok(()) => News::Started { fresh },
                Err(error) => News::Rejected(error),
            });
            // Te same komendy dały inny stan, więc zasady po obu stronach są różne.
            if table.game.as_ref().is_some_and(|g| g.checksum() != checksum) {
                news.write(News::Rejected("Gra i serwer mają różne wersje. Zbuduj je razem i odśwież stronę.".into()));
            }
        }
        ToClient::Command { command, checksum } => {
            let Some(game) = &mut table.game else { return };
            match game.apply(&command) {
                Ok(records) if game.checksum() == checksum => {
                    news.write(News::Played(records));
                }
                _ => {
                    // Rozjazd stanów: zapominam swój i proszę o całość.
                    table.game = None;
                    if let Link::Online(sender, _) = link {
                        send(sender, ToServer::Resync);
                    }
                }
            }
        }
    }
}

/// Rozdaje misję wbudowaną w grę.
fn deal(table: &mut Table, id: Option<&str>, news: &mut MessageWriter<News>) {
    let mut missions: Vec<Mission> =
        MISSIONS.files().filter_map(|f| serde_json::from_slice(f.contents()).ok()).collect();
    missions.sort_by(|a, b| a.title.cmp(&b.title));
    table.missions = missions.iter().map(MissionInfo::from).collect();
    let id = id.unwrap_or(FIRST_MISSION);
    let Some(mission) = missions.into_iter().find(|m| m.id == id) else {
        news.write(News::Rejected(format!("Nie ma misji `{id}`.")));
        return;
    };
    let clock = web_sys::window().and_then(|w| w.performance()).map_or(0.0, |p| p.time_origin() + p.now());
    let seed = ((clock * 1000.0) as u64 as u32).wrapping_mul(0x9e37_79b1);
    news.write(match table.start(mission, seed, &[]) {
        Ok(()) => News::Started { fresh: true },
        Err(error) => News::Rejected(error),
    });
}
