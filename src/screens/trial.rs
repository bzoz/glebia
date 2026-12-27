//! Proba morska: sterowanie, wskazniki i widok.

use crate::app::App;
use crate::screens::orders::{self, Choice};
use crate::draw::{self, Eye, Marks};
use crate::model::{order::{Need, Run, ALL}, report::Report, salvo::{self, Forecast}, shot::Wave, trial::*, *};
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
    /// Zaslona po przewinieciu czasu: 1 zakrywa widok, 0 go odslania.
    veil: f32,
    /// Za ktora rakieta leci kamera i ktora gracz kazal juz zostawic.
    pub chase: Option<usize>,
    left: Option<usize>,
    /// Podejscie do zamowienia, karta z wynikiem i ile zdarzen juz podsumowala.
    pub run: Option<Run>,
    pub card: Option<Report>,
    told: usize,
    quiet: f32,
    won: bool,
    /// Ostrzezenie przed strzalem i kiedy je policzono.
    warn: (f64, Option<String>),
    /// Zapowiedz salwy i dla jakiej salwy, chwili i glebokosci ja policzono.
    cast: Option<(Salvo, f64, f64, Forecast)>,
    /// Kolejnosc, ktora gracz wlasnie uklada, stukajac rury.
    pick: Option<Vec<usize>>,
    /// Czy gracz wie juz o trwajacej awarii.
    alarm: bool,
    /// Wiersz wskaznikow, o ktory gracz pyta.
    pub asked: usize,
}
impl View {
    pub fn new(p: &Project, order: Option<usize>) -> View {
        let order = order.map(|i| &ALL[i]);
        let t = order.map_or_else(|| Trial::new(p, Sea { wave: Wave { height: 1.2, period: 7.0 }, bottom: 400.0, ice: 0.0, strip: WIDE }), |o| o.trial(p));
        View { run: order.map(Run::new), card: None, told: 0, quiet: 0.0, won: false, warn: (-1.0, None), cast: None, pick: None, alarm: false, asked: 0, cam: [0.0, 14.0], high: 100.0, rate: 1.0, now: 1.0, paused: false, aim_depth: t.orders.depth, next: 0, history: vec![], sampled: -1.0, word: String::new(), spent: 0.0, field: [0.0; 4], at: 0.0, veil: 0.0, chase: None, left: None, t }
    }
    /// Czy trwa cos, co warto ogladac w zwolnionym tempie.
    fn busy(&self) -> bool { self.t.flights.iter().any(|f| matches!(f.phase, Phase::Tube | Phase::Water | Phase::Coast { .. }) || matches!(f.phase, Phase::Burn { t } if t < 1.5)) }
    fn run(&mut self, dt: f32, shape: f64, live: Option<silnik::Setup>) {
        let flying = self.t.flights.iter().any(|f| !matches!(f.phase, Phase::Done(_)));
        let opening = self.t.tubes.iter().any(|q| matches!(q, TubeState::Busy { left, .. } if *left < 3.0));
        // W srodku salwy zwalnia tylko do zwyklego tempa, a przerwy miedzy strzalami mijaja szybko.
        let volley = !self.t.queue.is_empty() && !self.t.flights.is_empty();
        let goal = if self.paused { 0.0 } else if self.busy() { if volley { 1.0 } else { 0.45 } } else if flying && !volley || opening || self.t.crushed.is_some() { self.rate.min(1.0) } else { self.rate };
        self.now = if self.paused { 0.0 } else { goal };
        // Morze z czastek plynie w prawdziwym czasie: przy lustrze szybszy okret rozerwalby je na strzepy.
        if live.is_some() && crate::scene::shallow(self.t.depth) { self.now = self.now.min((0.8 * crate::scene::CRUISE / self.t.w.abs().max(0.01)) as f32) }
        self.spent = (dt * self.now) as f64;
        self.t.step(self.spent);
        // Przy awarii czas zwalnia do zwyklego.
        if self.t.trouble.is_some() && self.t.events.last().is_some_and(|e| matches!(e.1, Event::Trouble(_)) && self.t.time - e.0 <= self.spent + 0.03) { self.rate = 1.0 }
        self.sample();
        self.judge(dt);
        self.veil = (self.veil - dt * 1.6).max(0.0);
        // Kamera leci za ostatnia rakieta, gdy nic juz nie wychodzi z rur.
        let calm = self.t.queue.is_empty() && !self.t.flights.iter().any(|f| matches!(f.phase, Phase::Tube | Phase::Water | Phase::Coast { .. })) && self.t.tubes.iter().all(|q| !matches!(q, TubeState::Busy { .. }));
        let was = self.chase;
        self.chase = (0..self.t.flights.len()).rev().find(|&i| calm && self.left != Some(i) && matches!(self.t.flights[i].phase, Phase::Burn { t } if t > 0.5));
        if was.is_some() && self.chase.is_none() { self.veil = 1.0 }
        self.aim(dt, shape);
        if was.is_some() && self.chase.is_none() { self.aim(100.0, shape) }
        // Swiat z czastek ma okno skonczonej wielkosci.
        if let Some(q) = live { (self.cam[1], self.high) = crate::scene::frame(q.size, self.t.depth, self.chase.map(|i| self.t.flights[i].y), self.cam[1], self.high, 1.0 / shape) }
    }
    /// Sprawdza cele i po strzale albo stracie okretu szykuje karte z wynikiem.
    fn judge(&mut self, dt: f32) {
        let t = &self.t;
        if let Some(r) = &mut self.run { r.update(t) }
        self.quiet = if self.still() { self.quiet + dt * self.now.min(1.0) } else { 0.0 };
        // Basen prob: nastepna makieta laduje sie sama.
        if t.fixed && t.dummy && self.quiet > 1.5 && t.tubes.iter().all(|q| matches!(q, TubeState::Empty { .. })) { self.t.reload() }
        let t = &self.t;
        let done = self.run.as_ref().is_some_and(|r| r.medals(t).passed);
        let news = t.events[self.told.min(t.events.len())..].iter().any(|e| match e.1 { Event::Crushed(_) => true, Event::Ended(_, f) => !t.dummy && f != Fate::Flew || t.tubes.iter().all(|q| matches!(q, TubeState::Empty { .. } | TubeState::Dead)) && !t.dummy, _ => false });
        // Po salwie zostal jeszcze sam powrot pod lod albo minuta spokoju: to nie jest porazka.
        let news = news && !(t.crushed.is_none() && self.run.as_ref().is_some_and(|r| !r.done() && r.goals.iter().zip(&r.order.goals).all(|(s, g)| s.done() || matches!(g.need, Need::Under { .. }) || matches!(g.need, Need::Steady { .. }) && s.share() >= 0.9)));
        // Karta czeka, az zgniecie ostatni przedzial.
        let wait = t.crushed.map_or(1.5, |c| 4.0 + ruin(c.max(t.sheet.rooms.len().saturating_sub(c + 1))) as f32);
        if self.card.is_none() && self.quiet > wait && (news || done && !self.won) {
            self.told = t.events.len();
            self.won |= done;
            self.card = Some(Report::of(t, self.run.as_ref()));
        }
    }
    fn sample(&mut self) {
        let t = &self.t;
        if t.time - self.sampled <= 0.5 { return }
        self.sampled = t.time;
        self.history.push([t.depth as f32, t.v as f32, t.pitch as f32, t.air as f32, (t.depth / t.sheet.crush) as f32]);
        if self.history.len() > 240 { self.history.remove(0); }
    }
    /// Czy okret jest juz tam, gdzie kazal gracz.
    pub fn there(&self) -> bool {
        let t = &self.t;
        if t.orders.depth <= 0.0 { t.surfaced() && t.flooded() < 0.02 } else { (t.depth - t.orders.depth).abs() < 0.5 && t.w.abs() < 0.03 && t.flooded() > 0.99 }
    }
    /// Nic nie leci i zadna wyrzutnia nie pracuje.
    fn still(&self) -> bool { let t = &self.t; t.queue.is_empty() && t.tubes.iter().all(|q| !matches!(q, TubeState::Busy { .. })) && t.flights.iter().all(|f| matches!(f.phase, Phase::Done(_))) }
    /// Czy da sie przewinac: nic nie leci, a jest na co czekac.
    fn dull(&self) -> bool {
        let t = &self.t;
        t.crushed.is_none() && !t.stuck && self.still() && t.depth < 0.95 * t.sheet.crush && (!self.there() || self.cruise())
    }
    /// Glebokosc najblizszego niezrobionego celu; `true`, gdy chodzi o pokrywe.
    /// Czy okretowi na starcie proby brakuje czegos, czego zadanie wymaga od samego projektu.
    fn unfit(&self) -> bool {
        let t = &self.t;
        self.run.as_ref().is_some_and(|r| t.events.is_empty() && t.surfaced() && !t.venting && r.order.wants(&t.project, &t.sheet).iter().any(|w| !w.ok))
    }
    fn next_depth(&self) -> Option<(f64, bool)> {
        let r = self.run.as_ref()?;
        let from = r.first()?;
        r.goals.iter().zip(&r.order.goals).skip(from).filter(|q| !q.0.done()).find_map(|(_, g)| match g.need {
            Need::Deep(m) | Need::Under { depth: m, .. } | Need::Proof { depth: m, .. } => Some((m, false)),
            // Lod jeszcze daleko albo juz za rufa: wynurzenie nic nie da, a przerywa cichy odcinek.
            Need::Crack { .. } if !(self.t.sea.strip[0]..=self.t.sea.strip[1]).contains(&self.t.x) => None,
            Need::Back(_) | Need::Dry(_) | Need::Lift(_) | Need::Deck { .. } | Need::Crack { .. } | Need::Hole { .. } => Some((0.0, false)),
            // W rejs wyplywa sie juz na glebokosci, z ktorej padnie strzal.
            Need::Voyage { .. } => r.order.goals.iter().find_map(|g| if let Need::Aged { hatch, .. } = g.need { Some((hatch, true)) } else { None }),
            // Po salwie okret ma jeszcze chwile zostac tam, skad strzelal.
            Need::Steady { .. } => r.order.goals.iter().find_map(|g| if let Need::Volley { hatch, .. } = g.need { Some((hatch, true)) } else { None }),
            Need::Aged { hatch, .. } | Need::Exit { hatch } | Need::Range { hatch, .. } | Need::Pair { hatch, .. } | Need::Volley { hatch, .. } => Some((hatch, true)),
            _ => None,
        })
    }
    /// Ile jest niezrobionych celow, ktore wymagaja dlugiego rejsu, i czy okret wlasnie plynie.
    fn legs(&self) -> usize { self.run.as_ref().map_or(0, |r| r.goals.iter().chain([&r.feat]).zip(r.order.goals.iter().chain([&r.order.feat])).filter(|(s, g)| !s.done() && matches!(g.need, Need::Passage { .. })).count()) + (self.t.sea.strip != WIDE && self.t.x < self.t.sea.strip[1] + 400.0) as usize }
    fn cruise(&self) -> bool { self.there() && !self.t.surfaced() && self.t.v > 0.8 * self.t.orders.speed && self.t.v > KNOT && self.legs() > 0 }
    /// Ile dni trwa rejs w tym zadaniu i czy mozna teraz w niego wyplynac.
    fn voyage(&self) -> Option<(f64, bool)> {
        let days = self.run.as_ref()?.order.goals.iter().find_map(|g| if let Need::Voyage { days } = g.need { Some(days) } else { None })?;
        let t = &self.t;
        Some((days, t.trouble.is_none() && t.days < 4.0 * days && t.crushed.is_none() && !t.surfaced() && self.there() && self.still() && t.depth < CREAK * t.sheet.crush && t.tubes.contains(&TubeState::Ready)))
    }
    /// Przewija do celu albo do chwili, w ktorej dzieje sie cos waznego.
    fn skip(&mut self) {
        let (seen, start) = (self.t.events.len(), self.t.time);
        // W rejsie stoja przed oczami same liczby, wiec przewija do zrobienia celu, najdalej o pol godziny.
        let (cruise, legs) = (self.cruise(), self.legs());
        while (if cruise { self.legs() == legs } else { !self.there() }) && self.t.time - start < if cruise { 1800.0 } else { 1500.0 } && self.t.depth < 0.95 * self.t.sheet.crush {
            self.t.step(0.1);
            self.sample();
            if let Some(r) = &mut self.run { r.update(&self.t) }
            if self.t.events[seen..].iter().any(|e| matches!(e.1, Event::Creak | Event::Leak(_) | Event::Bottom | Event::Trouble(_) | Event::Stuck | Event::Cracked | Event::Roof | Event::Clear | Event::Edge | Event::Thin)) { self.rate = 1.0; break }
        }
        self.veil = 1.0;
        self.aim(100.0, 1.0);
    }
    fn aim(&mut self, dt: f32, shape: f64) {
        // Kamera: okret i powierzchnia razem, a po odpaleniu takze rakieta.
        let t = &self.t;
        let mut top = -14.0f64;
        for f in &t.flights { if !matches!(f.phase, Phase::Done(_)) { top = top.min(-f.y - 25.0) } }
        let low = (t.depth + t.sheet.outer).max(38.0) + 18.0;
        top = top.max(low - 420.0);
        if t.depth > 130.0 && top > -20.0 { top = t.depth - 90.0 }
        let high = (low - top).max(t.sheet.length * 0.62).max(t.sheet.length * 1.12 * shape);
        let k = 1.0 - (-dt as f64 * 1.8).exp();
        self.cam[0] = t.x;
        if let Some(f) = self.chase.map(|i| &t.flights[i]) {
            let high = 115.0f64.max(t.sheet.rocket.length * 5.0);
            self.high += (high - self.high) * k;
            // Kamera ma predkosc rakiety, a wygladzamy tylko odchylke.
            self.cam[1] -= f.vy * dt as f64 * self.now as f64;
            self.cam[1] += (-f.y + 0.15 * self.high - self.cam[1]) * k;
            return;
        }
        self.high += (high - self.high) * k;
        self.cam[1] += ((low + top) / 2.0 - self.cam[1]) * k;
    }
}

