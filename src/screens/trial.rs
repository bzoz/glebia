//! Proba morska: sterowanie, wskazniki i widok.

use crate::app::App;
use crate::draw::{self, Eye, Marks};
use crate::model::{shot::Wave, trial::*, *};
use crate::paint::{alpha, blend, hex, Col, Weight::*, V2};
use crate::ui::*;

pub const LEFT: f32 = 225.0;

pub struct View {
    pub t: Trial,
    /// Przyspieszenie czasu wybrane przez gracza i to, ktore wlasnie dziala.
    pub rate: f32,
    pub now: f32,
    pub paused: bool,
    /// Srodek widoku: x swiata i glebokosc, oraz metry na wysokosc pola.
    pub cam: [f64; 2],
    pub high: f64,
    pub aim_depth: f64,
    pub next: usize,
    history: Vec<[f32; 5]>,
    sampled: f64,
    pub word: String,
    /// Czas proby, ktory minal w tej klatce, pole widoku i piksel srodka okretu w poziomie.
    pub spent: f64,
    pub field: R,
    pub at: f32,
}
impl View {
    pub fn new(p: &Project) -> View {
        let t = Trial::new(p, Sea { wave: Wave { height: 1.2, period: 7.0 }, bottom: 400.0 });
        View { cam: [0.0, 14.0], high: 100.0, rate: 1.0, now: 1.0, paused: false, aim_depth: 0.0, next: 0, history: vec![], sampled: -1.0, word: String::new(), spent: 0.0, field: [0.0; 4], at: 0.0, t }
    }
    /// Czy trwa cos, co warto ogladac w zwolnionym tempie.
    fn busy(&self) -> bool { self.t.flights.iter().any(|f| matches!(f.phase, Phase::Tube | Phase::Water | Phase::Coast { .. }) || matches!(f.phase, Phase::Burn { t } if t < 1.5)) }
    fn run(&mut self, dt: f32, shape: f64, live: Option<silnik::Size>) {
        let flying = self.t.flights.iter().any(|f| !matches!(f.phase, Phase::Done(_)));
        let opening = self.t.tubes.iter().any(|q| matches!(q, TubeState::Busy { left, .. } if *left < 3.0));
        let goal = if self.paused { 0.0 } else if self.busy() { 0.45 } else if flying || opening || self.t.crushed.is_some() { self.rate.min(1.0) } else { self.rate };
        self.now = if self.paused { 0.0 } else { goal };
        self.spent = (dt * self.now) as f64;
        self.t.step(self.spent);
        if self.t.time - self.sampled > 0.5 {
            self.sampled = self.t.time;
            let t = &self.t;
            self.history.push([t.depth as f32, t.v as f32, t.pitch as f32, t.air as f32, (t.depth / t.sheet.crush) as f32]);
            if self.history.len() > 240 { self.history.remove(0); }
        }
        // Kamera: okret i powierzchnia razem, a po odpaleniu takze rakieta.
        let t = &self.t;
        let mut top = -14.0f64;
        for f in &t.flights { if !matches!(f.phase, Phase::Done(_)) { top = top.min(-f.y - 25.0) } }
        let low = (t.depth + t.sheet.outer).max(38.0) + 18.0;
        top = top.max(low - 420.0);
        if t.depth > 130.0 && top > -20.0 { top = t.depth - 90.0 }
        let high = (low - top).max(t.sheet.length * 0.62).max(t.sheet.length * 1.12 * shape);
        let k = 1.0 - (-dt as f64 * 1.8).exp();
        self.high += (high - self.high) * k;
        self.cam[1] += ((low + top) / 2.0 - self.cam[1]) * k;
        self.cam[0] = t.x;
        // Swiat z czastek ma okno skonczonej wielkosci.
        if let Some(size) = live { (self.cam[1], self.high) = crate::scene::frame(size, t.depth, self.cam[1], self.high, 1.0 / shape) }
    }
}

