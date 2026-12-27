//! Przyciski, przelaczniki i suwaki. Wszystko w pikselach ekranu, a `s` to skala (1,0 przy 1080 wierszach).

use crate::paint::{alpha, hex, Col, Paint, Weight, V2};
use Weight::*;

/// Barwy zalezne od ekranu: niebieska kartka w projekcie, granat w probie.
#[derive(Clone, Copy)]
pub struct Look { pub back: Col, pub deep: Col, pub edge: Col, pub text: Col, pub sub: Col }
pub const SHEET: Look = Look { back: hex(0x163D86), deep: hex(0x12326F), edge: hex(0x3E6DBE), text: hex(0xEAF1FF), sub: hex(0xA9C0EC) };
pub const NIGHT: Look = Look { back: hex(0x101E40), deep: hex(0x0B1530), edge: hex(0x263A68), text: hex(0xEAF1FF), sub: hex(0x93A5CC) };
pub const ACCENT: Col = hex(0xFFD23F);
pub const INK: Col = hex(0x0B1730);
pub const RED: Col = hex(0xE5484D);
pub const GREEN: Col = hex(0x5FD6A0);
pub const BLUE: Col = hex(0x4C9BE8);

/// x, y, szerokosc, wysokosc.
pub type R = [f32; 4];
pub fn inside(r: R, p: V2) -> bool {
    p[0] >= r[0] && p[0] < r[0] + r[2] && p[1] >= r[1] && p[1] < r[1] + r[3]
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Key { Space, Escape, Delete, Enter, Left, Right, Up, Down, Tab, Z, Y, D, R, F, M, One, Two, Three, Four }

#[derive(Clone, Debug, Default)]
pub struct Input {
    pub mouse: V2,
    pub left: bool,
    pub pressed: bool,
    pub released: bool,
    pub pan: bool,
    pub wheel: f32,
    pub ctrl: bool,
    pub shift: bool,
    pub keys: Vec<Key>,
    /// Ostatnie bylo dotkniecie; `from` to miejsce, w ktorym palec stanal, `tap` to stukniecie bez przeciagania.
    pub touch: bool,
    pub from: V2,
    pub tap: bool,
}
impl Input {
    /// Po klatce znikaja zdarzenia jednorazowe.
    pub fn settle(&mut self) {
        (self.pressed, self.released, self.tap, self.wheel) = (false, false, false, 0.0);
        // Palec oderwany niczego nie wskazuje.
        if self.touch && !self.left && !self.pan { self.mouse = [-1e4; 2] }
        self.keys.clear();
    }
    pub fn key(&self, k: Key) -> bool { self.keys.contains(&k) }
}

/// Liczba po polsku: przecinek i odstep co trzy cyfry.
pub fn num(v: f64, places: usize) -> String {
    let t = format!("{:.*}", places, v.abs());
    let (whole, rest) = t.split_once('.').map_or((t.as_str(), None), |(a, b)| (a, Some(b)));
    let zero = t.chars().all(|c| c == '0' || c == '.');
    let mut out = String::new();
    for (n, c) in whole.chars().enumerate() {
        if n > 0 && (whole.len() - n) % 3 == 0 && whole.len() > 4 { out.push('\u{a0}') }
        out.push(c);
    }
    if let Some(r) = rest { out.push(','); out.push_str(r) }
    if v < 0.0 && !zero { format!("\u{2212}{out}") } else { out }
}

/// Liczba z rzeczownikiem: 1 strzal, 2 strzaly, 5 strzalow.
pub fn plural(n: i64, one: &str, few: &str, many: &str) -> String {
    let (t, h) = (n.abs() % 10, n.abs() % 100);
    let w = if n.abs() == 1 { one } else if (2..=4).contains(&t) && !(12..=14).contains(&h) { few } else { many };
    format!("{n} {w}")
}

/// Przewijanie paneli na malych ekranach.
#[derive(Default)]
pub struct Scroll { at: [f32; 8], most: [f32; 8], grab: Option<(usize, f32)> }
impl Scroll {
    pub fn free(&mut self) { self.grab = None }
}

/// Podzial ekranu: pasek u gory, panele po bokach, a na stojacym telefonie pod rysunkiem.
#[derive(Clone, Copy)]
pub struct Plan { pub field: R, pub left: R, pub right: R, pub tall: bool }
/// Skala interfejsu i czy ekran jest maly.
pub fn measure(w: f32, h: f32, dpi: f32) -> (f32, bool) {
    let small = h / dpi < 640.0 || w / dpi < 1000.0;
    if !small { return ((h / 1080.0).min(w / 1920.0).max(0.5), false) }
    (if w < h * 0.9 { (w / 503.0).min(dpi * 1.2) } else { (0.72 * dpi).min(w / 1000.0) }, true)
}
pub fn plan(w: f32, h: f32, s: f32, left: f32) -> Plan {
    let (top, r) = (54.0 * s, 278.0 * s);
    if w < h * 0.9 {
        let y = top + ((h - top) * 0.44).round();
        return Plan { field: [0.0, top, w, y - top], left: [0.0, y, w - r, h - y], right: [w - r, y, r, h - y], tall: true };
    }
    let l = left * s;
    Plan { field: [l, top, w - l - r, h - top], left: [0.0, top, l, h - top], right: [w - r, top, r, h - top], tall: false }
}

pub struct Ui<'a> {
    pub p: &'a mut Paint,
    pub i: &'a Input,
    pub s: f32,
    pub l: Look,
    /// Ktory suwak jest trzymany.
    pub held: &'a mut Option<u32>,
    /// Myszka jest nad czyms z interfejsu, wiec swiat pod spodem jej nie dostaje.
    pub busy: bool,
    /// Gdzie narysowano przyciski; nagrywarka klika po nazwie.
    pub marks: Vec<(R, String)>,
    /// Czesc ekranu kazdego z nich, w tej samej kolejnosci.
    pub rooms: Vec<Option<R>>,
    pub scroll: &'a mut Scroll,
    /// Czesc ekranu, w ktorej teraz dzialaja przyciski.
    pub room: Option<R>,
    pub small: bool,
    /// Nad ekranem lezy karta, wiec to, co pod nia, nie reaguje.
    pub mute: bool,
}