fn tell(v: &View) -> (String, Col) {
    if v.unfit() { return ("Zadanie wymaga więcej, niż ten okręt ma. Stuknij Popraw: żółte wiersze w projekcie pokażą, czego brakuje.".into(), ACCENT) }
    story(&v.t)
}
fn story(t: &Trial) -> (String, Col) {
    let why = |f: &Flight, e: Fate| match e {
        Fate::Sank => "Rakieta nie doszła do powierzchni. Podejdź płycej albo zwiększ ciśnienie wyrzutu.".to_string(),
        Fate::Splash => format!("Makieta wyskoczyła na {} m i spadła do wody.", num((f.top - t.sheet.rocket.length / 2.0).max(0.0), 1)),
        Fate::Toppled => format!("Rakieta się przewróciła. Przy zapłonie miała {} m/s, a okręt płynął {} w.", num(f.ignition, 0), num(t.v / KNOT, 1)),
        Fate::Ice => "Rakieta rozbiła się o lód. Najpierw przebij go kioskiem.".to_string(),
        Fate::Broke => "Rakieta pękła w rurze. Zmniejsz ciśnienie wyrzutu.".to_string(),
        Fate::Flew => "Rakieta leci. Na poligonie wyląduje za kilkanaście minut.".to_string(),
    };
    let c = NIGHT.text;
    // Bez zadnego zdarzenia liczy sie samo polozenie.
    let Some((at, e)) = t.events.last().copied() else {
        if t.orders.blow { return ("Sprężone powietrze wypycha wodę z balastu dołem.".into(), c) }
        if t.venting && t.surfaced() { return ("Powietrze ucieka górą, a woda wchodzi do balastu dołem. Okręt robi się coraz cięższy.".into(), c) }
        if t.venting { return ("Powietrze ucieka górą, a woda wchodzi do balastu dołem.".into(), c) }
        if t.w.abs() > 0.15 && !t.surfaced() { return (if t.w > 0.0 { "Okręt schodzi w dół." } else { "Okręt idzie w górę." }.into(), c) }
        if !t.surfaced() { return ("Okręt wisi w wodzie: waży tyle, ile woda, którą wypiera.".into(), c) }
        return ("Okręt leży na wodzie. Puste zbiorniki balastowe trzymają go na powierzchni. Ustaw głębokość, żeby się zanurzyć.".into(), c);
    };
    let old = t.time - at > 40.0;
    let lift = t.project.tubes().is_some_and(|q| q.2.launch == Launch::Lift);
    match e {
        Event::Crushed(_) => ("Kadłub nie wytrzymał ciśnienia. Najdłuższy przedział zgniotło pierwszy, a potem pękają kolejne grodzie.".into(), RED),
        Event::Leak(_) => ("Przeciek! Woda wpada do przedziału. Wynurzaj się.".into(), RED),
        Event::Trouble(q) => {
            let left = t.trouble.map_or(String::new(), |q| format!(" Naprawa potrwa jeszcze {} s.", num(q.1, 0)));
            (match q { Trouble::Breach(_) => format!("Awaria: pękła rura i do przedziału wpada woda. Im głębiej, tym szybciej.{left}"), Trouble::Planes => format!("Awaria: stery zacięły się na zanurzanie. Im szybciej płyniesz, tym mocniej ciągną w dół.{left}"),
                Trouble::Lid(i) => format!("Awaria: pokrywa wyrzutni {} się zacięła. Jej rakieta poleci dopiero po naprawie, a reszta salwy leci dalej. Dwa strzały blisko siebie mocniej ruszą okręt z głębokości.{left}", i + 1) }, RED)
        }
        Event::Fixed(q) => (match q { Trouble::Breach(_) => format!("Załoga załatała przeciek. W przedziale zostało {} t wody, pompa ją usuwa.", num(t.holds.iter().map(|h| h.water).sum(), 0)), Trouble::Planes => "Stery znowu działają.".into(), Trouble::Lid(i) => format!("Pokrywa wyrzutni {} już się otwiera.", i + 1) }, GREEN),
        Event::Stuck if t.stuck => (format!("Kiosk opiera się o lód. Wypór pcha go z siłą {} t, a lód pęknie przy {} t. Okręt musi być lżejszy.", num(t.push.max(0.0), 0), num(t.hard(), 0)), ACCENT),
        Event::Roof => (format!("Nad okrętem jest lód, jeszcze przez {} km. Nie da się tu wynurzyć bez przebicia go kioskiem.", num((t.sea.strip[1] - t.x) / 1e3, 1)), ACCENT),
        Event::Edge => ("Krawędź lodu zatrzymała okręt. Zanurz się i płyń pod nim.".into(), ACCENT),
        Event::Thin => (format!("Lód kończy się za {} km. Zatrzymaj okręt i wynurz się teraz, bo cofnąć się nie da.", num((t.sea.strip[1] - t.x).max(0.0) / 1e3, 1)), ACCENT),
        Event::Clear if t.gap.is_none() => ("Okręt wypłynął spod lodu, ale go nie przebił. Cofnąć się nie da, więc zacznij od nowa.".into(), RED),
        Event::Clear => ("Okręt wypłynął spod lodu na otwarte morze.".into(), GREEN),
        Event::Cracked => ("Lód pękł! Okręt wynurza się w przeręblu.".into(), GREEN),
        Event::Bent => ("Lód pękł, ale zwykły kiosk się zgniótł. Do lodu trzeba wzmocnionego.".into(), RED),
        Event::Voyage => {
            let (all, dead) = (t.tubes.len(), t.dead());
            let weak = t.project.rocket.stages.iter().map(|s| s.fuel).min_by(|a, b| a.data().life.total_cmp(&b.data().life)).map_or("", Fuel::name);
            let days = num(t.days, 0);
            if dead == 0 { (format!("Minęło {days} dni rejsu. Wszystkie rakiety są sprawne."), GREEN) } else { (format!("Minęło {days} dni rejsu. Niesprawne rakiety: {dead} z {all}, bo paliwo {weak} psuje się w rurze."), ACCENT) }
        }
        Event::Creak if t.depth > 0.65 * t.sheet.crush => ("Kadłub trzeszczy. Do zgniecenia zostało niewiele.".into(), ACCENT),
        Event::Bottom => ("Okręt leży na dnie.".into(), RED),
        Event::Open(_) if lift => ("Winda wynosi rakietę na pokład. To trwa 4 minuty, a okręt musi stać równo.".into(), c),
        Event::Open(_) => ("Pokrywa się otwiera. Ciśnienie w rurze zrównuje się z wodą.".into(), c),
        Event::Fired(_) => ("Gaz wypycha rakietę z rury.".into(), c),
        Event::Broached(_) if t.dummy => ("Makieta wyskoczyła z wody!".into(), ACCENT),
        Event::Broached(_) => ("Rakieta wyszła z wody. Teraz zapłon!".into(), ACCENT),
        Event::Ignited(_) => ("Silnik pracuje. Dysza prostuje lot.".into(), ACCENT),
        Event::Ended(i, f) if !old => (why(t.flights.iter().rev().find(|q| q.tube == i).unwrap(), f), if f == Fate::Flew { GREEN } else { ACCENT }),
        _ if t.orders.blow => ("Sprężone powietrze wypycha wodę z balastu dołem.".into(), c),
        _ if t.venting => ("Powietrze ucieka górą, a woda wchodzi do balastu dołem.".into(), c),
        _ if t.w > 0.15 => ("Okręt schodzi w dół.".into(), c),
        _ if t.w < -0.15 => ("Okręt idzie w górę.".into(), c),
        _ if t.surfaced() => ("Okręt jest na powierzchni.".into(), c),
        _ if t.v > 1.0 => ("Okręt płynie, a stery pilnują głębokości.".into(), c),
        _ => ("Okręt wisi w wodzie: waży tyle, ile woda, którą wypiera.".into(), c),
    }
}