fn story(t: &Trial) -> (String, Col) {
    let why = |f: &Flight, e: Fate| match e {
        Fate::Sank => "Rakieta nie doszła do powierzchni. Podejdź płycej albo zwiększ ciśnienie wyrzutu.".to_string(),
        Fate::Splash => "Makieta wyskoczyła i spadła do wody.".to_string(),
        Fate::Toppled => format!("Rakieta się przewróciła. Przy zapłonie miała {} m/s, a okręt płynął {} w.", num(f.ignition, 0), num(t.v / KNOT, 1)),
        Fate::Broke => "Rakieta pękła w rurze. Zmniejsz ciśnienie wyrzutu.".to_string(),
        Fate::Flew => "Rakieta leci. Na poligonie wyląduje za kilkanaście minut.".to_string(),
    };
    let c = NIGHT.text;
    // Bez zadnego zdarzenia liczy sie samo polozenie.
    let Some((at, e)) = t.events.last().copied() else {
        if t.venting { return ("Powietrze ucieka górą, a woda wchodzi do balastu dołem.".into(), c) }
        if !t.surfaced() { return ("Okręt wisi w wodzie: waży tyle, ile woda, którą wypiera.".into(), c) }
        return ("Okręt leży na wodzie. Puste zbiorniki balastowe trzymają go na powierzchni. Ustaw głębokość, żeby się zanurzyć.".into(), c);
    };
    let old = t.time - at > 40.0;
    match e {
        Event::Crushed(_) => ("Kadłub nie wytrzymał ciśnienia. Najdłuższy przedział zgniotło pierwszy.".into(), RED),
        Event::Leak(_) => ("Przeciek! Woda wpada do przedziału. Wynurzaj się.".into(), RED),
        Event::Creak if t.depth > 0.65 * t.sheet.crush => ("Kadłub trzeszczy. Do zgniecenia zostało niewiele.".into(), ACCENT),
        Event::Bottom => ("Okręt leży na dnie.".into(), RED),
        Event::Open(_) => ("Pokrywa się otwiera. Ciśnienie w rurze zrównuje się z wodą.".into(), c),
        Event::Fired(_) => ("Gaz wypycha rakietę z rury.".into(), c),
        Event::Broached(_) => ("Rakieta wyszła z wody. Teraz zapłon!".into(), ACCENT),
        Event::Ignited(_) => ("Silnik pracuje. Dysza prostuje lot.".into(), ACCENT),
        Event::Ended(i, f) if !old => (why(t.flights.iter().rev().find(|q| q.tube == i).unwrap(), f), if f == Fate::Flew { GREEN } else { ACCENT }),
        _ if t.orders.blow => ("Sprężone powietrze wypycha wodę z balastu dołem.".into(), c),
        _ if t.venting => ("Powietrze ucieka górą, a woda wchodzi do balastu dołem.".into(), c),
        _ if t.surfaced() => ("Okręt jest na powierzchni.".into(), c),
        _ => ("Okręt wisi w wodzie: waży tyle, ile woda, którą wypiera.".into(), c),
    }
}

pub fn show(a: &mut App, u: &mut Ui, w: f32, h: f32, dt: f32) {
    let Some(mut v) = a.trial.take() else { return };
    let s = u.s;
    let q = plan(w, h, s, LEFT);
    let f = q.field;
    v.run(dt, (f[3] / (f[2] - 66.0 * s)) as f64, a.live);
    v.field = f;
    v.at = f[0] + (f[2] - 66.0 * s) / 2.0 + (a.shape.nose() + a.shape.tail()) as f32 / 2.0 * (f[3] / v.high as f32);
    u.p.clip(Some(f));
    scene(a, &v, u, f);
    scale(&v, u, f);
    u.p.clip(None);
    let r = [f[0] + 10.0 * s, f[1] + if q.tall { 46.0 } else { 10.0 } * s, 196.0 * s, 30.0 * s];
    if let Some(i) = u.choice(r, &["Schemat", "Realistyczny"], a.live.is_some() as usize) {
        a.real = i == 1;
    }
    // Takze przy pierwszym wejsciu, zeby bylo wiadomo, skad schemat.
    if a.real && a.flat { a.real = false; a.say("Widok realistyczny potrzebuje WebGPU, a ta przeglądarka go nie włączyła.") }
    left(&mut v, u, q.left);
    right(&mut v, u, q.right);
    if u.i.key(Key::Space) && !v.paused { v.paused = true } else if u.i.key(Key::Space) { v.paused = false }
    if v.word == "projekt" { v.word.clear(); a.tab = crate::app::Tab::Design }
    if v.word == "od nowa" { v = View::new(&a.project) }
    a.trial = Some(v);
}

