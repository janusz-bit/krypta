//! Wspólny stół: jedna rozgrywka, do której siadają przeglądarka i agent.

use krypta_core::protocol::{MissionInfo, ToClient};
use krypta_core::{Command, Game, Mission, Perspective, Record, summarize};
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard};
use tokio::sync::{broadcast, watch};

pub struct Table {
    play: Mutex<Play>,
    missions: PathBuf,
    feed: broadcast::Sender<ToClient>,
    /// Numer ostatniej zmiany; budzi agentów czekających na ruch.
    pub version: watch::Sender<u64>,
}

pub struct Play {
    pub game: Game,
    pub version: u64,
    seed: u32,
    commands: Vec<Command>,
    history: Vec<(u64, Record)>,
}

impl Play {
    fn new(mission: Mission, seed: u32, version: u64) -> Result<Self, String> {
        let (game, opening) = Game::new(mission, seed)?;
        let history = opening.into_iter().map(|r| (version, r)).collect();
        Ok(Self { game, version, seed, commands: Vec::new(), history })
    }

    /// Opis zdarzeń po wersji `after`.
    pub fn log_since(&self, after: u64, perspective: Perspective) -> Vec<String> {
        let shown = |r: &&(u64, Record)| r.0 > after && (r.1.seen || perspective == Perspective::Director);
        summarize(self.history.iter().filter(shown).map(|(_, r)| r))
    }
}

impl Table {
    pub fn open(missions: PathBuf, first: &str) -> Result<Self, String> {
        let play = Play::new(read(&missions, first)?, seed(), 1)?;
        Ok(Self { play: Mutex::new(play), missions, feed: broadcast::channel(64).0, version: watch::channel(1).0 })
    }

    pub fn play(&self) -> MutexGuard<'_, Play> {
        // `Game::apply` podmienia stan dopiero po sukcesie, więc panika nie zostawia go w połowie zmiany.
        self.play.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    pub fn apply(&self, command: Command) -> Result<u64, String> {
        let mut play = self.play();
        let records = play.game.apply(&command)?;
        play.version += 1;
        let version = play.version;
        play.history.extend(records.into_iter().map(|r| (version, r)));
        play.commands.push(command.clone());
        let message = ToClient::Command { command, checksum: play.game.checksum() };
        self.publish(message, version);
        Ok(version)
    }

    pub fn start(&self, mission: Mission, wanted: Option<u32>) -> Result<u64, String> {
        let mut play = self.play();
        *play = Play::new(mission, wanted.unwrap_or_else(seed), play.version + 1)?;
        self.publish(sync(&play), play.version);
        Ok(play.version)
    }

    pub fn restart(&self) -> Result<u64, String> {
        let mission = self.play().game.mission().clone();
        self.start(mission, None)
    }

    // Wołane z zajętym stołem, żeby kolejność wiadomości zgadzała się z kolejnością zmian.
    fn publish(&self, message: ToClient, version: u64) {
        let _ = self.feed.send(message);
        self.version.send_replace(version);
    }

    /// Zapisuje się na wiadomości i zwraca stan, od którego one biegną.
    pub fn join(&self) -> (broadcast::Receiver<ToClient>, ToClient) {
        let play = self.play();
        (self.feed.subscribe(), sync(&play))
    }

    pub fn load(&self, id: &str) -> Result<Mission, String> {
        read(&self.missions, id)
    }

    /// Zapisuje sprawdzoną misję. Identyfikator jest już zweryfikowany, więc nie wyjdzie poza katalog.
    pub fn save(&self, mission: &Mission, overwrite: bool) -> Result<PathBuf, String> {
        let path = self.missions.join(format!("{}.json", mission.id));
        if path.exists() && !overwrite {
            return Err(format!("Misja `{}` już istnieje. Zmień `id` albo ustaw `overwrite`.", mission.id));
        }
        let text = serde_json::to_string_pretty(mission).map_err(|e| e.to_string())? + "\n";
        std::fs::write(&path, text).map_err(|e| format!("Nie udało się zapisać misji: {e}"))?;
        let _ = self.feed.send(self.catalogue());
        Ok(path)
    }

    pub fn list(&self) -> Vec<MissionInfo> {
        let files = std::fs::read_dir(&self.missions).into_iter().flatten().flatten();
        let names = files.filter_map(|f| f.path().file_stem()?.to_str().map(String::from));
        // Uszkodzony plik nie powinien ukrywać pozostałych misji.
        let missions = names.filter_map(|id| read(&self.missions, &id).ok());
        let mut list: Vec<_> = missions.map(|m| MissionInfo::from(&m)).collect();
        list.sort_by(|a, b| a.title.cmp(&b.title));
        list
    }

    pub fn catalogue(&self) -> ToClient {
        ToClient::Missions { missions: self.list() }
    }
}

fn sync(play: &Play) -> ToClient {
    ToClient::Sync {
        mission: Box::new(play.game.mission().clone()),
        seed: play.seed,
        commands: play.commands.clone(),
        checksum: play.game.checksum(),
    }
}

fn read(dir: &std::path::Path, id: &str) -> Result<Mission, String> {
    if id.is_empty() || !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
        return Err(format!("Niepoprawny identyfikator misji `{id}`."));
    }
    let path = dir.join(format!("{id}.json"));
    let text = std::fs::read_to_string(&path).map_err(|_| format!("Nie ma misji `{id}`."))?;
    serde_json::from_str(&text).map_err(|e| format!("Misja `{id}`: {e}"))
}

/// Ziarno nowej gry. Losowość potrzebna jest tylko tutaj; dalej wszystko z niego wynika.
fn seed() -> u32 {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
    (now.as_nanos() as u32).wrapping_mul(0x9e37_79b1)
}
