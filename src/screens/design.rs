//! Projekt okretu: lista elementow, rysunek, rownowaga i sprawdzenie.

use crate::app::App;
use crate::draw::{self, Eye, Marks};
use crate::model::{boat::Owner, *};
use crate::paint::{alpha, hex, Weight::*, V2};
use crate::ui::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Drag {
    /// Przestawiany przedzial: numer i czy juz ruszyl.
    Section { id: u32, from: V2, moved: bool },
    Device { id: u32, grab: f64 },
    Length { from: f64, was: f64 },
    Diameter { from: f64, was: f64 },
    Sail { grab: f64 },
}
#[derive(Default)]
pub struct State { pub chosen: Option<Owner>, pub drag: Option<Drag>, pub eye: Option<Eye> }

const LEFT: f32 = 225.0;

pub fn show(a: &mut App, u: &mut Ui, w: f32, h: f32) {
    let s = u.s;
    let q = plan(w, h, s, LEFT);
    let field = q.field;
    u.p.rect(field[0], field[1], field[2], field[3], 0.0, draw::FIELD);
    // Skala: caly okret w polu.
    let long = (a.shape.nose() - a.shape.tail()) as f32;
    let k = ((field[2] - 70.0 * s) / long).min(field[3] * 0.4 / (a.shape.ro as f32 * 2.0 + a.shape.sail_high as f32 + a.shape.hump as f32));
    let mid = (a.shape.nose() + a.shape.tail()) as f32 / 2.0;
    let mut eye = Eye { at: [field[0] + field[2] / 2.0 + mid * k, field[1] + field[3] * 0.335], k, tilt: 0.0 };
    // Podczas przeciagania widok stoi w miejscu.
    if a.design.drag.is_some() { eye = *a.design.eye.get_or_insert(eye) } else { a.design.eye = None }
    grid(u, field, &eye);

    let hover = (!u.busy && inside(field, u.i.mouse) && a.design.drag.is_none()).then(|| find(a, &eye, u.i.mouse)).flatten();
    draw::boat(u.p, &eye, &a.project, &a.sheet, &a.shape, s, &Marks { chosen: a.design.chosen, hover, labels: true });
    draw::sizes(u.p, &eye, &a.project, &a.sheet, &a.shape, s, a.design.chosen);
    handles(a, u, &eye);
    curve(a, u, &eye, [field[0] + 9.0 * s, field[1] + field[3] * 0.565, field[2] - 18.0 * s, field[3] * if u.small { 0.415 } else { 0.375 }]);
    if !u.small { u.text(field[0] + 18.0 * s, h - 18.0 * s, "Przeciągnij przedział, żeby go przestawić. Zbiorniki i ołów w zęzie przesuwasz na boki. Ctrl+Z cofa.", 12.5, Regular, alpha(draw::LINE, 0.6)); }
    if u.small && a.can_undo() && u.button([field[0] + 9.0 * s, field[1] + 9.0 * s, 74.0 * s, 32.0 * s], "Cofnij", false) { a.swap(true) }

    left(a, u, q.left);
    right(a, u, q.right);
    pointer(a, u, &eye, field, hover);
}

fn grid(u: &mut Ui, f: R, eye: &Eye) {
    let step = 5.0 * eye.k;
    let n = (f[2] / step) as i32 + 40;
    for i in -n..n {
        let x = eye.at[0] + i as f32 * step;
        if x > f[0] && x < f[0] + f[2] { u.p.line([x, f[1]], [x, f[1] + f[3]], 1.0, alpha(draw::LINE, if i % 2 == 0 { 0.10 } else { 0.05 })) }
        let y = eye.at[1] + i as f32 * step;
        if y > f[1] && y < f[1] + f[3] { u.p.line([f[0], y], [f[0] + f[2], y], 1.0, alpha(draw::LINE, if i % 2 == 0 { 0.10 } else { 0.05 })) }
    }
}

/// Co lezy pod myszka.
fn find(a: &App, eye: &Eye, m: V2) -> Option<Owner> {
    let [x, z] = eye.from(m);
    let r = a.shape.r;
    for q in &a.project.boat.bilge {
        let band = if matches!(q.kind, DeviceKind::Lead { .. }) { [-0.98 * r, -0.79 * r] } else { [-0.78 * r, -0.55 * r] };
        if z > band[0] && z < band[1] && draw::spots(q, r).iter().any(|e| x > e[0] - 0.3 && x < e[1] + 0.3) { return Some(Owner::Device(q.id)) }
    }
    if z < r + a.shape.hump + 0.5 && z > -r { if let Some(q) = a.sheet.rooms.iter().find(|q| x <= q.bow && x >= q.stern) { return Some(Owner::Section(q.id)) } }
    if x > a.shape.half + a.shape.bow * 0.35 && a.shape.inside(x, z) { return Some(Owner::Sonar) }
    if a.shape.inside(x, z) || a.shape.in_sail(x, z) || a.shape.in_fin(x, z) { return Some(Owner::Hull) }
    None
}