/// Prosty widok schematyczny.
fn scene(a: &App, v: &View, u: &mut Ui, f: R) {
    let s = u.s;
    let k = f[3] / v.high as f32;
    let y = |d: f64| f[1] + f[3] / 2.0 + (d - v.cam[1]) as f32 * k;
    let (sea, end) = (y(0.0), f[1] + f[3]);
    if a.live.is_none() {
    u.p.rect(f[0], f[1], f[2], (sea - f[1]).clamp(0.0, f[3]), 0.0, hex(0x1B3358));
    // Woda ciemnieje z glebokoscia.
    let n = 24;
    let top = sea.clamp(f[1], end);
    for i in 0..n {
        let (p, q) = (top + (end - top) * i as f32 / n as f32, top + (end - top) * (i + 1) as f32 / n as f32);
        let d = ((p - sea) / k / 160.0).clamp(0.0, 1.0);
        u.p.column(f[0], f[0] + f[2], [p.floor(); 2], [q.floor() + 0.0; 2], blend(hex(0x0D4A63), hex(0x061C30), d));
    }
    }
    let t = &v.t;
    let mid = (a.shape.nose() + a.shape.tail()) as f32 / 2.0;
    let eye = Eye { at: [f[0] + (f[2] - 66.0 * s) / 2.0 + mid * k, y(t.depth)], k, tilt: t.angle() as f32 };
    // Realistyczny okret i rakiety sa juz w obrazie swiata.
    if a.live.is_some() { return }
    draw::boat(u.p, &eye, &a.project, &a.sheet, &a.shape, (s * k / 9.0).clamp(0.5, 1.0), &Marks { chosen: None, hover: None, labels: false });
    for q in &t.flights {
        if matches!(q.phase, Phase::Done(Fate::Flew | Fate::Broke)) { continue }
        // Rakieta we wspolrzednych swiata; dziob okretu jest po lewej.
        let e = Eye { at: [f[0] + (f[2] - 66.0 * s) / 2.0 + mid * k - (q.x - v.cam[0]) as f32 * k, y(-q.y)], k, tilt: -q.tilt as f32 };
        draw::rocket(u.p, &e, &a.project.rocket, 0.0, -a.sheet.rocket.length / 2.0, s, hex(0xEAF1FF), draw::FIELD);
        if matches!(q.phase, Phase::Burn { .. }) { let b = e.to(0.0, -a.sheet.rocket.length / 2.0 - 3.0); u.p.glow(b[0], b[1], 9.0 * k, hex(0xFFB347)); u.p.glow(b[0], b[1], 4.0 * k, hex(0xFFF3D0)) }
    }
    if sea > f[1] && sea < end {
        let pts: Vec<V2> = (0..=80).map(|i| { let x = i as f32 / 80.0 * f[2]; let m = (x / k) as f64 - v.cam[0]; [f[0] + x, sea + ((m / t.sea.wave.length() - t.time / t.sea.wave.period) * std::f64::consts::TAU).sin() as f32 * t.sea.wave.height as f32 / 2.0 * k] }).collect();
        u.p.path(&pts, 2.0 * s, hex(0x9BE3F0));
    }
}

fn scale(v: &View, u: &mut Ui, f: R) {
    let s = u.s;
    let k = f[3] / v.high as f32;
    let y = |d: f64| f[1] + f[3] / 2.0 + (d - v.cam[1]) as f32 * k;
    let x = f[0] + f[2] - 66.0 * s;
    u.p.rect(x, f[1], 66.0 * s, f[3], 0.0, alpha(NIGHT.back, 0.55));
    let unit = [5.0, 10.0, 20.0, 50.0, 100.0].into_iter().find(|q| q * k as f64 > 42.0 * s as f64).unwrap_or(200.0);
    let mut d = 0.0;
    while y(d) < f[1] + f[3] {
        if y(d) > f[1] + 8.0 * s { u.right(x + 40.0 * s, y(d) + 4.0 * s, &num(d, 0), 12.0, Regular, NIGHT.sub); u.p.line([x + 47.0 * s, y(d)], [x + 58.0 * s, y(d)], 1.0 * s, NIGHT.sub) }
        d += unit;
    }
    for (d, c) in [(v.t.sheet.test, ACCENT), (v.t.sheet.crush, RED)] { if y(d) < f[1] + f[3] { u.p.rect(x + 58.0 * s, y(d) - 1.5 * s, 8.0 * s, 3.0 * s, 0.0, c); u.p.dash([f[0], y(d)], [x, y(d)], 1.0 * s, 12.0 * s, alpha(c, 0.35)) } }
    let q = y(v.t.depth).clamp(f[1] + 14.0 * s, f[1] + f[3] - 14.0 * s);
    u.p.rect(x - 14.0 * s, q - 12.0 * s, 62.0 * s, 24.0 * s, 4.0 * s, ACCENT);
    u.p.center(x + 17.0 * s, q + 5.0 * s, &format!("{} m", num(v.t.depth, 0)), 13.5 * s, Medium, INK);
}

