//! Przyciski, przelaczniki i suwaki. Wszystko w pikselach ekranu, a `s` to skala (1,0 przy 1080 wierszach).

use crate::paint::{alpha, hex, Col, Paint, Weight, V2};
use Weight::*;

pub const BACK: Col = hex(0x0F1D3D);
pub const PANEL: Col = hex(0x12204A);
pub const DEEP: Col = hex(0x0B1730);
pub const EDGE: Col = hex(0x2A3B6B);
pub const TEXT: Col = hex(0xEAF1FF);
pub const SUB: Col = hex(0x9FB0D8);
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
pub enum Key { Space, Escape, Delete, Enter, Left, Right, Up, Down, Tab, Z, Y, D, R, F, One, Two, Three, Four }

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
}
impl Input {
    /// Po klatce znikaja zdarzenia jednorazowe.
    pub fn settle(&mut self) {
        (self.pressed, self.released, self.wheel) = (false, false, 0.0);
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

pub struct Ui<'a> {
    pub p: &'a mut Paint,
    pub i: &'a Input,
    pub s: f32,
    /// Ktory suwak jest trzymany.
    pub held: &'a mut Option<u32>,
    /// Myszka jest nad czyms z interfejsu, wiec swiat pod spodem jej nie dostaje.
    pub busy: bool,
    /// Gdzie narysowano przyciski; nagrywarka klika po nazwie.
    pub marks: Vec<(R, String)>,
}

impl Ui<'_> {
    pub fn over(&self, r: R) -> bool { inside(r, self.i.mouse) && self.held.is_none() }
    pub fn hit(&mut self, r: R, name: &str) -> bool {
        self.marks.push((r, name.to_string()));
        let o = self.over(r);
        self.busy |= o;
        o && self.i.pressed
    }
    pub fn text(&mut self, x: f32, y: f32, t: &str, px: f32, w: Weight, c: Col) -> f32 { self.p.text(x, y, t, px * self.s, w, c) }
    pub fn right(&mut self, x: f32, y: f32, t: &str, px: f32, w: Weight, c: Col) { self.p.right(x, y, t, px * self.s, w, c) }
    pub fn panel(&mut self, r: R) {
        self.busy |= self.over(r);
        self.p.rect(r[0], r[1], r[2], r[3], 10.0 * self.s, alpha(BACK, 0.94));
        self.p.frame(r[0], r[1], r[2], r[3], 10.0 * self.s, 1.0 * self.s, EDGE);
    }
    pub fn button(&mut self, r: R, t: &str, on: bool) -> bool { self.colored(r, t, on, ACCENT, INK) }
    pub fn colored(&mut self, r: R, t: &str, on: bool, fill: Col, ink: Col) -> bool {
        let (s, over) = (self.s, self.over(r));
        if on {
            self.p.rect(r[0], r[1], r[2], r[3], 7.0 * s, fill);
            if over { self.p.rect(r[0], r[1], r[2], r[3], 7.0 * s, [1.0, 1.0, 1.0, 0.12]) }
        } else {
            self.p.rect(r[0], r[1], r[2], r[3], 7.0 * s, if over { EDGE } else { DEEP });
            self.p.frame(r[0], r[1], r[2], r[3], 7.0 * s, 1.5 * s, EDGE);
        }
        let wide = self.p.width(t, 15.0 * s, Medium);
        let px = (15.0 * s * ((r[2] - 10.0 * s) / wide).min(1.0)).floor().max(8.0);
        self.p.center(r[0] + r[2] / 2.0, r[1] + r[3] / 2.0 + 0.34 * px, t, px, Medium, if on { ink } else { TEXT });
        self.hit(r, t)
    }
    pub fn switch(&mut self, r: R, name: &str, state: &str, on: bool) -> bool {
        let s = self.s;
        let over = self.over(r);
        self.p.rect(r[0], r[1], r[2], r[3], 7.0 * s, if over { EDGE } else { DEEP });
        self.p.frame(r[0], r[1], r[2], r[3], 7.0 * s, 1.5 * s, EDGE);
        self.text(r[0] + 11.0 * s, r[1] + 17.0 * s, name, 14.0, Medium, TEXT);
        self.text(r[0] + 11.0 * s, r[1] + 33.0 * s, state, 12.0, Regular, SUB);
        let (w, h) = (32.0 * s, 17.0 * s);
        let (x, y) = (r[0] + r[2] - w - 10.0 * s, r[1] + (r[3] - h) / 2.0);
        self.p.rect(x, y, w, h, h / 2.0, if on { ACCENT } else { EDGE });
        self.p.disc(if on { x + w - h / 2.0 } else { x + h / 2.0 }, y + h / 2.0, h / 2.0 - 3.0 * s, if on { INK } else { SUB });
        self.hit(r, name)
    }
    /// Suwak; oddaje nowe polozenie 0..1, gdy jest trzymany.
    pub fn slider(&mut self, id: u32, x: f32, y: f32, w: f32, name: &str, value: &str, k: f32) -> Option<f32> {
        let s = self.s;
        self.text(x, y, name, 13.5, Regular, SUB);
        self.right(x + w, y, value, 14.0, Bold, TEXT);
        let (ly, k) = (y + 16.0 * s, k.clamp(0.0, 1.0));
        self.p.rect(x, ly - 1.25 * s, w, 2.5 * s, 1.25 * s, EDGE);
        self.p.rect(x, ly - 1.25 * s, w * k, 2.5 * s, 1.25 * s, ACCENT);
        let grip = [x - 8.0 * s, ly - 10.0 * s, w + 16.0 * s, 20.0 * s];
        if self.hit(grip, name) { *self.held = Some(id) }
        let held = *self.held == Some(id);
        self.p.disc(x + w * k, ly, if held { 8.5 } else { 7.0 } * s, ACCENT);
        self.busy |= held;
        (held && self.i.left).then(|| ((self.i.mouse[0] - x) / w).clamp(0.0, 1.0))
    }
}