pub fn show(a: &mut App, u: &mut Ui, w: f32, h: f32, dt: f32) {
    let Some(mut v) = a.trial.take() else { return };
    let s = u.s;
    let q = plan(w, h, s, LEFT);
    let f = q.field;
    // Pod karta proba stoi, zeby nic nie uciekalo.
    let mute = u.mute;
    u.mute |= v.card.is_some();
    v.run(if v.card.is_some() { 0.0 } else { dt }, (f[3] / (f[2] - 66.0 * s)) as f64, a.live);
    // W samouczku o wyniku mowi jego karta.
    if a.lesson.is_some() { v.card = None }
    if v.t.trouble.is_some() && !v.alarm { a.say(match v.t.trouble { Some((Trouble::Planes, _)) => "Awaria! Stery zacięły się na zanurzanie.",
        Some((Trouble::Lid(_), _)) => "Awaria! Pokrywa wyrzutni się zacięła.", _ => "Awaria! Do przedziału wpada woda." }) }
    v.alarm = v.t.trouble.is_some();
    v.field = f;
    v.at = f[0] + (f[2] - 66.0 * s) / 2.0 + (a.shape.nose() + a.shape.tail()) as f32 / 2.0 * (f[3] / v.high as f32);
    u.p.clip(Some(f));
    scene(a, &v, u, f);
    if v.chase.is_none() { scale(&v, u, f) } else { climb(&mut v, u, f, q.tall) }
    if v.veil > 0.0 { u.p.rect(f[0], f[1], f[2], f[3], 0.0, alpha(NIGHT.back, v.veil.powf(0.7))) }
    u.p.clip(None);
    let r = [f[0] + 10.0 * s, f[1] + if q.tall { 46.0 } else { 10.0 } * s, 196.0 * s, 30.0 * s];
    if let Some(i) = u.choice(r, &["Schemat", "Realistyczny"], a.live.is_some() as usize) {
        a.real = i == 1;
    }
    orders::loud(a, u, [r[0] + r[2] + 8.0 * s, r[1], 98.0 * s, 30.0 * s]);
    // Takze przy pierwszym wejsciu, zeby bylo wiadomo, skad schemat.
    if a.real && a.flat { a.real = false; a.say("Widok realistyczny potrzebuje WebGPU, a ta przeglądarka go nie włączyła.") }
    orders::goals(&v, u, f);
    left(&mut v, u, q.left);
    right(&mut v, u, q.right);
    if v.t.project != a.project { a.project = v.t.project.clone(); a.refresh() }
    if let Some(r) = &v.run { if a.progress.note(r, &v.t) { a.earned = true } }
    u.mute = mute;
    if let Some(card) = v.card.take() {
        match orders::card(u, &v, &card, w, h) {
            None => v.card = Some(card),
            Some(Choice::Close) => {}
            Some(Choice::Again) => v.word = "od nowa".into(),
            Some(Choice::Next) => a.tab = crate::app::Tab::Orders,
            Some(Choice::Fix(o)) => { a.tab = crate::app::Tab::Design; a.pick(o) }
        }
    }
    if u.i.key(Key::Space) && !v.paused { v.paused = true } else if u.i.key(Key::Space) { v.paused = false }
    if v.word == "rejs" {
        v.word.clear();
        if let Some((days, true)) = v.voyage() {
            v.t.voyage(days);
            // Zapowiedz salwy liczyla tez rakiety, ktore sie zepsuly.
            (v.veil, v.cast) = (1.0, None);
            a.say(tell(&v).0);
        }
    }
    if v.word == "projekt" { v.word.clear(); a.tab = crate::app::Tab::Design }
    if v.word == "od nowa" { v = a.sail() }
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
    let rocket = &a.project.rocket;
    for i in 0..t.tubes.len() { if let Some(z) = t.lift(i) { draw::rocket(u.p, &eye, rocket, t.sheet.tubes[i], z, s, hex(0xEAF1FF), draw::FIELD) } }
    draw::boat(u.p, &eye, &a.project, &a.sheet, &a.shape, (s * k / 9.0).clamp(0.5, 1.0), &Marks { chosen: None, hover: None, labels: false });
    for q in &t.flights {
        if matches!(q.phase, Phase::Done(Fate::Flew | Fate::Broke | Fate::Ice)) { continue }
        // Rakieta we wspolrzednych swiata; dziob okretu jest po lewej.
        let e = Eye { at: [f[0] + (f[2] - 66.0 * s) / 2.0 + mid * k - (q.x - v.cam[0]) as f32 * k, y(-q.y)], k, tilt: -q.tilt as f32 };
        draw::rocket(u.p, &e, &a.project.rocket, 0.0, -a.sheet.rocket.length / 2.0, s, hex(0xEAF1FF), draw::FIELD);
        if matches!(q.phase, Phase::Burn { .. }) { let b = e.to(0.0, -a.sheet.rocket.length / 2.0 - 3.0); u.p.glow(b[0], b[1], 9.0 * k, hex(0xFFB347)); u.p.glow(b[0], b[1], 4.0 * k, hex(0xFFF3D0)) }
    }
    if t.sea.ice > 0.0 {
        let step = 2.0 * s;
        for i in 0..(f[2] / step) as i32 {
            let x = i as f32 * step;
            if let Some([a, b]) = t.floe(v.cam[0] + (((f[2] - 66.0 * s) / 2.0 + mid * k - x) / k) as f64) { u.p.rect(f[0] + x, y(a), step + 0.5, (y(b) - y(a)).max(2.0 * s), 0.0, hex(0xDDF1FA)) }
        }
    }
    if sea > f[1] && sea < end {
        let high = t.swell().height as f32;
        let pts: Vec<V2> = (0..=80).map(|i| { let x = i as f32 / 80.0 * f[2]; let m = (x / k) as f64 - v.cam[0]; [f[0] + x, sea + ((m / t.sea.wave.length() - t.time / t.sea.wave.period) * std::f64::consts::TAU).sin() as f32 * high / 2.0 * k] }).collect();
        u.p.path(&pts, 2.0 * s, hex(0x9BE3F0));
    }
}