fn left(v: &mut View, u: &mut Ui, b: R) {
    let s = u.s;
    let h = b[1] + b[3];
    let y0 = u.pane(4, b, 60.0);
    let (x, w) = (21.0 * s, 183.0 * s);
    let mut y = y0 + 32.0 * s;
    u.text(x, y, "Sterowanie", 13.5, Regular, u.l.sub);
    y += 30.0 * s;
    let deep = (v.t.sheet.crush * 1.15).min(v.t.sea.bottom);
    let t = if v.aim_depth <= 0.0 { "powierzchnia".to_string() } else { format!("{} m", num(v.aim_depth, 0)) };
    if let Some(k) = u.slider(200, x, y, w, "Głębokość", &t, (v.aim_depth / deep).sqrt() as f32) {
        let d = (k as f64).powi(2) * deep;
        v.aim_depth = if d < v.t.sheet.outer * 0.75 { 0.0 } else { d.round() };
    }
    y += 44.0 * s;
    if v.aim_depth > 0.0 { for (k, d) in [(Key::Up, -1.0), (Key::Down, 1.0)] { if u.i.key(k) { v.aim_depth = (v.aim_depth + d).max(v.t.sheet.outer) } } }
    v.t.orders.depth = v.aim_depth;
    let most = v.t.sheet.speed;
    if let Some(k) = u.slider(201, x, y, w, "Prędkość", &format!("{} w.", num(v.t.orders.speed / KNOT, 0)), (v.t.orders.speed / most) as f32) { v.t.orders.speed = (k as f64 * most / KNOT).round() * KNOT }
    y += 40.0 * s;
    let r = [10.0 * s, y, 205.0 * s, 34.0 * s];
    if v.aim_depth <= 0.0 { if u.button(r, "Zanurz na 25 m", false) { v.aim_depth = 25.0 + v.t.sheet.outer / 2.0 + v.t.sheet.hump } } else if u.button(r, "Wynurz się", false) { v.aim_depth = 0.0 }
    y += 42.0 * s;
    let r = [10.0 * s, y, 205.0 * s, 42.0 * s];
    let over = u.over(r);
    if u.colored(r, if v.t.orders.blow { "Zatrzymaj szasowanie" } else { "Szasuj balast" }, true, RED, NIGHT.text) { v.t.orders.blow = !v.t.orders.blow; if v.t.orders.blow { v.aim_depth = 0.0 } }
    let _ = over;
    if v.t.orders.blow && v.t.surfaced() { v.t.orders.blow = false }
    y += 72.0 * s;
    u.text(x, y, "Rakiety", 13.5, Regular, u.l.sub);
    y += 12.0 * s;
    let n = v.t.tubes.len();
    let order = v.t.project.salvo.order.clone();
    let ready: Vec<usize> = order.iter().copied().filter(|i| v.t.tubes[*i] == TubeState::Ready && !v.t.queue.contains(i)).collect();
    if !ready.contains(&v.next) { if let Some(i) = ready.first() { v.next = *i } }
    let (cw, ch) = (48.0 * s, 46.0 * s);
    for i in 0..n {
        let r = [10.0 * s + (i % 4) as f32 * (cw + 4.3 * s), y + (i / 4) as f32 * (ch + 5.0 * s), cw, ch];
        let on = v.next == i && ready.contains(&i);
        u.p.rect(r[0], r[1], cw, ch, 5.0 * s, if u.over(r) { u.l.edge } else { u.l.deep });
        u.p.frame(r[0], r[1], cw, ch, 5.0 * s, 1.5 * s, if on { ACCENT } else { u.l.edge });
        u.text(r[0] + 6.0 * s, r[1] + 16.0 * s, &(i + 1).to_string(), 12.5, Bold, u.l.text);
        let c = match v.t.tubes[i] { TubeState::Ready if v.t.queue.contains(&i) => ACCENT, TubeState::Ready => u.l.text, TubeState::Busy { .. } => ACCENT, TubeState::Empty { .. } => u.l.edge };
        let (cx, by) = (r[0] + cw * 0.64, r[1] + ch - 7.0 * s);
        if let TubeState::Empty { water } = v.t.tubes[i] {
            u.p.frame(cx - 5.0 * s, by - 28.0 * s, 10.0 * s, 28.0 * s, 2.0 * s, 1.2 * s, c);
            let k = (water / (v.t.sheet.after + v.t.sheet.rocket.mass / 1e3).max(0.1)).clamp(0.0, 1.0) as f32;
            u.p.rect(cx - 4.0 * s, by - 26.0 * s * k, 8.0 * s, 26.0 * s * k, 1.0, draw::WATER);
        } else {
            u.p.rect(cx - 5.0 * s, by - 20.0 * s, 10.0 * s, 20.0 * s, 1.0 * s, c);
            u.p.tri([cx - 5.0 * s, by - 20.0 * s], [cx + 5.0 * s, by - 20.0 * s], [cx, by - 30.0 * s], 0.0, c);
        }
        if u.hit(r, &format!("Rura {}", i + 1)) && ready.contains(&i) { v.next = i }
    }
    y += n.div_ceil(4) as f32 * (ch + 5.0 * s) + 10.0 * s;
    let warn = v.t.warning();
    let r = [10.0 * s, y, 205.0 * s, 46.0 * s];
    let can = !ready.is_empty() && v.t.crushed.is_none();
    if can {
        let c = if warn.is_some() { hex(0xF08A3C) } else { ACCENT };
        if u.colored(r, &format!("Odpal {}", v.next + 1), true, c, INK) || u.i.key(Key::Enter) { v.t.fire(v.next); v.rate = v.rate.min(5.0) }
        y += 56.0 * s;
        if ready.len() > 1 { if u.button([10.0 * s, y, 205.0 * s, 32.0 * s], "Cała salwa", false) { v.t.salvo() } y += 42.0 * s }
        if let Some(t) = warn { y = u.p.wrap(x, y + 12.0 * s, w, &t, 13.0 * s, hex(0xF5A868)); }
    } else {
        u.p.wrap(x, y + 14.0 * s, w, if v.t.crushed.is_some() { "Okręt stracony." } else if v.t.queue.is_empty() { "Wszystkie wyrzutnie są puste." } else { "Salwa trwa." }, 13.5 * s, u.l.sub);
        if !v.t.queue.is_empty() && u.button([10.0 * s, y + 30.0 * s, 205.0 * s, 32.0 * s], "Wstrzymaj salwę", false) { v.t.queue.clear() }
        y += 66.0 * s;
    }
    u.pane_end(4, b, 60.0, y);
    if u.button([10.0 * s, h - 50.0 * s, 100.0 * s, 32.0 * s], "Od nowa", false) { v.word = "od nowa".into() }
    if u.button([115.0 * s, h - 50.0 * s, 100.0 * s, 32.0 * s], "Popraw", false) { v.word = "projekt".into() }
}

