//! Misja to dane, nie kod: pisze ją człowiek albo AI, a sprawdza [`crate::validate`].

use crate::{Kind, Pos};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct Mission {
    /// Identyfikator i nazwa pliku: małe litery a-z, cyfry i myślniki.
    pub id: String,
    pub title: String,
    /// Wprowadzenie pokazywane przed startem, 1-3 zdania.
    pub intro: String,
    /// Wiersze mapy, od góry, wszystkie tej samej długości (8-32 na 8-32).
    /// `#` ściana, `.` podłoga, `~` gruz (ruch kosztuje 2 pola),
    /// `o` skrzynie (blokują ruch, nie blokują wzroku, dają +2 KP przeciw strzałom).
    pub map: Vec<String>,
    /// 1-4 bohaterów (`fighter`, `wizard`).
    pub heroes: Vec<Spawn>,
    /// 1-16 wrogów. Pozostają bierni, dopóki nie zobaczą bohatera.
    pub enemies: Vec<Spawn>,
    /// Prostokąty, do których odwołują się cele i wyzwalacze.
    #[serde(default)]
    pub zones: Vec<Zone>,
    /// Wygrana następuje po spełnieniu wszystkich celów.
    pub objectives: Vec<Objective>,
    /// Zdarzenia zaplanowane przed misją. Każde wykona się najwyżej raz.
    #[serde(default)]
    pub triggers: Vec<Trigger>,
    /// Suma zagrożenia wrogów, których mistrz gry może dodać w trakcie misji.
    #[serde(default)]
    pub director_budget: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct Spawn {
    /// Unikalny identyfikator istoty.
    pub id: String,
    pub kind: Kind,
    /// Imię; domyślnie nazwa rodzaju.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// `[x, y]`: kolumna i wiersz, liczone od 0 od lewego górnego rogu.
    pub at: Pos,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct Zone {
    pub id: String,
    /// Lewy górny róg.
    pub at: Pos,
    /// `[szerokość, wysokość]`.
    pub size: Pos,
}

impl Zone {
    pub fn contains(&self, p: Pos) -> bool {
        (self.at.x..self.at.x + self.size.x).contains(&p.x) && (self.at.y..self.at.y + self.size.y).contains(&p.y)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct Objective {
    pub id: String,
    /// Krótki opis dla gracza.
    pub text: String,
    pub goal: Goal,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Goal {
    /// Żaden wróg nie stoi na nogach.
    DefeatAll {},
    /// Pokonany konkretny wróg.
    DefeatUnit { unit: String },
    /// Wszyscy żywi bohaterowie stoją w strefie.
    Reach { zone: String },
    /// Drużyna przetrwała tyle pełnych rund.
    Survive { rounds: u32 },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(deny_unknown_fields)]
pub struct Trigger {
    pub when: When,
    pub effects: Vec<Effect>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum When {
    MissionStart {},
    /// Początek rundy `round`.
    Round {
        round: u32,
    },
    UnitDown {
        unit: String,
    },
    /// Dowolny bohater wszedł do strefy.
    ZoneEntered {
        zone: String,
    },
    ObjectiveDone {
        objective: String,
    },
}

/// Zmiana w świecie. Tych samych efektów używają wyzwalacze misji i mistrz gry na żywo.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Effect {
    /// Kwestia dialogowa albo narracja. `speaker` to identyfikator istoty
    /// albo dowolna nazwa, np. `Narrator`.
    Say {
        speaker: String,
        text: String,
    },
    /// Nowy wróg. Od razu wie o bohaterach.
    Spawn {
        unit: Spawn,
    },
    AddObjective {
        objective: Objective,
    },
    /// Usuwa niespełniony cel. Nie można usunąć ostatniego.
    RemoveObjective {
        objective: String,
    },
}