/// Lot: wysokosc i predkosc zamiast skali glebokosci.
fn climb(v: &mut View, u: &mut Ui, f: R, tall: bool) {
    let Some(i) = v.chase else { return };
    let (s, q) = (u.s, v.t.flights[i]);
    let (wide, high) = (150.0 * s, 62.0 * s);
    let r = [f[0] + f[2] - wide - 10.0 * s, f[1] + if tall { 86.0 } else { 10.0 } * s, wide, high];
    u.p.rect(r[0], r[1], wide, high, 6.0 * s, alpha(NIGHT.back, 0.72));
    for (k, (n, t)) in [("Wysokość", format!("{} m", num(q.y, 0))), ("Prędkość", format!("{} m/s", num(q.vy.hypot(q.vx), 0)))].into_iter().enumerate() { u.row(r[0] + 10.0 * s, r[1] + (24.0 + 24.0 * k as f32) * s, wide - 20.0 * s, n, &t, NIGHT.text) }
    if u.button([r[0], r[1] + high + 8.0 * s, wide, 30.0 * s], "Wróć do okrętu", false) { v.left = Some(i) }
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
    // Znacznik pokrywy: od jej glebokosci zalezy strzal.
    let m = y(v.t.hatch());
    if m > f[1] && m < f[1] + f[3] { u.p.rect(x + 50.0 * s, m - 1.0 * s, 16.0 * s, 2.0 * s, 0.0, hex(0x9BE3F0)) }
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
    if v.t.fixed { y = pool(v, u, x, y, w) } else {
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
    // Szybki przycisk prowadzi do najblizszego celu z zadania, a bez niego na zmiane w dol i w gore.
    // Gdy glebokosc z celu jest juz ustawiona, nie proponuje innej, bo wyprowadzalby gracza z dobrego miejsca.
    let hatch = |m: f64| (format!("Pokrywa na {} m", num(m, 0)), m + v.t.sheet.outer / 2.0 + v.t.sheet.hump);
    let up = || ("Wynurz się".to_string(), 0.0);
    let goal = v.next_depth().map(|(m, lid)| if m <= 0.0 { up() } else if lid { hatch(m) } else { (format!("Zejdź na {} m", num(m, 0)), m) });
    if goal.as_ref().is_some_and(|q| (q.1 - v.aim_depth).abs() <= 0.5) {
        u.p.frame(r[0], r[1], r[2], r[3], 5.0 * s, 1.0 * s, alpha(u.l.edge, 0.4));
        u.p.center(112.0 * s, r[1] + 22.0 * s, "Głębokość ustawiona", 14.0 * s, Regular, alpha(u.l.sub, 0.5));
    } else {
        // Na glebokosc, na ktorej kadlub przecieka, prowadzi tylko suwak: przycisk odsyla do projektu.
        let weak = goal.as_ref().is_some_and(|q| q.1 >= LEAK * v.t.sheet.crush) && v.t.surfaced();
        let (name, d) = goal.unwrap_or_else(|| if v.aim_depth > 0.0 { up() } else { hatch(25.0) });
        if weak { if u.button(r, "Popraw okręt", false) { v.word = "projekt".into() } } else if u.button(r, &name, false) { v.aim_depth = d }
    }
    y += 40.0 * s;
    if v.dull() { if u.button([10.0 * s, y, 205.0 * s, 34.0 * s], if v.cruise() { "Przewiń rejs" } else { "Przewiń do celu" }, false) || u.i.key(Key::F) { v.skip() } } else { u.p.frame(10.0 * s, y, 205.0 * s, 34.0 * s, 5.0 * s, 1.0 * s, alpha(u.l.edge, 0.4)); u.p.center(112.0 * s, y + 22.0 * s, "Przewiń do celu", 14.0 * s, Regular, alpha(u.l.sub, 0.5)) }
    y += 42.0 * s;
    if let Some((days, can)) = v.voyage() {
        let (r, name) = ([10.0 * s, y - 2.0 * s, 205.0 * s, 34.0 * s], format!("Rejs {} dni", num(days, 0)));
        if can { if u.button(r, &name, false) { v.word = "rejs".into() } } else { u.p.frame(r[0], r[1], r[2], r[3], 5.0 * s, 1.0 * s, alpha(u.l.edge, 0.4)); u.p.center(112.0 * s, r[1] + 22.0 * s, &name, 14.0 * s, Regular, alpha(u.l.sub, 0.5)) }
        y += 40.0 * s;
    }
    let r = [10.0 * s, y, 205.0 * s, 42.0 * s];
    let over = u.over(r);
    if u.colored(r, if v.t.orders.blow { "Zatrzymaj szasowanie" } else { "Szasuj balast" }, true, RED, NIGHT.text) { v.t.orders.blow = !v.t.orders.blow; if v.t.orders.blow { v.aim_depth = 0.0 } }
    let _ = over;
    if v.t.orders.blow && v.t.surfaced() { v.t.orders.blow = false }
    }
    y += 72.0 * s;
    u.text(x, y, "Rakiety", 13.5, Regular, u.l.sub);
    y += 12.0 * s;
    let n = v.t.tubes.len();
    let order = v.t.project.salvo.order.clone();
    let ready: Vec<usize> = order.iter().copied().filter(|i| v.t.tubes[*i] == TubeState::Ready && !v.t.queue.contains(i)).collect();
    if !ready.contains(&v.next) { if let Some(i) = ready.first() { v.next = *i } }
    let lift = v.t.project.tubes().is_some_and(|q| q.2.launch == Launch::Lift);
    // Rachunek powtarza caly strzal, wiec wystarczy kilka razy na sekunde.
    if (v.t.time - v.warn.0).abs() > 0.3 { v.warn = (v.t.time, v.t.warning()) }
    let warn = v.warn.1.clone();
    let r = [10.0 * s, y, 205.0 * s, 46.0 * s];
    let can = !ready.is_empty() && v.t.crushed.is_none();
    if can {
        let c = if warn.is_some() { hex(0xF08A3C) } else { ACCENT };
        if u.colored(r, &format!("Odpal {}", v.next + 1), true, c, INK) || !u.mute && u.i.key(Key::Enter) { v.t.fire(v.next); v.rate = if lift { 20.0 } else { v.rate.min(5.0) } }
        y += 56.0 * s;
        if let Some(t) = warn { y = u.p.wrap(x, y + 12.0 * s, w, &t, 13.0 * s, hex(0xF5A868)) + 6.0 * s; }
        if ready.len() > 1 {
            if u.button([10.0 * s, y, 205.0 * s, 32.0 * s], "Cała salwa", false) { v.pick = None; v.t.salvo(); v.rate = 5.0 }
            y += 42.0 * s;
            if !lift { y = plan_salvo(v, u, x, y, w, ready.len()) }
        }
    } else {
        u.p.wrap(x, y + 14.0 * s, w, if v.t.crushed.is_some() { "Okręt stracony." } else if v.t.queue.is_empty() { if v.t.tubes.iter().any(|q| matches!(q, TubeState::Busy { .. })) { if lift { "Winda jedzie w górę." } else { "Wyrzutnia się otwiera." } } else { if v.t.dead() > 0 { "Zostały tylko niesprawne rakiety." } else { "Wszystkie wyrzutnie są puste." } } } else { "Salwa trwa." }, 13.5 * s, u.l.sub);
        if !v.t.queue.is_empty() && u.button([10.0 * s, y + 30.0 * s, 205.0 * s, 32.0 * s], "Wstrzymaj salwę", false) { v.t.queue.clear() }
        y += 66.0 * s;
    }
    y += 8.0 * s;
    // Dlugi szereg rur dostaje mniejsze kafelki, po osiem.
    let (row, small) = if n > 8 { (8, 0.48) } else { (4, 1.0) };
    let (cw, ch) = (48.0 * s * small, 46.0 * s);
    for i in 0..n {
        let r = [10.0 * s + (i % row) as f32 * (cw + if n > 8 { 2.9 } else { 4.3 } * s), y + (i / row) as f32 * (ch + 5.0 * s), cw, ch];
        let on = v.pick.as_ref().map_or(v.next == i && ready.contains(&i), |p| p.contains(&i));
        u.p.rect(r[0], r[1], cw, ch, 5.0 * s, if u.over(r) { u.l.edge } else { u.l.deep });
        u.p.frame(r[0], r[1], cw, ch, 5.0 * s, 1.5 * s, if on { ACCENT } else { u.l.edge });
        u.text(r[0] + 6.0 * s * small, r[1] + 13.0 * s, &v.pick.as_ref().map_or((i + 1).to_string(), |p| p.iter().position(|q| *q == i).map_or(String::new(), |k| (k + 1).to_string())), if n > 8 { 10.0 } else { 12.5 }, Bold, u.l.text);
        let c = match v.t.tubes[i] { _ if matches!(v.t.trouble, Some((Trouble::Lid(q), _)) if q == i) => RED, TubeState::Ready if v.t.queue.contains(&i) => ACCENT, TubeState::Ready => u.l.text, TubeState::Busy { .. } => ACCENT, TubeState::Dead => RED, TubeState::Empty { .. } => u.l.edge };
        let (cx, by) = (r[0] + cw * if n > 8 { 0.5 } else { 0.64 }, r[1] + ch - 7.0 * s);
        if let TubeState::Empty { water } = v.t.tubes[i] {
            u.p.frame(cx - 5.0 * s, by - 24.0 * s, 10.0 * s, 24.0 * s, 2.0 * s, 1.2 * s, c);
            let k = (water / (v.t.sheet.after + v.t.sheet.rocket.mass / 1e3).max(0.1)).clamp(0.0, 1.0) as f32;
            u.p.rect(cx - 4.0 * s, by - 23.0 * s * k, 8.0 * s, 23.0 * s * k, 1.0, draw::WATER);
        } else {
            u.p.rect(cx - 5.0 * s, by - 17.0 * s, 10.0 * s, 17.0 * s, 1.0 * s, c);
            u.p.tri([cx - 5.0 * s, by - 17.0 * s], [cx + 5.0 * s, by - 17.0 * s], [cx, by - 25.0 * s], 0.0, c);
            if v.t.tubes[i] == TubeState::Dead { u.p.line([cx - 8.0 * s, by - 2.0 * s], [cx + 8.0 * s, by - 23.0 * s], 2.5 * s, u.l.text) }
        }
        if u.hit(r, &format!("Rura {}", i + 1)) {
            if let Some(p) = &mut v.pick {
                if let Some(k) = p.iter().position(|q| *q == i) { p.remove(k); } else { p.push(i) }
                if p.len() == n { v.t.project.salvo.order = v.pick.take().unwrap() }
            } else if ready.contains(&i) { v.next = i }
        }
    }
    y += n.div_ceil(row) as f32 * (ch + 5.0 * s) + 10.0 * s;
    u.pane_end(4, b, 60.0, y);
    if u.button([10.0 * s, h - 50.0 * s, 100.0 * s, 32.0 * s], "Od nowa", false) { v.word = "od nowa".into() }
    if u.button([115.0 * s, h - 50.0 * s, 100.0 * s, 32.0 * s], "Popraw", false) { v.word = "projekt".into() }
}

