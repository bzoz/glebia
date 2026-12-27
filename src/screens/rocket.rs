//! Projekt rakiety i wyrzutu.

use crate::app::App;
use crate::draw::{self, Eye};
use crate::model::{shot::*, *};
use crate::paint::{alpha, hex, Weight::*, V2};
use crate::ui::*;

pub fn show(a: &mut App, u: &mut Ui, w: f32, h: f32) {
    let s = u.s;
    let q = plan(w, h, s, 300.0);
    let f = q.field;
    let end = f[1] + f[3];
    u.p.rect(f[0], f[1], f[2], f[3], 0.0, draw::FIELD);
    let step = 50.0 * s;
    for i in 0..40 {
        let c = alpha(draw::LINE, if i % 4 == 0 { 0.10 } else { 0.05 });
        let (x, y) = (f[0] + i as f32 * step, f[1] + i as f32 * step);
        if x < f[0] + f[2] { u.p.line([x, f[1]], [x, end], 1.0, c) }
        if y < end { u.p.line([f[0], y], [f[0] + f[2], y], 1.0, c) }
    }
    drawing(a, u, f);
    let y = f[1] + f[3] * 0.40;
    let half = (f[2] - 42.0 * s) / 2.0;
    let high = end - y - 16.0 * s;
    if f[2] > 800.0 * s {
        path(a, u, [f[0] + 14.0 * s, y, half, high]);
        tube(a, u, [f[0] + 28.0 * s + half, y, half, high]);
    } else {
        // Dwie karty obok siebie bylyby za waskie: zostaje jedna, z wyborem.
        let r = [f[0] + 9.0 * s, y, f[2] - 18.0 * s, end - y - 9.0 * s];
        if let Some(i) = u.choice([r[0], y, r[2], 30.0 * s], &["Droga przez wodę", "Czy się zmieści"], a.card) { a.card = i }
        let r = [r[0], y + 36.0 * s, r[2], r[3] - 36.0 * s];
        if a.card == 0 { path(a, u, r) } else { tube(a, u, r) }
    }
    left(a, u, q.left);
    right(a, u, q.right);
}

fn drawing(a: &App, u: &mut Ui, f: R) {
    let s = u.s;
    let rk = &a.sheet.rocket;
    let k = ((f[2] - 160.0 * s) / rk.length as f32).min(f[3] * 0.17 / rk.diameter as f32);
    let x0 = f[0] + (f[2] - rk.length as f32 * k) / 2.0;
    let cy = f[1] + f[3] * 0.2;
    // Dziob w lewo: pion rakiety lezy na osi x ekranu.
    let eye = Eye { at: [x0 + rk.length as f32 * k, cy], k, tilt: std::f32::consts::FRAC_PI_2 };
    draw::rocket(u.p, &eye, &a.project.rocket, 0.0, 0.0, s * 1.4, hex(0xD5E2FA), draw::FIELD);
    let d = rk.diameter;
    let mut z = 0.0;
    let below = cy + d as f32 * k * 0.5 + 26.0 * s;
    for (i, st) in a.project.rocket.stages.iter().enumerate() {
        z += 0.5 * d;
        let (p, q) = (eye.to(0.0, z)[0], eye.to(0.0, z + st.length)[0]);
        u.p.rect(q, cy - d as f32 * k * 0.36, p - q, d as f32 * k * 0.72, 4.0 * s, if st.fuel.liquid() { hex(0xD98B4A) } else { hex(0x7A8FB8) });
        if !st.fuel.liquid() { u.p.rect(q, cy - d as f32 * k * 0.07, p - q, d as f32 * k * 0.14, 0.0, draw::FIELD) }
        u.p.center((p + q) / 2.0, below, &format!("Człon {}", i + 1), 14.0 * s, Medium, draw::LINE);
        u.p.center((p + q) / 2.0, below + 18.0 * s, &format!("{}, {} t", st.fuel.name(), num(rk.stages[i].fuel / 1e3, 1)), 12.5 * s, Regular, SHEET.sub);
        z += st.length;
    }
    let nose = eye.to(0.0, rk.length - d * 0.5);
    u.p.center(nose[0], below, "Ładunek", 14.0 * s, Medium, draw::LINE);
    u.p.center(nose[0], below + 18.0 * s, &format!("{} kg", num(a.project.rocket.payload, 0)), 12.5 * s, Regular, SHEET.sub);
    let top = cy - d as f32 * k * 0.5 - 22.0 * s;
    let (p, q) = (eye.to(0.0, rk.length)[0], eye.to(0.0, 0.0)[0]);
    u.p.line([p, top], [q, top], 1.0 * s, draw::LINE);
    for x in [p, q] { u.p.line([x, top - 5.0 * s], [x, top + 5.0 * s], 1.0 * s, draw::LINE) }
    u.p.center((p + q) / 2.0, top - 8.0 * s, &format!("{} m, średnica {} m, {} t", num(rk.length, 1), num(d, 2), num(rk.mass / 1e3, 1)), 14.0 * s, Medium, draw::LINE);
}

