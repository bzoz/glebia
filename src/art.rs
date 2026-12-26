//! Wyglad okretu i rakiet dla silnika czastek: tlo wnetrza, przod i to, co swieci. Trzy tekstury na caly swiat.
//! Okret powstaje w swoich pikselach (u ku rufie, v w dol), wiec przy ruchu i przechyle nic po nim nie plywa.

use crate::draw::{spots, Eye};
use crate::model::{boat::Sheet, trial::ruin, *};
use crate::shape::{Shape, WALL};
use bytemuck::{Pod, Zeroable};

/// Piksel, w ktorym lezy poczatek ukladu, piksele na metr i przechyl (dziobem w dol).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose { pub at: [f32; 2], pub k: f32, pub tilt: f32 }
/// Rakieta poza rura; `pose.at` to os i dol dyszy.
#[derive(Clone, Copy, Debug)]
pub struct Missile { pub pose: Pose, pub burning: f32 }
#[derive(Clone, Debug, Default)]
pub struct Mood {
    pub time: f32,
    /// Dla kazdej wyrzutni: 0 zamknieta, 1 otwarta.
    pub lids: Vec<f32>,
    pub loaded: Vec<bool>,
    /// Moc reaktora, 0..1.
    pub power: f32,
    /// Kat sruby [rad].
    pub screw: f32,
    pub alarm: bool,
    /// Numer zgniecionego przedzialu, liczony od dziobu.
    pub crushed: Option<u32>,
    /// Naprezenie kadluba: 1 to glebokosc zgniecenia.
    pub strain: f32,
    /// Ile sekund minelo od zgniecenia.
    pub age: f32,
}
/// Lampa we wnetrzu: piksel tekstury i barwa (jasniejsza niz 1 dla mocnych).
#[derive(Clone, Copy, Debug)]
pub struct Lamp { pub at: [f32; 2], pub color: [f32; 3] }

/// Najwiecej zgniatanych przedzialow naraz; tyle miejsca ma art.wgsl.
const DENTS: usize = 12;
/// Ile trwa samo zapadanie sie scian [s].
pub const COLLAPSE: f32 = 1.5;
fn ease(t: f64) -> f64 { let t = t.clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }
/// Gladki szum 0..1 na prostej.
fn sway(t: f64) -> f64 { let (i, f) = (t.floor(), t - t.floor()); let (a, b) = (dice(i as i32), dice(i as i32 + 1)); a + (b - a) * ease(f) }

/// O ile metrow drzy obraz okretu: krotkie szarpniecia od 70% naprezenia, coraz gestsze, i dlugi wstrzas po zgnieceniu.
pub fn shake(time: f64, strain: f64, age: Option<f64>) -> [f64; 2] {
    let most = match age {
        Some(a) => 0.75 * (-1.6 * a).exp(),
        None => {
            let s = ((strain - 0.7) / 0.3).clamp(0.0, 1.0);
            if s <= 0.0 { return [0.0; 2] }
            (0.18 + 0.20 * s) * ease((sway(time * 1.4) - 0.50 + 0.50 * s) * 6.0)
        }
    };
    let n = (time * 26.0) as i32;
    [(dice(n) - 0.5) * most, (dice(n + 911) - 0.5) * 2.0 * most]
}
/// Kiedy gasnie przedzial odlegly o tyle grodzi od zgniecionego [s po zgnieceniu].
pub fn blackout(apart: usize) -> f64 { 0.5 + 0.65 * apart as f64 }

/// Przedzial, ktory zgniata woda: jaka czesc wysokosci zostala w 32 miejscach od rufy do dziobu, u gory i u dolu.
#[derive(Clone, Debug)]
pub struct Dent { pub room: usize, pub stern: f64, pub bow: f64, pub go: f64, top: [f64; 32], low: [f64; 32], sail: [f64; 2] }
impl Dent {
    /// Wszystkie wgniecenia: przed zgnieceniem najslabszy przedzial, potem kolejne w miare pekania grodzi.
    pub fn all(sheet: &Sheet, q: &Shape, strain: f64, crushed: Option<usize>, age: f64) -> Vec<Dent> {
        let Some(c) = crushed else { return Dent::of(sheet, q, strain, None, 0.0).into_iter().collect() };
        (0..sheet.rooms.len()).filter_map(|i| { let a = age - ruin(i.abs_diff(c)); if a < 0.0 { None } else { Dent::of(sheet, q, strain, Some(i), a) } }).take(DENTS).collect()
    }
    pub fn holds(&self, x: f64) -> bool { x > self.stern && x < self.bow }
    /// Przed zgnieceniem ugina sie najslabszy, czyli najdluzszy; potem liczy sie wskazany.
    pub fn of(sheet: &Sheet, q: &Shape, strain: f64, crushed: Option<usize>, age: f64) -> Option<Dent> {
        let long = |i: &usize| { let r = &sheet.rooms[*i]; r.bow - r.stern };
        if crushed.is_none() && strain < 0.75 { return None }
        let room = crushed.or_else(|| (0..sheet.rooms.len()).max_by(|a, b| long(a).total_cmp(&long(b))))?;
        let r = sheet.rooms.get(room)?;
        let (stern, bow) = (r.stern, r.bow);
        let l = (bow - stern).max(0.1);
        // Rury wyrzutni trzymaja kadlub jak slupy.
        let stiff = if sheet.tubes.iter().any(|x| *x > stern && *x < bow) { 0.72 } else { 1.0 };
        let (go, before) = if crushed.is_some() { (ease(age / 1.1).max(0.001), 1.0) } else { (0.0, ((strain - 0.75) / 0.25).clamp(0.0, 1.0)) };
        let deep = |i: usize, seed: f64| {
            let t = i as f64 / 31.0;
            let x = t * l;
            let away = (2.0 * t - 1.0).abs();
            let arch = (std::f64::consts::PI * t).sin().max(0.0).powf(0.45);
            let last = (0.32 + 0.34 * sway(x * 0.62 + seed) + 0.13 * sway(x * 1.9 + seed * 3.0)) * stiff;
            // Zaczyna sie w polowie dlugosci i biegnie do grodzi, a pod koniec blacha jeszcze osiada.
            let part = if crushed.is_some() { let p = ((age - 0.30 * away) / 0.62).clamp(0.0, 1.0); 0.88 * p * p + 0.12 * ease((age - 0.8) / 0.7) } else { 0.0 };
            arch * (last * part).max(0.055 * before * (0.5 + 0.5 * sway(x * 0.5 + seed)))
        };
        let mut top: [f64; 32] = std::array::from_fn(|i| 1.0 - deep(i, 3.0));
        let low = std::array::from_fn(|i| 1.0 - deep(i, 47.0));
        // Kiosk jest sztywny: poszycie pod nim zostaje proste, a on osiada razem z nim.
        let base = [q.sail - q.sail_long * 0.5, q.sail + q.sail_long * 0.5];
        let mut sail = [0.0; 2];
        if base[1] > stern && base[0] < bow {
            let drop = |x: f64| if x <= stern || x >= bow { 0.0 } else {
                let n = 5;
                (0..n).map(|k| { let x = x + (k as f64 - 2.0) * 0.8; let i = ((x - stern) / l * 31.0).clamp(0.0, 31.0) as usize; (1.0 - top[i]) * q.top(x) }).sum::<f64>() / n as f64
            };
            let (a, b) = (drop(base[0]), drop(base[1]));
            let most = 0.21 * q.sail_long;
            sail = [a.min(b + most), b.min(a + most)];
            for (i, v) in top.iter_mut().enumerate() {
                let x = stern + l * i as f64 / 31.0;
                let k = (x - base[0]) / (base[1] - base[0]);
                if i > 0 && i < 31 && k > -0.06 && k < 1.06 { *v = 1.0 - (sail[0] + (sail[1] - sail[0]) * k).max(0.0) / q.top(x).max(0.1) }
            }
        }
        Some(Dent { room, stern, bow, go, top, low, sail })
    }
    /// Jaka czesc wysokosci zostala w tym miejscu.
    pub fn left(&self, x: f64, up: bool) -> f64 {
        if x <= self.stern || x >= self.bow { return 1.0 }
        let t = (x - self.stern) / (self.bow - self.stern) * 31.0;
        let i = (t as usize).min(30);
        let v = if up { &self.top } else { &self.low };
        v[i] + (v[i + 1] - v[i]) * (t - i as f64)
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default)]
struct Inst { ab: [f32; 4], geo: [f32; 4], mat: [f32; 4], pose: [f32; 4], col: [u8; 4], alt: [u8; 4], lit: [u8; 4] }
const LAYOUT: wgpu::VertexBufferLayout = wgpu::VertexBufferLayout {
    array_stride: std::mem::size_of::<Inst>() as u64,
    step_mode: wgpu::VertexStepMode::Instance,
    attributes: &wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4, 2 => Float32x4, 3 => Float32x4, 4 => Unorm8x4, 5 => Unorm8x4, 6 => Unorm8x4],
};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Frame {
    screen: [f32; 2], k: f32, time: f32,
    hull: [f32; 4],
    ends: [f32; 4],
    crush: [[f32; 4]; DENTS],
    ambient: [f32; 4],
    tube: [f32; 4],
    tubes: [[f32; 4]; 6],
    sail: [[f32; 4]; 7],
    fin: [[f32; 4]; 6],
    many: [f32; 4],
    dent: [[f32; 4]; 16 * DENTS],
}

// Rodzaje ksztaltow i materialy z art.wgsl.
const BOX: f32 = 0.0;
const DISC: f32 = 1.0;
const SLAB: f32 = 2.0;
const TRAP: f32 = 3.0;
const ROCKET: f32 = 4.0;
const BALLAST: f32 = 5.0;
const SHELL: f32 = 6.0;
const SAIL: f32 = 7.0;
const FIN: f32 = 8.0;
const HALO: f32 = 10.0;
const JET: f32 = 11.0;

