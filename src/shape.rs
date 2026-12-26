//! Ksztalt okretu z boku. Jedno zrodlo dla rysunku technicznego, widoku realistycznego i maski czastek.
//! Uklad okretu: x ku dziobowi od srodka czesci walcowej, z w gore od osi, metry.

use crate::model::{boat::Sheet, Project};

/// Sciana kadluba na rysunku [m]; prawdziwa jest za cienka, zeby ja bylo widac.
pub const WALL: f64 = 0.5;

#[derive(Clone, Debug)]
pub struct Shape {
    /// Pol dlugosci czesci walcowej, promien mocny i z kadlubem lekkim.
    pub half: f64,
    pub r: f64,
    pub ro: f64,
    pub bow: f64,
    pub stern: f64,
    pub hump: f64,
    /// Garb nad wyrzutniami: od rufy do dziobu.
    pub deck: [f64; 2],
    pub sail: f64,
    pub sail_long: f64,
    pub sail_high: f64,
}

fn smooth(t: f64) -> f64 { let t = t.clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }

impl Shape {
    pub fn of(p: &Project, s: &Sheet) -> Shape {
        let half = p.boat.hull.length / 2.0;
        let w = s.tube[0];
        let (lo, hi) = s.tubes.iter().fold((f64::MAX, f64::MIN), |a, x| (a.0.min(*x), a.1.max(*x)));
        let long = (s.outer * 1.05).clamp(7.0, 13.0);
        let deck = if s.tubes.is_empty() { [0.0; 2] } else { [lo - w * 0.8, hi + w * 0.8] };
        Shape {
            half, r: p.boat.hull.diameter / 2.0, ro: s.outer / 2.0, bow: 1.3 * s.outer, stern: 2.2 * s.outer, hump: s.hump, deck,
            sail: p.boat.sail.clamp(-half + long, half - long * 0.3),
            sail_long: long,
            sail_high: (s.outer * 0.62).clamp(4.5, 7.0),
        }
    }
    pub fn nose(&self) -> f64 { self.half + self.bow }
    pub fn tail(&self) -> f64 { -self.half - self.stern }
    /// Polowa wysokosci kadluba lekkiego bez garbu.
    fn body(&self, x: f64) -> f64 {
        if x > self.half {
            let t = (x - self.half) / self.bow;
            if t >= 1.0 { 0.0 } else { self.ro * (1.0 - t.powf(2.2)).powf(0.52) }
        } else if x < -self.half {
            let t = (-self.half - x) / self.stern;
            if t >= 1.0 { 0.0 } else { self.ro * (1.0 - 0.94 * t.powf(1.55)) * if t > 0.97 { ((1.0 - t) / 0.03).sqrt() } else { 1.0 } }
        } else { self.ro }
    }
    pub fn bottom(&self, x: f64) -> f64 { -self.body(x) }
    pub fn top(&self, x: f64) -> f64 {
        let b = self.body(x);
        if self.hump <= 0.05 || b <= 0.0 { return b }
        let k = if x > self.deck[1] { 1.0 - smooth((x - self.deck[1]) / (2.0 + 2.5 * self.hump)) } else if x < self.deck[0] { 1.0 - smooth((self.deck[0] - x) / (4.0 + 7.0 * self.hump)) } else { 1.0 };
        b + self.hump * k
    }
    /// Polowa wysokosci kadluba mocnego; zero poza nim.
    pub fn strong(&self, x: f64) -> f64 {
        let over = x.abs() - self.half;
        let cap = self.r * 0.5;
        if over <= 0.0 { self.r } else if over < cap { self.r * (1.0 - (over / cap).powi(2)).sqrt() } else { 0.0 }
    }
    pub fn inside_strong(&self, x: f64, z: f64) -> bool { z.abs() < self.strong(x) }
    pub fn inside(&self, x: f64, z: f64) -> bool { z < self.top(x) && z > self.bottom(x) }
    /// Obrys kiosku od przodu ku rufie: wielokat (x, z).
    pub fn sail_outline(&self) -> Vec<[f64; 2]> {
        let (f, l, h, r) = (self.sail + self.sail_long / 2.0, self.sail_long, self.sail_high, self.ro);
        let top = r + h;
        vec![[f + 0.5, r - 0.3], [f - 0.1, top - 1.2], [f - 0.5, top - 0.35], [f - 1.3, top], [f - l * 0.86, top - 0.05], [f - l * 0.93, top - 0.5], [f - l, r - 0.3]]
    }
    pub fn in_sail(&self, x: f64, z: f64) -> bool { inside(&self.sail_outline(), x, z) }
    /// Ster rufowy: gorny (1) i dolny (-1).
    pub fn fin(&self, side: f64) -> Vec<[f64; 2]> {
        let a = self.tail() + self.stern * 0.42;
        let (h, w) = (self.ro * 1.28, self.stern * 0.21);
        let b = |x: f64| self.body(x) * 0.8;
        vec![[a + w * 0.55, side * b(a + w * 0.55)], [a + w * 0.12, side * (h - 0.4)], [a - w * 0.02, side * h], [a - w * 0.75, side * h], [a - w * 0.8, side * (h - 0.4)], [a - w * 0.8, side * b(a - w * 0.8)]]
    }
    pub fn in_fin(&self, x: f64, z: f64) -> bool { inside(&self.fin(1.0), x, z) || inside(&self.fin(-1.0), x, z) }
    /// Sruba: srodek i promien.
    pub fn screw(&self) -> ([f64; 2], f64) { ([self.tail() - 0.3, 0.0], self.ro * 0.62) }
    /// Podloga nad zeza.
    pub fn floor(&self) -> f64 { -0.55 * self.r }
}

/// Czy punkt lezy w wielokacie.
pub fn inside(p: &[[f64; 2]], x: f64, z: f64) -> bool {
    let mut odd = false;
    let mut j = p.len() - 1;
    for i in 0..p.len() {
        if (p[i][1] > z) != (p[j][1] > z) && x < (p[j][0] - p[i][0]) * (z - p[i][1]) / (p[j][1] - p[i][1]) + p[i][0] { odd = !odd }
        j = i;
    }
    odd
}
