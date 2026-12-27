//! Dzwiek liczony na biezaco z proby: bez nagran i bez zaleznosci od przegladarki. Strona albo karta dzwiekowa tylko odbiera probki.

use crate::{model::{order::State, trial::*, KNOT}, screens::trial::View};
use std::f32::consts::TAU;

/// Probki na sekunde.
pub const RATE: f32 = 32000.0;

/// Pojedyncze odglosy.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind { Clunk, Whoosh, Splash, Boom, Groan, Crack, Alarm, Ping }

/// Filtr pasmowy: `low` i `band` to jego stan.
#[derive(Clone, Copy, Default)]
struct Band { low: f32, band: f32 }
impl Band {
    fn run(&mut self, x: f32, hz: f32, damp: f32) -> f32 {
        let f = 2.0 * (std::f32::consts::PI * hz.min(RATE / 7.0) / RATE).sin();
        self.low += f * self.band;
        self.band += f * (x - self.low - damp * self.band);
        self.band
    }
}
#[derive(Clone, Copy)]
struct Voice { kind: Kind, age: f32, gain: f32, tone: f32, phase: f32, a: Band, b: Band }

/// Glosnosc odglosow ciaglych, 0-1.
#[derive(Clone, Copy, Default, Debug)]
pub struct Mix {
    /// Fale na powierzchni i szum glebiny.
    pub sea: f32,
    pub deep: f32,
    /// Maszynownia, woda przy kadlubie i wrzenie za sruba.
    pub engine: f32,
    pub flow: f32,
    pub froth: f32,
    /// Powietrze w balascie, woda z przecieku i silnik rakiety.
    pub air: f32,
    pub leak: f32,
    pub burn: f32,
}
impl Mix {
    fn list(&mut self) -> [&mut f32; 8] { [&mut self.sea, &mut self.deep, &mut self.engine, &mut self.flow, &mut self.froth, &mut self.air, &mut self.leak, &mut self.burn] }
}

pub struct Sound {
    pub on: bool,
    /// Dokad ida glosnosci i gdzie sa teraz.
    pub want: Mix,
    now: Mix,
    /// Obroty sruby na sekunde razy liczba pior.
    beat: f32,
    voices: Vec<Voice>,
    seed: u32,
    time: f32,
    turn: f32,
    slow: [f32; 7],
    bands: [Band; 5],
    /// Ile zdarzen proby juz zabrzmialo, ile celow bylo zrobionych i balast z poprzedniej klatki.
    heard: usize,
    goals: usize,
    last: (f64, f64),
}
impl Default for Sound {
    fn default() -> Self { Sound { on: true, want: Mix::default(), now: Mix::default(), beat: 1.0, voices: vec![], seed: 0x9E37_79B9, time: 0.0, turn: 0.0, slow: [0.0; 7], bands: Default::default(), heard: 0, goals: 0, last: (0.0, 0.0) } }
}
impl Sound {
    fn noise(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        self.seed as f32 / u32::MAX as f32 * 2.0 - 1.0
    }
    pub fn play(&mut self, kind: Kind, gain: f32) {
        // Po przewinieciu czasu zdarzen bywa naraz wiele, a wiecej niz kilka i tak zlewa sie w halas.
        if self.voices.len() >= 8 || self.voices.iter().any(|v| v.kind == kind && v.age < 0.08) { return }
        let tone = 1.0 + 0.18 * self.noise();
        self.voices.push(Voice { kind, age: 0.0, gain, tone, phase: 0.0, a: Band::default(), b: Band::default() });
    }
    pub fn quiet(&self) -> bool { self.voices.is_empty() && { let mut m = self.now; m.list().iter().all(|q| **q < 1e-3) } }

