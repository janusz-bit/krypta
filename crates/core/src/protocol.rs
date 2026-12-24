//! Wiadomości między przeglądarką a serwerem. Wspólne typy pilnują zgodności obu stron.

use crate::{Command, Mission};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MissionInfo {
    pub id: String,
    pub title: String,
    pub intro: String,
}

impl From<&Mission> for MissionInfo {
    fn from(m: &Mission) -> Self {
        Self { id: m.id.clone(), title: m.title.clone(), intro: m.intro.clone() }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ToServer {
    Command {
        command: Command,
    },
    Load {
        id: String,
    },
    Restart,
    /// Skrót stanu się nie zgadza: proszę o całą rozgrywkę.
    Resync,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ToClient {
    /// Cała rozgrywka to misja, ziarno i lista komend. Klient odtwarza z niej stan.
    Sync {
        mission: Box<Mission>,
        seed: u32,
        commands: Vec<Command>,
        checksum: String,
    },
    Command {
        command: Command,
        checksum: String,
    },
    Missions {
        missions: Vec<MissionInfo>,
    },
    Rejected {
        error: String,
    },
}