/// Predkosc rakiety w drodze z wyrzutni nad wode dla kilku glebokosci.
fn path(a: &App, u: &mut Ui, r: R) {
    let s = u.s;
    card(u, r, "Droga przez wodę", "prędkość rakiety, zależnie od głębokości pokrywy");
    let Some((_, _, t)) = a.project.tubes() else { return };
    let (x0, x1, y0, y1) = (r[0] + 44.0 * s, r[0] + r[2] - 18.0 * s, r[1] + 58.0 * s, r[1] + r[3] - 40.0 * s);
    if t.launch == Launch::Lift {
        u.p.wrap(r[0] + 16.0 * s, r[1] + 80.0 * s, r[2] - 32.0 * s, "Winda podnosi rakietę nad pokład i silnik rusza na powietrzu. Okręt musi być wynurzony i prawie poziomy. Żeby strzelać spod wody, wybierz wyrzut powietrzem albo gazem.", 14.5 * s, draw::LINE);
        return;
    }
    let wave = Wave { height: 2.0, period: 7.0 };
    let shots: Vec<Shot> = (0..=60).map(|h| eject(&a.sheet.slug, h as f64, t.pressure, 1.0, &wave)).collect();
    let most = (shots[0].muzzle * 1.15).max(10.0);
    let px = |h: f64| x0 + (h / 60.0) as f32 * (x1 - x0);
    let py = |v: f64| y1 - (v / most) as f32 * (y1 - y0);
    let unit = if most > 30.0 { 10.0 } else { 5.0 };
    let mut v = 0.0;
    while v < most { u.p.line([x0, py(v)], [x1, py(v)], 1.0, alpha(draw::LINE, 0.12)); u.right(x0 - 8.0 * s, py(v) + 4.0 * s, &num(v, 0), 11.5, Regular, SHEET.sub); v += unit }
    for h in [0, 15, 30, 45, 60] { u.p.center(px(h as f64), y1 + 17.0 * s, &format!("{h} m"), 11.5 * s, Regular, SHEET.sub) }
    // Bezpieczny zapas: co najmniej 5 m/s przy zaplonie.
    let last = shots.iter().rposition(|q| q.out && q.ignition >= 5.0);
    if let Some(n) = last { u.p.rect(x0, y0, px(n as f64) - x0, y1 - y0, 0.0, alpha(GREEN, 0.10)) }
    u.p.line([x0, py(shots[0].muzzle)], [x1, py(shots[0].muzzle)], 2.0 * s, hex(0x9BD3F5));
    let line: Vec<V2> = shots.iter().enumerate().filter(|q| q.1.out).map(|(h, q)| [px(h as f64), py(q.tail)]).collect();
    u.p.path(&line, 2.5 * s, ACCENT);
    u.text(x0 + 8.0 * s, py(shots[0].muzzle) - 8.0 * s, "z wyrzutni", 12.5, Medium, hex(0x9BD3F5));
    if let Some(q) = line.get(line.len() / 3) { u.text(q[0] + 6.0 * s, q[1] - 10.0 * s, "nad wodą", 12.5, Medium, ACCENT); }
    let t = match last { Some(60) => "Wystartuje nawet z 60 m.".to_string(), Some(n) => format!("Wystartuje najgłębiej z {n} m."), None => "Za słabo: nie wystartuje spod wody.".to_string() };
    u.right(x1, r[1] + 27.0 * s, &t, 13.5, Bold, if last.is_some() { GREEN } else { ACCENT });
}