fn handles(a: &mut App, u: &mut Ui, eye: &Eye) {
    let s = u.s;
    if !matches!(a.design.chosen, None | Some(Owner::Hull)) { return }
    let spots = [(eye.to(-a.shape.half, 0.0), "Uchwyt długości"), (eye.to(-a.shape.half * 0.62, a.shape.ro), "Uchwyt średnicy")];
    for (i, (p, name)) in spots.into_iter().enumerate() {
        let r = [p[0] - 9.0 * s, p[1] - 9.0 * s, 18.0 * s, 18.0 * s];
        let over = u.over(r) || matches!((i, a.design.drag), (0, Some(Drag::Length { .. })) | (1, Some(Drag::Diameter { .. })));
        let e = if over { 8.0 } else { 6.0 } * s;
        u.p.rect(p[0] - e, p[1] - e, 2.0 * e, 2.0 * e, 2.0 * s, ACCENT);
        u.p.frame(p[0] - e, p[1] - e, 2.0 * e, 2.0 * e, 2.0 * s, 1.5 * s, INK);
        if u.grip([r[0] - 6.0 * s, r[1] - 6.0 * s, r[2] + 12.0 * s, r[3] + 12.0 * s], name) {
            // Ruch liczony od miejsca chwytu w pikselach, bo skala rysunku sie zmienia.
            a.design.drag = Some(if i == 0 { Drag::Length { from: u.i.mouse[0] as f64 / eye.k as f64, was: a.project.boat.hull.length } } else { Drag::Diameter { from: u.i.mouse[1] as f64 / eye.k as f64, was: a.project.boat.hull.diameter } });
            a.design.chosen = Some(Owner::Hull);
        }
    }
}

fn pointer(a: &mut App, u: &mut Ui, eye: &Eye, field: R, hover: Option<Owner>) {
    let (m, s) = (u.i.mouse, u.s);
    let [x, _] = eye.from(m);
    if u.i.pressed && !u.busy && inside(field, m) && a.design.drag.is_none() {
        a.design.chosen = hover;
        a.design.drag = match hover {
            Some(Owner::Section(id)) => Some(Drag::Section { id, from: m, moved: false }),
            Some(Owner::Device(id)) => a.project.boat.bilge.iter().find(|q| q.id == id).map(|q| Drag::Device { id, grab: x - q.x }),
            Some(Owner::Hull) if a.shape.in_sail(x, eye.from(m)[1]) => Some(Drag::Sail { grab: x - a.project.boat.sail }),
            _ => None,
        };
        return;
    }
    let Some(d) = a.design.drag else { return };
    let half = a.project.boat.hull.length / 2.0;
    match d {
        Drag::Length { from, was } => {
            let l = was + (m[0] as f64 / eye.k as f64 - from) * 2.0;
            a.project.boat.hull.length = ((l * 2.0).round() / 2.0).clamp(30.0, 150.0);
        }
        Drag::Diameter { from, was } => a.project.boat.hull.diameter = (((was + (from - m[1] as f64 / eye.k as f64) * 2.0) * 10.0).round() / 10.0).clamp(6.0, 14.0),
        Drag::Sail { grab } => a.project.boat.sail = (x - grab).clamp(-half * 0.6, half * 0.9),
        Drag::Device { id, grab } => if let Some(q) = a.project.boat.bilge.iter_mut().find(|q| q.id == id) { q.x = (((x - grab) * 2.0).round() / 2.0).clamp(-half * 0.96, half * 0.96) },
        Drag::Section { id, from, moved } => {
            let moved = moved || (m[0] - from[0]).abs() > 6.0 * s;
            a.design.drag = Some(Drag::Section { id, from, moved });
            if moved {
                let i = a.project.boat.sections.iter().position(|q| q.id == id).unwrap_or(0);
                // Ile srodkow innych przedzialow lezy przed myszka.
                let to = a.sheet.rooms.iter().filter(|q| q.id != id && (q.bow + q.stern) / 2.0 > x).count();
                let edge = { let rest: Vec<_> = a.sheet.rooms.iter().filter(|q| q.id != id).collect(); if to == 0 { half } else { rest[to - 1].stern } };
                let (p, q) = (eye.to(edge, a.shape.r * 1.25), eye.to(edge, -a.shape.r * 1.25));
                u.p.line(p, q, 4.0 * s, ACCENT);
                let name = a.project.boat.sections[i].kind.name();
                let wide = u.p.width(name, 14.0 * s, Medium) + 20.0 * s;
                u.p.rect(m[0] + 12.0 * s, m[1] - 14.0 * s, wide, 27.0 * s, 6.0 * s, ACCENT);
                u.p.text(m[0] + 22.0 * s, m[1] + 4.5 * s, name, 14.0 * s, Medium, INK);
                if u.i.released { let q = a.project.boat.sections.remove(i); a.project.boat.sections.insert(to, q) }
            }
        }
    }
    a.refresh();
    if !u.i.left { a.design.drag = None }
}

