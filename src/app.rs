//! Gra: ekrany i to, co je laczy.

use crate::model::{boat::{Owner, Sheet}, order::{self, Progress}, trial::Trouble, *};
use crate::paint::{alpha, Frame, Paint, Press, Weight::*};
use crate::screens::{design, lesson, orders, rocket, trial};
use crate::scene::Scene;
use crate::shape::Shape;
use crate::ui::*;
use silnik::Setup;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tab { Orders, Design, Rocket, Trial }

/// Dokladnosci swiata od najlepszej, wszystkie na 240 x 135 m.
const GRAINS: [Setup; 4] = [Setup::HIGH, Setup::MEDIUM, Setup::LOW, Setup { per_cell: 2, ..Setup::LOW }];

/// Pilnuje, czy karta nadaza. Mediana, bo pojedyncze dlugie klatki (budowa programow karty, ukryta karta) nic nie znacza.
#[derive(Default)]
pub struct Pace { skip: usize, times: Vec<f32>, good: bool, bad: u32 }
impl Pace {
    /// Oddaje czas klatki, gdy trzeba zmniejszyc dokladnosc. Na starcie po ok. 45 klatkach, a gdy juz bylo dobrze,
    /// dopiero po trzech wolnych seriach z rzedu, zeby chwilowe obciazenie komputera nie psulo obrazu.
    pub fn slow(&mut self, lag: f32) -> Option<f32> {
        if self.skip < 15 { self.skip += 1; return None }
        self.times.push(lag);
        if self.times.len() < 30 { return None }
        let mut t = std::mem::take(&mut self.times);
        t.sort_by(f32::total_cmp);
        let mid = t[t.len() / 2];
        if mid <= 1.0 / 33.0 { (self.good, self.bad) = (true, 0); return None }
        self.bad += 1;
        if self.good && self.bad < 3 { return None }
        *self = Pace::default();
        Some(mid)
    }
}