const WHITE: u32 = 0xE8F0E6;
const WARM: u32 = 0xFFD9A0;
const RED: u32 = 0xFF4A38;
const BLUE: u32 = 0x8FD0FF;
const SODIUM: u32 = 0xFFB45E;
const GREEN: u32 = 0x58F08A;
const STEEL: u32 = 0x8295A1;

/// Gorna barwa sciany i lamperia.
const TORPEDO: (u32, u32) = (0x66736F, 0x3C5552);
const CONTROL: (u32, u32) = (0x54656F, 0x2E4553);
const CREW: (u32, u32) = (0x8A7A62, 0x5B4A3A);
const MISSILE: (u32, u32) = (0x4C5A66, 0x33414D);
const REACTOR: (u32, u32) = (0x5B6670, 0x3D4853);
const ENGINE: (u32, u32) = (0x6A6F66, 0x41504A);
const STERN: (u32, u32) = (0x5A6569, 0x37454A);
const BILGE_WALL: (u32, u32) = (0x39454A, 0x2A3438);

fn rgba(c: u32) -> [u8; 4] { [(c >> 16) as u8, (c >> 8) as u8, c as u8, 255] }
fn linear(c: u32) -> [f32; 3] {
    [16, 8, 0].map(|s| { let v = ((c >> s) & 255) as f32 / 255.0; if v < 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) } })
}
/// Ulamek 0..1 zalezny tylko od liczby, zeby wnetrze bylo co klatke takie samo.
fn dice(n: i32) -> f64 { let v = (n as f64 * 12.9898).sin() * 43758.547; v - v.floor() }

/// Pedzel: metry okretu (u ku rufie, v w dol) na prostokaty w calych pikselach.
struct Brush<'a> {
    list: &'a mut Vec<Inst>,
    lamps: &'a mut Vec<Lamp>,
    pose: [f32; 4],
    k: f64,
    /// Swiatlo rozproszone przedzialu i warstwa: 0 przod, 1 tyl.
    lit: [u8; 4],
    layer: f32,
    alarm: bool,
    time: f64,
    /// Czy rzeczy zgniataja sie razem ze scianami, ile pradu ma przedzial i jak bardzo mrugaja lampy.
    squash: bool,
    live: f32,
    flicker: f64,
}
impl Brush<'_> {
    fn px(&self, v: f64) -> f32 { (v * self.k + 1e-4).round() as f32 }
    fn rect(&self, u: f64, v: f64, w: f64, h: f64) -> [f32; 4] {
        let (a, b) = (self.px(u), self.px(v));
        [a, b, self.px(u + w).max(a + 1.0), self.px(v + h).max(b + 1.0)]
    }
    fn push(&mut self, ab: [f32; 4], kind: f32, p: [f32; 2], mat: [f32; 4], col: u32, alt: u32) {
        let mut lit = self.lit;
        lit[3] = (lit[3] as f32 * self.live) as u8;
        // Material 5 i 14 oraz lampy: swiecenie idzie z tego samego pradu.
        let mat = if kind == ROCKET { mat } else { [mat[0], mat[1], mat[2] * self.live, mat[3]] };
        let deep = if self.squash { 2.0 } else { 0.0 };
        self.list.push(Inst { ab, geo: [kind, p[0], p[1], self.layer + deep], mat, pose: self.pose, col: rgba(col), alt: rgba(alt), lit });
    }
    fn fill(&mut self, u: f64, v: f64, w: f64, h: f64, c: u32) { self.push(self.rect(u, v, w, h), BOX, [0.0; 2], [0.0; 4], c, 0) }
    /// Skrzynia z jasna gorna krawedzia.
    fn case(&mut self, u: f64, v: f64, w: f64, h: f64, c: u32) { self.push(self.rect(u, v, w, h), BOX, [0.0; 2], [1.0, 0.0, 0.0, 0.0], c, 0) }
    /// Walec lezacy; `r` to zaokraglenie koncow [m].
    fn lying(&mut self, u: f64, v: f64, w: f64, h: f64, r: f64, c: u32) { self.push(self.rect(u, v, w, h), BOX, [(r * self.k) as f32, 0.0], [2.0, 0.0, 0.0, 0.0], c, 0) }
    fn standing(&mut self, u: f64, v: f64, w: f64, h: f64, r: f64, c: u32) { self.push(self.rect(u, v, w, h), BOX, [(r * self.k) as f32, 0.0], [3.0, 0.0, 0.0, 0.0], c, 0) }
    /// Butla z pasem.
    fn bottle(&mut self, u: f64, v: f64, w: f64, h: f64, c: u32, band: u32) {
        let t = (0.12 * self.k) as f32;
        self.push(self.rect(u, v, w, h), BOX, [(w * 0.45 * self.k) as f32, 0.0], [3.0, t.max(0.6), 0.0, 0.0], c, band)
    }
    fn disc(&mut self, u: f64, v: f64, r: f64, mat: [f32; 4], c: u32, alt: u32) { self.push(self.rect(u - r, v - r, 2.0 * r, 2.0 * r), DISC, [0.0; 2], mat, c, alt) }
    /// Rura z odcinkow poziomych i pionowych, gruba na `w` metrow, najmniej piksel.
    fn pipe(&mut self, pts: &[[f64; 2]], w: f64, c: u32) {
        let t = (w * self.k).round().max(1.0) as f32;
        let s = (t / 2.0).floor();
        for q in pts.windows(2) {
            let (a, b) = ([self.px(q[0][0]) - s, self.px(q[0][1]) - s], [self.px(q[1][0]) - s, self.px(q[1][1]) - s]);
            let ab = [a[0].min(b[0]), a[1].min(b[1]), a[0].max(b[0]) + t, a[1].max(b[1]) + t];
            let mat = if t < 2.0 { 0.0 } else if (a[0] - b[0]).abs() > (a[1] - b[1]).abs() { 2.0 } else { 3.0 };
            self.push(ab, BOX, [0.0; 2], [mat, 0.0, 0.0, 0.0], c, 0);
        }
    }
    fn deck(&mut self, u0: f64, u1: f64, v: f64) {
        let (a, b, y) = (self.px(u0), self.px(u1), self.px(v));
        self.push([a, y, b, y + 1.0], BOX, [0.0; 2], [0.0; 4], 0x93A2A8, 0);
        if self.k > 5.0 { self.push([a, y + 1.0, b, y + 2.0], BOX, [0.0; 2], [0.0; 4], 0x4B575F, 0) }
    }
    fn wall(&mut self, u0: f64, u1: f64, v0: f64, v1: f64, c: (u32, u32)) {
        let dado = (1.25f64.min((v1 - v0) * 0.5) * self.k).round() as f32;
        let was = std::mem::replace(&mut self.layer, 1.0);
        self.push(self.rect(u0, v0, u1 - u0, v1 - v0), BOX, [0.0; 2], [6.0, dado, 0.0, 0.0], c.0, c.1);
        self.layer = was;
    }
    fn diode(&mut self, u: f64, v: f64, c: u32) {
        let (a, b) = (self.px(u), self.px(v));
        self.push([a, b, a + 1.0, b + 1.0], BOX, [0.0; 2], [0.0, 0.0, 1.6, 0.0], c, 0);
    }
    fn screen(&mut self, u: f64, v: f64, w: f64, h: f64, c: u32, seed: i32) {
        self.push(self.rect(u, v, w, h), BOX, [0.0; 2], [5.0, seed as f32, 1.3, 0.0], c, 0);
    }
    /// Listwa pod sufitem. Zostawia tez lampe dla silnika.
    fn lamp(&mut self, u: f64, v: f64, w: f64, c: u32, power: f32) {
        let c = if self.alarm { RED } else { c };
        // Przy trzeszczacym kadlubie lampy przygasaja, kazda po swojemu.
        let n = self.lamps.len() as i32;
        let off = self.flicker > 0.0 && dice((self.time * 11.0) as i32 * 53 + n * 17) < self.flicker * (0.3 + 0.7 * ease((sway(self.time * 1.4) - 0.3) * 4.0));
        let pulse = if self.alarm { 0.72 + 0.28 * (self.time * 5.5).sin() as f32 } else { 1.0 } * if off { 0.12 } else { 1.0 };
        let power = power * pulse * self.live;
        // Na mniejszej siatce ten sam piksel jest wiekszy, wiec swieci slabiej.
        let shine = 2.6 * (self.k as f32 / 8.0).clamp(0.4, 1.0);
        let mut r = self.rect(u - w / 2.0, v, w, 0.1);
        r[3] = r[1] + 1.0;
        self.push(r, BOX, [0.0; 2], [9.0, 0.0, shine * pulse, 0.0], c, 0);
        let [x, y, co, si] = self.pose;
        let (p, q) = ((u * self.k) as f32, (v * self.k) as f32 + 1.0);
        self.lamps.push(Lamp { at: [x + p * co + q * si, y - p * si + q * co], color: linear(c).map(|q| q * power) });
    }
    /// Marynarz: stopy na `v`. `way` 1 patrzy ku rufie, -1 ku dziobowi.
    fn man(&mut self, u: f64, v: f64, coat: u32, way: f64, sits: bool, hat: u32) {
        let y = self.px(v) as f64;
        let x = self.px(u) as f64;
        let s = self.k / 6.25;
        let mut r = |dx: f64, dy: f64, w: f64, h: f64, c: u32| {
            let q = |a: f64| (a * s).round();
            let (a, b) = if way > 0.0 { (q(dx), q(dx + w)) } else { (-q(dx + w), -q(dx)) };
            let (t, e) = (q(dy), q(dy + h));
            self.push([(x + a) as f32, (y + t) as f32, (x + b.max(a + 1.0)) as f32, (y + e.max(t + 1.0)) as f32], BOX, [0.0; 2], [0.0; 4], c, 0);
        };
        const SKIN: u32 = 0xDDAE86;
        const LEGS: u32 = 0x1E2A44;
        if sits {
            r(-1.0, -7.0, 1.0, 6.0, 0x39434C);
            r(0.0, -2.0, 3.0, 1.0, 0x39434C);
            r(0.0, -10.0, 3.0, 3.0, SKIN);
            r(0.0, -10.0, 3.0, 1.0, hat);
            r(0.0, -7.0, 3.0, 4.0, coat);
            r(3.0, -6.0, 2.0, 1.0, SKIN);
            r(0.0, -3.0, 4.0, 1.0, LEGS);
            r(3.0, -3.0, 1.0, 3.0, LEGS);
        } else {
            r(0.0, -11.0, 3.0, 3.0, SKIN);
            r(0.0, -11.0, 3.0, 1.0, hat);
            r(0.0, -8.0, 3.0, 4.0, coat);
            r(3.0, -7.0, 1.0, 2.0, coat);
            r(0.0, -4.0, 1.0, 4.0, LEGS);
            r(2.0, -4.0, 1.0, 4.0, LEGS);
            r(1.0, -4.0, 1.0, 1.0, LEGS);
        }
    }
    /// Ktos, kto chodzi tam i z powrotem miedzy dwoma miejscami.
    fn walker(&mut self, u0: f64, u1: f64, v: f64, coat: u32, seed: i32) {
        let long = (u1 - u0).max(0.0);
        let pace = if self.alarm { 1.9 } else { 0.7 };
        let t = (self.time * pace / long.max(1.0) + dice(seed) * 2.0).rem_euclid(2.0);
        // Na koncach przystaje.
        let k = ((if t < 1.0 { t } else { 2.0 - t }) * 1.5 - 0.25).clamp(0.0, 1.0);
        self.man(u0 + long * k, v, coat, if t < 1.0 { 1.0 } else { -1.0 }, false, 0x3A2A20);
    }
}