/// Odstep i kolejnosc salwy oraz to, co z nich wyniknie.
fn plan_salvo(v: &mut View, u: &mut Ui, x: f32, mut y: f32, w: f32, ready: usize) -> f32 {
    let s = u.s;
    y += 14.0 * s;
    let mut gap = v.t.project.salvo.gap;
    if u.dial(204, [x, y, w], "Odstęp", "s", &mut gap, [5.0, 60.0], 5.0) { v.t.project.salvo.gap = gap }
    y += 34.0 * s;
    let sets = salvo::orders(&v.t.sheet.tubes);
    let on = if v.pick.is_some() { 3 } else { sets.iter().position(|o| *o == v.t.project.salvo.order).unwrap_or(3) };
    for (i, name) in salvo::NAMES.into_iter().chain(["Ułóż sam"]).enumerate() {
        let r = [10.0 * s + (i % 2) as f32 * 105.0 * s, y + (i / 2) as f32 * 33.0 * s, 100.0 * s, 28.0 * s];
        if u.button(r, name, on == i) { if i < 3 { v.pick = None; v.t.project.salvo.order = sets[i].clone() } else { v.pick = Some(vec![]) } }
    }
    y += 66.0 * s;
    if v.pick.is_some() { return u.p.wrap(x, y + 14.0 * s, w, "Stukaj rury w kolejności strzałów.", 13.0 * s, ACCENT) + 8.0 * s }
    // Zapowiedz liczy cala salwe naprzod, wiec tylko po zmianie i co kilka sekund.
    let (now, t) = (v.t.project.salvo.clone(), &v.t);
    let old = v.cast.as_ref().is_none_or(|c| (t.time - c.1).abs() > 10.0 || (t.depth - c.2).abs() > 1.0);
    if (old || v.cast.as_ref().is_some_and(|c| c.0 != now)) && u.held.is_none() { v.cast = Some((now, t.time, t.depth, salvo::forecast(t))) }
    let Some((_, _, _, c)) = &v.cast else { return y };
    let time = if c.time < 100.0 { format!("{} s", num(c.time, 0)) } else { format!("{} min", num(c.time / 60.0, 1)) };
    let bad = hex(0xF5A868);
    y += 14.0 * s;
    for (name, value, hot) in [
        ("Czas salwy", time, false),
        ("Pochylenie do", format!("{}°", num(c.pitch.to_degrees(), 1)), c.pitch.to_degrees() > 3.0),
        (if c.up > c.down { "Podniesie się o" } else { "Opadnie o" }, format!("{} m", num(c.up.max(c.down), 1)), c.up.max(c.down) > 5.0),
    ] { u.row(x, y, w, name, &value, if hot { bad } else { u.l.text }); y += 21.0 * s }
    if c.weak > 0 { y = u.p.wrap(x, y, w, &format!("Powietrza starczy na {} z {} rakiet.", ready.saturating_sub(c.weak), ready), 13.0 * s, bad) + 4.0 * s }
    if c.lost { y = u.p.wrap(x, y, w, "Okręt zatonie, zanim skończy salwę.", 13.0 * s, RED) + 4.0 * s }
    if c.up.max(c.down) > 5.0 && t.v < 2.0 { y = u.p.wrap(x, y, w, "Płyń 4 w. lub szybciej, a stery pomogą trzymać głębokość.", 13.0 * s, u.l.text) + 4.0 * s }
    y + 2.0 * s
}

