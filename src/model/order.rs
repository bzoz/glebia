//! Zamowienia: cele, budzet, medale i postep gracza. Czesc 5 z docs/projekt.md.
//! Cele czyta sie z samej proby (`Trial`), wiec wynik nie zalezy od tego, jak czesto ekran pyta.

use super::{shot::Wave, trial::*, *};
use crate::ui::num;

/// Ile metrow moze zabraknac do glebokosci z celu. Automat dochodzi do zadanej glebokosci powoli,
/// a po strzale okret faluje; wzorcowy wraca z zapasem do 0,8 m.
pub const SLACK: f64 = 1.0;

/// Co trzeba zrobic. Glebokosci przy strzale licza sie od pokrywy, inaczej strzal z powierzchni omijalby cel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Need {
    /// Glebokosc osi kadluba [m].
    Deep(f64),
    /// Powrot na powierzchnie z tej glebokosci.
    Back(f64),
    /// Powrot z tej glebokosci bez przecieku.
    Dry(f64),
    /// Rakieta z windy na tyle km.
    Lift(f64),
    /// Tyle skokow makiety: glebokosc pokrywy, wysokosc ogona nad woda [m].
    Hops { count: usize, hatch: f64, height: f64 },
    /// Tyle skokow z rzedu w tym przedziale wysokosci.
    Even { count: usize, hatch: f64, low: f64, high: f64 },
    /// Rakieta wychodzi z wody.
    Exit { hatch: f64 },
    Range { hatch: f64, km: f64 },
    /// Dwa udane strzaly w tylu sekundach.
    Pair { hatch: f64, within: f64 },
}

#[derive(Clone, Debug, PartialEq)]
pub enum State { Todo, Doing { share: f64, text: String }, Done }
impl State {
    pub fn done(&self) -> bool { *self == State::Done }
    /// Postep 0-1.
    pub fn share(&self) -> f64 { match self { State::Todo => 0.0, State::Doing { share, .. } => *share, State::Done => 1.0 } }
    pub fn text(&self) -> &str { match self { State::Todo => "", State::Doing { text, .. } => text, State::Done => "zrobione" } }
}
fn doing(share: f64, text: String) -> State { State::Doing { share: share.clamp(0.0, 0.99), text } }