/// Przedzial na rysunku: od dziobu (u0) do rufy (u1), sufit i podloga.
#[derive(Clone, Copy)]
struct Room { u0: f64, u1: f64, top: f64, floor: f64, r: f64 }
impl Room {
    fn long(&self) -> f64 { self.u1 - self.u0 }
    fn at(&self, k: f64) -> f64 { self.u0 + self.long() * k }
    /// Poziomy pokladow od gory, ostatni to podloga nad zeza.
    fn decks(&self) -> Vec<f64> {
        let n = ((self.r * 1.45 / 2.3).round() as i32).max(2);
        let h = (self.floor - self.top) / n as f64;
        (1..=n).map(|i| self.top + h * i as f64).collect()
    }
}

fn overhead(b: &mut Brush, q: &Room, v: f64) {
    b.layer = 1.0;
    if b.k > 5.0 { b.pipe(&[[q.u0, v + 0.42], [q.u1, v + 0.42]], 0.1, 0xA8483A) }
    b.pipe(&[[q.u0, v + 0.22], [q.u1, v + 0.22]], 0.1, 0xD9A92E);
    b.layer = 0.0;
}
fn lamps(b: &mut Brush, q: &Room, v: f64, c: &[u32], step: f64, power: f32) {
    let n = ((q.long() / step).round() as usize).max(1);
    for i in 0..n { b.lamp(q.at((i as f64 + 0.5) / n as f64), v + 0.08, 1.1f64.min(q.long() * 0.5), c[i % c.len()], power) }
}

fn bunks(b: &mut Brush, u: f64, w: f64, v: f64, h: f64, seed: i32) {
    let tiers = if h > 2.1 { 3 } else { 2 };
    let step = (h - 0.55) / tiers as f64;
    for i in 0..tiers {
        let y = v - 0.32 - step * i as f64;
        b.case(u, y, w, 0.30, [0xB7543F, 0x4E78A8, 0x6D8A5A][((i as i32 + seed) % 3) as usize]);
        b.fill(u, y - 0.2, 0.42, 0.22, 0xE6E2D4);
        if dice(seed * 7 + i as i32) > 0.55 {
            // Spi: glowa na poduszce i koc.
            b.fill(u + 0.12, y - 0.32, 0.3, 0.25, 0xDDAE86);
            b.fill(u + 0.45, y - 0.2, w - 0.75, 0.24, 0x8C9A9C);
        }
    }
    for x in [u, u + w] { b.pipe(&[[x, v - h + 0.5], [x, v - 0.02]], 0.1, 0x59493A) }
}
fn shelf(b: &mut Brush, u: f64, w: f64, v: f64, h: f64, seed: i32) {
    b.push(b.rect(u, v - h, w, h), BOX, [0.0; 2], [17.0, seed as f32, 0.0, 0.0], 0x6D604B, 0x4A4034);
}

fn crew(b: &mut Brush, q: &Room) {
    let decks = q.decks();
    let n = ((q.long() / 2.7).round() as i32).max(1);
    let mut top = q.top;
    for (i, &v) in decks.iter().enumerate() {
        let i = i as i32;
        let h = v - top;
        let last = i as usize == decks.len() - 1;
        b.wall(q.u0, q.u1, top, v, if last && decks.len() > 2 { TORPEDO } else { CREW });
        overhead(b, q, top);
        let w = q.long() / n as f64;
        for j in 0..n {
            let (u, w) = (q.u0 + w * j as f64 + 0.3, w - 0.6);
            let seed = j * 5 + i * 11;
            // Uklad pokoi: prycze przeplataja sie z mesa, kuchnia i magazynem.
            match if last && decks.len() > 2 { 5 + (j + 1) % 3 } else { [[0, 0, 1, 2, 0, 3, 0, 4], [1, 0, 0, 3, 0, 1, 0, 4]][(i % 2) as usize][(j % 8) as usize] } {
                0 => { b.layer = 1.0; bunks(b, u, w, v, h, seed); b.layer = 0.0 }
                1 => {
                    b.fill(u + w * 0.16, v - 0.92, w * 0.68, 0.16, 0xC79A62);
                    b.pipe(&[[u + w * 0.5, v - 0.8], [u + w * 0.5, v - 0.02]], 0.12, 0x59493A);
                    b.fill(u + w * 0.38, v - 1.08, 0.16, 0.16, 0xE6E2D4);
                    b.fill(u + w * 0.60, v - 1.08, 0.16, 0.16, 0xD9772F);
                    b.man(u + 0.12, v, 0x8A3B32, 1.0, true, 0x3A2A20);
                    b.man(u + w - 0.12, v, 0xE3E3DA, -1.0, true, 0x6B4A2A);
                }
                2 => {
                    b.case(u, v - 0.95, w, 0.95, 0x8D9A9C);
                    b.case(u + w * 0.1, v - h + 0.75, w * 0.35, 0.45, 0xA3B0B2);
                    b.screen(u + w * 0.12, v - 0.65, w * 0.3, 0.4, 0xFFC46A, seed);
                    b.fill(u + w * 0.62, v - 1.2, 0.35, 0.25, 0xC9A24A);
                    b.diode(u + w * 0.6, v - 0.75, SODIUM);
                    b.man(u + w * 0.75, v, 0xE3E3DA, -1.0, false, 0xF0F0EA);
                }
                3 => { shelf(b, u, w * 0.55, v, h - 0.7, seed); b.walker(u + w * 0.6, u + w * 0.95, v, 0x2E4A7A, seed) }
                4 => {
                    let n = (w / 0.55) as i32;
                    for m in 0..n { b.case(u + m as f64 * 0.55, v - 1.9f64.min(h - 0.6), 0.5, 1.9f64.min(h - 0.6), if m % 3 == 1 { 0x5E7F86 } else { 0x4F6B72 }) }
                }
                5 => {
                    b.case(u, v - 1.0, w * 0.45, 1.0, 0x5D5140);
                    b.case(u + w * 0.06, v - 1.7, w * 0.32, 0.7, 0x6D604B);
                    b.case(u + w * 0.5, v - 1.25, w * 0.42, 1.25, 0x4C5C62);
                }
                6 => {
                    b.case(u, v - 1.15, w * 0.4, 1.15, 0xB9C2C0);
                    b.disc(u + w * 0.2, v - 0.55, 0.32, [0.0; 4], 0x24404E, 0);
                    b.case(u + w * 0.45, v - 1.15, w * 0.4, 1.15, 0xB9C2C0);
                    b.disc(u + w * 0.65, v - 0.55, 0.32, [0.0; 4], 0x24404E, 0);
                    b.diode(u + w * 0.35, v - 1.0, GREEN);
                }
                _ => {
                    for m in 0..((w / 0.8) as i32).max(1) { b.bottle(u + 0.8 * m as f64, v - 1.5, 0.68, 1.5, 0x7F93A0, 0xFFD23F) }
                }
            }
        }
        lamps(b, q, top, if last && decks.len() > 2 { &[WHITE] } else { &[WARM] }, 4.6, 0.8);
        b.deck(q.u0, q.u1, v);
        top = v;
    }
}

