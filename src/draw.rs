//! Rysunek techniczny okretu i rakiety: biale linie na niebieskiej kartce.

use crate::model::{boat::{Owner, Sheet}, *};
use crate::paint::{alpha, blend, hex, Col, Paint, Weight::*, V2};
use crate::shape::Shape;
use crate::ui::{num, ACCENT};

pub const FIELD: Col = hex(0x1D4C9E);
pub const LINE: Col = hex(0xEAF1FF);
pub const FILL: Col = hex(0x2C60B8);
pub const WATER: Col = hex(0x57B8E8);
const PALE: Col = hex(0xD5E2FA);

/// Skad patrzymy: piksel, w ktorym lezy (0, 0) okretu, piksele na metr i przechyl (dziobem w dol).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Eye { pub at: V2, pub k: f32, pub tilt: f32 }
impl Eye {
    /// Dziob jest po lewej.
    pub fn to(&self, x: f64, z: f64) -> V2 {
        let (s, c) = self.tilt.sin_cos();
        let (px, py) = (-x as f32 * self.k, -z as f32 * self.k);
        [self.at[0] + px * c + py * s, self.at[1] - px * s + py * c]
    }
    pub fn from(&self, p: V2) -> [f64; 2] {
        let (s, c) = self.tilt.sin_cos();
        let (dx, dy) = (p[0] - self.at[0], p[1] - self.at[1]);
        [-((dx * c - dy * s) / self.k) as f64, -((dx * s + dy * c) / self.k) as f64]
    }
}

/// Wielokat wypukly albo prawie: trojkaty od srodka krawedzi.
fn fan(p: &mut Paint, pts: &[V2], c: Col) {
    // Kolumny co piksel sa bez szwow i dzialaja dla kazdego ksztaltu, ktory pion przecina dwa razy.
    let lo = pts.iter().map(|q| q[0]).fold(f32::MAX, f32::min);
    let hi = pts.iter().map(|q| q[0]).fold(f32::MIN, f32::max);
    let mut xs: Vec<f32> = pts.iter().map(|q| q[0]).collect();
    xs.sort_by(f32::total_cmp);
    xs.dedup_by(|a, b| (*a - *b).abs() < 0.01);
    let span = |x: f32| {
        let (mut a, mut b) = (f32::MAX, f32::MIN);
        for i in 0..pts.len() {
            let (q, r) = (pts[i], pts[(i + 1) % pts.len()]);
            if (q[0] - x) * (r[0] - x) <= 0.0 && (q[0] - r[0]).abs() > 1e-4 { let y = q[1] + (r[1] - q[1]) * (x - q[0]) / (r[0] - q[0]); a = a.min(y); b = b.max(y) }
        }
        (a, b)
    };
    let _ = (lo, hi);
    for w in xs.windows(2) {
        let e = (w[1] - w[0]) * 0.01;
        let (a, b) = (span(w[0] + e), span(w[1] - e));
        if a.0 <= a.1 && b.0 <= b.1 { p.column(w[0], w[1], [a.0, b.0], [a.1, b.1], c) }
    }
}
pub fn polygon(p: &mut Paint, eye: &Eye, pts: &[[f64; 2]], fill: Option<Col>, line: Option<(f32, Col)>) {
    let mut q: Vec<V2> = pts.iter().map(|a| eye.to(a[0], a[1])).collect();
    if let Some(c) = fill { fan(p, &q, c) }
    if let Some((w, c)) = line { q.push(q[0]); p.path(&q, w, c) }
}