#[derive(Clone, Copy, Debug)]
pub struct Goal { pub text: &'static str, pub need: Need }

#[derive(Clone, Copy, Debug)]
pub struct Order {
    /// Nazwa w zapisie: nie zmieniac, bo gracze straca medale.
    pub id: &'static str,
    pub name: &'static str,
    pub brief: &'static str,
    pub goals: [Goal; 3],
    /// Wyczyn na medal Popis.
    pub feat: Goal,
    /// Najwieksza cena na medal Zaliczone i na medal Oszczedny [mln].
    pub budget: f64,
    pub thrifty: f64,
    pub sea: Sea,
    /// Basen prob: makiety, okret na uwiezi z pokrywa na tej glebokosci.
    pub basin: Option<f64>,
}

/// Progi Oszczedny: najtanszy znaleziony projekt, ktory spelnia liczby celow przy najmniejszym reaktorze 30 MW, poszyciu 12 mm
/// i zezie z gotowca, plus jedna trzecia roznicy do gotowca, w gore do 5 mln. Najtanszy i gotowiec: 151 i 188, 152 i 187, 159 i 238.
/// O cenie decyduje reaktor: 1 MW to ok. 1,6 mln razem z maszynownia i krotszym kadlubem.
pub const ALL: [Order; 3] = [
    Order {
        id: "zanurzenie",
        name: "Pierwsze zanurzenie",
        brief: "Urząd Prób chce zobaczyć, że okręt umie zejść pod wodę i wrócić. Na koniec wystrzel rakietę z windy, stojąc na powierzchni.",
        goals: [
            Goal { text: "Zejdź na 60 m", need: Need::Deep(60.0) },
            Goal { text: "Wróć na powierzchnię", need: Need::Back(60.0) },
            Goal { text: "Wystrzel z windy rakietę na 300 km", need: Need::Lift(300.0) },
        ],
        // Gotowiec cieknie od 146 m (0,9 ze 162 m), wiec potrzebuje poszycia 19 mm.
        feat: Goal { text: "Zejdź na 150 m bez przecieku i wróć", need: Need::Dry(150.0) },
        budget: 200.0,
        thrifty: 165.0,
        // Kolysze o 0,6 stopnia, winda wytrzymuje 1,5.
        sea: Sea { wave: Wave { height: 0.8, period: 6.0 }, bottom: 400.0 },
        basin: None,
    },
    Order {
        id: "korek",
        name: "Korek",
        brief: "Powietrze ma wypchnąć makietę rakiety spod wody jak korek z butelki. Okręt stoi na uwięzi w Basenie Prób, makieta nie ma silnika.",
        goals: [
            Goal { text: "Makieta skacze 10 m nad wodę, pokrywa na 15 m", need: Need::Hops { count: 1, hatch: 15.0, height: 10.0 } },
            Goal { text: "Drugi taki skok", need: Need::Hops { count: 2, hatch: 15.0, height: 10.0 } },
            Goal { text: "Trzeci taki skok", need: Need::Hops { count: 3, hatch: 15.0, height: 10.0 } },
        ],
        // Jeden krok suwaka, 0,05 MPa, zmienia skok o 3,4 m, wiec w przedzial 2 m trafia tylko jedno ustawienie: dla gotowca 0,35 MPa.
        feat: Goal { text: "Trzy skoki z rzędu, każdy od 10 do 12 m", need: Need::Even { count: 3, hatch: 15.0, low: 10.0, high: 12.0 } },
        budget: 205.0,
        thrifty: 165.0,
        sea: Sea { wave: Wave::CALM, bottom: 100.0 },
        basin: Some(15.0),
    },
    Order {
        id: "fala",
        name: "Spod fali",
        brief: "Pierwsza prawdziwa rakieta spod wody. Silnik zapala się dopiero nad falą, a prąd wody przewraca ją, gdy okręt płynie za szybko.",
        goals: [
            Goal { text: "Wypchnij rakietę nad wodę, pokrywa na 25 m", need: Need::Exit { hatch: 25.0 } },
            Goal { text: "Doleć z tej głębokości na 1000 km", need: Need::Range { hatch: 25.0, km: 1000.0 } },
            Goal { text: "Drugi udany strzał w ciągu 5 min", need: Need::Pair { hatch: 25.0, within: 300.0 } },
        ],
        // Gotowiec moze strzelac z 25 m do 12 wezlow, a z 45 m tylko do 4.
        feat: Goal { text: "Oba strzały z pokrywą na 45 m", need: Need::Pair { hatch: 45.0, within: 300.0 } },
        budget: 255.0,
        thrifty: 190.0,
        sea: Sea { wave: Wave { height: 2.5, period: 8.0 }, bottom: 400.0 },
        basin: None,
    },
];

fn clock(s: f64) -> String { let s = s.max(0.0) as i64; format!("{}:{:02}", s / 60, s % 60) }

/// Na jaka wysokosc nad woda wyskoczyl ogon [m].
pub fn hop(t: &Trial, f: &Flight) -> f64 { f.top - t.sheet.rocket.length / 2.0 }
/// Najwieksza glebokosc osi, zanim kadlub pekl.
pub fn deepest(t: &Trial) -> f64 { t.lost.map_or(t.deepest, |l| l.depth) }
pub fn from(f: &Flight, hatch: f64) -> bool { f.hatch >= hatch - SLACK }
pub fn flew(f: &Flight) -> bool { f.phase == Phase::Done(Fate::Flew) }

impl Need {
    /// Stan celu wprost z proby. Tanie, mozna wolac w kazdej klatce.
    pub fn state(&self, t: &Trial) -> State {
        let lift = t.project.tubes().is_some_and(|q| q.2.launch == Launch::Lift);
        let up = t.surfaced() && t.flooded() < 0.02 && t.crushed.is_none();
        let live = t.flights.iter().rev().find(|f| !matches!(f.phase, Phase::Done(_)));
        let flying = |f: &Flight| doing(0.5 + 0.5 * f.y / 2000.0, format!("rakieta leci, {} m", num(f.y.max(0.0), 0)));
        // Dopoki okret nie zszedl dosc gleboko, licza sie metry pokrywy.
        let sink = |want: f64| {
            let h = t.hatch();
            if h < 0.0 { State::Todo } else if h < want - SLACK { doing(0.5 * h / want, format!("pokrywa na {} m z {}", num(h, 0), num(want, 0))) } else { doing(0.5, format!("pokrywa na {} m, można strzelać", num(h, 0))) }
        };
        match *self {
            Need::Deep(m) => {
                let d = deepest(t);
                if d >= m - SLACK { State::Done } else if d < t.sheet.outer { State::Todo } else { doing(d / m, format!("{} m z {}", num(d, 0), num(m, 0))) }
            }
            Need::Back(m) => {
                let d = deepest(t);
                if d < m - SLACK { State::Todo }
                else if up { State::Done }
                else if t.depth > t.sheet.outer * 0.75 { doing(0.8 * (1.0 - t.depth / d), format!("do powierzchni {} m", num(t.depth, 0))) }
                else { doing(0.8 + 0.2 * (1.0 - t.flooded()), format!("balast pusty w {}%", num(100.0 * (1.0 - t.flooded()), 0))) }
            }
            Need::Dry(m) => {
                if t.events.iter().any(|e| matches!(e.1, Event::Leak(_))) { return doing(0.0, "był przeciek".into()) }
                match Need::Deep(m).state(t) {
                    State::Done => match Need::Back(m).state(t) { State::Doing { share, text } => doing(0.5 + 0.5 * share, text), s => s },
                    State::Doing { share, text } => doing(0.5 * share, text),
                    s => s,
                }
            }
            Need::Lift(km) => {
                if !lift { return State::Todo }
                let far = t.sheet.rocket.range;
                if t.flights.iter().any(flew) { return if far >= km { State::Done } else { doing(0.9 * far / km, format!("zasięg {} km z {}", num(far, 0), num(km, 0))) } }
                if let Some(f) = live { return flying(f) }
                t.tubes.iter().find_map(|q| if let TubeState::Busy { left, all } = q { Some(doing(0.5 * (1.0 - left / all), format!("winda jedzie, jeszcze {} s", num(*left, 0)))) } else { None }).unwrap_or(State::Todo)
            }
            Need::Hops { count, hatch, height } => {
                if !t.dummy { return State::Todo }
                let good = t.flights.iter().filter(|f| from(f, hatch) && hop(t, f) >= height).count();
                if good >= count { return State::Done }
                if good + 1 < count { return State::Todo }
                match t.flights.last().map(|f| hop(t, f)) { Some(h) if h > 0.0 && h < height => doing(h / height, format!("{} m z {}", num(h, 1), num(height, 0))), _ => State::Todo }
            }
            Need::Even { count, hatch, low, high } => {
                if !t.dummy { return State::Todo }
                let ends = || t.flights.iter().filter(|f| matches!(f.phase, Phase::Done(_)));
                let row = ends().fold(0, |n, f| if n >= count { n } else if from(f, hatch) && (low..=high).contains(&hop(t, f)) { n + 1 } else { 0 });
                if row >= count { return State::Done }
                ends().last().map_or(State::Todo, |f| doing(row as f64 / count as f64, format!("{} z {}, ostatni {} m", row, count, num(hop(t, f).max(0.0), 1))))
            }
            Need::Exit { hatch } => if !lift && t.flights.iter().any(|f| from(f, hatch) && hop(t, f) > 0.0) { State::Done } else { sink(hatch) },
            Need::Range { hatch, km } => {
                let far = t.sheet.rocket.range;
                if t.flights.iter().any(|f| flew(f) && from(f, hatch)) { return if far >= km { State::Done } else { doing(0.9 * far / km, format!("zasięg {} km z {}", num(far, 0), num(km, 0))) } }
                match live { Some(f) if from(f, hatch) => flying(f), _ => sink(hatch) }
            }
            Need::Pair { hatch, within } => {
                let good: Vec<f64> = t.flights.iter().filter(|f| flew(f) && from(f, hatch)).map(|f| f.time).collect();
                if good.windows(2).any(|q| q[1] - q[0] <= within) { return State::Done }
                let Some(last) = good.last() else { return match live { Some(f) if from(f, hatch) => doing(0.25, "pierwsza rakieta leci".into()), _ => match sink(hatch) { State::Doing { share, text } => doing(0.5 * share, text), s => s } } };
                match live {
                    Some(f) if from(f, hatch) && f.time - last <= within => doing(0.75, "druga rakieta leci".into()),
                    _ if t.time - last <= within => doing(0.5, format!("na drugi strzał zostało {}", clock(within - (t.time - last)))),
                    _ => doing(0.0, format!("od ostatniego strzału minęło {}", clock(t.time - last))),
                }
            }
        }
    }
}

impl Order {
    /// Gotowiec, ktorym da sie zaliczyc to zamowienie.
    pub fn starter(&self) -> Project {
        match self.id {
            "zanurzenie" => Project::first(),
            "korek" => {
                // Okret nr 4 z jedna wyrzutnia i mniejszym reaktorem.
                let mut p = Project::under();
                p.name = self.name.into();
                p.boat.hull.length = 46.0;
                p.boat.sail = 46.0 * 0.22;
                for s in &mut p.boat.sections { if let SectionKind::Reactor { heat, .. } = &mut s.kind { *heat = 44.0 } }
                for q in &mut p.boat.bilge { q.x *= 46.0 / 57.0; if let DeviceKind::Trim { arm, .. } = &mut q.kind { *arm = 46.0 * 0.7 } }
                if let Some((_, columns, tube)) = p.tubes_mut() { (*columns, tube.pressure) = (1, 400.0) }
                p.salvo.order = vec![0];
                let _ = p.balance();
                p
            }
            _ => Project::under(),
        }
    }
    /// Proba w warunkach z zamowienia: fala, dno, a dla Korka uwiez, makiety i od razu wlasciwa glebokosc.
    pub fn trial(&self, p: &Project) -> Trial {
        let mut t = Trial::new(p, self.sea);
        if let Some(h) = self.basin {
            (t.dummy, t.fixed) = (true, true);
            t.submerge(h + t.sheet.outer / 2.0 + t.sheet.hump);
        }
        t
    }
    /// Ceny porownuje sie tak, jak widzi je gracz: w calych milionach.
    pub fn affordable(&self, price: f64) -> bool { price.round() <= self.budget }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Medals { pub passed: bool, pub thrifty: bool, pub feat: bool }
impl Medals {
    pub const NAMES: [&'static str; 3] = ["Zaliczone", "Oszczędny", "Popis"];
    pub fn all(&self) -> [bool; 3] { [self.passed, self.thrifty, self.feat] }
}

/// Jedno podejscie do zamowienia, czyli jedna proba. Raz zaliczony cel zostaje zaliczony.
#[derive(Clone, Debug)]
pub struct Run { pub order: &'static Order, pub goals: [State; 3], pub feat: State }
impl Run {
    pub fn new(order: &'static Order) -> Run { Run { order, goals: [State::Todo, State::Todo, State::Todo], feat: State::Todo } }
    /// Wolac w kazdej klatce po `Trial::step`.
    pub fn update(&mut self, t: &Trial) {
        let needs = self.order.goals.iter().chain([&self.order.feat]);
        for (s, g) in self.goals.iter_mut().chain([&mut self.feat]).zip(needs) { if !s.done() { *s = g.need.state(t) } }
    }
    pub fn done(&self) -> bool { self.goals.iter().all(State::done) }
    /// Kazdy medal wymaga wszystkich celow i ceny w budzecie; Popis i Oszczedny wolno zdobyc roznymi projektami.
    pub fn medals(&self, t: &Trial) -> Medals {
        let price = t.sheet.price;
        let passed = self.done() && self.order.affordable(price);
        Medals { passed, thrifty: passed && price.round() <= self.order.thrifty, feat: passed && self.feat.done() }
    }
    /// Jedno zdanie o wyniku podejscia.
    pub fn verdict(&self, t: &Trial) -> String {
        let (price, o) = (num(t.sheet.price, 0), self.order);
        let left = self.goals.iter().filter(|g| !g.done()).count();
        if left > 0 { return format!("Zrobione cele: {} z 3.", 3 - left) }
        let m = self.medals(t);
        if !m.passed { return format!("Cele są zrobione, ale okręt kosztuje {price} mln, a budżet to {} mln.", num(o.budget, 0)) }
        if !m.thrifty { return format!("Zadanie zaliczone za {price} mln. Medal Oszczędny jest do {} mln.", num(o.thrifty, 0)) }
        format!("Zadanie zaliczone oszczędnie, za {price} mln.")
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Mark {
    pub id: String,
    #[serde(default)]
    pub medals: Medals,
    /// Najnizsza cena zaliczonego projektu [mln].
    #[serde(default)]
    pub best: Option<f64>,
}
/// Postep gracza, zapisywany jako JSON tak jak projekt.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Progress { pub version: u32, #[serde(default)] pub marks: Vec<Mark> }
impl Default for Progress {
    fn default() -> Self { Progress { version: 1, marks: vec![] } }
}
impl Progress {
    pub fn text(&self) -> String { serde_json::to_string(self).unwrap_or_default() }
    /// Zly albo pusty tekst daje pusty postep. Wpisy nieznane tej wersji zostaja, zeby nowszy zapis nie przepadl.
    pub fn read(t: &str) -> Progress {
        let mut p = Progress::default();
        let Ok(q) = serde_json::from_str::<Progress>(t) else { return p };
        for m in q.marks { p.add(&m.id, m.medals, m.best.unwrap_or(0.0)); }
        p
    }
    fn mark(&self, id: &str) -> Option<&Mark> { self.marks.iter().find(|m| m.id == id) }
    pub fn medals(&self, i: usize) -> Medals { ALL.get(i).and_then(|o| self.mark(o.id)).map_or(Medals::default(), |m| m.medals) }
    pub fn best(&self, i: usize) -> Option<f64> { ALL.get(i).and_then(|o| self.mark(o.id)).and_then(|m| m.best) }
    /// Zamowienie jest otwarte, gdy poprzednie jest zaliczone.
    pub fn open(&self, i: usize) -> bool { i < ALL.len() && (i == 0 || self.medals(i - 1).passed || self.medals(i).passed) }
    /// Pierwsze otwarte zamowienie bez medalu Zaliczone.
    pub fn next(&self) -> Option<usize> { (0..ALL.len()).find(|i| self.open(*i) && !self.medals(*i).passed) }
    /// Dopisuje wynik podejscia i mowi, czy cos sie zmienilo (wtedy trzeba zapisac).
    pub fn note(&mut self, run: &Run, t: &Trial) -> bool { self.add(run.order.id, run.medals(t), t.sheet.price) }
    fn add(&mut self, id: &str, m: Medals, price: f64) -> bool {
        if !m.passed { return false }
        let i = self.marks.iter().position(|q| q.id == id).unwrap_or_else(|| { self.marks.push(Mark { id: id.into(), medals: Medals::default(), best: None }); self.marks.len() - 1 });
        let q = &mut self.marks[i];
        let was = q.clone();
        q.medals = Medals { passed: true, thrifty: q.medals.thrifty || m.thrifty, feat: q.medals.feat || m.feat };
        if price.is_finite() && price > 0.0 { q.best = Some(q.best.map_or(price, |b| b.min(price))) }
        *q != was
    }
}