fn control(b: &mut Brush, q: &Room, shape: &Shape) {
    let decks = q.decks();
    let v = decks[0];
    let l = q.long();
    b.wall(q.u0, q.u1, q.top, v, CONTROL);
    overhead(b, q, q.top);
    // Peryskop stoi pod kioskiem, jesli kiosk jest nad centrala.
    let eye = if -shape.sail > q.u0 + 1.2 && -shape.sail < q.u1 - 1.2 { -shape.sail } else { q.at(0.5) };
    // Pulpity ida od grodzi ku peryskopowi, operatorzy siedza plecami do niego.
    for (way, room) in [(1.0, eye - q.u0), (-1.0, q.u1 - eye)] {
        let n = ((room - 0.9) / 2.1) as i32;
        for i in 0..n.max(1) {
            let u = if way > 0.0 { q.u0 } else { q.u1 } + way * (0.85 + 2.1 * i as f64);
            let i = i * 2 + (way < 0.0) as i32;
            b.case(u - 0.62, v - 0.95, 1.24, 0.95, 0x2F3F4B);
            b.screen(u - 0.52, v - 1.85, 1.04, 0.85, [0x36D6C8, 0x4DB8FF, 0x5FE08A, 0x36D6C8][(i % 4) as usize], i * 9 + 3);
            b.diode(u - 0.4, v - 0.65, GREEN);
            b.diode(u - 0.1, v - 0.65, [SODIUM, RED, GREEN][(i % 3) as usize]);
            if room > 1.9 { b.man(u + 1.05 * way, v, 0x27406E, -way, true, 0x3A2A20) }
        }
    }
    b.standing(eye - 0.18, q.top, 0.36, v - q.top - 0.5, 0.0, 0xA7B3B8);
    b.case(eye - 0.42, v - 1.75, 0.84, 0.42, 0xD3B25A);
    if l > 6.0 { b.man(eye + 0.35, v, 0x1F2E55, -1.0, false, 0xE8ECEF) }
    lamps(b, q, q.top, &[RED, BLUE, BLUE], 2.9, 1.3);
    b.deck(q.u0, q.u1, v);
    let mut top = v;
    for (i, &v) in decks.iter().enumerate().skip(1) {
        let i = i as i32;
        b.wall(q.u0, q.u1, top, v, if i % 2 == 1 { TORPEDO } else { BILGE_WALL });
        overhead(b, q, top);
        // Szafy elektroniki, zyroskop i radio.
        let n = ((l / 1.55) as i32).max(2);
        for j in 0..n {
            let u = q.u0 + l * (j as f64 + 0.12) / n as f64;
            let w = l / n as f64 * 0.76;
            let h = (v - top - 0.75).min(1.9);
            match (j + i * 2) % 5 {
                2 => { b.lying(u, v - 0.95, w, 0.95, 0.3, 0x7E98A0); b.case(u + w * 0.2, v - 1.35, w * 0.6, 0.4, 0x4D6B66) }
                4 => b.walker(u, u + w * 0.6, v, 0x5A6B45, j + i),
                _ => {
                    b.case(u, v - h, w, h, 0x33454F);
                    if (j + i) % 2 == 0 { b.screen(u + 0.15, v - h + 0.25, w - 0.3, 0.45, 0x5FE08A, j * 3 + 40) }
                    for m in 0..6 { b.diode(u + 0.2 + 0.25 * (m % 3) as f64, v - h * 0.5 + 0.3 * (m / 3) as f64, [GREEN, SODIUM, GREEN, 0xFF5A4A, GREEN, BLUE][m as usize]) }
                }
            }
        }
        lamps(b, q, top, &[WHITE], 4.2, 1.1);
        b.deck(q.u0, q.u1, v);
        top = v;
    }
}

fn reactor(b: &mut Brush, q: &Room, power: f64, steam: Option<f64>) {
    let (r, l) = (q.r, q.long());
    b.wall(q.u0, q.u1, q.top, q.floor, REACTOR);
    // Oslona i basen.
    let (a, e) = (q.at(0.07), q.at(0.93));
    let (t, f) = (q.top + 0.3, q.floor);
    b.case(a, t, e - a, f - t, 0x7C878C);
    let wall = (0.075 * l).clamp(0.4, 0.8);
    let (ia, ie, it, id) = (a + wall, e - wall, t + 0.62, f - 0.45);
    b.fill(ia, it, ie - ia, id - it, 0x39444E);
    let stripes = (0.45 * b.k).max(2.0) as f32;
    b.push(b.rect(a, t, e - a, 0.5), BOX, [0.0; 2], [4.0, stripes, 0.0, 0.0], 0xD9A92E, 0x22272B);
    let w = ie - ia;
    let level = 0.26;
    b.push(b.rect(ia, id - (id - it) * level, w, (id - it) * level), BOX, [0.0; 2], [10.0, 1.0, 0.0, 0.0], 0x1F6FA8, 0);
    let vw = (w * 0.36).min(r * 0.52).max(1.2);
    let (vu, vt, vb) = (ia + w * 0.27 - vw / 2.0, it + (id - it) * 0.20, id - 0.15);
    let gw = (w * 0.27).min(r * 0.4).max(0.9);
    let (gu, gt, gb) = (ia + w * 0.80 - gw / 2.0, it + 0.12, id - (id - it) * 0.16);
    let mid = vt + (vb - vt) * 0.40;
    let p = 0.34f64.min(w * 0.05);
    b.pipe(&[[vu + vw - 0.2, mid], [gu + 0.2, mid]], p, 0xD8553A);
    b.pipe(&[[vu + vw - 0.2, mid + (vb - vt) * 0.32], [gu + 0.2, mid + (vb - vt) * 0.32]], p, 0x3D86C8);
    // Para idzie gora do maszynowni.
    let gc = gu + gw / 2.0;
    if let Some(to) = steam { b.pipe(&[[gc, gt + 0.4], [gc, q.top + 0.25], [to, q.top + 0.25]], p, 0xB9C4C8) }
    b.standing(gu, gt, gw, gb - gt, gw * 0.42, 0x9AA7AC);
    let pu = (vu + vw + gu) / 2.0;
    if gu - vu - vw > 0.9 { b.standing(pu - 0.32, vt - 0.25, 0.64, (vb - vt) * 0.34, 0.3, 0xA9775A) }
    b.standing(vu, vt, vw, vb - vt, vw * 0.42, 0x8E9BA2);
    let (cu, ct, cw, ch) = (vu + vw * 0.13, vt + (vb - vt) * 0.18, vw * 0.74, (vb - vt) * 0.70);
    b.push(b.rect(cu, ct, cw, ch), BOX, [0.0; 2], [14.0, 0.0, (0.25 + 2.2 * power) as f32, 0.0], 0x1C5E9A, 0x2FA0FF);
    let rods = if b.k > 5.0 { 4 } else { 3 };
    for i in 0..rods {
        let u = cu + cw * (i as f64 + 0.5) / rods as f64;
        let split = ct + ch * (0.62 - 0.26 * power);
        b.pipe(&[[u, ct + ch * 0.36], [u, ct + ch * 0.92]], 0.1, 0xC7D6DC);
        b.pipe(&[[u, vt - 0.55], [u, split]], 0.1, 0xE0B23C);
    }
    b.lit = lit(BLUE, 0.05);
    b.push(b.rect(cu + cw / 2.0 - 2.4, ct + ch * 0.6 - 2.4, 4.8, 4.8), HALO, [0.0; 2], [0.0, 0.0, (0.34 * power) as f32, 0.0], 0x2FA0FF, 0);
    b.lit = lit(WHITE, 0.07);
    for k in [0.27, 0.80] { b.lamp(ia + w * k, it + 0.03, 1.0f64.min(w * 0.2), WHITE, 1.1) }
    if a - q.u0 > 0.7 { b.walker(q.u0 + 0.2, a - 0.4, f, 0xD9D9CF, 77) }
    b.deck(q.u0, q.u1, f);
}

fn engine(b: &mut Brush, q: &Room, spin: f64, power: f64, steam: bool) {
    let l = q.long();
    b.wall(q.u0, q.u1, q.top, q.floor, ENGINE);
    overhead(b, q, q.top);
    let h = q.floor - q.top;
    let shaft = 0.0;
    let axis = (shaft - 0.05 * h).min(q.top + h * 0.42);
    // Skraplacz pod turbina.
    let (cu, cw, ct) = (q.at(0.05), l * 0.56, axis + h * 0.19);
    let cb = q.floor - 0.05;
    for k in [0.18, 0.34] { b.pipe(&[[q.at(k), axis], [q.at(k), ct + 0.1]], 0.4, 0x6F7E86) }
    b.case(cu, ct, cw, cb - ct, 0x6E8288);
    b.fill(cu + 0.3, ct + 0.3, cw - 0.6, cb - ct - 0.6, 0x243640);
    b.push(b.rect(cu + 0.3, ct + (cb - ct) * 0.55, cw - 0.6, (cb - ct) * 0.45 - 0.3), BOX, [0.0; 2], [10.0, 1.0, 0.0, 0.0], 0x1F6FA8, 0);
    let rows = ((cb - ct - 0.6) / 0.42) as i32;
    for i in 0..rows.min(4) { let y = ct + 0.5 + 0.42 * i as f64; b.pipe(&[[cu + 0.45, y], [cu + cw - 0.45, y]], 0.1, 0x7FB4C8) }
    // Turbina rozszerza sie ku rufie.
    let (a, e) = (q.at(0.07), q.at(0.40));
    let (h0, h1) = (h * 0.10, h * 0.255);
    if steam { let p = 0.34f64; b.pipe(&[[a + 0.3, q.top + 0.25], [a + 0.3, axis - h0 + 0.1]], p, 0xB9C4C8) }
    let (y0, y1) = (b.rect(a, axis - h0, 1.0, 2.0 * h0), b.rect(a, axis - h1, 1.0, 2.0 * h1));
    b.push([b.px(a), y0[1], b.px(e), y0[3]], TRAP, [y1[1], y1[3]], [8.0, 0.0, 0.0, 0.0], 0x5E8A7E, 0);
    b.lying(e, axis - 0.24, q.at(0.46) - e, 0.48, 0.0, 0xC9D2D4);
    let g = [q.at(0.45), q.at(0.66)];
    let gh = h * 0.235;
    b.lying(g[0], axis - gh, g[1] - g[0], 2.0 * gh, 0.0, 0xB8743A);
    for u in [g[0], g[1] - 0.35] { b.lying(u, axis - gh, 0.35, 2.0 * gh, 0.0, 0x7E4B22) }
    b.diode(g[0] + 0.6, axis - gh * 0.3, if power > 0.02 { GREEN } else { 0xFF5A4A });
    // Przekladnia i wal.
    b.lying(g[1], axis - 0.2, q.at(0.73) - g[1], 0.4, 0.0, 0xC9D2D4);
    let (t, d) = (axis - h * 0.2, shaft + h * 0.23);
    b.case(q.at(0.72), t, l * 0.2, d - t, 0x4F7470);
    let wheel = (l * 0.085).min(h * 0.19);
    b.disc(q.at(0.82), shaft, wheel, [11.0, spin as f32, 0.0, 0.0], 0xA9B4B6, 0xD9A92E);
    b.lying(q.at(0.92), shaft - 0.22, q.u1 - q.at(0.92), 0.44, 0.0, 0xC9D2D4);
    // Pompa, tablica i mechanik.
    b.lying(q.at(0.68), q.floor - 1.05, l * 0.2, 1.0, 0.4, 0x5C7C90);
    b.diode(q.at(0.72), q.floor - 0.7, GREEN);
    if q.floor - d > 1.9 || l > 6.0 { b.walker(q.at(0.62), q.at(0.90), q.floor, 0xC98A2E, 5) }
    lamps(b, q, q.top, &[SODIUM], 3.6, 1.5);
    b.lamp(q.at(0.3), ct + 0.36, 0.6, SODIUM, 0.4);
    b.deck(q.u0, q.u1, q.floor);
}