struct Pen<'a> { p: &'a mut Paint, e: Eye, s: f32 }
impl Pen<'_> {
    fn line(&mut self, a: [f64; 2], b: [f64; 2], w: f32, c: Col) { let (a, b) = (self.e.to(a[0], a[1]), self.e.to(b[0], b[1])); self.p.line(a, b, w * self.s, c) }
    /// Prostokat od (x0, z0) do (x1, z1).
    fn rect(&mut self, x: [f64; 2], z: [f64; 2], fill: Option<Col>, w: f32, c: Col) {
        let q = [[x[0], z[0]], [x[1], z[0]], [x[1], z[1]], [x[0], z[1]]];
        polygon(self.p, &self.e, &q, fill, (w > 0.0).then_some((w * self.s, c)));
    }
    fn round(&mut self, x: [f64; 2], z: [f64; 2], r: f64, fill: Option<Col>, w: f32, c: Col) {
        if self.e.tilt != 0.0 { return self.rect(x, z, fill, w, c) }
        let (a, b) = (self.e.to(x[0].max(x[1]), z[0].max(z[1])), self.e.to(x[0].min(x[1]), z[0].min(z[1])));
        let r = r as f32 * self.e.k;
        if let Some(f) = fill { self.p.rect(a[0], a[1], b[0] - a[0], b[1] - a[1], r, f) }
        if w > 0.0 { self.p.frame(a[0], a[1], b[0] - a[0], b[1] - a[1], r, w * self.s, c) }
    }
    fn ring(&mut self, at: [f64; 2], r: f64, w: f32, c: Col) { let q = self.e.to(at[0], at[1]); self.p.ring(q[0], q[1], r as f32 * self.e.k, w * self.s, c) }
    fn disc(&mut self, at: [f64; 2], r: f64, c: Col) { let q = self.e.to(at[0], at[1]); self.p.disc(q[0], q[1], r as f32 * self.e.k, c) }
}

/// Rakieta stojaca: x srodka, z dolu. `lay` w pikselach nie obraca; pion wyznacza Eye.
pub fn rocket(p: &mut Paint, eye: &Eye, r: &Rocket, x: f64, z: f64, s: f32, body: Col, line: Col) {
    let d = r.diameter;
    let long = r.sheet().length;
    let h = d / 2.0;
    let mut pts = vec![[x - h, z + 0.35 * d], [x - h, z + long - d]];
    for i in 1..24 { let t = i as f64 / 24.0 * std::f64::consts::PI; pts.push([x - h * t.cos(), z + long - d + d * t.sin().powf(0.62)]) }
    pts.extend([[x + h, z + long - d], [x + h, z + 0.35 * d]]);
    polygon(p, eye, &pts, Some(body), None);
    polygon(p, eye, &[[x - h * 0.45, z + 0.35 * d], [x + h * 0.45, z + 0.35 * d], [x + h * 0.75, z], [x - h * 0.75, z]], Some(blend(body, FIELD, 0.45)), None);
    let mut at = z;
    let mut pen = Pen { p, e: *eye, s };
    for q in &r.stages {
        at += 0.5 * d;
        let _ = q;
        pen.line([x - h, at], [x + h, at], 1.0, line);
        at += q.length;
        pen.line([x - h, at], [x + h, at], 1.0, line);
    }
}

pub struct Marks { pub chosen: Option<Owner>, pub hover: Option<Owner>, pub labels: bool }

