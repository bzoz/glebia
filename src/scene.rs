//! Swiat z czastek pod proba: maska okretu i rakiet, zrodla gazu i wody, okno jadace za okretem.
//! Czastki tylko pokazuja to, co policzyl model; niczego w nim nie zmieniaja.

use crate::art::{blackout, shake, Artist, Dent, Missile, Mood, Pose, COLLAPSE};
use crate::draw::Eye;
use crate::model::{trial::*, *};
use crate::shape::{Shape, WALL};
use silnik::{Blast, Burst, Light, Matter, Mote, Setup, Size, Solid, Source, View, World};

/// Ile metrow powietrza widac nad morzem, gdy okret jest plytko, i ile wody najmniej pod oknem nad okretem.
const SKY: f64 = 62.0;
const OVER: f64 = 82.0;

pub struct Scene {
    world: World,
    artist: Artist,
    /// Kazda pokrywa otwiera sie i zamyka plynnie.
    lids: Vec<f32>,
    pub setup: Setup,
    size: Size,
    solids: Vec<Solid>,
    /// Okno w oczkach: lewy gorny rog w ukladzie swiata (x w prawo, y w dol od lustra).
    corner: [i64; 2],
    /// Ile metrow okret przeplynal i zszedl bez okna: przy szybkim ruchu jedzie samo tlo.
    gone: [f64; 2],
    /// Czas proby po poprzedniej klatce; gdy skoczyl, swiat rodzi sie od nowa.
    clock: f64,
    /// Czy okno poprzednio lecialo za rakieta i o ile metrow jest przez to z boku okretu.
    chased: bool,
    side: f64,
    /// Poprzednie polozenie okretu i rakiet, z ktorego wynika predkosc scian.
    last: Option<([f64; 2], f64)>,
    rockets: Vec<[f64; 2]>,
    seen: usize,
    wet: Vec<f64>,
    spin: f32,
}

/// Najszybszy ruch okretu przez wode swiata [m/s].
pub const CRUISE: f64 = 7.0;

/// Ile sekund minelo od zgniecenia.
fn age(t: &Trial) -> Option<f64> { t.crushed.and(t.lost).map(|l| (t.time - l.time).max(0.0)) }

/// Od ktorej glebokosci zaczyna sie okno swiata.
fn roof(depth: f64) -> f64 { (-SKY).max(depth - OVER) }
/// Czy w oknie widac lustro wody. Wtedy pionowego ruchu nie da sie oddac tlu.
pub fn shallow(depth: f64) -> bool { depth < OVER + 4.0 }

/// Gorna krawedz okna, gdy leci za rakieta: rusza plynnie, dopiero gdy rakieta zbliza sie do starej krawedzi,
/// i zostawia pod nia coraz wiecej miejsca na slup dymu. Druga liczba mowi, na ile kamera jest juz przy rakiecie.
fn rise(size: Size, depth: f64, chase: Option<f64>) -> (f64, f64) {
    let (old, h) = (roof(depth), (size.h as f32 * size.cell) as f64);
    let Some(y) = chase else { return (old, 0.0) };
    let from = (-old - 27.0).max(5.0);
    let part = |over: f64| ((y - from) / over).clamp(0.0, 1.0);
    (old.min(-(y + 27.0 + (0.4 * h - 27.0) * part(65.0))), part(150.0))
}

/// Kamera miesci sie w oknie: srodek pionu, wysokosc.
pub fn frame(size: Size, depth: f64, chase: Option<f64>, mid: f64, high: f64, aspect: f64) -> (f64, f64) {
    let (w, h) = ((size.w as f32 * size.cell) as f64, (size.h as f32 * size.cell) as f64);
    let high = high.min(h - 1.0).min((w - 8.0) / aspect);
    let top = rise(size, depth, chase).0 + 0.5;
    (mid.clamp(top + high / 2.0, (top + h - 1.0 - high / 2.0).max(top + high / 2.0)), high)
}