/// Rakieta w przekroju kadluba, w tej samej skali.
fn tube(a: &App, u: &mut Ui, r: R) {
    let s = u.s;
    card(u, r, "Czy się zmieści", "przekrój kadłuba");
    let sh = &a.sheet;
    let [w, long] = sh.tube;
    let (ro, ri) = (sh.outer / 2.0, sh.outer / 2.0 - 0.35);
    let k = (r[3] - 90.0 * s) / (sh.outer + sh.hump + 1.0) as f32;
    let c = [r[0] + r[2] * 0.40, r[1] + r[3] - 22.0 * s - ro as f32 * k];
    let eye = Eye { at: c, k, tilt: 0.0 };
    if sh.hump > 0.05 { let (g, y) = ((w * 1.6) as f32 * k, (ro + sh.hump) as f32 * k); u.p.rect(c[0] - g, c[1] - y, 2.0 * g, y, 1.2 * k, draw::FILL); u.p.frame(c[0] - g, c[1] - y, 2.0 * g, y, 1.2 * k, 1.5 * s, draw::LINE) }
    u.p.disc(c[0], c[1], ro as f32 * k, hex(0x1A458F));
    u.p.ring(c[0], c[1], ro as f32 * k, 3.0 * s, draw::LINE);
    let _ = ri;
    let base = ro + sh.hump - long;
    let rows = a.project.tubes().map_or(1, |t| t.0);
    for i in 0..rows {
        let x = if rows == 1 { 0.0 } else { (i as f64 - 0.5) * (w * 1.35) };
        let (p, q) = (eye.to(x + w / 2.0, base + long), eye.to(x - w / 2.0, base));
        u.p.rect(p[0], p[1], q[0] - p[0], q[1] - p[1], 3.0 * s, hex(0x153A7C));
        u.p.frame(p[0], p[1], q[0] - p[0], q[1] - p[1], 3.0 * s, 2.0 * s, ACCENT);
        draw::rocket(u.p, &eye, &a.project.rocket, x, base + 0.5, s, hex(0xD5E2FA), draw::FIELD);
    }
    let x = r[0] + r[2] * 0.72;
    let wide = r[2] * 0.26;
    let mut y = r[1] + 80.0 * s;
    for (n, v) in [("Kadłub", format!("{} m", num(sh.outer, 1))), ("Wyrzutnia", format!("{} m", num(long, 1))), ("Garb", format!("{} m", num(sh.hump, 1)))] { u.row(x, y, wide, n, &v, draw::LINE); y += 24.0 * s }
    let t = if sh.hump > 0.05 { "Wyrzutnia wystaje. Garb ją przykrywa, ale hamuje okręt i hałasuje." } else { "Rakieta mieści się w kadłubie." };
    u.p.wrap(x, y + 8.0 * s, wide, t, 13.0 * s, SHEET.sub);
}

fn card(u: &mut Ui, r: R, name: &str, sub: &str) {
    let s = u.s;
    u.p.rect(r[0], r[1], r[2], r[3], 8.0 * s, alpha(SHEET.back, 0.75));
    u.p.frame(r[0], r[1], r[2], r[3], 8.0 * s, 1.0 * s, SHEET.edge);
    u.text(r[0] + 14.0 * s, r[1] + 27.0 * s, name, 16.0, Bold, draw::LINE);
    u.text(r[0] + 14.0 * s, r[1] + 45.0 * s, sub, 12.5, Regular, SHEET.sub);
}

fn left(a: &mut App, u: &mut Ui, b: R) {
    let s = u.s;
    let edge = if b[2] < 260.0 * s { 14.0 } else { 22.0 } * s;
    let (x, wide) = (edge, b[2] - 2.0 * edge);
    let mut y = u.pane(2, b, 0.0) + 34.0 * s;
    let mut hit = false;
    let gap = 42.0 * s;
    let rk = &mut a.project.rocket;
    u.text(x, y, "Rakieta", 17.0, Bold, u.l.text);
    y += 28.0 * s;
    hit |= u.dial(100, [x, y, wide], "Średnica", "m", &mut rk.diameter, [0.8, 2.4], 0.01);
    y += gap;
    hit |= u.dial(101, [x, y, wide], "Ładunek", "kg", &mut rk.payload, [300.0, 3000.0], 50.0);
    y += gap;
    if let Some(i) = u.choice([x, y - 6.0 * s, wide, 30.0 * s], &["1 człon", "2 człony", "3 człony"], rk.stages.len() - 1) {
        let last = *rk.stages.last().unwrap();
        rk.stages.resize(i + 1, Stage { length: (last.length * 0.45).max(0.3), ..last });
        hit = true;
    }
    y += 54.0 * s;
    for (i, q) in rk.stages.iter_mut().enumerate() {
        u.text(x, y, &format!("Człon {}", i + 1), 15.0, Bold, u.l.text);
        y += 12.0 * s;
        let names: Vec<&str> = Fuel::ALL.iter().map(|f| f.name()).collect();
        let on = Fuel::ALL.iter().position(|f| *f == q.fuel).unwrap();
        for (row, part) in [(0usize, 0..2usize), (1, 2..5)] {
            let sel = if part.contains(&on) { on - part.start } else { 9 };
            if let Some(k) = u.choice([x, y + 34.0 * s * row as f32, wide, 29.0 * s], &names[part.clone()], sel) { q.fuel = Fuel::ALL[part.start + k]; hit = true }
        }
        y += 88.0 * s;
        hit |= u.dial(110 + i as u32 * 2, [x, y, wide], "Długość paliwa", "m", &mut q.length, [0.3, 9.0], 0.1);
        y += gap;
        hit |= u.dial(111 + i as u32 * 2, [x, y, wide], "Czas palenia", "s", &mut q.burn, [30.0, 130.0], 1.0);
        y += gap + 6.0 * s;
    }
    if let Some((_, _, t)) = a.project.tubes_mut() {
        u.text(x, y, "Wyrzut", 15.0, Bold, u.l.text);
        y += 12.0 * s;
        if let Some(i) = u.choice([x, y, wide, 30.0 * s], &["Winda", "Powietrze", "Gaz i para"], t.launch as usize) { t.launch = [Launch::Lift, Launch::Air, Launch::Gas][i]; hit = true }
        y += 58.0 * s;
        if t.launch != Launch::Lift {
            let mut mpa = t.pressure / 1e3;
            if u.dial(120, [x, y, wide], "Nadciśnienie wyrzutu", "MPa", &mut mpa, [0.1, if t.launch == Launch::Gas { 2.0 } else { 0.9 }], 0.05) { t.pressure = mpa * 1e3; hit = true }
            y += gap;
        }
    }
    u.pane_end(2, b, 0.0, y);
    if hit { a.refresh() }
}