/// Ciezar i wypor na metr dlugosci.
fn curve(a: &App, u: &mut Ui, eye: &Eye, r: R) {
    let s = u.s;
    u.p.rect(r[0], r[1], r[2], r[3], 8.0 * s, alpha(SHEET.back, 0.75));
    u.p.frame(r[0], r[1], r[2], r[3], 8.0 * s, 1.0 * s, SHEET.edge);
    let x = u.text(r[0] + 14.0 * s, r[1] + 27.0 * s, "Ciężar i wypór wzdłuż kadłuba", 16.0, Bold, draw::LINE);
    let thin = r[2] < 760.0 * s;
    if !thin { u.text(x + 18.0 * s, r[1] + 27.0 * s, "tony na metr, w zanurzeniu", 13.0, Regular, SHEET.sub); }
    let sh = &a.sheet;
    let half = a.shape.half;
    let (lo, hi) = (a.shape.tail(), a.shape.nose());
    // Rozklad: co ma miejsce, lezy u siebie; reszta kadluba rozklada sie po calej dlugosci.
    let n = 160;
    let step = (hi - lo) / n as f64;
    let mut weight = vec![0.0f64; n];
    let mut spread = |from: f64, to: f64, m: f64| {
        let d = m / (to - from).max(step);
        for (i, w) in weight.iter_mut().enumerate() {
            let (p, q) = (lo + step * i as f64, lo + step * (i + 1) as f64);
            *w += d * (q.min(to) - p.max(from)).max(0.0) / step;
        }
    };
    for p in &sh.parts {
        match p.owner {
            Owner::Section(id) => { let q = sh.rooms.iter().find(|q| q.id == id).unwrap(); spread(q.stern, q.bow, p.mass) }
            Owner::Device(id) => {
                let q = a.project.boat.bilge.iter().find(|q| q.id == id).unwrap();
                let e = draw::spots(q, a.shape.r);
                for x in &e { let m = (x[0] + x[1]) / 2.0; let w = (x[1] - x[0]).max(6.0) / 2.0; spread(m - w, m + w, p.mass / e.len() as f64) }
            }
            Owner::Sonar => spread(p.x - 2.0, p.x + 2.0, p.mass),
            Owner::Hull => spread(-half - 2.0 + p.x, half + 2.0 + p.x, p.mass),
        }
    }
    let rise: Vec<f64> = (0..n).map(|i| { let x = lo + step * (i as f64 + 0.5); a.shape.strong(x).powi(2) }).collect();
    let k = sh.lift / (rise.iter().sum::<f64>() * step);
    let rise: Vec<f64> = rise.iter().map(|v| v * k).collect();
    let most = weight.iter().chain(&rise).fold(1.0f64, |a, b| a.max(*b)) * 1.12;
    let (top, base) = (r[1] + if thin { 60.0 } else { 48.0 } * s, r[1] + r[3] - 42.0 * s);
    let y = |v: f64| base - (v / most) as f32 * (base - top);
    let unit = [10.0, 20.0, 30.0, 60.0, 100.0].into_iter().find(|q| most / q < 5.0).unwrap_or(200.0);
    let mut v = 0.0;
    while v < most { u.p.line([r[0] + 46.0 * s, y(v)], [r[0] + r[2] - 14.0 * s, y(v)], 1.0, alpha(draw::LINE, 0.12)); u.right(r[0] + 38.0 * s, y(v) + 4.0 * s, &num(v, 0), 11.5, Regular, SHEET.sub); v += unit }
    let px = |i: f64| eye.to(lo + step * i, 0.0)[0];
    for i in 0..n { u.p.column(px(i as f64 + 1.0), px(i as f64), [y(rise[i]); 2], [base; 2], alpha(draw::WATER, 0.28)) }
    let line = |v: &[f64]| -> Vec<V2> { (0..n).flat_map(|i| [[px(i as f64), y(v[i])], [px(i as f64 + 1.0), y(v[i])]]).collect() };
    let smooth: Vec<V2> = (0..n).map(|i| [px(i as f64 + 0.5), y(rise[i])]).collect();
    u.p.path(&smooth, 2.0 * s, hex(0x9BD3F5));
    u.p.path(&line(&weight), 2.0 * s, ACCENT);
    // Srodki.
    let (g, b) = (eye.to(sh.x, 0.0)[0], eye.to(0.0, 0.0)[0]);
    let foot = r[1] + if thin { 54.0 } else { 40.0 } * s;
    for (x, c) in [(b, hex(0x9BD3F5)), (g, ACCENT)] {
        u.p.dash([x, foot], [x, base], 1.4 * s, 9.0 * s, alpha(c, 0.8));
        u.p.tri([x, base + 3.0 * s], [x - 6.0 * s, base + 13.0 * s], [x + 6.0 * s, base + 13.0 * s], 0.0, c);
    }
    let over = sh.mass - sh.lift;
    let ty = base + 28.0 * s;
    u.p.rect(r[0] + 14.0 * s, ty - 10.0 * s, 14.0 * s, 3.0 * s, 1.0, ACCENT);
    let e = u.text(r[0] + 34.0 * s, ty - 4.0 * s, &format!("Ciężar {} t", num(sh.mass, 0)), 13.5, Medium, draw::LINE);
    u.p.rect(e + 18.0 * s, ty - 10.0 * s, 14.0 * s, 3.0 * s, 1.0, hex(0x9BD3F5));
    u.text(e + 38.0 * s, ty - 4.0 * s, &format!("Wypór {} t", num(sh.lift, 0)), 13.5, Medium, draw::LINE);
    let word = if over.abs() < 2.0 { "Równowaga: w zanurzeniu wisi w miejscu".to_string() } else if over > 0.0 { format!("Za ciężki o {} t", num(over, 0)) } else { format!("Za lekki o {} t", num(-over, 0)) };
    let deg = sh.trim.to_degrees();
    let lean = if deg.abs() < 1.0 { "leży poziomo".to_string() } else { format!("{} w dół o {}°", if deg > 0.0 { "dziób" } else { "rufa" }, num(deg.abs(), 0)) };
    let (t, c) = (format!("{word}, {lean}"), if over.abs() < 2.0 && deg.abs() < 1.0 { GREEN } else { ACCENT });
    if thin { u.text(r[0] + 14.0 * s, r[1] + 45.0 * s, &t, 13.0, Bold, c); } else { u.right(r[0] + r[2] - 14.0 * s, ty - 4.0 * s, &t, 13.5, Bold, c) }
}