/// Caly okret. `s` to skala interfejsu.
pub fn boat(p: &mut Paint, eye: &Eye, project: &Project, sheet: &Sheet, shape: &Shape, s: f32, marks: &Marks) {
    let col = |o: Owner| if marks.chosen == Some(o) { ACCENT } else { LINE };
    // Kadlub lekki.
    let n = 120;
    let xs: Vec<f64> = (0..=n).map(|i| shape.tail() + (shape.nose() - shape.tail()) * (0.5 - 0.5 * (std::f64::consts::PI * i as f64 / n as f64).cos())).collect();
    for f in [shape.fin(1.0), shape.fin(-1.0)] { polygon(p, eye, &f, Some(FILL), Some((1.5 * s, LINE))) }
    polygon(p, eye, &shape.sail_outline(), Some(FILL), Some((1.5 * s, LINE)));
    let mut outline: Vec<[f64; 2]> = xs.iter().map(|x| [*x, shape.top(*x)]).collect();
    outline.extend(xs.iter().rev().map(|x| [*x, shape.bottom(*x)]));
    let hull = marks.chosen == Some(Owner::Hull);
    polygon(p, eye, &outline, Some(FILL), Some((if hull { 2.5 } else { 1.5 } * s, if hull { ACCENT } else { LINE })));
    // Balast w koncach.
    let mut pen = Pen { p, e: *eye, s };
    for i in 0..5 {
        let z = shape.ro * (-0.75 + 0.3 * i as f64);
        for side in [1.0, -1.0] {
            let (a, b) = (side * (shape.half + shape.strong(shape.half) * 0.55), side * (shape.half + if side > 0.0 { shape.bow * 0.92 } else { shape.stern * 0.45 }));
            let n = 24;
            for k in 0..n {
                let x = |k: f64| a + (b - a) * k / n as f64;
                let (x0, x1) = (x(k as f64 + 0.2), x(k as f64 + 0.7));
                if shape.inside(x0, z - 0.3) && shape.inside(x1, z - 0.3) && shape.inside(x1, z + 0.3) && !shape.inside_strong(x0, z) { pen.line([x0, z], [x1, z], 1.0, alpha(WATER, 0.7)) }
            }
        }
    }
    // Maszty.
    let top = shape.ro + shape.sail_high;
    for (dx, h, w) in [(0.12, 3.2, 0.35), (0.0, 4.2, 0.2), (-0.16, 1.8, 0.35)] {
        let x = shape.sail + dx * shape.sail_long;
        pen.rect([x, x + w], [top, top + h], Some(FILL), 1.0, LINE);
    }
    // Wal i sruba.
    let (c, r) = shape.screw();
    for side in [1.0, -1.0] {
        polygon(pen.p, eye, &[[c[0] + 0.5, side * 0.15], [c[0] + 0.9, side * r * 0.75], [c[0] + 0.1, side * r], [c[0] - 0.7, side * r * 0.7], [c[0] - 0.4, side * 0.15]], Some(FILL), Some((1.5 * s, LINE)));
    }
    // Kadlub mocny: ciemniejsze wnetrze.
    let cap = shape.half + shape.r * 0.5;
    let xs: Vec<f64> = (0..=80).map(|i| -cap + 2.0 * cap * (0.5 - 0.5 * (std::f64::consts::PI * i as f64 / 80.0).cos())).collect();
    let mut strong: Vec<[f64; 2]> = xs.iter().map(|x| [*x, shape.strong(*x)]).collect();
    strong.extend(xs.iter().rev().map(|x| [*x, -shape.strong(*x)]));
    let plate = (project.boat.hull.plate as f32 * 1000.0 / 14.0).clamp(1.5, 4.5);
    polygon(p, eye, &strong, Some(hex(0x1A458F)), Some((plate * s, LINE)));
    // Sonar.
    let o = Owner::Sonar;
    let r = if project.boat.big_sonar { 0.3 } else { 0.2 } * shape.ro * 2.0 / 2.0 + 0.6;
    let at = [shape.half + shape.bow * 0.62, -0.2 * shape.ro];
    let mut pen = Pen { p, e: *eye, s };
    pen.disc(at, r, hex(0x1A458F));
    pen.ring(at, r, 1.5, col(o));
    for i in -2..=2 { let x = i as f64 * r * 0.32; let h = (r * r - x * x).sqrt() * 0.85; pen.line([at[0] + x, at[1] - h], [at[0] + x, at[1] + h], 1.0, alpha(col(o), 0.6)) }

    // Zeza pod spodem, bo wyrzutnie siegaja dna.
    for q in &project.boat.bilge { device(&mut pen, sheet, shape, q, col(Owner::Device(q.id))) }
    for (room, sec) in sheet.rooms.iter().zip(&project.boat.sections) {
        let o = Owner::Section(sec.id);
        section(&mut Pen { p, e: *eye, s }, project, sheet, shape, sec, [room.stern, room.bow], col(o), marks.chosen == Some(o), marks.hover == Some(o));
    }
    let mut pen = Pen { p, e: *eye, s };
    let r = shape.r;
    pen.line([sheet.rooms.first().map_or(0.0, |q| q.bow), r], [sheet.rooms.first().map_or(0.0, |q| q.bow), -r], 3.0, LINE);
}