/// Czas: w pasku u gory, a na stojacym telefonie nad widokiem.
pub fn clock(a: &mut App, u: &mut Ui, w: f32, h: f32) {
    let Some(v) = &mut a.trial else { return };
    let s = u.s;
    let tall = w < h * 0.9;
    let top = if tall { 62.0 } else { 13.0 } * s;
    let mut bx = if tall { 10.0 * s } else { w - 262.0 * s };
    for (n, r) in [("1×", 1.0), ("5×", 5.0), ("20×", 20.0)] { if u.button([bx, top, 42.0 * s, 28.0 * s], n, !v.paused && v.rate == r) { (v.rate, v.paused) = (r, false) } bx += 47.0 * s }
    if u.button([bx, top, 60.0 * s, 28.0 * s], "Pauza", v.paused) { v.paused = !v.paused }
    let t = v.t.time as i64;
    let e = if tall { 266.0 * s } else { w - 278.0 * s };
    u.right(e, top + 20.0 * s, &format!("{:02}:{:02}", t / 60, t % 60), 16.0, Medium, u.l.text);
    if v.now > 0.0 && v.now < 0.9 {
        if tall { u.text(e + 12.0 * s, top + 20.0 * s, "zwolnione tempo", 13.0, Regular, ACCENT); } else if !u.small { u.right(e - 52.0 * s, top + 20.0 * s, "zwolnione tempo", 13.0, Regular, ACCENT) }
    }
}