#[allow(clippy::too_many_arguments)]
fn tubes(b: &mut Brush, q: &Room, project: &Project, sheet: &Sheet, shape: &Shape, mood: &Mood, rows: usize, tube: &Tube, first: usize, n: usize) {
    b.wall(q.u0, q.u1, q.top, q.floor, MISSILE);
    b.deck(q.u0, q.u1, q.floor);
    let [w, h] = sheet.tube;
    let top = -(shape.ro + shape.hump);
    let base = top + h;
    let at: Vec<f64> = sheet.tubes[first..first + n].iter().step_by(rows).map(|x| -x).collect();
    // Miedzy rurami: przewody i lampy sodowe.
    let mut gaps = vec![(q.u0 + at[0] - w / 2.0) / 2.0];
    gaps.extend(at.windows(2).map(|a| (a[0] + a[1]) / 2.0));
    gaps.push((q.u1 + at[at.len() - 1] + w / 2.0) / 2.0);
    for u in gaps {
        b.pipe(&[[u, q.top], [u, q.floor - 0.05]], 0.12, 0xC98A2E);
        b.case(u - 0.2, q.floor - 1.5, 0.4, 0.6, 0x3E5560);
        b.diode(u, q.floor - 1.3, GREEN);
        b.lamp(u, q.top + 0.1, 0.4, SODIUM, 0.7);
    }
    for (c, u) in at.iter().enumerate() {
        let near = first + c * rows;
        let open = |i: usize| mood.lids.get(i).copied().unwrap_or(0.0).clamp(0.0, 1.0) as f64;
        let has = |i: usize| mood.loaded.get(i).copied().unwrap_or(true);
        // Z rzedu blizszego nic nie zaslania dalszego, gdy jest pusty.
        let show = (near..near + rows).find(|i| has(*i));
        let was = b.lit;
        b.lit = lit(if b.alarm { 0xFFB0A0 } else { 0xE6EEFA }, 0.22);
        b.layer = 1.0;
        b.push(b.rect(u - w / 2.0, top, w, h), BOX, [0.0; 2], [15.0, open(near) as f32, 0.0, 0.0], if tube.wet { 0x1E5878 } else { 0x16222B }, 0);
        b.layer = 0.0;
        let rocket_low = base - 0.4;
        match tube.launch {
            Launch::Gas => { b.case(u - w * 0.3, base - 0.42, w * 0.6, 0.42, 0xC98A2E); b.diode(*u, base - 0.25, if show.is_some() { GREEN } else { 0xFF5A4A }) }
            Launch::Air => { b.lying(u - w * 0.4, base - 0.42, w * 0.8, 0.42, 0.2, 0x7F93A0); b.fill(u - 0.12, base - 0.42, 0.24, 0.42, 0xFFD23F) }
            Launch::Lift => {
                b.fill(u - w * 0.44, base - 0.42, w * 0.88, 0.2, 0xD9A92E);
                for s in [-0.42, 0.42] { b.pipe(&[[u + w * s, top + 0.3], [u + w * s, base - 0.1]], 0.08, 0x59676B) }
            }
        }
        if let Some(i) = show { missile(b, &project.rocket, *u, rocket_low, if i == near { 1.0 } else { 0.62 }) }
        b.lit = was;
        // Stal rury: dwie sciany i dno.
        let t = (WALL * 0.55).max(1.0 / b.k);
        b.push(b.rect(u - w / 2.0 - t, top, t, h + t), BOX, [0.0; 2], [16.0, 0.0, 0.0, 0.0], STEEL, 0xA9BAC3);
        b.push(b.rect(u + w / 2.0, top, t, h + t), BOX, [0.0; 2], [16.0, 0.0, 0.0, 0.0], STEEL, 0xA9BAC3);
        b.case(u - w / 2.0, base, w, t, STEEL);
        b.lit = lit(0xBFD8E4, 0.10);
        for i in (near..near + rows).rev() {
            let far = (i - near) as f64;
            lid(b, *u + far * 0.35, top, w + 2.0 * t, open(i), far);
        }
        b.lit = was;
    }
}
/// Pokrywa obraca sie na zawiasie od strony rufy.
fn lid(b: &mut Brush, u: f64, top: f64, w: f64, open: f64, far: f64) {
    let c = if far > 0.0 { 0x7C8E99 } else if open > 0.5 { 0xDCE6EA } else { 0x8EA2AE };
    let thick = 0.42;
    if far > 0.0 && open < 0.05 { return }
    if open < 0.05 { b.case(u - w / 2.0, top - thick * 0.6, w, thick, c); return }
    let hinge = [u + w / 2.0, top - thick * 0.3];
    if open > 0.95 { b.case(hinge[0] - thick, hinge[1] - w, thick, w, c); return }
    // W polowie drogi: krotkie klocki wzdluz ramienia.
    let a = open * std::f64::consts::FRAC_PI_2;
    let n = ((w * b.k).ceil() as i32).max(4);
    let s = thick.max(1.5 / b.k);
    for i in 0..n { let d = w * i as f64 / n as f64; b.fill(hinge[0] - d * a.cos() - s / 2.0, hinge[1] - d * a.sin() - s / 2.0, s, s, c) }
}
/// Rakieta: os `u`, dol dyszy `v`.
fn missile(b: &mut Brush, r: &Rocket, u: f64, v: f64, tone: f32) {
    let d = r.diameter * b.k;
    let long = r.sheet().length * b.k;
    let mut z = 0.0;
    let mut tops = [0.0f32; 3];
    for (i, s) in r.stages.iter().enumerate().take(3) { z += (0.5 * r.diameter + s.length) * b.k; tops[i] = z as f32 }
    let wide = d.round().max(3.0) as f32;
    let (a, y) = (b.px(u - r.diameter / 2.0), b.px(v));
    b.push([a, y - long.round() as f32, a + wide, y], ROCKET, [wide, tone], [0.0, tops[0], tops[1], tops[2]], 0, 0);
}

/// Zgnieciony przedzial: pogiete poklady i to, co z niego zostalo.
fn wreck(b: &mut Brush, q: &Room) {
    let n = (q.long() * 1.6) as i32;
    for i in 0..n {
        let u = q.at((i as f64 + 0.5) / n as f64);
        let (v, w) = (q.r * (0.62 * dice(i * 3 + 1) - 0.26), 0.35 + 1.1 * dice(i * 3 + 2));
        let c = [0x4B575F, 0x59493A, 0x3A464C, 0x6B3A32, 0x33454F, 0x4C5C62][(i % 6) as usize];
        // Pogiety pret: trzy kawalki schodkami.
        if i % 2 == 0 { for j in 0..3 { let j = j as f64; b.fill(u + w * j * 0.6, v + (dice(i) - 0.5) * j * 0.6, w * 0.6, 0.16, 0x6F828F) } } else { b.case(u, v, w * 0.6, 0.25 + 0.5 * dice(i * 5), c) }
    }
    // Zerwany przewod jeszcze iskrzy.
    for i in 0..3 { if dice((b.time * 9.0) as i32 + i * 31) > 0.72 { b.diode(q.at(0.2 + 0.3 * i as f64), -q.r * 0.2 + 0.3 * i as f64, 0xBFE4FF) } }
}

