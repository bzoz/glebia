//! Fizyka gry bez grafiki. Metry, sekundy, tony, kiloniutony, radiany, kPa. Wzory opisuje docs/projekt.md, czesc 4.
//! Os x biegnie od srodka czesci walcowej ku dziobowi, z w gore od osi kadluba.

pub mod boat;
pub mod order;
pub mod report;
pub mod rocket;
pub mod salvo;
pub mod shot;
pub mod trial;

use serde::{Deserialize, Serialize};

pub const G: f64 = 9.81;
/// Woda morska [t/m3].
pub const RHO: f64 = 1.025;
/// Cisnienie powietrza [kPa].
pub const P0: f64 = 101.325;
pub const KNOT: f64 = 0.5144;
/// Czesc przekroju pod podloga, czyli zeza.
pub const BILGE: f64 = 0.168;

/// Cisnienie wody na glebokosci [kPa].
pub fn pressure(depth: f64) -> f64 { P0 + RHO * G * depth.max(0.0) }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Project {
    pub version: u32,
    pub name: String,
    pub boat: Boat,
    pub rocket: Rocket,
    pub salvo: Salvo,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Boat {
    pub hull: Hull,
    /// Od dziobu do rufy.
    pub sections: Vec<Section>,
    pub bilge: Vec<Device>,
    /// Kiosk: polozenie wzgledem srodka kadluba, ku dziobowi.
    pub sail: f64,
    #[serde(default)]
    pub sail_ice: bool,
    #[serde(default)]
    pub propeller: Propeller,
    #[serde(default)]
    pub big_sonar: bool,
    #[serde(default)]
    pub hover: bool,
    /// Ilu ludzi trzeba wzgledem pierwszych okretow.
    #[serde(default = "one")]
    pub crew: f64,
}
fn one() -> f64 { 1.0 }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Hull {
    pub diameter: f64,
    pub length: f64,
    /// Grubosc poszycia [m].
    pub plate: f64,
    pub steel: Steel,
    /// Odstep kadluba lekkiego [m].
    pub gap: f64,
    pub bulkheads: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Steel { A, B, C, Titanium }
impl Steel {
    pub const ALL: [Steel; 4] = [Steel::A, Steel::B, Steel::C, Steel::Titanium];
    /// Granica plastycznosci [kPa], gestosc [t/m3], cena [mln/t].
    pub fn data(self) -> (f64, f64, f64) {
        match self {
            Steel::A => (340e3, 7.85, 0.03),
            Steel::B => (550e3, 7.85, 0.05),
            Steel::C => (690e3, 7.85, 0.08),
            Steel::Titanium => (800e3, 4.5, 0.25),
        }
    }
    pub fn name(self) -> &'static str { ["Stal zwykła", "Stal okrętowa", "Stal wysokiej wytrzymałości", "Tytan"][self as usize] }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Propeller { #[default] Plain, Skewed }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Section {
    pub id: u32,
    pub kind: SectionKind,
    /// Dlugosc ponad potrzebna [m].
    #[serde(default)]
    pub slack: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum SectionKind {
    /// Moc cieplna [MW].
    Reactor { kind: Grade, heat: f64 },
    Engine { kind: Grade },
    Crew,
    Control,
    Tubes { rows: u32, columns: u32, tube: Tube },
}
impl SectionKind {
    pub fn name(&self) -> &'static str {
        match self {
            SectionKind::Reactor { .. } => "Reaktor",
            SectionKind::Engine { .. } => "Maszynownia",
            SectionKind::Crew => "Załoga",
            SectionKind::Control => "Centrala",
            SectionKind::Tubes { .. } => "Wyrzutnie",
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Grade { Light, Standard, Quiet }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Tube {
    pub launch: Launch,
    pub wet: bool,
    /// Nadcisnienie ponad wode przy pokrywie [kPa].
    pub pressure: f64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Launch { Lift, Air, Gas }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Device { pub id: u32, pub x: f64, pub kind: DeviceKind }
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum DeviceKind {
    /// Objetosc [m3] i pompa [t/s].
    Compensation { volume: f64, pump: f64 },
    /// Para zbiornikow w odstepie `arm`.
    Trim { volume: f64, pump: f64, arm: f64 },
    Air { volume: f64 },
    Battery { mass: f64 },
    Lead { mass: f64 },
}
impl DeviceKind {
    pub fn name(&self) -> &'static str {
        match self {
            DeviceKind::Compensation { .. } => "Zbiornik kompensacyjny",
            DeviceKind::Trim { .. } => "Zbiorniki trymowe",
            DeviceKind::Air { .. } => "Sprężone powietrze",
            DeviceKind::Battery { .. } => "Akumulatory",
            DeviceKind::Lead { .. } => "Ołów",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Rocket {
    pub diameter: f64,
    /// Od dolu do gory.
    pub stages: Vec<Stage>,
    /// Ladunek [kg], sama masa.
    pub payload: f64,
    #[serde(default)]
    pub fuel_at_sea: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Stage { pub fuel: Fuel, pub length: f64, pub burn: f64 }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Fuel { Liquid1, Liquid2, Solid1, Solid2, Solid3 }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Salvo { pub order: Vec<usize>, pub gap: f64 }

impl Project {
    pub fn tubes(&self) -> Option<(u32, u32, &Tube)> {
        self.boat.sections.iter().find_map(|s| match &s.kind { SectionKind::Tubes { rows, columns, tube } => Some((*rows, *columns, tube)), _ => None })
    }
    pub fn tubes_mut(&mut self) -> Option<(&mut u32, &mut u32, &mut Tube)> {
        self.boat.sections.iter_mut().find_map(|s| match &mut s.kind { SectionKind::Tubes { rows, columns, tube } => Some((rows, columns, tube)), _ => None })
    }
    pub fn sheet(&self) -> boat::Sheet { boat::Sheet::of(self) }

    fn base(name: &str, hull: Hull, heat: f64, grade: Grade, tubes: (u32, u32, Tube), rocket: Rocket, bilge: [f64; 4]) -> Project {
        let s = |id, kind| Section { id, kind, slack: 0.0 };
        let l = hull.length;
        let [comp, pump, air, battery] = bilge;
        let d = |id, x, kind| Device { id, x, kind };
        let n = (tubes.0 * tubes.1) as usize;
        let mut p = Project {
            version: 1,
            name: name.into(),
            boat: Boat {
                sail: l * 0.22,
                hull,
                sections: vec![
                    s(1, SectionKind::Crew),
                    s(2, SectionKind::Control),
                    s(3, SectionKind::Tubes { rows: tubes.0, columns: tubes.1, tube: tubes.2 }),
                    s(4, SectionKind::Reactor { kind: grade, heat }),
                    s(5, SectionKind::Engine { kind: grade }),
                ],
                bilge: vec![
                    d(10, 0.0, DeviceKind::Compensation { volume: comp, pump }),
                    d(11, 0.0, DeviceKind::Trim { volume: 30.0, pump: 0.1, arm: l * 0.7 }),
                    d(12, -l * 0.05, DeviceKind::Air { volume: air }),
                    d(13, l * 0.35, DeviceKind::Battery { mass: battery }),
                    d(14, l * 0.3, DeviceKind::Lead { mass: 0.0 }),
                ],
                sail_ice: false,
                propeller: Propeller::Plain,
                big_sonar: false,
                hover: false,
                crew: 1.0,
            },
            rocket,
            salvo: Salvo { order: (0..n).collect(), gap: 30.0 },
        };
        let _ = p.balance();
        p
    }
    /// Pierwszy okret: jedna wyrzutnia z winda, strzela po wynurzeniu.
    pub fn first() -> Project {
        Self::base(
            "Pierwszy",
            Hull { diameter: 7.5, length: 54.0, plate: 0.018, steel: Steel::A, gap: 0.0, bulkheads: 5 },
            50.0,
            Grade::Light,
            (1, 1, Tube { launch: Launch::Lift, wet: false, pressure: 300.0 }),
            Rocket { diameter: 1.0, stages: vec![Stage { fuel: Fuel::Liquid1, length: 3.0, burn: 50.0 }], payload: 500.0, fuel_at_sea: false },
            [20.0, 0.2, 15.0, 60.0],
        )
    }
    /// Pierwszy strzal spod wody.
    pub fn under() -> Project {
        Self::base(
            "Spod fali",
            Hull { diameter: 8.0, length: 57.0, plate: 0.026, steel: Steel::A, gap: 0.0, bulkheads: 5 },
            70.0,
            Grade::Light,
            (1, 2, Tube { launch: Launch::Air, wet: false, pressure: 700.0 }),
            Rocket { diameter: 1.37, stages: vec![Stage { fuel: Fuel::Solid1, length: 5.6, burn: 55.0 }], payload: 700.0, fuel_at_sea: false },
            [40.0, 0.3, 15.0, 60.0],
        )
    }
    /// Duzy okret z szesnastoma rakietami.
    pub fn sixteen() -> Project {
        let mut p = Self::base(
            "Szesnaście",
            Hull { diameter: 10.0, length: 77.0, plate: 0.030, steel: Steel::B, gap: 0.0, bulkheads: 6 },
            78.0,
            Grade::Standard,
            (2, 8, Tube { launch: Launch::Gas, wet: false, pressure: 900.0 }),
            Rocket { diameter: 1.4, stages: vec![Stage { fuel: Fuel::Solid1, length: 4.1, burn: 55.0 }, Stage { fuel: Fuel::Solid1, length: 1.8, burn: 60.0 }], payload: 500.0, fuel_at_sea: false },
            [150.0, 0.8, 20.0, 100.0],
        );
        p.boat.big_sonar = true;
        p.boat.hover = true;
        let _ = p.balance();
        p
    }
}