fn right(a: &mut App, u: &mut Ui, b: R) {
    let s = u.s;
    let (w, h) = (b[0] + b[2], b[1] + b[3]);
    let y0 = u.pane(3, b, 84.0);
    let (x, wide) = (w - 258.0 * s, 239.0 * s);
    let q = a.sheet.rocket.clone();
    u.text(x, y0 + 31.0 * s, "Zasięg", 13.5, Regular, u.l.sub);
    let e = u.text(x, y0 + 80.0 * s, &num(q.range, 0), 46.0, Bold, u.l.text);
    u.text(e + 10.0 * s, y0 + 80.0 * s, "km", 20.0, Regular, u.l.sub);
    let top = y0 + 120.0 * s;
    let mut y = super::orders::wants(a, u, x, top, wide, &["Zasięg", "Ładunek", "Wyrzut", "Sprawne po rejsie", "Koszt"]);
    if y > top { y += 14.0 * s }
    let rows = [
        ("Zapas prędkości", format!("{} m/s", num(q.dv, 0))),
        ("Straty na ciężar i powietrze", format!("{} m/s", num(q.losses, 0))),
        ("Prędkość na końcu", format!("{} m/s", num(q.speed.max(0.0), 0))),
        ("Ciąg do ciężaru", num(q.lift, 2)),
        ("Masa", format!("{} t", num(q.mass / 1e3, 1))),
        ("Cena jednej", format!("{} mln", num(q.price, 1))),
        ("Sprawne po 90 dniach", format!("{} z 100", a.project.rocket.ready(100, 90.0))),
    ];
    for (n, v) in rows { u.row(x, y, wide, n, &v, u.l.text); y += 26.0 * s }
    if let Some((_, _, t)) = a.project.tubes().filter(|t| t.2.launch != Launch::Lift) {
        y += 16.0 * s;
        u.text(x, y, "Odpalenie z 25 m", 15.0, Bold, u.l.text);
        y += 26.0 * s;
        let e = eject(&a.sheet.slug, 25.0, t.pressure, 1.0, &Wave { height: 2.0, period: 7.0 });
        for (n, v, bad) in [
            ("Przyspieszenie w rurze", format!("{} g", num(e.g, 1)), e.g > 10.0),
            ("Ciśnienie gazu", format!("{} bar", num(e.gas, 1)), false),
            ("Prędkość nad wodą", if e.out { format!("{} m/s", num(e.tail, 1)) } else { "nie wyjdzie".into() }, !e.out),
            ("Przechył w locie", format!("{}°", num(e.tilt.to_degrees(), 0)), e.tilt > 0.43),
        ] { u.row(x, y, wide, n, &v, if bad { ACCENT } else { u.l.text }); y += 26.0 * s }
        y += 16.0 * s;
        u.text(x, y, "Skąd ta liczba?", 14.0, Bold, ACCENT);
        y = u.p.wrap(x, y + 22.0 * s, wide, "Ciśnienie razy przekrój rakiety to siła, która ją wypycha. Po odjęciu ciężaru zostaje przyspieszenie.", 13.5 * s, u.l.text);
        let area = a.sheet.slug.area();
        y = u.p.wrap(x, y + 4.0 * s, wide, &format!("{} kPa × {} m² / {} t − 9,8 = {} m/s²", num(t.pressure, 0), num(area, 2), num(q.mass / 1e3, 1), num(e.g * G, 0)), 13.0 * s, u.l.sub);
    }
    u.pane_end(3, b, 84.0, y);
    if u.colored([w - 268.0 * s, h - 74.0 * s, 258.0 * s, 50.0 * s], "Wypłyń na próbę", !a.sheet.blocked(), ACCENT, INK) { a.go(crate::app::Tab::Trial) }
}
