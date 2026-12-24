//! Rdzeń gry: zasady, stan i boty. Bez I/O, czasu i losowości z zewnątrz.
//!
//! Ten sam kod działa w przeglądarce (WASM) i na serwerze. Stan zmienia się
//! wyłącznie przez [`Command`], więc ta sama misja, ziarno i lista komend dają
//! zawsze ten sam wynik. Na tym opiera się synchronizacja przeglądarki z serwerem.

mod bot;
pub mod catalog;
mod game;
mod grid;
mod mission;
pub mod protocol;
mod rng;
mod validate;
mod view;

pub use catalog::{Kind, Side};
pub use game::{Action, Command, Controller, Event, Game, Outcome, Record, summarize};
pub use grid::Pos;
pub use mission::*;
pub use validate::{Report, SimStats, simulate, validate};
pub use view::{AttackOption, Legal, MoveOption, Perspective, UnitView, View};