fn devices(b: &mut Brush, project: &Project, sheet: &Sheet, r: f64, dents: &[Dent]) {
    for q in &project.boat.bilge {
        let v = if matches!(q.kind, DeviceKind::Lead { .. }) { [0.80 * r, 0.93 * r] } else { [0.585 * r, 0.78 * r] };
        let h = v[1] - v[0];
        for x in spots(q, r) {
            let (u, w) = (-x[1], x[1] - x[0]);
            b.squash = dents.iter().any(|d| d.holds(-(u + w / 2.0)));
            match q.kind {
                DeviceKind::Lead { mass } => if mass > 0.0 {
                    let n = ((w / 0.9).round() as i32).max(1);
                    for i in 0..n { b.case(u + w * i as f64 / n as f64, v[0], w / n as f64, h, if i % 2 == 0 { 0x77828F } else { 0x6A7581 }) }
                },
                DeviceKind::Compensation { volume, .. } => tank(b, u, v[0], w, h, (sheet.comp.water / (volume * RHO)).clamp(0.0, 1.0)),
                DeviceKind::Trim { .. } => tank(b, u, v[0], w, h, 0.5),
                DeviceKind::Air { .. } => {
                    let n = ((w / 0.8) as usize).max(2);
                    for i in 0..n { b.bottle(u + w / n as f64 * i as f64 + 0.05, v[0], w / n as f64 - 0.1, h, 0x7F93A0, 0xFFD23F) }
                }
                DeviceKind::Battery { .. } => {
                    let n = ((w / 0.8) as usize).max(2);
                    for i in 0..n {
                        let (a, e) = (u + w / n as f64 * i as f64, w / n as f64);
                        b.case(a + 0.05, v[0] + 0.15, e - 0.1, h - 0.15, 0x3A4650);
                        b.fill(a + e * 0.3, v[0], e * 0.4, 0.16, 0xD9A92E);
                        if i % 2 == 0 { b.diode(a + e * 0.5, v[0] + h * 0.6, GREEN) }
                    }
                }
            }
        }
    }
}
fn tank(b: &mut Brush, u: f64, v: f64, w: f64, h: f64, full: f64) {
    b.case(u, v, w, h, STEEL);
    let t = 1.0 / b.k;
    b.push(b.rect(u + t, v + t, w - 2.0 * t, h - 2.0 * t), BOX, [0.0; 2], [10.0, full as f32, 0.0, 0.0], 0x2A83B8, 0x16222B);
}

/// Lopaty sruby widziane z boku, od najdalszej.
fn screw(b: &mut Brush, shape: &Shape, kind: Propeller, angle: f64) {
    use std::f64::consts::TAU;
    let (at, r) = shape.screw();
    let (n, sweep) = if kind == Propeller::Skewed { (7, 0.95) } else { (4, 0.25) };
    let hub = r * 0.17;
    let mut order: Vec<f64> = (0..n).map(|i| angle + TAU * i as f64 / n as f64).collect();
    order.sort_by(|a, b| a.sin().total_cmp(&b.sin()));
    let was = b.lit;
    for f in order {
        let side = f.sin();
        let near = (side + 1.0) / 2.0;
        let c = if side > 0.0 { 0xF0A64A } else { 0x9A622C };
        b.lit = lit(0xFFE0B0, 0.10 + 0.10 * near as f32);
        let steps = 9;
        let mut last: Option<[f64; 3]> = None;
        for i in 0..=steps {
            let k = i as f64 / steps as f64;
            let rr = hub + (r - hub) * k;
            let phi = f + sweep * k * k * 0.8;
            let v = -rr * phi.cos();
            // Szerokosc lopaty: skret przy piascie, najszerzej w dwoch trzecich, waski koniec.
            let chord = r * 0.30 * (std::f64::consts::PI * (0.16 + 0.80 * k)).sin().max(0.08).powf(0.6) * (0.42 + 0.58 * phi.sin().abs());
            let c0 = -at[0] + 0.15 + sweep * 0.7 * k * k;
            let now = [v, c0 - chord, c0 + chord];
            if let Some(l) = last {
                let (a, e) = if l[0] < now[0] { (l, now) } else { (now, l) };
                let (y0, y1) = (b.px(a[0]), b.px(e[0]));
                if y1 > y0 {
                    let x = |v: f64| (v * b.k) as f32;
                    b.push([x(a[1]), y0, x(a[2]), y1], SLAB, [x(e[1]), x(e[2])], [3.0, 0.0, 0.0, 0.0], c, 0);
                }
            }
            last = Some(now);
        }
    }
    b.lit = lit(0xFFE0B0, 0.16);
    let (a, w) = (-at[0] - 0.45, r * 0.42 + 0.45);
    b.push(b.rect(a, -hub * 1.25, w, hub * 2.5), BOX, [(hub * 1.2 * b.k) as f32, 0.0], [2.0, 0.0, 0.0, 0.0], 0xEFA24A, 0);
    b.lit = was;
}

fn lit(c: u32, share: f32) -> [u8; 4] { let q = rgba(c); [q[0], q[1], q[2], (share.clamp(0.0, 1.0) * 255.0) as u8] }

pub struct Artist {
    device: wgpu::Device,
    queue: wgpu::Queue,
    size: [u32; 2],
    pipe: wgpu::RenderPipeline,
    uniform: wgpu::Buffer,
    group: wgpu::BindGroup,
    buffer: wgpu::Buffer,
    room: usize,
    art: silnik::Art,
    textures: [wgpu::Texture; 3],
    list: Vec<Inst>,
    lamps: Vec<Lamp>,
    /// Ile wody w balascie glownym, 0..1.
    pub flood: f32,
    /// Swiatlo z zewnatrz padajace na kadlub (liniowe). Silnik nie rozjasnia srodka stali, wiec dokladamy je tutaj.
    pub ambient: [f32; 3],
}

const COLOR: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;
const SHINE: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