fn left(a: &mut App, u: &mut Ui, b: R) {
    let s = u.s;
    let h = b[1] + b[3];
    let mut y = u.pane(0, b, 102.0) + 30.0 * s;
    let title = |u: &mut Ui, y: &mut f32, t: &str| { u.text(21.0 * s, *y, t, 13.5, Regular, u.l.sub); *y += 12.0 * s };
    let entry = |u: &mut Ui, y: &mut f32, name: &str, detail: &str, on: bool| {
        let r = [10.0 * s, *y, 205.0 * s, 30.0 * s];
        if on { u.p.rect(r[0], r[1], r[2], r[3], 6.0 * s, u.l.deep); u.p.frame(r[0], r[1], r[2], r[3], 6.0 * s, 1.5 * s, ACCENT) } else if u.over(r) { u.p.rect(r[0], r[1], r[2], r[3], 6.0 * s, u.l.edge) }
        // Dluga nazwa przy duzej masie dostaje mniejsza czcionke.
        let free = r[2] - 30.0 * s - u.p.width(detail, 12.5 * s, Regular);
        let px = 14.5 * (free / u.p.width(name, 14.5 * s, Medium)).min(1.0);
        u.text(r[0] + 12.0 * s, r[1] + 20.0 * s, name, px, Medium, u.l.text);
        u.right(r[0] + r[2] - 10.0 * s, r[1] + 20.0 * s, detail, 12.5, Regular, u.l.sub);
        *y += 32.0 * s;
        u.hit(r, name)
    };
    let mass = |a: &App, o: Owner| a.sheet.part(o).map_or("dodaj".to_string(), |p| format!("{} t", num(p.mass, 0)));
    let c = a.design.chosen;
    title(u, &mut y, "Kadłub");
    let hull = a.sheet.parts.iter().filter(|p| p.owner == Owner::Hull).map(|p| p.mass).sum::<f64>();
    if entry(u, &mut y, "Kadłub i kiosk", &format!("{} t", num(hull, 0)), c == Some(Owner::Hull)) { a.pick(Some(Owner::Hull)) }
    if entry(u, &mut y, "Sonar", &mass(a, Owner::Sonar), c == Some(Owner::Sonar)) { a.pick(Some(Owner::Sonar)) }
    y += 18.0 * s;
    title(u, &mut y, "Przedziały");
    let kinds: [fn() -> SectionKind; 5] = [
        || SectionKind::Crew, || SectionKind::Control,
        || SectionKind::Tubes { rows: 1, columns: 1, tube: Tube { launch: Launch::Air, wet: false, pressure: 500.0 } },
        || SectionKind::Reactor { kind: Grade::Light, heat: 60.0 }, || SectionKind::Engine { kind: Grade::Light },
    ];
    for f in kinds {
        let k = f();
        let have = a.project.boat.sections.iter().find(|q| std::mem::discriminant(&q.kind) == std::mem::discriminant(&k)).map(|q| q.id);
        let o = Owner::Section(have.unwrap_or(0));
        if entry(u, &mut y, k.name(), &mass(a, o), c == Some(o)) {
            let id = have.unwrap_or_else(|| { let id = a.project.fresh(); a.project.boat.sections.push(Section { id, kind: k, slack: 0.0 }); id });
            a.pick(Some(Owner::Section(id)));
            a.refresh();
        }
    }
    y += 18.0 * s;
    title(u, &mut y, "W zęzie, pod podłogą");
    let kinds: [fn() -> DeviceKind; 5] = [
        || DeviceKind::Compensation { volume: 40.0, pump: 0.3 }, || DeviceKind::Trim { volume: 30.0, pump: 0.1, arm: 35.0 },
        || DeviceKind::Air { volume: 15.0 }, || DeviceKind::Battery { mass: 60.0 }, || DeviceKind::Lead { mass: 50.0 },
    ];
    for f in kinds {
        let k = f();
        let have = a.project.boat.bilge.iter().find(|q| std::mem::discriminant(&q.kind) == std::mem::discriminant(&k)).map(|q| q.id);
        let o = Owner::Device(have.unwrap_or(0));
        if entry(u, &mut y, k.name(), &mass(a, o), c == Some(o)) {
            let id = have.unwrap_or_else(|| { let id = a.project.fresh(); a.project.boat.bilge.push(Device { id, x: 0.0, kind: k }); id });
            a.pick(Some(Owner::Device(id)));
            a.refresh();
        }
    }
    u.pane_end(0, b, 102.0, y + 6.0 * s);
    let r = [10.0 * s, h - 92.0 * s, 205.0 * s, 34.0 * s];
    if u.button(r, "Równoważ ołowiem", false) {
        let done = a.project.balance();
        a.refresh();
        a.say(match done { Ok(()) => "Okręt wisi w wodzie poziomo i nic nie waży.".to_string(), Err(e) => e });
    }
    for (i, (n, p)) in [("Mały", Project::first as fn() -> Project), ("Średni", Project::under), ("Duży", Project::sixteen)].into_iter().enumerate() {
        if u.button([(10.0 + 69.0 * i as f32) * s, h - 50.0 * s, 66.0 * s, 32.0 * s], n, false) { a.open(p()) }
    }
}