pub struct App {
    paint: Option<Paint>,
    scroll: Scroll,
    /// Gestosc ekranu, od ktorej zalezy wielkosc napisow na telefonie.
    pub dpi: f32,
    /// Ktora karta rakiety jest widoczna, gdy dwie sie nie mieszcza.
    pub card: usize,
    saved: Option<Project>,
    /// Swiat z czastek; powstaje przy pierwszej probie.
    scene: Option<Scene>,
    /// Czy gracz chce widok realistyczny i czy karta go teraz rysuje.
    pub real: bool,
    pub live: Option<Setup>,
    /// Dokladnosc swiata: 0 najlepsza; spada, gdy karta nie nadaza.
    pub grain: usize,
    /// Sredni czas klatki [s] i ile klatek juz trwa pomiar.
    pace: Pace,
    /// Prawdziwy czas ostatniej klatki [s], nieprzyciety. Zero wylacza dobieranie dokladnosci.
    pub lag: f32,
    /// Karta bez obliczen (WebGL): zostaje schemat.
    pub flat: bool,
    pub time: f32,
    pub held: Option<u32>,
    pub marks: Vec<(R, String)>,
    pub tab: Tab,
    pub project: Project,
    pub sheet: Sheet,
    pub shape: Shape,
    /// Stan projektu przed ostatnia zmiana.
    settled: Project,
    undo: Vec<Project>,
    redo: Vec<Project>,
    pub design: design::State,
    pub trial: Option<trial::View>,
    /// Ktore zamowienie gracz wykonuje, jego medale i czy trzeba je zapisac.
    pub order: Option<usize>,
    pub progress: Progress,
    pub earned: bool,
    /// Ile bylo wyjsc z awaria: z tego numeru losuje sie nastepna.
    pub tries: u64,
    /// Zamowienie, ktore jest juz zapamietane.
    kept: Option<usize>,
    /// Trwajacy samouczek, ktore sa juz zrobione i czy trzeba to zapisac.
    pub lesson: Option<lesson::Run>,
    pub learned: [bool; lesson::ALL.len()],
    taught: bool,
    /// Krotki komunikat i ile jeszcze ma byc widoczny.
    pub toast: Option<(String, f32)>,
    pub sound: crate::sound::Sound,
}
impl Default for App {
    fn default() -> Self { Self::new() }
}
impl App {
    pub fn new() -> Self {
        let project = Project::under();
        let sheet = project.sheet();
        App {
            paint: Some(Paint::new()), scroll: Default::default(), dpi: 1.0, card: 0, saved: None, scene: None, real: true, live: None, grain: 0, pace: Pace::default(), lag: 0.0, flat: false, time: 0.0, held: None, marks: vec![], tab: Tab::Orders,
            shape: Shape::of(&project, &sheet), sheet, settled: project.clone(), project, undo: vec![], redo: vec![],
            design: Default::default(), trial: None, order: None, progress: Progress::default(), earned: false, tries: 0, kept: None, lesson: None, learned: Default::default(), taught: false, toast: None, sound: Default::default(),
        }
    }
    pub fn open(&mut self, p: Project) { self.undo.push(self.settled.clone()); self.project = p; self.settled = self.project.clone(); self.refresh(); self.design.chosen = None }
    /// Podmienia projekt na czas samouczka; nie zostawia sladu w cofaniu.
    pub fn lend(&mut self, p: Project) { self.project = p; self.settled = self.project.clone(); self.refresh(); self.design = Default::default() }
    pub fn learn(&mut self, i: usize) { self.taught |= !self.learned[i]; self.learned[i] = true }
    /// Zrobione samouczki do zapamietania, jezeli przybyl nowy.
    pub fn store_lessons(&mut self) -> Option<String> {
        std::mem::take(&mut self.taught).then(|| lesson::ALL.iter().zip(self.learned).filter(|q| q.1).map(|q| q.0.id).collect::<Vec<_>>().join(" "))
    }
    pub fn restore_lessons(&mut self, t: &str) { for id in t.split_whitespace() { if let Some(i) = lesson::ALL.iter().position(|l| l.id == id) { self.learned[i] = true } } }
    pub fn refresh(&mut self) { self.sheet = self.project.sheet(); self.shape = Shape::of(&self.project, &self.sheet) }
    pub fn say(&mut self, t: impl Into<String>) { self.toast = Some((t.into(), 5.0)) }
    /// Projekt do zapamietania, jezeli zmienil sie od ostatniego pytania.
    pub fn store(&mut self) -> Option<String> {
        // Okret z samouczka jest pozyczony, a wlasny gracza jest juz zapisany.
        if self.lesson.is_some() || self.held.is_some() || self.saved.as_ref() == Some(&self.settled) { return None }
        self.saved = Some(self.settled.clone());
        serde_json::to_string(&self.settled).ok()
    }
    /// Projekt zapamietany poprzednio. Uszkodzony zapis jest pomijany.
    pub fn restore(&mut self, t: &str) {
        let Ok(p) = serde_json::from_str::<Project>(t) else { return };
        self.open(p);
        self.undo.clear();
        self.saved = Some(self.settled.clone());
    }
    /// Medale do zapamietania, jezeli cos sie zmienilo.
    pub fn store_progress(&mut self) -> Option<String> { std::mem::take(&mut self.earned).then(|| self.progress.text()) }
    /// Nazwa zaczetego zamowienia, jezeli gracz je zmienil. Pusta oznacza swobodna probe.
    pub fn store_order(&mut self) -> Option<&'static str> {
        if self.lesson.is_some() || self.kept == self.order { return None }
        self.kept = self.order;
        Some(self.order.map_or("", |i| order::ALL[i].id))
    }
    pub fn restore_order(&mut self, id: &str) {
        self.order = order::ALL.iter().position(|o| o.id == id).filter(|i| self.progress.open(*i));
        self.kept = self.order;
    }
    /// Zaczyna zamowienie albo wraca do swobodnej proby.
    pub fn take(&mut self, i: Option<usize>) {
        if self.order != i { self.order = i; self.trial = None }
        if let Some(o) = i.map(|i| &order::ALL[i]) {
            // Na uwiezi nie ma czego poprawiac w kadlubie, wiec gra zaczyna sie od razu.
            self.go(if o.basin.is_some() { Tab::Trial } else { Tab::Design });
            let (p, b) = (self.sheet.price.round(), o.budget);
            if p > b { self.say(format!("Okręt kosztuje {} mln, a budżet to {} mln.", num(p, 0), num(b, 0))) }
        }
    }
    pub fn can_undo(&self) -> bool { self.lesson.is_none() && !self.undo.is_empty() }
    pub fn swap(&mut self, back: bool) {
        if self.lesson.is_some() { return }
        let (from, to) = if back { (&mut self.undo, &mut self.redo) } else { (&mut self.redo, &mut self.undo) };
        let Some(p) = from.pop() else { return };
        to.push(std::mem::replace(&mut self.project, p));
        self.settled = self.project.clone();
        self.refresh();
    }

    /// Cala klatka: ruch, swiat i interfejs.
    pub fn draw(&mut self, press: &mut Press, input: &Input, w: u32, h: u32, dt: f32, out: &wgpu::TextureView) {
        self.flat = press.flat;
        // Na stojacym ekranie okno swiata jest kwadratem z tej samej liczby oczek, zeby zmiescil sie dlugi okret.
        let side = |q: Setup| if w < h { let k = q.size.w * 3 / 4; Setup { size: silnik::Size { w: k, h: k, ..q.size }, ..q } } else { q };
        self.live = (self.real && !self.flat).then(|| side(GRAINS[self.grain]));
        let f = self.frame(input, w as f32, h as f32, dt);
        let mut under = false;
        if let (Tab::Trial, Some(setup), Some(v)) = (self.tab, self.live, &self.trial) {
            if self.scene.as_ref().is_some_and(|s| s.setup != setup) { self.scene = None }
            let scene = self.scene.get_or_insert_with(|| Scene::new(&press.device, &press.queue, setup));
            scene.step(&v.t, &self.shape, v.chase, v.spent, dt as f64);
            scene.draw(&v.t, out, press.format, v.field, v.at, (v.cam[1], v.high));
            under = true;
            if let Some(slow) = self.pace.slow(self.lag) {
                if self.grain + 1 < GRAINS.len() { self.grain += 1 } else if slow > 1.0 / 12.0 { self.real = false; self.say("Karta nie nadąża za cząstkami, więc wracam do schematu.") }
            }
        }
        press.draw(self.paint.as_mut().unwrap(), &f, out, under);
    }
    pub fn speak(&mut self, english: bool) { if let Some(p) = &mut self.paint { p.english = english } }
    pub fn english(&self) -> bool { self.paint.as_ref().is_some_and(|p| p.english) }
    /// Napisy, ktorych nie dalo sie przetlumaczyc; dla testow.
    pub fn untold(&self) -> Vec<String> { self.paint.as_ref().map_or(vec![], |p| p.missing.iter().cloned().collect()) }
    /// Polecenia nagrywarki i testow.
    pub fn command(&mut self, name: &str, rest: &str) {
        match name {
            "gotowiec" => self.open(match rest { "pierwszy" => Project::first(), "fala" => Project::under(), _ => Project::sixteen() }),
            "zadanie" => { let i: usize = rest.parse().unwrap(); self.open(order::ALL[i].starter()); self.take(Some(i)) }
            "samouczek" => lesson::start(self, rest.parse().unwrap()),
            "krok" => { let n = rest.parse().unwrap(); self.lesson.as_mut().expect("samouczek").step = n }
            "awaria" => { let v = self.trial.as_mut().expect("proba"); if rest == "pokrywa" { v.t.due = Some((Trouble::Lid(0), 0.0)) } else { v.t.strike(if rest == "stery" { Trouble::Planes } else { Trouble::Breach(0) }) } }
            "jezyk" => self.speak(rest == "en"),
            "schemat" => self.real = false,
            "ustaw" => { let v = self.trial.as_mut().expect("proba"); let d: f64 = rest.parse().unwrap(); v.t.submerge(d); v.aim_depth = d }
            "ziarno" => self.grain = rest.parse().unwrap(),
            "cel" => self.trial.as_mut().expect("proba").aim_depth = rest.parse().unwrap(),
            "rejs" => self.trial.as_mut().expect("proba").t.orders.speed = rest.parse::<f64>().unwrap() * KNOT,
            "wybierz" => self.design.chosen = self.sheet.parts.iter().find(|p| p.name == rest).map(|p| p.owner),
            // Sama proba bez rysowania, tyle sekund.
            "skok" => { let v = self.trial.as_mut().expect("proba"); v.t.orders.depth = v.aim_depth; for _ in 0..(rest.parse::<f32>().unwrap() * 50.0) as u32 { v.t.step(0.02) } }
            _ => panic!("nieznane polecenie {name}"),
        }
    }

    pub fn frame(&mut self, input: &Input, w: f32, h: f32, dt: f32) -> Frame {
        self.time += dt;

        if !input.left { self.held = None; self.scroll.free() }
        let (s, small) = measure(w, h, self.dpi);
        // Pod karta samouczka nic nie reaguje.
        let under = self.lesson.as_ref().is_some_and(|r| inside(r.card, input.mouse));
        if input.ctrl && input.key(Key::Z) { self.swap(!input.shift) }
        if input.ctrl && input.key(Key::Y) { self.swap(false) }
        if input.key(Key::M) { self.sound.on = !self.sound.on }
        // Ekran wypozycza czcionke i trzymany suwak na czas klatki.
        let mut paint = self.paint.take().unwrap();
        paint.clear();
        let mut scroll = std::mem::take(&mut self.scroll);
        let mut held = self.held;
        let l = if matches!(self.tab, Tab::Trial | Tab::Orders) { NIGHT } else { SHEET };
        let mut u = Ui { p: &mut paint, i: input, s, l, held: &mut held, busy: under, marks: vec![], rooms: vec![], scroll: &mut scroll, room: None, small, mute: under };
        match self.tab {
            Tab::Orders => orders::show(self, &mut u, w, h),
            Tab::Design => design::show(self, &mut u, w, h),
            Tab::Rocket => rocket::show(self, &mut u, w, h),
            Tab::Trial => trial::show(self, &mut u, w, h, dt),
        }
        self.bar(&mut u, w, h);
        if self.tab == Tab::Trial { trial::clock(self, &mut u, w, h) }
        u.mute = false;
        lesson::show(self, &mut u, w, h, dt);
        if let Some((t, left)) = &mut self.toast {
            *left -= dt;
            let k = left.min(1.0).max(0.0);
            let px = (15.0 * s).min(15.0 * s * (w - 50.0 * s) / u.p.width(t, 15.0 * s, Medium));
            let wide = u.p.width(t, px, Medium) + 36.0 * s;
            let r = [(w - wide) / 2.0, h - 92.0 * s, wide, 38.0 * s];
            u.p.rect(r[0], r[1], r[2], r[3], 9.0 * s, alpha(ACCENT, k));
            u.p.center(w / 2.0, r[1] + 24.5 * s, t, px, Medium, alpha(INK, k));
            if *left <= 0.0 { self.toast = None }
        }
        self.marks = u.marks;
        self.sound.listen(self.trial.as_ref().filter(|_| self.tab == Tab::Trial));
        self.scroll = scroll;
        self.paint = Some(paint);
        self.held = held;
        if self.held.is_none() && !input.left && self.project != self.settled {
            let was = std::mem::replace(&mut self.settled, self.project.clone());
            if self.lesson.is_none() { self.undo.push(was); self.redo.clear() }
        }
        Frame { screen: [w, h], zoom: 1.0, time: self.time, white: 1.0, ..Default::default() }
    }

    fn bar(&mut self, u: &mut Ui, w: f32, h: f32) {
        let s = u.s;
        u.p.rect(0.0, 0.0, w, 54.0 * s, 0.0, u.l.back);
        let tall = w < h * 0.9;
        let x = u.text(if tall { 14.0 } else { 24.0 } * s, 35.0 * s, "Głębia", 21.0, Bold, u.l.text);
        let name = self.project.name.clone();
        let name = self.order.map_or(name.clone(), |i| { let o = &order::ALL[i]; format!("{} · {} z {} mln", o.name, num(self.sheet.price, 0), num(o.budget, 0)) });
        if !tall { u.text(x + 17.0 * s, 35.0 * s, &name, 16.0, Regular, u.l.sub); }
        let tabs = [(Tab::Orders, "Zadania"), (Tab::Design, "Projekt"), (Tab::Rocket, "Rakieta"), (Tab::Trial, "Próba")];
        let (tw, th) = (if tall { 96.0 } else { 110.0 } * s, 33.0 * s);
        let x0 = if tall { w - tw * tabs.len() as f32 - 12.0 * s } else { (w - tw * tabs.len() as f32) / 2.0 };
        u.p.rect(x0, 11.0 * s, tw * tabs.len() as f32, th, th / 2.0, u.l.deep);
        for (i, (t, n)) in tabs.into_iter().enumerate() {
            let r = [x0 + tw * i as f32, 11.0 * s, tw, th];
            let on = self.tab == t;
            if on { u.p.rect(r[0], r[1], r[2], r[3], th / 2.0, ACCENT) } else if u.over(r) { u.p.rect(r[0], r[1], r[2], r[3], th / 2.0, u.l.edge) }
            u.p.center(r[0] + tw / 2.0, r[1] + 22.0 * s, n, 15.5 * s, Medium, if on { INK } else { u.l.text });
            if u.hit(r, n) && !on { self.go(t) }
        }
    }
    /// Nowe wyjscie w morze. Po medalu Zaliczone w wiekszych zadaniach cos sie psuje.
    pub fn sail(&mut self) -> trial::View {
        let mut v = trial::View::new(&self.project, self.order);
        if self.lesson.is_some() { v.t.sea = lesson::SEA; return v }
        let n = self.order.map_or(0, |i| order::ALL[i].surprises(self.progress.medals(i).passed));
        if n > 0 { self.tries += 1 }
        match n {
            0 => {}
            1 => { v.t.plot(self.tries); self.say("To zadanie masz już zaliczone, więc w tej próbie coś się zepsuje.") }
            _ => { v.t.plot_two(self.tries); self.say("W tym rejsie zepsują się dwie rzeczy. Nie wiadomo kiedy.") }
        }
        v
    }
    pub fn go(&mut self, t: Tab) {
        if t == Tab::Trial {
            if self.sheet.blocked() {
                let why = self.sheet.notes.iter().find(|n| n.block).unwrap().text.clone();
                return self.say(why);
            }
            if self.trial.as_ref().is_none_or(|v| v.t.project != self.project) { self.trial = Some(self.sail()) }
        }
        self.tab = t;
    }
    pub fn pick(&mut self, o: Option<Owner>) { self.design.chosen = o }
}