impl Artist {
    /// Tekstury maja `w` na `h` pikseli: dwa na oczko swiata.
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue, w: u32, h: u32) -> Self {
        let sh = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("okret"), source: wgpu::ShaderSource::Wgsl(include_str!("art.wgsl").into()) });
        let target = |format| Some(wgpu::ColorTargetState { format, blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING), write_mask: wgpu::ColorWrites::ALL });
        let pipe = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("okret"),
            layout: None,
            vertex: wgpu::VertexState { module: &sh, entry_point: Some("vs"), compilation_options: Default::default(), buffers: &[LAYOUT] },
            primitive: wgpu::PrimitiveState { topology: wgpu::PrimitiveTopology::TriangleStrip, ..Default::default() },
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState { module: &sh, entry_point: Some("fs"), compilation_options: Default::default(), targets: &[target(COLOR), target(COLOR), target(SHINE)] }),
            multiview: None,
            cache: None,
        });
        let uniform = device.create_buffer(&wgpu::BufferDescriptor { label: None, size: std::mem::size_of::<Frame>() as u64, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &pipe.get_bind_group_layout(0), entries: &[wgpu::BindGroupEntry { binding: 0, resource: uniform.as_entire_binding() }] });
        let textures = [COLOR, COLOR, SHINE].map(|format| device.create_texture(&wgpu::TextureDescriptor {
            label: Some("okret"),
            size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        }));
        let [back, front, glow] = [0, 1, 2].map(|i| Some(textures[i].create_view(&Default::default())));
        let room = 2048;
        Artist {
            device: device.clone(), queue: queue.clone(), size: [w, h], pipe, uniform, group,
            buffer: Self::buffer(device, room), room,
            art: silnik::Art { back, front, glow }, textures,
            list: vec![], lamps: vec![], flood: 1.0, ambient: [0.10, 0.22, 0.26],
        }
    }
    fn buffer(device: &wgpu::Device, room: usize) -> wgpu::Buffer {
        device.create_buffer(&wgpu::BufferDescriptor { label: None, size: (room * std::mem::size_of::<Inst>()) as u64, usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false })
    }
    /// Lampy z ostatniego rysunku, najwazniejsze najpierw. Pozycja w pikselach tekstury.
    pub fn lamps(&self) -> &[Lamp] { &self.lamps }
    /// Tlo, przod i swiecenie, do zapisu na dysk.
    pub fn textures(&self) -> &[wgpu::Texture; 3] { &self.textures }
    /// Ile ksztaltow mial ostatni rysunek.
    pub fn count(&self) -> usize { self.list.len() }

    /// Rysuje okret i rakiety. Zwraca zawsze te same trzy tekstury, wiec silnikowi wystarczy podac je raz.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(&mut self, project: &Project, sheet: &Sheet, shape: &Shape, pose: &Pose, mood: &Mood, missiles: &[Missile]) -> silnik::Art {
        let dents = Dent::all(sheet, shape, mood.strain as f64, mood.crushed.map(|i| i as usize), mood.age as f64);
        self.compose(project, sheet, shape, pose, mood, missiles, &dents);
        self.queue.write_buffer(&self.uniform, 0, bytemuck::bytes_of(&self.frame(project, sheet, shape, pose, mood, &dents)));
        if self.list.len() > self.room {
            self.room = self.list.len().next_power_of_two();
            self.buffer = Self::buffer(&self.device, self.room);
        }
        self.queue.write_buffer(&self.buffer, 0, bytemuck::cast_slice(&self.list));
        let mut e = self.device.create_command_encoder(&Default::default());
        {
            let ops = wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Store };
            let goals = [&self.art.back, &self.art.front, &self.art.glow].map(|v| v.as_ref().map(|view| wgpu::RenderPassColorAttachment { view, resolve_target: None, ops }));
            let mut pass = e.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("okret"),
                color_attachments: &goals,
                ..Default::default()
            });
            pass.set_pipeline(&self.pipe);
            pass.set_bind_group(0, &self.group, &[]);
            pass.set_vertex_buffer(0, self.buffer.slice(..));
            pass.draw(0..4, 0..self.list.len() as u32);
        }
        self.queue.submit([e.finish()]);
        self.art.clone()
    }

    fn frame(&self, project: &Project, sheet: &Sheet, q: &Shape, pose: &Pose, mood: &Mood, dents: &[Dent]) -> Frame {
        let mut f = Frame {
            screen: self.size.map(|v| v as f32), k: pose.k, time: mood.time,
            hull: [q.half, q.r, q.ro, q.hump].map(|v| v as f32),
            ends: [q.bow, q.stern, q.deck[0], q.deck[1]].map(|v| v as f32),
            many: [0.0, self.flood, 0.0, 0.0],
            ambient: [self.ambient[0], self.ambient[1], self.ambient[2], WALL as f32],
            ..Zeroable::zeroed()
        };
        f.many[0] = dents.len() as f32;
        for (n, d) in dents.iter().enumerate() {
            f.crush[n] = [d.stern as f32, d.bow as f32, d.go as f32, 0.0];
            for (i, v) in d.top.iter().chain(&d.low).enumerate() { f.dent[n * 16 + i / 4][i % 4] = *v as f32 }
        }
        let n = sheet.tubes.len().min(24);
        let top = q.ro + q.hump;
        f.tube = [(sheet.tube[0] / 2.0) as f32, (top - sheet.tube[1]) as f32, n as f32, project.boat.sail_ice as u32 as f32];
        for (i, x) in sheet.tubes.iter().take(n).enumerate() { f.tubes[i / 4][i % 4] = *x as f32 }
        for (to, p) in f.sail.iter_mut().zip(q.sail_outline()) { (to[0], to[1]) = (p[0] as f32, p[1] as f32) }
        for (to, p) in f.fin.iter_mut().zip(q.fin(1.0)) { (to[0], to[1]) = (p[0] as f32, p[1] as f32) }
        f
    }

    #[allow(clippy::too_many_arguments)]
    fn compose(&mut self, project: &Project, sheet: &Sheet, q: &Shape, pose: &Pose, mood: &Mood, missiles: &[Missile], dents: &[Dent]) {
        self.list.clear();
        self.lamps.clear();
        let turn = |p: &Pose| { let (s, c) = p.tilt.sin_cos(); [p.at[0], p.at[1], c, s] };
        let alarm = mood.alarm || mood.crushed.is_some() || mood.strain > 0.9;
        let outside = { let m = self.ambient.iter().cloned().fold(0.01, f32::max); let c = self.ambient.map(|v| ((v / m).powf(1.0 / 2.2) * 255.0) as u8); [c[0], c[1], c[2], (m.min(1.0) * 255.0) as u8] };
        let mut b = Brush { list: &mut self.list, lamps: &mut self.lamps, pose: turn(pose), k: pose.k as f64, lit: outside, layer: 0.0, alarm, time: mood.time as f64, squash: false, live: 1.0, flicker: 0.0 };
        let spin = mood.screw as f64;
        let age = mood.crushed.map(|_| mood.age as f64);
        let strain = ((mood.strain as f64 - 0.7) / 0.3).clamp(0.0, 1.0);
        // Po zgnieceniu prety spadaja i reaktor gasnie.
        let power = mood.power.clamp(0.0, 1.0) as f64 * age.map_or(1.0, |a| (-a / 1.4).exp());
        // Ile pradu ma przedzial: gasna po kolei od zgniecionego, kazdy najpierw mruga.
        let live = |i: i32| -> f32 {
            let (Some(a), Some(c)) = (age, mood.crushed) else { return 1.0 };
            let left = blackout((i - c as i32).unsigned_abs() as usize) + 0.5 * dice(i + 7) - a;
            if left <= 0.0 { 0.0 } else if left < 0.9 && dice((mood.time * 14.0) as i32 + i * 31) < 0.55 { 0.1 } else { 1.0 }
        };
        b.flicker = if age.is_some() { 0.25 } else if strain > 0.0 { 0.30 + 0.35 * strain } else { 0.0 };
        let rest = sheet.rooms.len() as i32;
        let hi = -(q.ro + q.hump.max(0.0)) - 0.5;
        let whole = b.rect(-q.nose() - 0.5, hi, q.nose() - q.tail() + 1.0, q.ro + 0.5 - hi);

        // Kiosk siada na wgnieceniu i przechyla sie razem z nim.
        let level = b.pose;
        let base = dents.iter().fold([0.0f64; 2], |a, d| [a[0].max(d.sail[0]), a[1].max(d.sail[1])]);
        let sunk = Some(base).filter(|d| *d != [0.0; 2]).map_or(level, |d| {
            let (drop, lean) = ((d[0] + d[1]) / 2.0, ((d[0] - d[1]) / q.sail_long).atan() as f32);
            let (u, v) = ((-q.sail * b.k) as f32, (-q.ro * b.k) as f32);
            let (s, c) = (pose.tilt - lean).sin_cos();
            // Punkt u podstawy kiosku schodzi o `drop`, a reszta obraca sie wokol niego.
            let to = [level[0] + u * level[2] + (v + (drop * b.k) as f32) * level[3], level[1] - u * level[3] + (v + (drop * b.k) as f32) * level[2]];
            [to[0] - u * c - v * s, to[1] + u * s - v * c, c, s]
        });
        // Za kadlubem: maszty, sruba, stery, kiosk.
        b.live = live(rest / 2).max(if age.is_some() { 0.35 } else { 1.0 });
        b.pose = sunk;
        let top = -(q.ro + q.sail_high);
        for (i, (dx, h, w)) in [(0.12, 3.2, 0.35), (0.0, 4.2, 0.2), (-0.16, 1.8, 0.35)].into_iter().enumerate() {
            let u = -(q.sail + dx * q.sail_long + w);
            b.standing(u, top - h, w, h + 0.3, 0.0, 0x5D6B76);
            if i == 1 { b.case(u - 0.12, top - h, w + 0.24, 0.45, 0x7E8C96) }
        }
        b.pose = level;
        b.live = 1.0;
        screw(&mut b, q, project.boat.propeller, spin);
        let fin = q.fin(1.0);
        let (lo, up) = fin.iter().fold((f64::MAX, f64::MIN), |a, p| (a.0.min(p[0]), a.1.max(p[0])));
        let tall = q.ro * 1.28;
        for (kind, v) in [(FIN, -tall - 0.3), (FIN + 1.0, -0.3)] { let r = b.rect(-up - 0.3, v, up - lo + 0.6, tall + 0.6); b.push(r, kind, [0.0; 2], [0.0; 4], 0, 0) }
        // Zawias steru.
        let hinge = -(lo + (up - lo) * 0.34);
        for s in [-1.0, 1.0] { let (a, e) = (s * tall * 0.94, s * tall * 0.3); b.pipe(&[[hinge, a.min(e)], [hinge, a.max(e)]], 0.1, 0x1C262E) }
        let l = q.sail_long;
        b.pose = sunk;
        b.push(b.rect(-(q.sail + l / 2.0) - 1.0, top - 0.3, l + 2.0, q.sail_high + 1.0), SAIL, [0.0; 2], [0.0; 4], 0, 0);
        let front = -(q.sail + l / 2.0);
        b.live = live(rest / 2);
        for i in 0..3 {
            b.push(b.rect(front + 1.5 + 0.9 * i as f64, top + 0.9, 0.5, 0.35), BOX, [0.0; 2], [0.0, 0.0, 0.45, 0.0], 0xFFD9A0, 0);
        }
        b.live = 1.0;
        // Drzwi i ster kioskowy.
        let (du, dv) = (front + l * 0.72, -q.ro - 2.3 - 0.25 * q.hump);
        for (u, v, w, h) in [(du, dv, 1.0, 0.1), (du, dv, 0.1, 1.9), (du + 0.95, dv, 0.1, 1.9)] { b.fill(u, v, w, h, 0x1B262E) }
        let plane = [front + l * 0.18, front + l * 0.60, top + q.sail_high * 0.52];
        b.lying(plane[0], plane[2] - 0.22, plane[1] - plane[0], 0.44, 0.22, 0x6A7E8E);
        b.fill(plane[0] + 0.15, plane[2] - 0.22, plane[1] - plane[0] - 0.3, 0.1, 0xA9BAC3);

        b.pose = level;
        // Balast i wszystko, co w nim stoi.
        b.push(whole, BALLAST, [0.0; 2], [0.0; 4], 0, 0);
        let big = if project.boat.big_sonar { 0.3 } else { 0.2 } * q.ro + 0.6;
        let nose = [-(q.half + q.bow * 0.62), 0.2 * q.ro];
        b.case(nose[0] - 0.2, nose[1], 0.4, q.ro * 0.55, 0x4B575F);
        b.disc(nose[0], nose[1], big, [13.0, 0.0, 0.0, 0.0], 0x3E5560, 0xA9C3C8);
        // Zawory denne na koncach i odpowietrzniki.
        for x in [q.half + q.bow * 0.35, -q.half - q.stern * 0.2] { b.fill(-x - 0.45, -q.bottom(x) - 0.42, 0.9, 0.25, 0xD9A92E); b.case(-x - 0.3, -q.top(x) + 0.12, 0.6, 0.35, 0xA9BAC3) }
        // Wal w rufie i ster glebokosci.
        let cap = q.half + q.r * 0.5;
        b.lying(cap - 0.3, -0.22, -q.tail() - cap + 0.3, 0.44, 0.0, 0xC9D2D4);
        for k in [0.12, 0.42] { let u = cap + (-q.tail() - cap) * k; b.case(u, -0.55, 0.5, 1.1, 0x7E8C92) }

        // Kadlub mocny: zeza, konce, przedzialy.
        let (top, floor, low) = (-(q.r - WALL * 0.8), 0.55 * q.r, q.r - WALL * 0.8);
        let dark = lit(0xBFD0D8, 0.08);
        let glow = |c: u32, a: f32| if alarm { lit(RED, a * 0.9) } else { lit(c, a) };
        b.lit = dark;
        // Denka: sciana wchodzi pod stal, a szersze od elipsy pasy schodza ku osi.
        for side in [-1.0, 1.0] {
            b.live = live(if side < 0.0 { -1 } else { rest });
            let n = 12;
            for i in 0..n {
                let (a, e) = (q.r * 0.5 * i as f64 / n as f64, q.r * 0.5 * (i + 1) as f64 / n as f64);
                let h = q.strong(q.half + a) - 0.05;
                let (u0, u1) = if side > 0.0 { (q.half + a, q.half + e) } else { (-q.half - e, -q.half - a) };
                b.lit = glow(WARM, 0.07);
                if h < floor { b.wall(u0, u1, -h, h, STERN) } else { b.wall(u0, u1, -h, floor, STERN); b.lit = dark; b.wall(u0, u1, floor, h, BILGE_WALL) }
            }
            b.lit = glow(WARM, 0.07);
            let (a, e) = if side > 0.0 { (q.half, q.half + q.r * 0.38) } else { (-q.half - q.r * 0.38, -q.half) };
            b.deck(a, e, floor);
            let c = (a + e) / 2.0;
            if side < 0.0 {
                // Dziobowe denko: pompy i zawor.
                b.lying(a + 0.5, floor - 0.9, e - a - 0.7, 0.85, 0.35, 0x5C7C90);
                b.pipe(&[[c, -q.r * 0.45], [c, floor - 0.8]], 0.2, 0x3D86C8);
                b.disc(c, -q.r * 0.12, 0.42, [11.0, 0.3, 0.0, 0.0], 0xC93B34, 0x2F3F4B);
                b.lamp(c + 0.1, -q.r * 0.62, 0.8, WARM, 0.8);
            }
        }
        b.live = 1.0;
        b.lit = dark;
        // Zeza osobno pod kazdym przedzialem, bo jeden z nich moze sie zapasc.
        let mut cuts = vec![-q.half];
        for d in dents { cuts.extend([-d.bow, -d.stern]) }
        cuts.push(q.half);
        cuts.sort_by(f64::total_cmp);
        for w in cuts.windows(2) { if w[1] > w[0] + 0.01 { b.squash = dents.iter().any(|d| d.holds(-(w[0] + w[1]) / 2.0)); b.wall(w[0], w[1], floor, low, BILGE_WALL) } }
        b.squash = false;
        let last = sheet.rooms.last().map_or(q.half, |r| r.stern);
        if last > -q.half + 0.05 {
            // Wolne miejsce: gole wregi i skrzynie z zapasami.
            b.live = live(rest);
            b.lit = glow(WHITE, 0.05);
            b.wall(-last, q.half, top, floor, STERN);
            let long = q.half + last;
            b.deck(-last, q.half, floor);
            if long > 1.6 { b.lamp(-last + long / 2.0, top + 0.1, 0.8, WHITE, 0.8); b.case(-last + 0.4, floor - 0.8, 0.9, 0.8, 0x5D5140) }
        }
        b.live = 1.0;
        b.lit = dark;
        let rooms: Vec<(usize, &Section, Room)> = sheet.rooms.iter().zip(&project.boat.sections).enumerate()
            .map(|(i, (r, s))| (i, s, Room { u0: -r.bow, u1: -r.stern, top, floor, r: q.r })).collect();
        devices(&mut b, project, sheet, q.r, dents);
        let bent = |i: usize| dents.iter().any(|d| d.room == i);
        let lost = |i: usize| dents.iter().any(|d| d.room == i && d.go > 0.0);
        b.squash = false;
        let shaft = rooms.iter().rev().find(|r| matches!(r.1.kind, SectionKind::Engine { .. })).map_or(q.half, |r| r.2.u1);
        let mut first = 0;
        let mut silos = vec![];
        for (n, (i, sec, room)) in rooms.iter().enumerate() {
            b.squash = bent(*i);
            b.live = live(*i as i32);
            match &sec.kind {
                SectionKind::Crew => { b.lit = glow(WARM, 0.07); crew(&mut b, room) }
                SectionKind::Control => { b.lit = glow(0x9CC4E8, 0.09); control(&mut b, room, q) }
                SectionKind::Reactor { .. } => {
                    b.lit = glow(WHITE, 0.07);
                    let to = rooms.get(n + 1).filter(|r| matches!(r.1.kind, SectionKind::Engine { .. })).map(|r| r.2.at(0.07) + 0.3);
                    reactor(&mut b, room, power, to);
                }
                SectionKind::Engine { .. } => {
                    b.lit = glow(SODIUM, 0.10);
                    engine(&mut b, room, spin, power, n > 0 && matches!(rooms[n - 1].1.kind, SectionKind::Reactor { .. }));
                }
                SectionKind::Tubes { rows, columns, tube } => {
                    let count = ((rows * columns) as usize).min(sheet.tubes.len() - first);
                    if count > 0 && lost(*i) {
                        // Zgniecione rury chowaja sie pod pogietym poszyciem.
                        b.lit = glow(SODIUM, 0.08);
                        tubes(&mut b, room, project, sheet, q, mood, *rows as usize, tube, first, count);
                    } else if count > 0 { silos.push((*i, *room, *rows as usize, tube, first, count)) } else { b.lit = glow(SODIUM, 0.08); b.wall(room.u0, room.u1, top, floor, MISSILE); b.deck(room.u0, room.u1, floor) }
                    first += count;
                }
            }
            // Zgnieciony: miedzy blachami zostaja polamane rzeczy. Przed zgnieceniem tryska z grodzi.
            if lost(*i) { b.live = 1.0; b.lit = lit(0xBFD0D8, 0.03); if dents.iter().any(|d| d.room == *i && d.go > 0.13) { wreck(&mut b, room) } }
        }
        b.squash = false;
        b.live = live(rest);
        // Wal idzie za urzadzeniami, az do piasty.
        b.lit = glow(WARM, 0.09);
        b.lying(shaft, -0.22, cap - shaft, 0.44, 0.0, 0xC9D2D4);
        b.case(q.half + 0.35, -0.62, q.r * 0.16, 1.24, 0x7E8C92);
        b.lying(q.half + 0.2, floor - 0.95, q.r * 0.26, 0.6, 0.25, 0xC98A2E);
        b.lamp(q.half + q.r * 0.18, -q.r * 0.70, 0.7, WARM, 0.8);

        b.live = 1.0;
        // Stal na wierzchu, a rury wyrzutni przez nia.
        b.push(whole, SHELL, [0.0; 2], [0.0; 4], 0, 0);
        for (i, room, rows, tube, first, n) in silos {
            b.squash = bent(i);
            b.live = live(i as i32);
            b.lit = glow(SODIUM, 0.08);
            tubes(&mut b, &room, project, sheet, q, mood, rows, tube, first, n);
        }
        (b.squash, b.live) = (false, 1.0);
        // Grodzie.
        b.lit = { let mut c = outside; c[3] = (c[3] as f32 * 1.6).min(255.0) as u8; c };
        let ends = rooms.iter().map(|r| r.2.u0).chain(rooms.last().map(|r| r.2.u1));
        let t = (0.34 * b.k).round().max(2.0) / b.k;
        // Obok zgniecionego przedzialu woda wpycha grodzie do sasiadow.
        for u in ends {
            let bend: f64 = dents.iter().map(|d| {
                let push = 1.1 * d.go + 0.12 * strain * (d.go <= 0.0) as i32 as f64;
                if (u + d.bow).abs() < 0.01 { -push } else if (u + d.stern).abs() < 0.01 { push } else { 0.0 }
            }).sum();
            let p = [0.0, (bend * b.k).round() as f32];
            b.push(b.rect(u - t / 2.0, -q.r + 0.1, t, 2.0 * q.r - 0.2), BOX, p, [16.0, 0.0, 0.0, 0.0], STEEL, 0xC2D0D8);
            b.push(b.rect(u - t / 2.0, floor - 1.95, t, 1.75), BOX, p, [0.0; 4], 0xD9A92E, 0);
        }
        // Od 90% naprezenia woda tryska z laczen grodzi najslabszego przedzialu.
        if let Some(d) = dents.first().filter(|_| age.is_none() && mood.strain > 0.9) {
            let hard = ((mood.strain as f64 - 0.9) / 0.1).clamp(0.0, 1.0);
            b.lit = lit(0xE4F6FA, 0.12);
            for i in 0..(2 + (5.0 * hard) as i32) {
                let left = i % 2 == 0;
                let v = -q.r * 0.72 + q.r * 1.05 * dice(i * 13 + 5);
                let long = (1.6 + 2.6 * hard + 0.8 * dice(i + 40)).min((d.bow - d.stern) * 0.45);
                let u = if left { -d.bow + t / 2.0 } else { -d.stern - t / 2.0 - long };
                b.push(b.rect(u, v, long, (floor - v).max(0.3)), JET, [if left { 1.0 } else { -1.0 }, i as f32 * 2.3], [0.0; 4], 0, 0);
            }
        }

        for m in missiles {
            b.pose = turn(&m.pose);
            b.k = m.pose.k as f64;
            b.lit = lit(0xFFE8D0, 0.04);
            missile(&mut b, &project.rocket, 0.0, 0.0, 0.78);
            if m.burning > 0.01 {
                let d = project.rocket.diameter;
                let f = m.burning.clamp(0.0, 1.0) * (0.92 + 0.08 * (mood.time * 47.0).sin());
                // Rozgrzana dysza i jasny rdzen pod nia.
                b.push(b.rect(-0.30 * d, -0.12 * d, 0.6 * d, 0.14 * d), BOX, [0.0; 2], [0.0, 0.0, 3.5 * f, 0.0], 0xFFE9B8, 0);
                b.push(b.rect(-0.75 * d, -0.9 * d, 1.5 * d, 3.2 * d), HALO, [0.0; 2], [0.0, 0.0, 3.0 * f, 0.0], 0xFFB347, 0);
            }
        }
    }
}

impl From<Eye> for Pose { fn from(e: Eye) -> Pose { Pose { at: e.at, k: e.k, tilt: e.tilt } } }