    /// Co teraz slychac. Bez proby na ekranie wszystko cichnie.
    pub fn listen(&mut self, view: Option<&View>) {
        self.want = Mix::default();
        let Some(v) = view else { return };
        let t = &v.t;
        // Nowa proba zaczyna sie od zera zdarzen.
        if t.events.len() < self.heard || t.time < self.last.0 { (self.heard, self.goals, self.last) = (0, 0, (t.time, t.trapped)) }
        let fresh = self.heard..t.events.len();
        self.heard = t.events.len();
        for &(at, e) in &t.events[fresh] {
            if t.time - at > 3.0 { continue }
            match e {
                Event::Open(_) => self.play(Kind::Clunk, 0.5),
                Event::Fired(_) => self.play(Kind::Whoosh, 0.8),
                Event::Broached(_) => self.play(Kind::Splash, 0.6),
                Event::Ignited(_) => self.play(Kind::Boom, 0.7),
                Event::Ended(_, Fate::Flew) => {}
                Event::Ended(..) => self.play(Kind::Splash, 0.7),
                Event::Creak => self.play(Kind::Groan, 0.7),
                Event::Leak(_) => { self.play(Kind::Crack, 0.6); self.play(Kind::Alarm, 0.4) }
                Event::Crushed(_) => { self.play(Kind::Crack, 0.9); self.play(Kind::Boom, 1.0) }
                Event::Bottom => self.play(Kind::Boom, 0.6),
                Event::Stuck => { self.play(Kind::Clunk, 0.6); self.play(Kind::Groan, 0.5) }
                Event::Cracked => { self.play(Kind::Crack, 0.9); self.play(Kind::Splash, 0.5) }
                Event::Bent => self.play(Kind::Groan, 0.8),
                Event::Trouble(_) => self.play(Kind::Alarm, 0.5),
                _ => {}
            }
        }
        let goals = v.run.as_ref().map_or(0, |r| r.goals.iter().filter(|g| State::done(g)).count());
        if goals > self.goals { self.play(Kind::Ping, 0.5) }
        self.goals = goals;
        let span = t.time - self.last.0;
        let air = if span > 0.0 { (t.trapped - self.last.1) / span } else { 0.0 };
        self.last = (t.time, t.trapped);
        // Pauza i karta z wynikiem zatrzymuja probe, wiec zostaje tylko cichy szum wody.
        let still = v.paused || v.card.is_some();
        let under = (t.depth - t.sheet.outer / 2.0).max(0.0) as f32;
        let (wave, near) = (t.swell().height as f32, (-under / 18.0).exp());
        self.want.sea = near * (0.25 + 0.12 * wave).min(0.9);
        self.want.deep = (0.25 + under / 300.0).min(0.7) * (1.0 - 0.6 * near);
        if still { self.want.sea *= 0.5; self.want.deep *= 0.5; return }
        let kn = (t.v / KNOT) as f32;
        let parts = t.noise();
        // Odglosy maszyn sa w decybelach; gra ma je oddac jako cicho albo glosno, nie jeden do jednego.
        let loud = |i: usize| ((parts[i].1 as f32 - 60.0) / 60.0).clamp(0.0, 1.0);
        self.want.engine = 0.15 + 0.6 * loud(1).max(loud(0));
        self.want.flow = (kn / 30.0).min(1.0) * 0.6;
        self.want.froth = if kn > 1.0 { ((parts[3].1 - parts[1].1.max(parts[2].1)) as f32 / 20.0).clamp(0.0, 0.8) } else { 0.0 };
        self.beat = 0.6 + kn * 0.28;
        self.want.air = ((air.abs() as f32) / 25.0).sqrt().min(0.8) * if air.abs() > 0.5 { 1.0 } else { 0.0 };
        self.want.leak = ((0..t.holds.len()).map(|i| t.leak(i)).sum::<f64>() as f32 * 8.0).sqrt().min(0.8);
        self.want.burn = t.flights.iter().enumerate().filter(|(_, f)| matches!(f.phase, Phase::Burn { .. })).map(|(i, f)| if v.chase == Some(i) { 0.55 } else { 0.9 / (1.0 + (f.y.max(0.0) as f32) / 350.0) }).fold(0.0, f32::max);
    }

