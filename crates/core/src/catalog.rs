//! Statystyki istot. Odległości są w polach (1 pole = 5 stóp).
//!
//! `Skeleton` i `SkeletonArcher` mają statystyki Skeleton z SRD 5.2.1, a czar
//! Roztrzaskanie to Shatter. Mag i kapitan szkieletów są własne. Bohaterowie to
//! 3. poziom: wojownik w kolczudze z tarczą i mag z rzuconą Zbroją maga.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum Side {
    Party,
    Enemies,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// Bohater: wojownik do walki wręcz, wysoki KP.
    Fighter,
    /// Bohater: mag, ataki z dystansu i czar obszarowy.
    Wizard,
    /// Wróg: szkielet z krótkim mieczem i łukiem (zagrożenie 1).
    Skeleton,
    /// Wróg: szkielet trzymający dystans (zagrożenie 1).
    SkeletonArcher,
    /// Wróg: mag szkieletów, mocniejszy atak z dystansu (zagrożenie 2).
    SkeletonMage,
    /// Wróg: kapitan szkieletów, wytrzymały dowódca (zagrożenie 3).
    SkeletonCaptain,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Damage {
    Slashing,
    Piercing,
    Bludgeoning,
    Fire,
    Necrotic,
}

#[derive(Debug, Serialize)]
pub struct Attack {
    pub id: &'static str,
    pub name: &'static str,
    pub bonus: i32,
    /// Liczba kości, ścianki, premia.
    pub dice: (i32, i32, i32),
    pub ranged: bool,
    /// Zasięg bez kary.
    pub range: i32,
    /// Zasięg maksymalny; powyżej `range` atak ma utrudnienie.
    pub long: i32,
    pub damage: Damage,
}

impl Attack {
    pub fn average(&self) -> i32 {
        self.dice.0 * (self.dice.1 + 1) / 2 + self.dice.2
    }
}

/// Czar obszarowy: rzut obronny na Kondycję, sukces to połowa obrażeń.
#[derive(Debug, Serialize)]
pub struct Spell {
    pub id: &'static str,
    pub name: &'static str,
    pub range: i32,
    /// Kwadrat promienia w polach.
    #[serde(skip)]
    pub radius_sq: i32,
    pub dc: i32,
    pub dice: (i32, i32),
    pub slots: u8,
}

pub struct Stats {
    pub name: &'static str,
    pub side: Side,
    pub ac: i32,
    pub hp: i32,
    pub speed: i32,
    pub initiative: i32,
    pub con_save: i32,
    /// Koszt w budżecie mistrza gry.
    pub threat: u32,
    pub attacks: &'static [Attack],
    pub spell: Option<&'static Spell>,
    pub vulnerable: Option<Damage>,
    pub keeps_distance: bool,
}

const fn melee(id: &'static str, name: &'static str, bonus: i32, dice: (i32, i32, i32), damage: Damage) -> Attack {
    Attack { id, name, bonus, dice, ranged: false, range: 1, long: 1, damage }
}

const fn ranged(
    id: &'static str,
    name: &'static str,
    bonus: i32,
    dice: (i32, i32, i32),
    (range, long): (i32, i32),
    damage: Damage,
) -> Attack {
    Attack { id, name, bonus, dice, ranged: true, range, long, damage }
}

const SHORTSWORD: Attack = melee("shortsword", "krótki miecz", 5, (1, 6, 3), Damage::Piercing);
const SHORTBOW: Attack = ranged("shortbow", "krótki łuk", 5, (1, 6, 3), (16, 64), Damage::Piercing);

static SHATTER: Spell =
    Spell { id: "shatter", name: "Roztrzaskanie", range: 12, radius_sq: 6, dc: 13, dice: (3, 8), slots: 2 };

static FIGHTER: Stats = Stats {
    name: "Wojownik",
    side: Side::Party,
    ac: 18,
    hp: 28,
    speed: 6,
    initiative: 1,
    con_save: 4,
    threat: 0,
    attacks: &[
        melee("longsword", "długi miecz", 5, (1, 8, 3), Damage::Slashing),
        ranged("javelin", "oszczep", 5, (1, 6, 3), (6, 24), Damage::Piercing),
    ],
    spell: None,
    vulnerable: None,
    keeps_distance: false,
};

static WIZARD: Stats = Stats {
    name: "Mag",
    side: Side::Party,
    ac: 15,
    hp: 20,
    speed: 6,
    initiative: 2,
    con_save: 2,
    threat: 0,
    attacks: &[
        ranged("fire_bolt", "ognisty pocisk", 5, (1, 10, 0), (24, 24), Damage::Fire),
        melee("quarterstaff", "kostur", 2, (1, 6, 0), Damage::Bludgeoning),
    ],
    spell: Some(&SHATTER),
    vulnerable: None,
    keeps_distance: true,
};

static SKELETON: Stats = Stats {
    name: "Szkielet",
    side: Side::Enemies,
    ac: 14,
    hp: 13,
    speed: 6,
    initiative: 3,
    con_save: 2,
    threat: 1,
    attacks: &[SHORTSWORD, SHORTBOW],
    spell: None,
    vulnerable: Some(Damage::Bludgeoning),
    keeps_distance: false,
};

static SKELETON_ARCHER: Stats =
    Stats { name: "Szkielet łucznik", attacks: &[SHORTBOW, SHORTSWORD], keeps_distance: true, ..SKELETON };

static SKELETON_MAGE: Stats = Stats {
    name: "Szkielet mag",
    ac: 12,
    hp: 18,
    initiative: 2,
    threat: 2,
    attacks: &[
        ranged("bone_chill", "kościany chłód", 5, (2, 6, 0), (12, 12), Damage::Necrotic),
        melee("staff", "kościany kostur", 3, (1, 6, 1), Damage::Bludgeoning),
    ],
    keeps_distance: true,
    ..SKELETON
};

static SKELETON_CAPTAIN: Stats = Stats {
    name: "Kapitan szkieletów",
    ac: 16,
    hp: 34,
    initiative: 2,
    con_save: 4,
    threat: 3,
    attacks: &[melee("bone_axe", "kościany topór", 5, (1, 12, 3), Damage::Slashing)],
    ..SKELETON
};

impl Kind {
    pub const ALL: [Kind; 6] =
        [Kind::Fighter, Kind::Wizard, Kind::Skeleton, Kind::SkeletonArcher, Kind::SkeletonMage, Kind::SkeletonCaptain];

    pub fn stats(self) -> &'static Stats {
        match self {
            Kind::Fighter => &FIGHTER,
            Kind::Wizard => &WIZARD,
            Kind::Skeleton => &SKELETON,
            Kind::SkeletonArcher => &SKELETON_ARCHER,
            Kind::SkeletonMage => &SKELETON_MAGE,
            Kind::SkeletonCaptain => &SKELETON_CAPTAIN,
        }
    }
}