impl Scene {
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue, setup: Setup) -> Scene {
        let size = setup.size;
        let n = (size.w * size.h) as usize;
        let artist = Artist::new(device, queue, size.w * 2, size.h * 2);
        let mut world = World::with(device, queue, setup);
        // Plaski kadlub bylby tlokiem, wiec woda przeplywa na jego druga strone, jak naprawde wzdluz burt.
        world.set_flow_around(0, 0.2);
        Scene { world, artist, lids: vec![], setup, size, solids: vec![Solid::default(); n], corner: [0; 2], gone: [0.0; 2], clock: 0.0, chased: false, side: 0.0, last: None, rockets: vec![], seen: 0, wet: vec![], spin: 0.0 }
    }
    pub fn stats(&self) -> silnik::Stats { self.world.stats() }

    /// Okret w metrach okna.
    fn eye(&self, t: &Trial) -> Eye {
        let c = self.size.cell as f64;
        Eye { at: [(-t.x - self.gone[0] - self.corner[0] as f64 * c) as f32, (t.depth - self.gone[1] - self.corner[1] as f64 * c) as f32], k: 1.0, tilt: t.angle() as f32 }
    }
    fn missile(&self, f: &Flight) -> Eye {
        let c = self.size.cell as f64;
        Eye { at: [(-f.x - self.gone[0] - self.corner[0] as f64 * c) as f32, (-f.y - self.gone[1] - self.corner[1] as f64 * c) as f32], k: 1.0, tilt: -f.tilt as f32 }
    }

    /// Jedna klatka: `dt` to czas proby, ktory wlasnie minal.
    pub fn step(&mut self, t: &Trial, shape: &Shape, chase: Option<usize>, dt: f64, real: f64) {
        let c = self.size.cell as f64;
        let (w, h) = (self.size.w as i64, self.size.h as i64);
        let mid = (shape.nose() + shape.tail()) / 2.0;
        // Swiat nie przyspiesza razem z czasem proby, wiec sciany moga sie poruszac szybciej niz naprawde.
        let step = dt.min(real);
        // W plaskim swiecie szybki kadlub pcha przed soba wal wody, wiec nadmiar drogi przejmuje tlo.
        if let (Some((p, _)), true) = (self.last, step > 0.0) {
            let way = [-t.x - self.gone[0] - p[0], t.depth - self.gone[1] - p[1]];
            let mut over = way.map(|w| w - w.clamp(-CRUISE * step, CRUISE * step));
            if shallow(t.depth) || chase.is_some() { over[1] = 0.0 }
            for i in 0..2 { self.gone[i] += over[i] }
            self.world.sail(over.map(|x| x as f32));
        }
        // Okno stoi, dopoki okret nie odjedzie o cale oczko.
        let fly = chase.and_then(|i| t.flights.get(i));
        let (top, near) = rise(self.size, t.depth, fly.map(|f| f.y));
        self.side = fly.map_or(0.0, |f| (-f.x + t.x + mid) * near);
        let aim = |gone: [f64; 2]| [((-t.x - gone[0] - mid + self.side) / c).round() as i64 - w / 2, ((top - gone[1]) / c).round() as i64];
        let mut want = aim(self.gone);
        // Nad woda szybki lot przejmuje tlo, tak samo jak szybki rejs.
        if fly.is_some() && top + h as f64 * c < -8.0 {
            let most = (40.0 * step / c).ceil() as i64;
            let over = [0, 1].map(|i| { let d = want[i] - self.corner[i]; (d - d.clamp(-most, most)) as f64 * c });
            for i in 0..2 { self.gone[i] += over[i] }
            self.world.sail(over.map(|x| x as f32));
            want = aim(self.gone);
        }
        let at = [-t.x - self.gone[0], t.depth - self.gone[1]];
        let jump = (t.time - self.clock - dt).abs() > 0.5;
        self.clock = t.time;
        let fresh = self.last.is_none() || jump || self.chased && fly.is_none() || t.events.len() < self.seen || (0..2).any(|i| (want[i] - self.corner[i]).abs() > 24) || self.wet.len() != t.holds.len();
        self.chased = fly.is_some();
        let by = [want[0] - self.corner[0], want[1] - self.corner[1]];
        self.corner = want;
        self.world.set_sea(silnik::Sea { level: (-want[1] as f64 * c - self.gone[1]) as f32, waves: t.sea.wave.height as f32, swell: (t.swell().height / t.sea.wave.height.max(0.01)) as f32, wind: 4.0, night: 0.6 });

        let v = match self.last { Some((p, _)) if !fresh && step > 0.0 => [0, 1].map(|i| ((at[i] - p[i]) / step).clamp(-12.0, 12.0) as f32), _ => [0.0; 2] };
        let turn = match self.last { Some((_, a)) if !fresh && step > 0.0 => ((t.angle() - a) / step).clamp(-0.5, 0.5) as f32, _ => 0.0 };
        self.last = Some((at, t.angle()));
        if fresh || step > 0.0 { self.mask(t, shape, v, turn, step) }
        if fresh {
            self.world.reset(None);
            self.seen = t.events.len();
            self.wet = t.holds.iter().map(|q| q.water).collect();
        } else if by != [0, 0] { self.world.shift([by[0] as i32, by[1] as i32]) }
        self.paint(t, shape, step);
        // Swiat zrobiony w czasie pauzy potrzebuje jednego kroku, zeby bylo co pokazac.
        if step <= 0.0 { if fresh { self.world.step(1.0 / 60.0) } return }
        self.events(t, shape);
        self.sources(t, shape, dt, step);
        self.world.step(step as f32);
    }

    fn mask(&mut self, t: &Trial, q: &Shape, v: [f32; 2], turn: f32, step: f64) {
        let (w, h, c) = (self.size.w as i32, self.size.h as i32, self.size.cell);
        self.solids.fill(Solid::default());
        let wall = WALL.max(2.0 * c as f64);
        if t.sea.ice > 0.0 {
            // Lod stoi w miejscu; okret malowany pozniej jest na wierzchu.
            let shift = [self.gone[0] + self.corner[0] as f64 * c as f64, self.gone[1] + self.corner[1] as f64 * c as f64];
            for x in 0..w {
                let Some([a, b]) = t.floe(-((x as f64 + 0.5) * c as f64 + shift[0])) else { continue };
                let (a, b) = (((a - shift[1]) / c as f64).round() as i32, ((b - shift[1]) / c as f64).round() as i32);
                for y in a.max(0)..b.max(a + 2).min(h) { self.solids[(y * w + x) as usize] = Solid::ice() }
            }
        }
        let e = self.eye(t);
        // Rogi okretu wyznaczaja prostokat, ktory trzeba przejrzec.
        let (hi, lo) = (q.ro + q.sail_high.max(q.hump).max(q.ro * 0.3) + 1.0, -q.ro * 1.3 - 1.0);
        let corners = [[q.nose(), hi], [q.nose(), lo], [q.tail() - 1.0, hi], [q.tail() - 1.0, lo]].map(|p| e.to(p[0], p[1]));
        let span = |i: usize, top: i32| {
            let (a, b) = corners.iter().fold((f32::MAX, f32::MIN), |a, p| (a.0.min(p[i]), a.1.max(p[i])));
            ((a / c).floor().max(0.0) as i32, ((b / c).ceil() as i32).clamp(0, top))
        };
        let ((x0, x1), (y0, y1)) = (span(0, w), span(1, h));
        let deck = q.ro + q.hump;
        let (tw, tl) = (t.sheet.tube[0], t.sheet.tube[1]);
        let mouth = |i: usize| match t.tubes[i] { TubeState::Ready | TubeState::Dead => false, TubeState::Busy { left, .. } => left < 3.0, TubeState::Empty { .. } => true };
        let dents = age(t).map_or(vec![], |a| Dent::all(&t.sheet, q, 1.0, t.crushed, a));
        let before = age(t).map_or(vec![], |a| Dent::all(&t.sheet, q, 1.0, t.crushed, a - step));
        let left = |list: &[Dent], x: f64, up: bool| list.iter().find(|d| d.holds(x)).map(|d| d.left(x, up));
        let kind = |x: f64, z: f64| -> i16 {
            // Zgnieciony przedzial jest pelny: blachy, woda i to, co miedzy nimi.
            if let Some(k) = left(&dents, x, z > 0.0) {
                let edge = if z > 0.0 { q.top(x) } else { -q.bottom(x) } * k;
                return if z.abs() < edge { silnik::FRAME } else { silnik::OPEN };
            }
            for (i, at) in t.sheet.tubes.iter().enumerate() {
                let d = (x - at).abs();
                if d < tw / 2.0 + wall && z < deck && z > deck - tl - wall {
                    if d >= tw / 2.0 || z < deck - tl { return silnik::STEEL }
                    if mouth(i) {
                        // Rakieta czeka w otwartej rurze.
                        if matches!(t.tubes[i], TubeState::Busy { .. }) && z < deck - 1.0 { return silnik::ROCKET }
                        return silnik::OPEN;
                    }
                    return if z > deck - wall { silnik::STEEL } else { silnik::INTERIOR };
                }
            }
            if q.inside(x, z) {
                let s = q.strong(x);
                if z.abs() < s {
                    let edge = (s - z.abs()).min(q.half + q.r * 0.5 - x.abs());
                    if edge < wall { return silnik::STEEL }
                    if t.sheet.rooms.iter().any(|r| (x - r.bow).abs() < wall / 2.0 || (x - r.stern).abs() < wall / 2.0) { return silnik::STEEL }
                    return silnik::INTERIOR;
                }
                return silnik::FRAME;
            }
            // Kiosk i stery sa waskie: w plaskim swiecie bylyby tamami, wiec woda je mija, a widac sam obraz.
            silnik::OPEN
        };
        for y in y0..y1 {
            for x in x0..x1 {
                let p = [(x as f32 + 0.5) * c, (y as f32 + 0.5) * c];
                let [lx, lz] = e.from(p);
                let m = kind(lx, lz);
                if m != silnik::OPEN {
                    // Kat rosnie dziobem w dol, a dziob jest po lewej.
                    let r = [p[0] - e.at[0], p[1] - e.at[1]];
                    // Sciany zgniatanego przedzialu ida ku osi.
                    let sink = match left(&dents, lx, lz > 0.0) {
                        Some(k) if step > 0.0 => (lz * (left(&before, lx, lz > 0.0).unwrap_or(1.0) / k.max(0.05) - 1.0) / step).clamp(-12.0, 12.0) as f32,
                        _ => 0.0,
                    };
                    self.solids[(y * w + x) as usize] = Solid::new(m, 0, [v[0] + turn * r[1], v[1] - turn * r[0] + sink]);
                }
            }
        }
        // Rakiety w drodze.
        let (d, long) = (t.sheet.rocket.diameter, t.sheet.rocket.length);
        self.rockets.resize(t.flights.len(), [f64::NAN; 2]);
        for (i, f) in t.flights.iter().enumerate() {
            let now = [-f.x - self.gone[0], -f.y - self.gone[1]];
            let was = std::mem::replace(&mut self.rockets[i], now);
            if matches!(f.phase, Phase::Done(Fate::Flew | Fate::Broke | Fate::Ice)) { continue }
            let e = self.missile(f);
            if e.at[1] < -20.0 { continue }
            let v = if was[0].is_nan() || step <= 0.0 { [0.0; 2] } else { [0, 1].map(|k| ((now[k] - was[k]) / step).clamp(-60.0, 60.0) as f32) };
            let r = (long / 2.0 + d) as f32;
            let (x0, x1) = (((e.at[0] - r) / c).max(0.0) as i32, (((e.at[0] + r) / c) as i32 + 1).clamp(0, w));
            let (y0, y1) = (((e.at[1] - r) / c).max(0.0) as i32, (((e.at[1] + r) / c) as i32 + 1).clamp(0, h));
            for y in y0..y1 {
                for x in x0..x1 {
                    let [lx, lz] = e.from([(x as f32 + 0.5) * c, (y as f32 + 0.5) * c]);
                    // Zaokraglony wierzcholek.
                    let nose = ((lz - (long / 2.0 - d)) / d).clamp(0.0, 1.0);
                    if lz.abs() < long / 2.0 && lx.abs() < d / 2.0 * (1.0 - nose * nose).sqrt().max(0.05) { self.solids[(y * w + x) as usize] = Solid::new(silnik::ROCKET, 1 + (i % 14) as i16, v) }
                }
            }
        }
        self.world.set_solids(&self.solids);
    }

    fn events(&mut self, t: &Trial, q: &Shape) {
        let e = self.eye(t);
        for (_, what) in &t.events[self.seen.min(t.events.len())..] {
            match *what {
                Event::Open(i) => self.world.burst(Burst { at: e.to(t.sheet.tubes[i], q.ro + q.hump + 0.3), half: [t.sheet.tube[0] as f32 * 0.6, 0.2], what: Mote::Bubble, count: 60, v: [0.0, -1.0], spread: 1.0 }),
                Event::Ended(i, Fate::Broke) => self.world.blast(Blast { at: e.to(t.sheet.tubes[i], q.ro + q.hump), r: 1.0, bar: 15.0, debris: 160, sparks: 300 }),
                Event::Ignited(i) => if let Some(f) = t.flights.iter().rev().find(|f| f.tube == i) {
                    let e = self.missile(f);
                    self.world.burst(Burst { at: e.to(0.0, -t.sheet.rocket.length / 2.0), half: [0.6, 0.3], what: Mote::Spark, count: 220, v: [0.0, 25.0], spread: 18.0 });
                },
                Event::Ended(i, Fate::Ice) => if let Some(f) = t.flights.iter().rev().find(|f| f.tube == i) { self.world.blast(Blast { at: self.missile(f).to(0.0, t.sheet.rocket.length / 2.0), r: 1.0, bar: 6.0, debris: 160, sparks: 60 }) },
                // Kiosk rozrzuca kawalki lodu.
                Event::Cracked => for k in 0..5 {
                    let at = e.to(q.sail + (k as f64 - 2.0) * q.sail_long * 0.35, q.ro + q.sail_high + 0.8);
                    self.world.burst(Burst { at, half: [1.6, 0.5], what: Mote::Debris, count: 70, v: [(2.0 - k as f32) * 1.5, -7.0], spread: 4.0 });
                    self.world.burst(Burst { at, half: [1.6, 0.4], what: Mote::Drop, count: 60, v: [0.0, -8.0], spread: 4.0 });
                },
                _ => {}
            }
        }
        self.seen = t.events.len();
    }

    /// Zgniecenie: odlamki i babel przy pierwszym pekaniu, blysk, gdy sciany sie spotkaja, a potem powietrze z gasnacych przedzialow.
    fn ruin(&mut self, t: &Trial, q: &Shape, dt: f64, step: f64) {
        let e = self.eye(t);
        let Some((i, a)) = t.crushed.zip(age(t)) else { return self.leaks(t, q) };
        for d in Dent::all(&t.sheet, q, 1.0, t.crushed, a) { if let Some(a) = t.ruined(d.room) { self.burst(t, q, &d, a, dt, step) } }
        // Gdy w przedziale gasnie swiatlo, ucieka z niego powietrze, az i jego zgniecie.
        for (j, r) in t.sheet.rooms.iter().enumerate() {
            let left = a - blackout(j.abs_diff(i)) - 0.3;
            if t.ruined(j).is_some() || !(0.0..3.0).contains(&left) { continue }
            let x = if j < i { r.stern + 1.0 } else { r.bow - 1.0 };
            self.world.add(Source { at: e.to(x, q.top(x) + 0.5), half: [0.5, 0.3], matter: Matter::Air, rate: (5.0 * (1.0 - left / 3.0) * dt / step) as f32, v: [0.0, -5.0], temp: 15.0 });
            self.world.burst(Burst { at: e.to(x, q.top(x) + 0.4), half: [0.6, 0.2], what: Mote::Bubble, count: 3, v: [0.0, -2.5], spread: 1.0 });
        }
    }
    /// Jeden przedzial, `a` sekund po zgnieceniu.
    fn burst(&mut self, t: &Trial, q: &Shape, d: &Dent, a: f64, dt: f64, step: f64) {
        let (e, i) = (self.eye(t), d.room);
        let Some(r) = t.sheet.rooms.get(i) else { return };
        let (long, mid) = (r.bow - r.stern, (r.bow + r.stern) / 2.0);
        let now = |x: f64| a >= x && a - dt < x;
        let wide = |x: f64| r.stern + long * x;
        let n = (long / 2.5).ceil().max(3.0) as usize;
        let strip = (long / n as f64 / 2.0) as f32;
        for k in 0..n {
            let x = wide((k as f64 + 0.5) / n as f64);
            let away = ((k as f64 + 0.5) / n as f64 * 2.0 - 1.0).abs();
            let (top, low) = (q.top(x) * d.left(x, true), q.bottom(x) * d.left(x, false));
            // Poszycie peka od srodka ku grodziom.
            if now(0.02 + 0.30 * away) {
                for (z, v) in [(top, [0.0, -6.0]), (low, [0.0, 3.0])] {
                    self.world.burst(Burst { at: e.to(x, z), half: [strip, 0.4], what: Mote::Debris, count: 36, v, spread: 5.0 });
                    self.world.burst(Burst { at: e.to(x, z), half: [strip, 0.5], what: Mote::Bubble, count: 60, v: [0.0, -3.0], spread: 4.0 });
                }
            }
            if now(0.45 + 0.20 * away) { self.world.burst(Burst { at: e.to(x, top + 0.4), half: [strip, 0.4], what: Mote::Debris, count: 60, v: [0.0, -20.0], spread: 9.0 }) }
            // Cale powietrze przedzialu wychodzi gora: najpierw duzo, potem strugi z rozdarc.
            let out = if a < 0.35 { 0.0 } else { (long * q.r * 3.5) * (-(a - 0.35) / 0.8).exp() / 0.8 + if k % 2 == 0 { 0.7 * (-a / 9.0).exp() * n as f64 } else { 0.0 } } / n as f64;
            if out > 0.04 { self.world.add(Source { at: e.to(x, top + 0.8), half: [strip * 0.8, 0.5], matter: Matter::Air, rate: (out * dt / step).min(120.0) as f32, v: [0.0, -5.0 - 13.0 * (-(a - 0.35) / 0.9).exp() as f32], temp: 30.0 }) }
            if a > 0.3 && a < 9.0 { self.world.burst(Burst { at: e.to(x, top + 0.5), half: [strip, 0.2], what: Mote::Bubble, count: if a < COLLAPSE as f64 { 14 } else if (a * 20.0) as usize % n == k { 5 } else { 0 }, v: [0.0, -3.0], spread: 1.6 }) }
        }
        if now(0.42) { self.world.blast(Blast { at: e.to(mid, 0.0), r: 1.3, bar: 9.0, debris: 90, sparks: 320 }) }
    }
    /// Przed zgnieceniem: krople ze strumieni przy grodziach.
    fn leaks(&mut self, t: &Trial, q: &Shape) {
        let strain = t.depth / t.sheet.crush;
        let Some(d) = Dent::of(&t.sheet, q, strain, None, 0.0).filter(|_| strain > 0.9) else { return };
        let e = self.eye(t);
        let hard = ((strain - 0.9) / 0.1).clamp(0.0, 1.0);
        for (x, way) in [(d.bow - 0.7, 1.0), (d.stern + 0.7, -1.0)] {
            self.world.burst(Burst { at: e.to(x, q.r * 0.2), half: [0.2, q.r as f32 * 0.5], what: Mote::Drop, count: 1 + (2.0 * hard) as u32, v: [way * (4.0 + 5.0 * hard) as f32, -1.0], spread: 1.5 });
        }
    }

    fn sources(&mut self, t: &Trial, q: &Shape, dt: f64, step: f64) {
        let e = self.eye(t);
        self.ruin(t, q, dt, step);
        let thick = q.ro * 1.6;
        // Balast: m3/s na metr grubosci przekroju, po polowie na dziobie i rufie.
        let tanks = [q.half + q.bow * 0.35, -q.half - q.stern * 0.2];
        for x in tanks {
            let mut gas = |z: f64, rate: f64, v: [f32; 2], m: Matter| if rate > 0.01 { self.world.add(Source { at: e.to(x, z), half: [1.4, 0.3], matter: m, rate: rate as f32, v, temp: 12.0 }) };
            // Odpowietrzniki sa waskie, wiec w przekroju strumien jest gestszy niz srednia po szerokosci.
            gas(q.top(x) + 0.7, t.vented / thick / 2.0 * 2.5, [0.0, -6.0], Matter::Air);
            gas(q.bottom(x) - 0.7, t.spilled / thick / 2.0, [0.0, 2.0], Matter::Air);
        }
        if t.vented > 0.0 && t.depth < q.ro + 1.5 {
            for x in tanks { self.world.burst(Burst { at: e.to(x, q.top(x) + 0.5), half: [1.0, 0.2], what: Mote::Drop, count: 5, v: [0.0, -9.0], spread: 2.5 }) }
        }
        if t.blown > 0.0 && t.flooded() > 0.01 {
            for x in tanks {
                let at = e.to(x, q.bottom(x) - 0.5);
                self.world.burst(Burst { at, half: [1.6, 0.2], what: Mote::Bubble, count: 10, v: [0.0, 4.0], spread: 1.5 });
                self.world.add(Source { at, half: [1.6, 0.3], matter: Matter::Air, rate: (t.blown / thick / 2.0 * 0.25).max(0.4) as f32, v: [0.0, 5.0], temp: 5.0 });
            }
        }
        // Woda w przedzialach: tyle, ile przybylo w modelu.
        for (i, r) in t.sheet.rooms.iter().enumerate() {
            let more = t.holds[i].water - self.wet[i];
            self.wet[i] = t.holds[i].water;
            if more <= 0.0 || Some(i) == t.crushed { continue }
            let (long, high) = (r.bow - r.stern - 1.0, 2.0 * q.r - 1.0);
            let full = 0.6 * t.sheet.area * (r.bow - r.stern) * RHO;
            let rate = (more / full * long * high / step).min(40.0);
            // Strumien wpada z gory, od strony sciany.
            self.world.add(Source { at: e.to((r.bow + r.stern) / 2.0, q.r * 0.72), half: [0.4, 0.3], matter: Matter::Water, rate: rate as f32, v: [2.0, 9.0], temp: 8.0 });
        }
        // Gaz wyrzutu i plomien silnika.
        let w = t.sheet.tube[0];
        let hot = t.project.tubes().is_some_and(|q| q.2.launch == Launch::Gas);
        for f in &t.flights {
            let m = self.missile(f);
            if m.at[1] < -40.0 { continue }
            let long = t.sheet.rocket.length;
            let (matter, temp) = if hot { (Matter::Steam, 400.0) } else { (Matter::Air, 15.0) };
            let pace = (dt / step) as f32;
            match f.phase {
                Phase::Tube => self.world.add(Source { at: { let base = q.ro + q.hump - t.sheet.tube[1] + 0.7; e.to(t.sheet.tubes[f.tube], (f.y + t.depth - long / 2.0 - 0.6).max(base)) }, half: [w as f32 * 0.4, 0.4], matter, rate: ((w * f.vy * 1.7) as f32 + 8.0) * pace, v: [0.0; 2], temp }),
                // Reszta gazu wychodzi z rury za rakieta.
                Phase::Water if f.age < 1.6 => self.world.add(Source { at: e.to(t.sheet.tubes[f.tube], q.ro + q.hump - 1.5), half: [w as f32 * 0.4, 0.5], matter, rate: (w * f.muzzle * 1.2 * (1.0 - f.age / 1.6)) as f32, v: [0.0, -6.0], temp }),
                Phase::Burn { .. } => {
                    let at = m.to(0.0, -long / 2.0 - 0.4);
                    let (o, d) = (m.to(0.0, 0.0), m.to(0.0, -1.0));
                    let n = [d[0] - o[0], d[1] - o[1]];
                    let size = t.sheet.rocket.diameter as f32;
                    self.world.add(Source { at, half: [size * 0.5, 0.5], matter: Matter::Fire, rate: 42.0 * size, v: [n[0] * 75.0, n[1] * 75.0 - f.vy as f32 * 0.3], temp: 2700.0 });
                    self.world.burst(Burst { at, half: [size * 0.35, 0.3], what: Mote::Spark, count: 6, v: [n[0] * 45.0, n[1] * 45.0], spread: 9.0 });
                }
                _ => {}
            }
        }
        // Sruba mieci wode i na plytkiej wodzie robi pecherzyki.
        let (at, r) = q.screw();
        self.spin += (t.v * step) as f32;
        if t.v > 2.0 { self.world.burst(Burst { at: e.to(at[0] - 0.4, 0.0), half: [0.2, r as f32 * 0.8], what: Mote::Bubble, count: if t.v > 6.0 { 4 } else { 1 }, v: [1.5, 0.0], spread: 0.6 }) }
    }

    /// Okret i rakiety w teksturach swiata: dwa piksele na oczko.
    fn paint(&mut self, t: &Trial, q: &Shape, step: f64) {
        let k = 2.0 / self.size.cell;
        let pose = |e: Eye| Pose { at: [e.at[0] * k, e.at[1] * k], k, tilt: e.tilt };
        self.lids.resize(t.tubes.len(), 0.0);
        for (l, q) in self.lids.iter_mut().zip(&t.tubes) {
            let goal = match q { TubeState::Ready | TubeState::Dead => 0.0, TubeState::Busy { left, .. } => ((4.0 - left) as f32).clamp(0.0, 1.0), TubeState::Empty { .. } => 1.0 };
            *l += (goal - *l).clamp(-1.0, 1.0) * (step as f32 * 4.0).min(1.0);
        }
        let mood = Mood {
            time: t.time as f32,
            lids: self.lids.clone(),
            loaded: (0..t.tubes.len()).map(|i| !matches!(t.tubes[i], TubeState::Empty { .. }) && t.lift(i).is_none()).collect(),
            power: (0.15 + 0.85 * t.v / t.sheet.speed.max(0.1)) as f32,
            screw: self.spin,
            strain: (t.depth / t.sheet.crush) as f32,
            age: age(t).unwrap_or(0.0) as f32,
            alarm: t.holds.iter().any(|q| q.hole > 0.0),
            crushed: t.crushed.map(|i| i as u32),
        };
        let long = t.sheet.rocket.length;
        let mut shots: Vec<Missile> = t.flights.iter().filter(|f| !matches!(f.phase, Phase::Done(Fate::Flew | Fate::Broke | Fate::Ice))).map(|f| {
            let e = self.missile(f);
            (Eye { at: e.to(0.0, -long / 2.0), ..e }, if matches!(f.phase, Phase::Burn { .. }) { 1.0 } else { 0.0 })
        }).filter(|(e, _)| e.at[1] > -30.0).map(|(e, burning)| Missile { pose: pose(e), burning }).collect();
        // Drzy tylko obraz: maska stoi, zeby nie poruszac wody.
        let jolt = shake(t.time, t.depth / t.sheet.crush, age(t));
        let mut boat = self.eye(t);
        for i in 0..2 { boat.at[i] += jolt[i] as f32 }
        shots.extend((0..t.tubes.len()).filter_map(|i| t.lift(i).map(|z| Missile { pose: pose(Eye { at: boat.to(t.sheet.tubes[i], z), ..boat }), burning: 0.0 })));
        self.artist.flood = t.flooded() as f32;
        let art = self.artist.draw(&t.project, &t.sheet, q, &pose(boat), &mood, &shots);
        self.world.set_art(art);
        // Gesto wiszace lampy dziela sie jasnoscia, zeby kajuty nie byly przepalone.
        let lamps = self.artist.lamps();
        let list: Vec<Light> = lamps.iter().take(60).map(|l| {
            let near = lamps.iter().filter(|q| (q.at[0] - l.at[0]).hypot(q.at[1] - l.at[1]) < 5.0 * k).count() as f32;
            Light { at: [l.at[0] / k, l.at[1] / k], r: 0.35, color: l.color.map(|c| c * (1.3 / near).min(0.8)) }
        }).collect();
        self.world.set_lights(&list);
    }

    /// Rysuje wycinek wokol okretu: `at` to piksel srodka okretu w polu `field`, `cam` srodek i wysokosc widoku w metrach.
    pub fn draw(&mut self, t: &Trial, target: &wgpu::TextureView, format: wgpu::TextureFormat, field: [f32; 4], at: f32, cam: (f64, f64)) {
        let k = field[3] / cam.1 as f32;
        let e = self.eye(t);
        let x0 = e.at[0] + self.side as f32 - (at - field[0]) / k;
        let y0 = (cam.0 - cam.1 / 2.0 - self.gone[1] - self.corner[1] as f64 * self.size.cell as f64) as f32;
        self.world.draw(target, format, &View { rect: [x0, y0, x0 + field[2] / k, y0 + field[3] / k], field, white: 1.0, top: 1.0 });
    }
}
