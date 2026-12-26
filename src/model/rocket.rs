//! Rakieta: masa, dlugosc, zapas predkosci i zasieg.

use super::*;
use std::f64::consts::PI;

const EARTH: f64 = 6371e3;

pub struct FuelData { pub density: f64, pub fill: f64, pub isp: f64, pub dry: f64, pub life: f64, pub price: f64 }
impl Fuel {
    pub const ALL: [Fuel; 5] = [Fuel::Liquid1, Fuel::Solid1, Fuel::Liquid2, Fuel::Solid2, Fuel::Solid3];
    pub fn data(self) -> FuelData {
        let f = |density, fill, isp, dry, life, price| FuelData { density, fill, isp, dry, life, price };
        match self {
            Fuel::Liquid1 => f(1250.0, 0.90, 230.0, 0.16, 0.5, 0.8),
            Fuel::Solid1 => f(1700.0, 0.80, 240.0, 0.15, 5.0, 1.0),
            Fuel::Liquid2 => f(1200.0, 0.90, 280.0, 0.075, 12.0, 1.2),
            Fuel::Solid2 => f(1750.0, 0.88, 265.0, 0.11, 15.0, 1.4),
            Fuel::Solid3 => f(1800.0, 0.94, 285.0, 0.07, 25.0, 2.0),
        }
    }
    pub fn name(self) -> &'static str {
        match self { Fuel::Liquid1 => "Ciekłe I", Fuel::Solid1 => "Stałe I", Fuel::Liquid2 => "Ciekłe II", Fuel::Solid2 => "Stałe II", Fuel::Solid3 => "Stałe III" }
    }
    pub fn liquid(self) -> bool { matches!(self, Fuel::Liquid1 | Fuel::Liquid2) }
}

#[derive(Clone, Debug, Default)]
pub struct StageSheet { pub fuel: f64, pub dry: f64, pub dv: f64, pub thrust: f64 }

#[derive(Clone, Debug, Default)]
pub struct RocketSheet {
    /// Masa [kg], dlugosc i srednica [m].
    pub mass: f64,
    pub length: f64,
    pub diameter: f64,
    pub dv: f64,
    pub losses: f64,
    pub speed: f64,
    /// Zasieg [km].
    pub range: f64,
    /// Ciag do ciezaru przy starcie.
    pub lift: f64,
    pub price: f64,
    pub stages: Vec<StageSheet>,
}

/// Najdalszy rzut na kuli [km] dla predkosci nadanej przy ziemi [m/s].
pub fn range(v: f64) -> f64 {
    if v <= 0.0 { return 0.0 }
    let nu = v * v / (G * EARTH);
    if nu >= 1.0 { return PI * EARTH / 1e3 }
    2.0 * EARTH * (nu / (2.0 - nu)).asin() / 1e3
}

impl Rocket {
    pub fn sheet(&self) -> RocketSheet {
        let d = self.diameter;
        let area = PI * d * d / 4.0;
        let mut m = self.payload + 200.0 + 30.0 * d * d;
        let mut r = RocketSheet { diameter: d, length: d + self.stages.iter().map(|s| s.length + 0.5 * d).sum::<f64>(), ..Default::default() };
        for s in self.stages.iter().rev() {
            let f = s.fuel.data();
            let fuel = f.density * f.fill * area * s.length;
            let dry = f.dry * fuel;
            let full = m + fuel + dry;
            let dv = f.isp * G * (full / (full - fuel)).ln();
            let thrust = fuel * f.isp * G / s.burn;
            r.stages.insert(0, StageSheet { fuel, dry, dv, thrust });
            r.dv += dv;
            m = full;
            r.lift = thrust / (m * G);
        }
        r.mass = m;
        r.losses = 0.5 * G * self.stages.iter().map(|s| s.burn).sum::<f64>() + 150.0;
        r.speed = r.dv - r.losses;
        r.range = range(r.speed);
        r.price = 1.0 + 0.15 * m / 1e3 * self.stages.first().map_or(1.0, |s| s.fuel.data().price);
        r
    }
    /// Ile z `n` rakiet dziala po tylu dniach w rurze.
    pub fn ready(&self, n: u32, days: f64) -> u32 {
        let life = self.stages.iter().map(|s| s.fuel.data().life).fold(f64::MAX, f64::min);
        (n as f64 * (-days / 365.0 / life).exp()).round() as u32
    }
}