fn right(v: &mut View, u: &mut Ui, b: R) {
    let s = u.s;
    let y0 = u.pane(5, b, 0.0);
    let (x, wide) = (b[0] + 20.0 * s, 239.0 * s);
    let t = &v.t;
    u.text(x, y0 + 31.0 * s, "Głębokość", 13.5, Regular, u.l.sub);
    let e = u.text(x, y0 + 80.0 * s, &num(t.depth, 0), 46.0, Bold, u.l.text);
    u.text(e + 10.0 * s, y0 + 80.0 * s, "m", 20.0, Regular, u.l.sub);
    let word = if t.w > 0.05 { format!("zanurza się {} m/s", num(t.w, 1)) } else if t.w < -0.05 { format!("wynurza się {} m/s", num(-t.w, 1)) } else { String::new() };
    u.right(x + wide, y0 + 80.0 * s, &word, 13.0, Regular, GREEN);
    let (load, _) = t.load();
    let heavy = t.sheet.mass + load - t.pumped - RHO * (t.sheet.solid + t.sheet.ballast * (1.0 - t.flooded()));
    let deg = t.angle().to_degrees();
    let noise = boat::total(&t.noise());
    let loud = t.noise().iter().copied().max_by(|a, b| a.1.total_cmp(&b.1)).unwrap().0;
    let rows: [(&str, String, Option<usize>, Col); 6] = [
        ("Nadwyżka wyporu", format!("{} t", num(-heavy, 0)), None, u.l.text),
        ("Pochylenie", format!("{}° {}", num(deg.abs(), 1), if deg.abs() < 0.05 { "" } else if deg > 0.0 { "dziobem" } else { "rufą" }), Some(2), hex(0x62D2E0)),
        ("Prędkość", format!("{} w.", num(t.v / KNOT, 1)), Some(1), hex(0xF2A0B5)),
        ("Sprężone powietrze", format!("{} bar", num(250.0 * t.air / t.sheet.air.max(1.0), 0)), Some(3), hex(0x7FB2F5)),
        ("Naprężenie kadłuba", format!("{}%", num(100.0 * t.depth.max(0.0) / t.sheet.crush, 0)), Some(4), if t.depth > t.sheet.test { RED } else { GREEN }),
        ("Słychać z", if boat::heard(noise) > 1500.0 { format!("{} km", num(boat::heard(noise) / 1e3, 1)) } else { format!("{} m", num(boat::heard(noise), 0)) }, None, u.l.text),
    ];
    let mut y = y0 + 124.0 * s;
    for (n, val, line, c) in rows {
        u.row(x, y, wide, n, &val, u.l.text);
        if let Some(i) = line {
            let v: Vec<f32> = v.history.iter().map(|q| q[i]).collect();
            if v.len() > 1 {
                let (lo, hi) = v.iter().fold((f32::MAX, f32::MIN), |a, q| (a.0.min(*q), a.1.max(*q)));
                let span = (hi - lo).max([10.0, 1.0, 0.05, 200.0, 0.1][i]);
                let pts: Vec<V2> = v.iter().enumerate().map(|(k, q)| [x + wide * k as f32 / (v.len() - 1) as f32, y + 30.0 * s - (q - lo) / span * 18.0 * s]).collect();
                u.p.path(&pts, 1.6 * s, c);
            }
            y += 24.0 * s;
        }
        y += 28.0 * s;
    }
    u.text(x, y - 6.0 * s, &format!("najgłośniejsze: {loud}"), 12.5, Regular, u.l.sub);
    y += 30.0 * s;
    u.text(x, y, "Co się dzieje", 16.0, Bold, u.l.text);
    let (text, c) = story(t);
    y = u.p.wrap(x, y + 24.0 * s, wide, &text, 14.5 * s, c) + 14.0 * s;
    u.text(x, y, "Skąd ta liczba?", 14.0, Bold, ACCENT);
    y = u.p.wrap(x, y + 22.0 * s, wide, "Wypór to masa wody, którą okręt zajął miejsce. Od niego odejmujemy masę okrętu.", 13.5 * s, u.l.text);
    let push = RHO * (t.sheet.solid + t.sheet.ballast * (1.0 - t.flooded()));
    y = u.p.wrap(x, y + 2.0 * s, wide, &format!("{} m³ × 1,025 − {} t = {} t", num(push / RHO, 0), num(t.sheet.mass + load - t.pumped, 0), num(-heavy, 0)), 13.0 * s, u.l.sub);
    u.pane_end(5, b, 0.0, y);
}
