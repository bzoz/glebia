//! Wyrzut z rury i droga przez wode.

use super::*;
use std::f64::consts::PI;

/// Czas od wyjscia ogona do zaplonu [s].
pub const WAIT: f64 = 0.4;
/// Najwieksze odchylenie dyszy.
pub const GIMBAL: f64 = 6.0 * PI / 180.0;

/// Fala: wysokosc [m] i okres [s].
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Wave { pub height: f64, pub period: f64 }
impl Wave {
    pub const CALM: Wave = Wave { height: 0.0, period: 7.0 };
    pub fn length(&self) -> f64 { G * self.period * self.period / (2.0 * PI) }
    fn k(&self) -> f64 { (2.0 * PI / self.period).powi(2) / G }
    /// Predkosc wody od fali na tej glebokosci.
    pub fn drift(&self, depth: f64) -> f64 { PI * self.height / self.period * (-self.k() * depth.max(0.0)).exp() }
    /// Przechyl okretu tej dlugosci na fali [rad].
    pub fn tilt(&self, length: f64, depth: f64) -> f64 {
        let (l, x) = (self.length(), PI * length / self.length());
        PI * self.height / l * (x.sin() / x).abs() * (-self.k() * depth.max(0.0)).exp()
    }
}

/// Rakieta jako cialo w wodzie.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Slug { pub mass: f64, pub diameter: f64, pub length: f64, pub lift: f64 }
impl Slug {
    pub fn of(r: &rocket::RocketSheet) -> Slug { Slug { mass: r.mass, diameter: r.diameter, length: r.length, lift: r.lift } }
    pub fn area(&self) -> f64 { PI * self.diameter * self.diameter / 4.0 }
    pub fn volume(&self) -> f64 { 0.92 * self.area() * self.length }
    pub fn inertia(&self) -> f64 { self.mass * self.length * self.length / 12.0 }
    /// Przyspieszenie w rurze przy nadcisnieniu [kPa].
    pub fn push(&self, over: f64) -> f64 { over * 1e3 * self.area() / self.mass - G }
}

/// Ruch rakiety w wodzie: glebokosc srodka, predkosc w gore, odchylenie od pionu.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Ride { pub depth: f64, pub v: f64, pub tilt: f64, pub spin: f64 }
impl Ride {
    /// Jaka czesc rakiety jest pod woda.
    pub fn wet(&self, s: &Slug) -> f64 { ((self.depth + s.length / 2.0) / s.length).clamp(0.0, 1.0) }
    pub fn step(&mut self, s: &Slug, u: f64, wave: &Wave, dt: f64) {
        let f = self.wet(s);
        let water = RHO * 1e3;
        let side = u + wave.drift(self.depth);
        let force = -0.5 * water * 0.15 * s.area() * self.v * self.v.abs() * (2.0 * f).min(1.0) - s.mass * G + water * G * s.volume() * f;
        self.v += force / (1.05 * s.mass) * dt;
        self.spin += 0.04 * water * s.volume() * side * self.v * f / s.inertia() * dt;
        self.tilt += self.spin * dt;
        self.depth -= self.v * dt;
    }
}

#[derive(Clone, Debug, Default)]
pub struct Shot {
    pub out: bool,
    /// Predkosc u wylotu, gdy dziob dochodzi do powierzchni, gdy wychodzi ogon i przy zaplonie [m/s].
    pub muzzle: f64,
    pub nose: f64,
    pub tail: f64,
    pub ignition: f64,
    /// Najwieksze odchylenie [rad].
    pub tilt: f64,
    /// Przyspieszenie w rurze w g.
    pub g: f64,
    /// Cisnienie gazu [bar].
    pub gas: f64,
    /// Jak wysoko skoczy ogon bez silnika [m].
    pub hop: f64,
    pub time: f64,
}

/// Odpalenie policzone z gory: `depth` to glebokosc pokrywy, `u` predkosc okretu wzgledem wody.
pub fn eject(s: &Slug, depth: f64, over: f64, u: f64, wave: &Wave) -> Shot {
    let a = s.push(over);
    let muzzle = (2.0 * a * s.length).max(0.0).sqrt();
    let mut r = Shot { muzzle, g: a / G, gas: (pressure(depth) + over) / 100.0, ..Default::default() };
    if muzzle <= 0.0 { return r }
    let mut q = Ride { depth: depth - s.length / 2.0, v: muzzle, tilt: 0.0, spin: 0.0 };
    let dt = 1e-3;
    let mut nose = None;
    while q.depth + s.length / 2.0 > 0.0 && q.v > 0.0 && r.time < 30.0 {
        q.step(s, u, wave, dt);
        r.time += dt;
        if nose.is_none() && q.depth <= s.length / 2.0 { nose = Some(q.v) }
    }
    r.nose = nose.unwrap_or(0.0);
    r.out = q.v > 0.0;
    if !r.out { return r }
    r.tail = q.v;
    r.ignition = q.v - G * WAIT;
    r.hop = q.v * q.v / (2.0 * G);
    let turn = 6.0 * s.lift * G * GIMBAL.sin() / s.length;
    r.tilt = q.tilt + q.spin * WAIT + q.spin * q.spin / (2.0 * turn);
    r
}