fn right(a: &mut App, u: &mut Ui, b: R) {
    let s = u.s;
    let (w, h) = (b[0] + b[2], b[1] + b[3]);
    let (x, wide) = (w - 258.0 * s, 239.0 * s);
    let mut y = u.pane(1, b, 112.0) + 39.0 * s;
    u.text(x, y, "Sprawdzenie projektu", 17.0, Bold, u.l.text);
    y += 28.0 * s;
    let sh = a.sheet.clone();
    let rows = [
        ("Wyporność w zanurzeniu", format!("{} t", num(sh.lift + RHO * sh.ballast, 0))),
        ("Wyporność na powierzchni", format!("{} t", num(sh.lift, 0))),
        ("Zapas pływalności", format!("{}%", num(100.0 * sh.ballast / sh.solid, 0))),
        ("Prędkość największa", format!("{} w.", num(sh.speed / KNOT, 1))),
        ("Załoga", plural(sh.crew as i64, "osoba", "osoby", "osób")),
    ];
    for (n, v) in rows { u.row(x, y, wide, n, &v, u.l.text); y += 24.0 * s }
    y += 10.0 * s;
    u.text(x, y, "Wytrzymałość kadłuba", 15.0, Bold, u.l.text);
    y += 14.0 * s;
    let all = sh.crush * 1.12;
    let k = |d: f64| (d / all) as f32 * wide;
    u.p.rect(x, y, k(sh.test), 8.0 * s, 4.0 * s, GREEN);
    u.p.rect(x + k(sh.test) + 2.0 * s, y, k(sh.crush) - k(sh.test) - 2.0 * s, 8.0 * s, 0.0, ACCENT);
    u.p.rect(x + k(sh.crush) + 2.0 * s, y, wide - k(sh.crush) - 2.0 * s, 8.0 * s, 4.0 * s, RED);
    y += 25.0 * s;
    u.text(x, y, &format!("bezpiecznie do {} m", num(sh.test, 0)), 13.0, Medium, u.l.text);
    u.right(x + wide, y, &format!("pęka: {} m", num(sh.crush, 0)), 13.0, Regular, u.l.sub);
    y += 24.0 * s;
    if sh.notes.is_empty() {
        u.p.disc(x + 5.0 * s, y - 4.0 * s, 5.0 * s, GREEN);
        u.text(x + 19.0 * s, y, "Gotowy do wypłynięcia", 14.0, Medium, u.l.text);
        y += 22.0 * s;
    }
    for n in sh.notes.iter().take(4) {
        u.p.disc(x + 5.0 * s, y - 4.0 * s, 5.0 * s, if n.block { RED } else { ACCENT });
        let from = y;
        y = u.p.wrap(x + 19.0 * s, y, wide - 19.0 * s, &n.text, 13.5 * s, u.l.text);
        if u.hit([x, from - 14.0 * s, wide, y - from], &n.text) { a.pick(Some(n.owner)) }
        y += 4.0 * s;
    }
    // Zadanie: co z niego zalezy od projektu. Stukniecie prowadzi do czesci, ktora to zmienia.
    if let Some(i) = a.order.filter(|_| a.lesson.is_none()) {
        y += 12.0 * s;
        u.text(x, y, "Wymagania zadania", 15.0, Bold, u.l.text);
        y += 23.0 * s;
        for q in crate::model::order::ALL[i].wants(&a.project, &sh) {
            u.p.disc(x + 5.0 * s, y - 4.5 * s, 4.0 * s, if q.ok { GREEN } else { ACCENT });
            u.row(x + 19.0 * s, y, wide - 19.0 * s, q.name, &q.value, if q.ok { u.l.text } else { ACCENT });
            if u.hit([x, y - 15.0 * s, wide, 21.0 * s], q.name) { a.pick(Some(q.owner)) }
            y += 21.0 * s;
        }
    }
    y += 4.0 * s;
    u.p.line([b[0], y], [w, y], 1.0, u.l.edge);
    y += 30.0 * s;
    let y = params(a, u, x, y, wide);
    u.pane_end(1, b, 112.0, y + 8.0 * s);
    // Cena i wyplyniecie.
    u.row(x, h - 88.0 * s, wide, "Koszt", &format!("{} mln koron", num(sh.price, 0)), u.l.text);
    let r = [w - 268.0 * s, h - 74.0 * s, 258.0 * s, 50.0 * s];
    if u.colored(r, "Wypłyń na próbę", !sh.blocked(), ACCENT, INK) { a.go(crate::app::Tab::Trial) }
}