    /// Nastepne probki, od -1 do 1.
    pub fn fill(&mut self, out: &mut [f32]) {
        if !self.on { self.voices.clear() }
        for o in out.iter_mut() { *o = self.next() }
    }
    fn next(&mut self) -> f32 {
        let dt = 1.0 / RATE;
        self.time = (self.time + dt) % 3600.0;
        let mut want = if self.on { self.want } else { Mix::default() };
        for (n, w) in self.now.list().into_iter().zip(want.list()) { *n += (*w - *n) * dt * 5.0 }
        let m = self.now;
        self.turn = (self.turn + self.beat * dt) % 1.0;
        let (a, b) = (self.noise(), self.noise());
        let [brown, low, hiss, mid, sea, spray, floor] = &mut self.slow;
        *brown = *brown * 0.9975 + a * 0.05;
        // Ponizej 60 Hz glosniki i tak milcza, wiec najnizszy pomruk jest odciety.
        *floor += (*brown - *floor) * 0.012;
        *low += (*brown - *floor - *low) * 0.03;
        *mid += (b - *mid) * 0.12;
        *hiss += (a - *hiss) * 0.5;
        *sea += (*mid - *sea) * 0.25;
        *spray += (*hiss - *spray) * 0.3;
        let (brown, low, hiss, mid, sea, spray) = (*brown - *floor, *low, *hiss, *mid, *sea, *spray);
        let time = self.time;
        // Fale nachodza na siebie w dwoch roznych rytmach.
        let roll = 0.55 + 0.3 * (time * TAU / 6.3).sin() + 0.15 * (time * TAU / 2.9 + 1.0).sin();
        let blade = (0.5 + 0.5 * (self.turn * TAU).cos()).powi(3);
        let hum = (time * TAU * 50.0).sin() * 0.5 + (time * TAU * 100.0).sin() * 0.3 + (time * TAU * 148.0).sin() * 0.16 + (time * TAU * 297.0).sin() * 0.05;
        let mut s = 2.0 * m.sea * roll * (sea * 1.1 + spray * 0.12)
            + 0.55 * m.deep * (low * 0.5 + brown * 0.12)
            + 2.4 * m.engine * (hum * 0.10 + self.bands[0].run(mid, 230.0, 0.25) * 0.05)
            + 2.0 * m.flow * (mid * 0.25 + brown * 0.15) * (0.75 + 0.25 * blade)
            + 1.7 * m.froth * (self.bands[1].run(hiss, 2100.0, 0.7) * 0.5) * (0.25 + blade)
            + 2.3 * m.air * (self.bands[2].run(a, 900.0, 0.8) * 0.45 + mid * 0.3)
            + 1.6 * m.leak * (self.bands[3].run(b, 1500.0, 0.9) * 0.4 + mid * 0.35)
            + 1.3 * m.burn * (brown * 1.3 + mid * 1.1 + self.bands[4].run(a, 320.0, 0.6) * 0.3);
        let mut voices = std::mem::take(&mut self.voices);
        for v in &mut voices { let n = self.noise(); s += v.gain * v.next(n); v.age += dt }
        voices.retain(|v| v.age < v.kind.len());
        self.voices = voices;
        (s * 0.7).tanh()
    }
}
impl Kind {
    pub const ALL: [Kind; 8] = [Kind::Clunk, Kind::Whoosh, Kind::Splash, Kind::Boom, Kind::Groan, Kind::Crack, Kind::Alarm, Kind::Ping];
    /// Ile sekund trwa.
    pub fn len(self) -> f32 { match self { Kind::Clunk => 0.6, Kind::Whoosh => 2.2, Kind::Splash => 2.0, Kind::Boom => 3.0, Kind::Groan => 1.8, Kind::Crack => 2.0, Kind::Alarm => 1.6, Kind::Ping => 3.0 } }
}
impl Voice {
    fn next(&mut self, n: f32) -> f32 {
        let (t, k) = (self.age, self.tone);
        let sine = |hz: f32| (t * hz * TAU).sin();
        let rise = |over: f32| (t / over).min(1.0);
        // Kazdy odglos na koncu dochodzi do zera, zeby nie trzasnal.
        let tail = ((self.kind.len() - t) / 0.1).clamp(0.0, 1.0);
        tail * match self.kind {
            Kind::Clunk => sine(92.0 * k) * (-t / 0.09).exp() * rise(0.002) + self.a.run(n, 700.0 * k, 0.3) * (-t / 0.03).exp() * 0.6,
            Kind::Whoosh => self.a.run(n, (250.0 + 900.0 * t) * k, 0.7) * rise(0.06) * (-t / 0.6).exp() * 0.8 + sine(46.0) * rise(0.01) * (-t / 0.22).exp(),
            Kind::Splash => self.a.run(n, (2200.0 * (-t / 0.8).exp() + 450.0) * k, 0.8) * rise(0.03) * (-t / 0.55).exp() * 0.7,
            Kind::Boom => (self.a.run(n, 130.0 * k, 0.5) * 0.9 + sine(38.0 * k) * 0.6) * rise(0.012) * (-t / 0.7).exp(),
            Kind::Groan => {
                // Stal trze o stal: nierowny ton pobudza dwa rezonanse kadluba.
                self.phase = (self.phase + (58.0 - 14.0 * t + 6.0 * (t * 17.0).sin()) * k / RATE) % 1.0;
                let saw = self.phase * 2.0 - 1.0 + 0.2 * n;
                (self.a.run(saw, 240.0 * k, 0.12) * 0.28 + self.b.run(saw, 610.0 * k, 0.1) * 0.12) * rise(0.18) * (-(t - 0.5).max(0.0) / 0.4).exp()
            }
            Kind::Crack => {
                // Kilka pekniec, coraz rzadziej.
                let hit = if n.abs() > 1.0 - 0.0025 * (-t / 0.35).exp() { n.signum() * 7.0 } else { 0.0 };
                self.a.run(hit, 1300.0 * k, 0.35) * 0.9 + self.b.run(n, 110.0, 0.5) * (-t / 0.4).exp() * rise(0.01) * 0.7
            }
            Kind::Alarm => { let hz = if (t * 2.5) % 1.0 < 0.5 { 620.0 } else { 495.0 }; self.phase = (self.phase + hz / RATE) % 1.0; ((self.phase * TAU).sin() * 1.6).tanh() * 0.35 * rise(0.02) }
            Kind::Ping => { let one = |t: f32| if t > 0.0 { (t * 1150.0 * TAU).sin() * (t / 0.006).min(1.0) * (-t / 0.42).exp() } else { 0.0 }; (one(t) + 0.3 * one(t - 0.55)) * 0.45 }
        }
    }
}