/// Basen prob: okret na uwiezi, wiec ustawia sie tylko glebokosc i cisnienie wyrzutu.
fn pool(v: &mut View, u: &mut Ui, x: f32, mut y: f32, w: f32) -> f32 {
    let s = u.s;
    let add = v.t.sheet.outer / 2.0 + v.t.sheet.hump;
    let calm = v.still();
    let mut hatch = v.t.hatch().round();
    if u.dial(202, [x, y, w], "Głębokość pokrywy", "m", &mut hatch, [10.0, 60.0], 1.0) && calm { v.t.submerge(hatch + add); v.aim_depth = hatch + add }
    y += 44.0 * s;
    let mut p = v.t.project.tubes().map_or(0.0, |q| q.2.pressure) / 1000.0;
    if u.dial(203, [x, y, w], "Ciśnienie wyrzutu", "MPa", &mut p, [0.1, 0.9], 0.05) && calm {
        if let Some((_, _, t)) = v.t.project.tubes_mut() { t.pressure = (p * 1000.0).round() }
        v.t.sheet = v.t.project.sheet();
    }
    y = u.p.wrap(x, y + 48.0 * s, w, "Okręt stoi na uwięzi. Następna makieta ładuje się sama.", 13.0 * s, u.l.sub);
    y - 48.0 * s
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
    let day = if v.t.days > 0.0 && !u.small { format!("dzień {}, ", num(v.t.days, 0)) } else { String::new() };
    let e = if tall { 266.0 * s } else { w - 278.0 * s };
    u.right(e, top + 20.0 * s, &format!("{day}{:02}:{:02}", t / 60, t % 60), 16.0, Medium, u.l.text);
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
    let mut asked = v.asked;
    for (k, (n, val, line, c)) in rows.into_iter().enumerate() {
        let r = [x - 8.0 * s, y - 18.0 * s, wide + 16.0 * s, 26.0 * s];
        if u.over(r) { u.p.rect(r[0], r[1], r[2], r[3], 5.0 * s, u.l.deep) }
        if u.hit(r, n) { asked = k }
        u.row(x, y, wide, n, &val, if asked == k { ACCENT } else { u.l.text });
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
    let (text, c) = tell(v);
    y = u.p.wrap(x, y + 24.0 * s, wide, &text, 14.5 * s, c) + 14.0 * s;
    u.text(x, y, "Skąd ta liczba?", 14.0, Bold, ACCENT);
    let from = y;
    let (why, sum) = reason(t, asked);
    y = u.p.wrap(x, y + 22.0 * s, wide, &why, 13.5 * s, u.l.text);
    y = u.p.wrap(x, y + 2.0 * s, wide, &sum, 13.0 * s, u.l.sub);
    u.hit([x - 8.0 * s, from - 18.0 * s, wide + 16.0 * s, y - from + 8.0 * s], "Skąd ta liczba?");
    u.pane_end(5, b, 0.0, y);
    v.asked = asked;
}

/// Wyjasnienie wybranego wskaznika i jego rachunek.
fn reason(t: &Trial, row: usize) -> (String, String) {
    let s = &t.sheet;
    match row {
        1 => ("Okręt pochyla się, gdy środek ciężaru nie leży pod środkiem wyporu. Zbiorniki trymowe pompują wodę między dziobem a rufą i go prostują.".into(),
            format!("w zbiornikach {} z {} t·m", num(t.trimmed.abs(), 0), num(s.trim_most, 0))),
        2 => ("Śruba pokonuje opór wody. Dwa razy szybciej to osiem razy więcej mocy.".into(),
            format!("½ × 1,025 × {} m² × ({} m/s)³ ÷ 0,75 = {} MW", num(s.drag, 1), num(t.v, 1), num(0.5 * RHO * s.drag * t.v.powi(3) / 0.75 / 1e3, 1))),
        3 => {
            let empty = pressure(t.depth) / 100.0 * s.ballast * t.flooded();
            let air = t.project.tubes().filter(|q| q.2.launch == Launch::Air).map(|q| t.need(q.2.pressure));
            let left = if empty < 1.0 { String::new() } else { format!(" Pełne szasowanie balastu z tej głębokości bierze {} bar·m³.", num(empty, 0)) };
            (format!("Powietrze wypycha wodę z balastu{}. Im głębiej, tym więcej go trzeba.{left}", if air.is_some() { " i rakiety z rur" } else { "" }),
                air.map_or(format!("w butlach {} bar·m³", num(t.air, 0)), |n| format!("{} ÷ {} bar·m³ na strzał: starczy na {}", num(t.air, 0), num(n, 0), num((t.air / n).floor(), 0))))
        }
        4 => ("Woda ściska kadłub tym mocniej, im głębiej płynie okręt. Przy 100% stal nie wytrzyma.".into(),
            format!("{} m ÷ {} m = {}%", num(t.depth.max(0.0), 0), num(s.crush, 0), num(100.0 * t.depth.max(0.0) / s.crush, 0))),
        5 => ("Każde urządzenie hałasuje. Najgłośniejsze zagłusza resztę, więc wyciszaj je pierwsze.".into(),
            t.noise().iter().filter(|n| n.1 > 0.0).map(|n| format!("{} {} dB", n.0, num(n.1, 0))).collect::<Vec<_>>().join(", ")),
        _ => {
            let (push, mass) = (RHO * (s.solid + s.ballast * (1.0 - t.flooded())), s.mass + t.load().0 - t.pumped);
            ("Wypór to masa wody, którą okręt zajął miejsce. Od niego odejmujemy masę okrętu.".into(),
                format!("{} m³ × 1,025 − {} t = {} t", num(push / RHO, 0), num(mass, 0), num(push - mass, 0)))
        }
    }
}