/// Ustawienia wybranego elementu.
fn params(a: &mut App, u: &mut Ui, x: f32, y0: f32, wide: f32) -> f32 {
    let s = u.s;
    let mut y = y0;
    let o = a.design.chosen.unwrap_or(Owner::Hull);
    let part: (f64, f64) = a.sheet.parts.iter().filter(|p| p.owner == o).fold((0.0, 0.0), |q, p| (q.0 + p.mass, q.1 + p.price));
    let name = match o {
        Owner::Hull => "Kadłub",
        Owner::Sonar => "Sonar",
        Owner::Section(id) => a.project.boat.sections.iter().find(|q| q.id == id).map_or("", |q| q.kind.name()),
        Owner::Device(id) => a.project.boat.bilge.iter().find(|q| q.id == id).map_or("", |q| q.kind.name()),
    };
    if name.is_empty() { a.design.chosen = None; return y }
    u.text(x, y, name, 17.0, Bold, u.l.text);
    y += 22.0 * s;
    u.text(x, y, &format!("{} t, {} mln", num(part.0, 0), num(part.1, 0)), 13.0, Regular, u.l.sub);
    y += 28.0 * s;
    let mut hit = false;
    let mut gone = false;
    let gap = 42.0 * s;
    macro_rules! dial { ($id:expr, $n:expr, $u:expr, $v:expr, $r:expr, $st:expr) => {{ hit |= u.dial($id, [x, y, wide], $n, $u, $v, $r, $st); y += gap; }} }
    macro_rules! hint { ($t:expr) => {{ y = u.p.wrap(x, y, wide, $t, 13.0 * s, u.l.sub) + 8.0 * s; }} }
    let grades = ["Lekki", "Zwykły", "Cichy"];
    match o {
        Owner::Hull => {
            let b = &mut a.project.boat;
            dial!(1, "Średnica", "m", &mut b.hull.diameter, [6.0, 14.0], 0.1);
            dial!(2, "Długość części walcowej", "m", &mut b.hull.length, [30.0, 150.0], 0.5);
            let mut mm = b.hull.plate * 1e3;
            dial!(3, "Grubość poszycia", "mm", &mut mm, [12.0, 80.0], 1.0);
            b.hull.plate = mm / 1e3;
            dial!(4, "Odstęp kadłuba lekkiego", "m", &mut b.hull.gap, [0.0, 2.0], 0.1);
            let mut n = b.hull.bulkheads as f64;
            dial!(5, "Grodzie", "", &mut n, [2.0, 10.0], 1.0);
            b.hull.bulkheads = n as u32;
            y -= 6.0 * s;
            if let Some(i) = u.choice([x, y, wide, 30.0 * s], &["Stal A", "Stal B", "Stal C", "Tytan"], b.hull.steel as usize) { b.hull.steel = Steel::ALL[i]; hit = true }
            y += 37.0 * s;
            if let Some(i) = u.choice([x, y, wide, 30.0 * s], &["Zwykły kiosk", "Kiosk do lodu"], b.sail_ice as usize) { b.sail_ice = i == 1; hit = true }
            y += 37.0 * s;
            if let Some(i) = u.choice([x, y, wide, 30.0 * s], &["Bez automatu", "Automat zawisu"], b.hover as usize) { b.hover = i == 1; hit = true }
        }
        Owner::Sonar => {
            let b = &mut a.project.boat;
            if let Some(i) = u.choice([x, y, wide, 30.0 * s], &["Mały", "Duży"], b.big_sonar as usize) { b.big_sonar = i == 1; hit = true }
            y += 50.0 * s;
            hint!("Ucho okrętu. Leży w dziobie, najdalej od hałasu maszynowni.");
        }
        Owner::Section(id) => {
            let q = a.project.boat.sections.iter_mut().find(|q| q.id == id).unwrap();
            let mut slack = q.slack;
            match &mut q.kind {
                SectionKind::Reactor { kind, heat } => {
                    if let Some(i) = u.choice([x, y - 8.0 * s, wide, 30.0 * s], &grades, *kind as usize) { *kind = [Grade::Light, Grade::Standard, Grade::Quiet][i]; hit = true }
                    y += 44.0 * s;
                    dial!(10, "Moc cieplna", "MW", heat, [30.0, 250.0], 2.0);
                    hint!("Reaktor gotuje wodę, para kręci turbiną, a turbina śrubą. Na wał trafia około 15% ciepła.");
                }
                SectionKind::Engine { kind } => {
                    if let Some(i) = u.choice([x, y - 8.0 * s, wide, 30.0 * s], &["Lekka", "Zwykła", "Cicha"], *kind as usize) { *kind = [Grade::Light, Grade::Standard, Grade::Quiet][i]; hit = true }
                    y += 44.0 * s;
                    u.row(x, y, wide, "Moc na wale", &format!("{} MW", num(a.sheet.power, 1)), u.l.text);
                    y += 26.0 * s;
                    hint!("Lekka jest tania, ale słychać ją dwa razy dalej.");
                    y += 12.0 * s;
                    u.text(x, y, "Śruba", 13.5, Regular, u.l.sub);
                    let screw = &mut a.project.boat.propeller;
                    if let Some(i) = u.choice([x, y + 10.0 * s, wide, 30.0 * s], &["4 pióra", "7 piór"], *screw as usize) { *screw = [Propeller::Plain, Propeller::Skewed][i]; hit = true }
                    y += 60.0 * s;
                    hint!("Siedem wygiętych piór może kręcić się szybciej, zanim woda za śrubą zacznie wrzeć i hałasować. Taka śruba jest droższa i o 10 t cięższa.");
                }
                SectionKind::Crew => {
                    dial!(11, "Dodatkowe miejsce", "m", &mut slack, [0.0, 15.0], 0.5);
                    hint!("Liczba ludzi wynika z mocy reaktora i liczby rakiet.");
                }
                SectionKind::Control => hint!("Stąd dowódca prowadzi okręt. Peryskop przechodzi przez kiosk, więc centrala lubi być pod nim."),
                SectionKind::Tubes { rows, columns, tube } => {
                    let (mut c, mut r) = (*columns as f64, *rows as f64);
                    dial!(12, "Kolumny", "", &mut c, [1.0, 12.0], 1.0);
                    dial!(13, "Rzędy", "", &mut r, [1.0, 2.0], 1.0);
                    (*columns, *rows) = (c as u32, r as u32);
                    dial!(14, "Dodatkowe miejsce", "m", &mut slack, [0.0, 15.0], 0.5);
                    y -= 6.0 * s;
                    if let Some(i) = u.choice([x, y, wide, 30.0 * s], &["Winda", "Powietrze", "Gaz i para"], tube.launch as usize) { tube.launch = [Launch::Lift, Launch::Air, Launch::Gas][i]; hit = true }
                    y += 37.0 * s;
                    if tube.launch != Launch::Lift { if let Some(i) = u.choice([x, y, wide, 30.0 * s], &["Sucha", "Zalana"], tube.wet as usize) { tube.wet = i == 1; hit = true } }
                }
            }
            q.slack = slack;
        }
        Owner::Device(id) => {
            let q = a.project.boat.bilge.iter_mut().find(|q| q.id == id).unwrap();
            match &mut q.kind {
                DeviceKind::Compensation { volume, pump } => {
                    dial!(20, "Objętość", "m³", volume, [20.0, 300.0], 5.0);
                    dial!(21, "Pompa", "t/s", pump, [0.1, 1.0], 0.05);
                    hint!("Po strzale do suchej wyrzutni wlewa się woda. Ten zbiornik oddaje jej tyle samo.");
                }
                DeviceKind::Trim { volume, pump, arm } => {
                    dial!(22, "Objętość", "m³", volume, [10.0, 80.0], 5.0);
                    dial!(23, "Pompa", "t/s", pump, [0.03, 0.2], 0.01);
                    dial!(24, "Odstęp zbiorników", "m", arm, [10.0, 120.0], 1.0);
                    hint!("Przelewają wodę między dziobem a rufą i prostują okręt.");
                }
                DeviceKind::Air { volume } => { dial!(25, "Butle, 250 bar", "m³", volume, [5.0, 80.0], 1.0); hint!("Wypychają wodę z balastu w awarii i rakiety z wyrzutni.") }
                DeviceKind::Battery { mass } => { dial!(26, "Masa", "t", mass, [40.0, 300.0], 5.0); hint!("Zasila okręt, gdy reaktor stoi.") }
                DeviceKind::Lead { mass } => { dial!(27, "Masa", "t", mass, [0.0, 3000.0], 5.0); hint!("Domyka ciężar i wyrównuje pochylenie. Im niżej leży, tym stateczniejszy okręt.") }
            }
            if u.button([x, y, wide, 30.0 * s], "Usuń", false) { gone = true }
            y += 34.0 * s;
        }
    }
    if matches!(o, Owner::Hull | Owner::Section(_)) { y += 34.0 * s }
    if let Owner::Section(id) = o { if u.i.key(Key::Delete) { a.project.boat.sections.retain(|q| q.id != id); gone = true } }
    if let Owner::Device(id) = o { if gone || u.i.key(Key::Delete) { a.project.boat.bilge.retain(|q| q.id != id); gone = true } }
    if gone { a.design.chosen = None }
    if hit || gone {
        // Kolejnosc salwy musi pasowac do liczby rur.
        let n = a.project.tubes().map_or(0, |t| (t.0 * t.1) as usize);
        if a.project.salvo.order.len() != n { a.project.salvo.order = (0..n).collect() }
        a.refresh();
    }
    y
}