/// Szerokosc urzadzenia w zezie [m].
pub fn wide(k: &DeviceKind, r: f64) -> f64 {
    let area = BILGE * std::f64::consts::PI * r * r;
    match k {
        DeviceKind::Compensation { volume, .. } => volume / area,
        DeviceKind::Trim { volume, .. } => volume / area,
        DeviceKind::Air { volume } => volume * 1.6 / area,
        DeviceKind::Battery { mass } => mass / 2.0 / area,
        DeviceKind::Lead { mass } => mass / 9.0 / area,
    }.max(1.2)
}
/// Prostokaty urzadzenia w zezie: od rufy do dziobu.
pub fn spots(q: &Device, r: f64) -> Vec<[f64; 2]> {
    let w = wide(&q.kind, r) / 2.0;
    match q.kind { DeviceKind::Trim { arm, .. } => vec![[q.x + arm / 2.0 - w, q.x + arm / 2.0 + w], [q.x - arm / 2.0 - w, q.x - arm / 2.0 + w]], _ => vec![[q.x - w, q.x + w]] }
}

fn device(pen: &mut Pen, sheet: &Sheet, shape: &Shape, q: &Device, c: Col) {
    let r = shape.r;
    // Olow lezy najnizej, reszta tuz pod podloga.
    let z = if matches!(q.kind, DeviceKind::Lead { .. }) { [-0.94 * r, -0.8 * r] } else { [-0.77 * r, -0.58 * r] };
    for x in spots(q, r) {
        match q.kind {
            DeviceKind::Lead { mass } => if mass > 0.0 { pen.rect(x, z, Some(hex(0x8FA3C8)), 1.0, c) },
            DeviceKind::Compensation { volume, .. } => {
                let k = (sheet.comp.water / (volume * RHO)).clamp(0.0, 1.0);
                pen.rect(x, [z[0], z[0] + (z[1] - z[0]) * k], Some(alpha(WATER, 0.75)), 0.0, c);
                pen.rect(x, z, None, 1.5, c);
            }
            DeviceKind::Trim { .. } => { pen.rect(x, [z[0], (z[0] + z[1]) / 2.0], Some(alpha(WATER, 0.75)), 0.0, c); pen.rect(x, z, None, 1.5, c) }
            DeviceKind::Air { .. } => {
                let n = (((x[1] - x[0]) / 0.8) as usize).max(2);
                for i in 0..n { let w = (x[1] - x[0]) / n as f64; let a = x[0] + w * i as f64; pen.round([a + 0.06, a + w - 0.06], z, 0.3, Some(FILL), 1.2, c) }
            }
            DeviceKind::Battery { .. } => {
                pen.rect(x, z, Some(FILL), 1.5, c);
                let n = ((x[1] - x[0]) / 0.7) as usize;
                for i in 1..n { let a = x[0] + (x[1] - x[0]) * i as f64 / n as f64; pen.line([a, z[0]], [a, z[1]], 1.0, alpha(c, 0.7)) }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn section(pen: &mut Pen, project: &Project, sheet: &Sheet, shape: &Shape, sec: &Section, x: [f64; 2], c: Col, chosen: bool, hover: bool) {
    let (r, l) = (shape.r, x[1] - x[0]);
    let floor = shape.floor();
    if chosen || hover { pen.rect([x[0] + 0.15, x[1] - 0.15], [-r + 0.2, r - 0.2], Some(alpha(ACCENT, if chosen { 0.14 } else { 0.07 })), 0.0, c) }
    let above = !matches!(sec.kind, SectionKind::Reactor { .. } | SectionKind::Engine { .. });
    if above { pen.line([x[0], floor], [x[1], floor], 1.5, LINE) }
    let at = |k: f64| x[1] - l * k; // od dziobu
    match &sec.kind {
        SectionKind::Reactor { .. } => {
            let (w, h) = ((l * 0.42).min(r * 0.9), r * 0.72);
            pen.round([at(0.06), at(0.94)], [-r * 0.82, r * 0.8], 0.6, None, 1.5, c);
            let a = at(0.32);
            pen.round([a - w / 2.0, a + w / 2.0], [-h, h * 0.75], w / 2.0, Some(FILL), 2.0, c);
            for i in 0..5 { let q = a + (i as f64 - 2.0) * w * 0.15; pen.line([q, -h * 0.45], [q, h * 0.95], 1.4, ACCENT) }
            let (b, v) = (at(0.74), w * 0.36);
            pen.round([b - v, b + v], [-h * 0.6, h * 0.95], v, Some(FILL), 1.8, c);
            for q in [-0.3, 0.3] { pen.line([b + q * v, -h * 0.4], [b + q * v, h * 0.35], 1.0, c) }
            pen.line([a - w / 2.0, h * 0.25], [b + v, h * 0.25], 2.5, c);
            pen.line([a - w / 2.0, -h * 0.3], [b + v, -h * 0.3], 2.5, c);
        }
        SectionKind::Engine { .. } => {
            let t = [at(0.12), at(0.4)];
            polygon(pen.p, &pen.e, &[[t[0], r * 0.22], [t[1], r * 0.55], [t[1], -r * 0.15], [t[0], r * 0.12]], Some(FILL), Some((1.8 * pen.s, c)));
            for i in 1..5 { let k = i as f64 / 5.0; let q = t[0] + (t[1] - t[0]) * k; pen.line([q, r * (0.17 - 0.3 * k)], [q, r * (0.18 + 0.35 * k)], 1.0, c) }
            pen.line([t[1], r * 0.18], [at(1.0), r * 0.18], 3.0, c);
            pen.rect([at(0.52), at(0.7)], [-r * 0.12, r * 0.48], Some(FILL), 1.8, c);
            pen.ring([at(0.61), r * 0.18], (l * 0.06).min(r * 0.2), 1.5, c);
            pen.rect([at(0.1), at(0.62)], [-r * 0.72, -r * 0.3], Some(FILL), 1.5, c);
            pen.rect([at(0.16), at(0.56)], [-r * 0.62, -r * 0.42], None, 1.0, c);
            pen.rect([at(0.8), at(0.93)], [r * 0.02, r * 0.34], Some(FILL), 1.5, c);
        }
        SectionKind::Crew => {
            let decks = ((r * 1.45 / 2.3).round() as i32).max(2);
            let h = (r * 0.82 - floor) / decks as f64;
            for i in 0..decks {
                let z = floor + h * i as f64;
                if i > 0 { pen.line([x[0], z], [x[1], z], 1.2, LINE) }
                let n = ((l / 2.6) as i32).max(1);
                for k in 0..n {
                    let a = x[0] + (k as f64 + 0.12) * l / n as f64;
                    let b = x[0] + (k as f64 + 0.88) * l / n as f64;
                    if (k + i) % 4 == 3 { pen.rect([a, b], [z + 0.1, z + h * 0.35], None, 1.0, alpha(c, 0.8)) }
                    else { for q in 0..3 { let y = z + h * (0.16 + 0.24 * q as f64); pen.line([a, y], [b, y], 2.2, alpha(c, 0.75)) } }
                }
            }
        }
        SectionKind::Control => {
            let z = floor + (r * 0.8 - floor) * 0.45;
            pen.line([x[0], z], [x[1], z], 1.2, LINE);
            for k in [0.2, 0.5, 0.8] {
                let a = at(k);
                pen.rect([a - 0.5, a + 0.5], [z + 0.1, z + 1.3], Some(FILL), 1.3, c);
                pen.rect([a - 0.35, a + 0.35], [z + 0.75, z + 1.15], Some(alpha(WATER, 0.8)), 0.0, c);
                pen.rect([a - 0.55, a + 0.55], [floor + 0.15, z - 0.5], None, 1.0, alpha(c, 0.75));
            }
            pen.line([shape.sail, z + 0.6], [shape.sail, shape.ro + shape.sail_high], 1.2, alpha(LINE, 0.55));
        }
        SectionKind::Tubes { rows, tube, .. } => {
            let [w, h] = sheet.tube;
            let base = shape.ro + shape.hump - h;
            for q in sheet.tubes.iter().step_by(*rows as usize) {
                pen.rect([q - w / 2.0, q + w / 2.0], [base, base + h], Some(hex(0x153A7C)), 1.8, c);
                if tube.wet { pen.rect([q - w / 2.0 + 0.1, q + w / 2.0 - 0.1], [base + 0.1, base + h - 0.1], Some(alpha(WATER, 0.45)), 0.0, c) }
                rocket(pen.p, &pen.e, &project.rocket, *q, base + 0.4, pen.s, if chosen { ACCENT } else { PALE }, FIELD);
                pen.round([q - w / 2.0 - 0.15, q + w / 2.0 + 0.15], [base + h - 0.05, base + h + 0.3], 0.15, Some(FILL), 1.5, c);
                if tube.launch == Launch::Gas { pen.disc([*q, base + 0.2], 0.16, ACCENT) }
            }
        }
    }
    pen.line([x[0], r], [x[0], -r], 3.0, LINE);
}

/// Podpisy przedzialow i wymiary pod kadlubem.
pub fn sizes(p: &mut Paint, eye: &Eye, project: &Project, sheet: &Sheet, shape: &Shape, s: f32, chosen: Option<Owner>) {
    let y = eye.at[1] + (shape.ro as f32 * 1.35) * eye.k + 20.0 * s;
    let mut ends: Vec<f64> = vec![shape.nose()];
    let edge = |p: &mut Paint, x: f64| { let q = eye.to(x, 0.0)[0]; p.line([q, y + 9.0 * s], [q, y + 19.0 * s], 1.0 * s, LINE) };
    let line = |p: &mut Paint, a: f64, b: f64, name: &str, on: bool| {
        let (a, b, m) = (eye.to(a, 0.0)[0], eye.to(b, 0.0)[0], (a + b) / 2.0);
        p.line([a, y + 14.0 * s], [b, y + 14.0 * s], 1.0 * s, alpha(LINE, 0.7));
        let mid = (a + b) / 2.0;
        let px = 14.0 * s;
        let fit = ((b - a - 4.0 * s) / p.width(name, px, Medium)).min(1.0);
        if fit > 0.6 { p.center(mid, y, name, px * fit, Medium, if on { ACCENT } else { LINE }) }
        let t = format!("{} m", num(m.abs() * 0.0 + ((a - b).abs() / eye.k) as f64, 1));
        if b - a > 30.0 * s { p.center(mid, y + 33.0 * s, &t, 12.5 * s, Regular, alpha(LINE, 0.65)) }
    };
    line(p, shape.nose(), shape.half, "Balast", false);
    for (r, sec) in sheet.rooms.iter().zip(&project.boat.sections) {
        line(p, r.bow, r.stern, sec.kind.name(), chosen == Some(Owner::Section(sec.id)));
        ends.push(r.bow);
        ends.push(r.stern);
    }
    let last = sheet.rooms.last().map_or(shape.half, |r| r.stern);
    if last > -shape.half + 0.3 { line(p, last, -shape.half, "wolne", false); ends.push(-shape.half) }
    line(p, last.min(-shape.half), shape.tail(), "Ster i balast", false);
    ends.push(shape.tail());
    for x in ends { edge(p, x) }
}