impl Ui<'_> {
    pub fn over(&self, r: R) -> bool { !self.mute && inside(r, self.i.mouse) && self.held.is_none() && self.room.is_none_or(|q| inside(q, self.i.mouse)) }
    pub fn hit(&mut self, r: R, name: &str) -> bool {
        self.marks.push((r, name.to_string()));
        self.rooms.push(self.room);
        let o = self.over(r);
        self.busy |= o;
        o && if self.i.touch { self.i.tap } else { self.i.pressed }
    }
    /// Uchwyt lapany od razu, takze palcem.
    pub fn grip(&mut self, r: R, name: &str) -> bool { self.hit(r, name); self.over(r) && self.i.pressed }
    /// Zaczyna panel z trescia, ktora moze byc dluzsza od niego. Oddaje poczatek tresci; `foot` to staly pasek na dole.
    pub fn pane(&mut self, id: usize, r: R, foot: f32) -> f32 {
        self.panel_flat(r);
        let view = [r[0], r[1], r[2], r[3] - foot * self.s];
        let (m, f) = (self.i.mouse, self.i.from);
        let (dx, dy) = (m[0] - f[0], m[1] - f[1]);
        let q = &mut *self.scroll;
        if self.i.touch && self.i.left && self.held.is_none() && q.grab.is_none() && inside(view, f) && dy.abs() > 9.0 * self.s && dy.abs() > dx.abs() { q.grab = Some((id, q.at[id])) }
        if let Some((_, at)) = q.grab.filter(|g| g.0 == id) { q.at[id] = at - dy }
        if inside(view, m) { q.at[id] -= self.i.wheel * 50.0 * self.s }
        q.at[id] = q.at[id].clamp(0.0, q.most[id]);
        self.p.clip(Some(view));
        self.room = Some(view);
        r[1] - self.scroll.at[id]
    }
    /// Konczy tresc panelu na wysokosci `y`.
    pub fn pane_end(&mut self, id: usize, r: R, foot: f32, y: f32) {
        let s = self.s;
        let high = r[3] - foot * s;
        let q = &mut *self.scroll;
        let long = y + q.at[id] - r[1];
        q.most[id] = (long - high).max(0.0);
        if q.most[id] > 1.0 {
            let k = high / long;
            let (at, x) = (q.at[id] / long * high, r[0] + r[2] - 4.0 * s);
            self.p.rect(x, r[1] + at, 3.0 * s, k * high, 1.5 * s, alpha(self.l.sub, 0.6));
        }
        self.p.clip(None);
        self.room = None;
        if foot > 0.0 && self.scroll.most[id] > 1.0 { self.p.line([r[0], r[1] + high], [r[0] + r[2], r[1] + high], 1.0, self.l.edge) }
    }
    pub fn text(&mut self, x: f32, y: f32, t: &str, px: f32, w: Weight, c: Col) -> f32 { self.p.text(x, y, t, px * self.s, w, c) }
    pub fn right(&mut self, x: f32, y: f32, t: &str, px: f32, w: Weight, c: Col) { self.p.right(x, y, t, px * self.s, w, c) }
    pub fn panel(&mut self, r: R) {
        self.busy |= self.over(r);
        self.p.rect(r[0], r[1], r[2], r[3], 10.0 * self.s, alpha(self.l.back, 0.94));
        self.p.frame(r[0], r[1], r[2], r[3], 10.0 * self.s, 1.0 * self.s, self.l.edge);
    }
    pub fn panel_flat(&mut self, r: R) {
        self.busy |= self.over(r);
        self.p.rect(r[0], r[1], r[2], r[3], 0.0, self.l.back);
    }
    /// Kilka wariantow obok siebie; oddaje kliknietego.
    pub fn choice(&mut self, r: R, names: &[&str], on: usize) -> Option<usize> {
        let gap = 5.0 * self.s;
        let w = (r[2] - gap * (names.len() as f32 - 1.0)) / names.len() as f32;
        (0..names.len()).filter(|i| self.button([r[0] + (w + gap) * *i as f32, r[1], w, r[3]], names[*i], *i == on)).last()
    }
    /// Suwak z prawdziwa liczba, skokiem i zakresem.
    pub fn dial(&mut self, id: u32, at: [f32; 3], name: &str, unit: &str, v: &mut f64, range: [f64; 2], step: f64) -> bool {
        let places = if step >= 0.999 { 0 } else if step >= 0.0999 { 1 } else { 2 };
        let t = format!("{}{}{}", num(*v, places), if unit.is_empty() { "" } else { " " }, unit);
        let k = ((*v - range[0]) / (range[1] - range[0])) as f32;
        let Some(k) = self.slider(id, at[0], at[1], at[2], name, &t, k) else { return false };
        let new = (((range[0] + k as f64 * (range[1] - range[0])) / step).round() * step).clamp(range[0], range[1]);
        let changed = (new - *v).abs() > step * 0.01;
        if changed { *v = new }
        changed
    }
    /// Wiersz: nazwa po lewej, liczba po prawej.
    pub fn row(&mut self, x: f32, y: f32, w: f32, name: &str, value: &str, c: Col) {
        self.text(x, y, name, 13.5, Regular, self.l.sub);
        self.right(x + w, y, value, 14.0, Bold, c);
    }
    pub fn button(&mut self, r: R, t: &str, on: bool) -> bool { self.colored(r, t, on, ACCENT, INK) }
    pub fn colored(&mut self, r: R, t: &str, on: bool, fill: Col, ink: Col) -> bool {
        let (s, over) = (self.s, self.over(r));
        if on {
            self.p.rect(r[0], r[1], r[2], r[3], 7.0 * s, fill);
            if over { self.p.rect(r[0], r[1], r[2], r[3], 7.0 * s, [1.0, 1.0, 1.0, 0.12]) }
        } else {
            self.p.rect(r[0], r[1], r[2], r[3], 7.0 * s, if over { self.l.edge } else { self.l.deep });
            self.p.frame(r[0], r[1], r[2], r[3], 7.0 * s, 1.5 * s, self.l.edge);
        }
        let wide = self.p.width(t, 15.0 * s, Medium);
        let px = (15.0 * s * ((r[2] - 10.0 * s) / wide).min(1.0)).floor().max(8.0);
        self.p.center(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0 + 0.34 * px, t, px, Medium, if on { ink } else { self.l.text });
        self.hit(r, t)
    }
    pub fn switch(&mut self, r: R, name: &str, state: &str, on: bool) -> bool {
        let s = self.s;
        let over = self.over(r);
        self.p.rect(r[0], r[1], r[2], r[3], 7.0 * s, if over { self.l.edge } else { self.l.deep });
        self.p.frame(r[0], r[1], r[2], r[3], 7.0 * s, 1.5 * s, self.l.edge);
        self.text(r[0] + 11.0 * s, r[1] + 17.0 * s, name, 14.0, Medium, self.l.text);
        self.text(r[0] + 11.0 * s, r[1] + 33.0 * s, state, 12.0, Regular, self.l.sub);
        let (w, h) = (32.0 * s, 17.0 * s);
        let (x, y) = (r[0] + r[2] - w - 10.0 * s, r[1] + (r[3] - h) / 2.0);
        self.p.rect(x, y, w, h, h / 2.0, if on { ACCENT } else { self.l.edge });
        self.p.disc(if on { x + w - h / 2.0 } else { x + h / 2.0 }, y + h / 2.0, h / 2.0 - 3.0 * s, if on { INK } else { self.l.sub });
        self.hit(r, name)
    }
    /// Suwak; oddaje nowe polozenie 0..1, gdy jest trzymany.
    pub fn slider(&mut self, id: u32, x: f32, y: f32, w: f32, name: &str, value: &str, k: f32) -> Option<f32> {
        let s = self.s;
        self.text(x, y, name, 13.5, Regular, self.l.sub);
        self.right(x + w, y, value, 14.0, Bold, self.l.text);
        let (ly, k) = (y + 16.0 * s, k.clamp(0.0, 1.0));
        self.p.rect(x, ly - 1.25 * s, w, 2.5 * s, 1.25 * s, self.l.edge);
        self.p.rect(x, ly - 1.25 * s, w * k, 2.5 * s, 1.25 * s, ACCENT);
        let grip = [x - 8.0 * s, ly - 10.0 * s, w + 16.0 * s, 20.0 * s];
        let tap = self.hit(grip, name);
        if self.i.touch {
            // Palec najpierw pokazuje, czy przewija panel, czy przesuwa suwak.
            if tap { return Some(((self.i.mouse[0] - x) / w).clamp(0.0, 1.0)) }
            let (f, m) = (self.i.from, self.i.mouse);
            let wide = [grip[0], grip[1] - 12.0 * s, grip[2], grip[3] + 20.0 * s];
            if !self.mute && self.i.left && self.held.is_none() && self.scroll.grab.is_none() && inside(wide, f) && self.room.is_none_or(|q| inside(q, f)) && (m[0] - f[0]).abs() > 6.0 * s && (m[0] - f[0]).abs() > (m[1] - f[1]).abs() { *self.held = Some(id) }
        } else if tap { *self.held = Some(id) }
        let held = *self.held == Some(id);
        self.p.disc(x + w * k, ly, if held { 8.5 } else { 7.0 } * s, ACCENT);
        self.busy |= held;
        (held && self.i.left).then(|| ((self.i.mouse[0] - x) / w).clamp(0.0, 1.0))
    }
}
