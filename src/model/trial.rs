//! Proba morska: ruch okretu, balast, przecieki, odpalenia i lot. Ten sam projekt i sterowanie daja zawsze ten sam wynik.

use super::{boat::*, shot::*, *};

const DT: f64 = 0.02;
/// Od jakiej czesci glebokosci zgniecenia kadlub trzeszczy i od jakiej cieknie.
pub const CREAK: f64 = 0.7;
pub const LEAK: f64 = 0.9;
/// Tyle sekund po ostatnim strzale liczy sie jeszcze przechyl i glebokosc salwy. Dluzsza przerwa zaczyna nowa salwe.
pub const SETTLE: f64 = 60.0;
/// Ile sekund zaloga lata przeciek z niespodzianki, a ile odblokowuje stery.
pub const PATCH: f64 = 240.0;
pub const FREE: f64 = 90.0;
/// Ile sekund trwa odblokowanie pokrywy.
pub const PRY: f64 = 60.0;
/// Srednica dziury [m].
const BREACH: f64 = 0.15;
/// Co ile metrow drogi zapisuje sie slad.
pub const LEG: f64 = 100.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sea {
    pub wave: Wave,
    pub bottom: f64,
    /// Grubosc lodu [m]; zero to otwarte morze.
    pub ice: f64,
    /// Od ktorego do ktorego metra drogi lezy lod.
    pub strip: [f64; 2],
}
/// Najwiekszy kat przy starcie z windy [rad].
pub const LEVEL: f64 = 1.5 * std::f64::consts::PI / 180.0;
/// Tyle metrow przed koncem pasa lodu gra ostrzega, ze trzeba go przebic teraz.
pub const THIN: f64 = 1500.0;
/// Lod na calej drodze.
pub const WIDE: [f64; 2] = [f64::NEG_INFINITY, f64::INFINITY];
impl Default for Sea {
    fn default() -> Self { Sea { wave: Wave { height: 1.5, period: 7.0 }, bottom: 600.0, ice: 0.0, strip: WIDE } }
}

/// Czego chce gracz.
#[derive(Clone, Debug)]
pub struct Orders {
    /// Predkosc [m/s].
    pub speed: f64,
    /// Glebokosc osi kadluba; zero oznacza plywanie na powierzchni.
    pub depth: f64,
    /// Szasowanie awaryjne, dopoki trzymane.
    pub blow: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TubeState {
    Ready,
    /// Zalewanie, otwieranie pokrywy albo jazda windy: ile zostalo i ile trwa [s].
    Busy { left: f64, all: f64 },
    /// Pusta: ile ton wody juz jest w srodku.
    Empty { water: f64 },
    /// Rakieta zepsula sie w czasie rejsu. Dalej wazy tyle samo.
    Dead,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fate {
    /// Nie doszla do powierzchni.
    Sank,
    /// Wyskoczyla i spadla bez zaplonu (makieta).
    Splash,
    /// Przewrocila sie po zaplonie albo spadla.
    Toppled,
    /// Pekla w rurze.
    Broke,
    /// Uderzyla w lod.
    Ice,
    Flew,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase { Tube, Water, Coast { t: f64 }, Burn { t: f64 }, Done(Fate) }

/// Jedna rakieta w drodze. `x` do przodu, `y` w gore od lustra; oba dla srodka rakiety.
#[derive(Clone, Copy, Debug)]
pub struct Flight {
    pub tube: usize,
    pub phase: Phase,
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
    /// Odchylenie od pionu, dodatnie wierzcholkiem ku rufie.
    pub tilt: f64,
    pub spin: f64,
    pub mass: f64,
    pub gimbal: f64,
    pub age: f64,
    pub top: f64,
    pub most: f64,
    pub muzzle: f64,
    /// Predkosc przy zaplonie.
    pub ignition: f64,
    /// Chwila odpalenia i to, co wtedy bylo: glebokosc pokrywy, predkosc okretu, jego pelny kat,
    /// nadcisnienie, na ktore starczylo powietrza [kPa], i powietrze w butlach przed strzalem [bar m3].
    pub time: f64,
    pub hatch: f64,
    pub speed: f64,
    pub angle: f64,
    pub over: f64,
    pub air: f64,
    /// Ile dni rejsu okret mial juz za soba.
    pub days: f64,
    /// Wysokosc fali w tym miejscu [m].
    pub wave: f64,
}

/// Po ilu sekundach od pierwszego pekniecia woda zgniata przedzial odlegly o tyle grodzi: pekaja one jedna po drugiej.
pub fn ruin(apart: usize) -> f64 { 1.5 * apart as f64 }

/// Stan w chwili zgniecenia: potem okret tonie, wiec najwieksza glebokosc i przechyl nic juz nie mowia.
#[derive(Clone, Copy, Debug)]
pub struct Lost {
    pub time: f64,
    pub depth: f64,
    pub worst_pitch: f64,
    /// O ile ton okret byl za ciezki.
    pub heavy: f64,
}

/// Sto metrow drogi: kiedy okret na nie wplynal, z ilu metrow bylo go najdalej slychac i czy wystawal nad wode.
#[derive(Clone, Copy, Debug)]
pub struct Leg { pub time: f64, pub heard: f64, pub up: bool }

/// Ostatnia salwa: ile strzalow, pierwszy i ostatni [s], glebokosc osi na poczatku i jej skrajne wartosci [m],
/// najwieksze pochylenie bez kolysania fali [rad].
#[derive(Clone, Copy, Debug, Default)]
pub struct Swing { pub shots: usize, pub first: f64, pub last: f64, pub depth: f64, pub low: f64, pub high: f64, pub pitch: f64 }
impl Swing {
    /// Najwieksza odchylka glebokosci [m].
    pub fn drift(&self) -> f64 { (self.low - self.depth).max(self.depth - self.high) }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event { Dived, Surfaced, Creak, Leak(usize), Crushed(usize), Bottom, Open(usize), Fired(usize), Broached(usize), Ignited(usize), Ended(usize, Fate), Voyage, Trouble(Trouble), Fixed(Trouble),
    /// Kiosk oparl sie o lod, lod pekl, a slaby kiosk sie przy tym zgniotl.
    Stuck, Cracked, Bent,
    /// Srodek okretu wplynal pod pas lodu albo spod niego wyplynal.
    Roof, Clear,
    /// Okret na powierzchni doplynal do krawedzi lodu.
    Edge,
    /// Pas lodu niedlugo sie skonczy, a okret go jeszcze nie przebil.
    Thin }

/// Niespodzianka: awaria, ktora nie wynika z projektu, ale od projektu zalezy, co wtedy zrobic.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trouble {
    Breach(usize),
    Planes,
    /// Pokrywa tej wyrzutni nie chce sie otworzyc: rakieta czeka na naprawe, reszta salwy leci dalej.
    Lid(usize),
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Hold { pub water: f64, pub hole: f64 }

#[derive(Clone, Debug)]
pub struct Trial {
    pub project: Project,
    pub sheet: Sheet,
    pub sea: Sea,
    pub orders: Orders,
    /// Rakiety bez silnika.
    pub dummy: bool,
    /// Okret stoi w miejscu jak na uwiezi (Basen prob).
    pub fixed: bool,
    pub time: f64,
    pub x: f64,
    /// Glebokosc osi kadluba.
    pub depth: f64,
    pub v: f64,
    /// Predkosc w dol.
    pub w: f64,
    /// Kat, dodatni dziobem w dol, bez kolysania fali.
    pub pitch: f64,
    pub spin: f64,
    aim: f64,
    /// Powietrze w balascie glownym i w butlach [bar m3].
    pub trapped: f64,
    pub air: f64,
    pub venting: bool,
    /// Powietrze uciekajace z balastu odpowietrznikami i dolem oraz wtlaczane [m3/s].
    pub vented: f64,
    pub spilled: f64,
    pub blown: f64,
    /// Ile ton wypompowano ze zbiornika kompensacyjnego.
    pub pumped: f64,
    pub trimmed: f64,
    pub holds: Vec<Hold>,
    pub tubes: Vec<TubeState>,
    pub queue: Vec<usize>,
    wait: f64,
    pub flights: Vec<Flight>,
    pub crushed: Option<usize>,
    pub deepest: f64,
    pub worst_pitch: f64,
    pub events: Vec<(f64, Event)>,
    rest: f64,
    /// Powietrze wydane z butli od poczatku proby [bar m3]; samo `air` rosnie z powrotem na powierzchni.
    pub used: f64,
    /// Najwieksza glebokosc, jaka zadal gracz, zanim kadlub pekl.
    pub aimed: f64,
    pub lost: Option<Lost>,
    /// Slad drogi od portu, wpis `i` to metry od `i * LEG`.
    pub trail: Vec<Leg>,
    pub swing: Swing,
    /// Dni rejsu. Zegar proby ich nie liczy.
    pub days: f64,
    /// Trwajaca awaria i ile sekund do naprawy.
    pub trouble: Option<(Trouble, f64)>,
    /// Awaria, ktora dopiero przyjdzie, i po ilu sekundach spokojnego plywania pod woda.
    pub due: Option<(Trouble, f64)>,
    /// Przerebel: od ktorego do ktorego metra drogi.
    pub gap: Option<[f64; 2]>,
    /// Czy kiosk opiera sie teraz o lod i z jaka sila wypor go pcha [t].
    pub stuck: bool,
    pub push: f64,
    /// Czy szasowano, zanim lod pekl.
    pub blew: bool,
    pub roof: bool,
    /// Nastepna awaria: zostanie wylosowana, gdy zaloga upora sie z ta.
    pub more: Option<u64>,
}

impl Trial {
    pub fn new(project: &Project, sea: Sea) -> Trial {
        let sheet = project.sheet();
        let reserve = sheet.ballast / sheet.solid;
        let float = sheet.lift / sheet.mass.max(1.0);
        let depth = (draft((1.0 / ((1.0 + reserve) * float)).clamp(0.0, 1.0)) - 0.5) * sheet.outer;
        let mut t = Trial {
            sea,
            orders: Orders { speed: 0.0, depth: 0.0, blow: false },
            dummy: false,
            fixed: false,
            time: 0.0,
            x: 0.0,
            depth,
            v: 0.0,
            w: 0.0,
            pitch: 0.0,
            spin: 0.0,
            aim: 0.0,
            trapped: sheet.ballast * pressure(depth) / 100.0,
            air: sheet.air,
            venting: false,
            vented: 0.0,
            spilled: 0.0,
            blown: 0.0,
            pumped: 0.0,
            trimmed: 0.0,
            holds: vec![Hold::default(); sheet.rooms.len()],
            tubes: vec![TubeState::Ready; sheet.tubes.len()],
            queue: vec![],
            wait: 0.0,
            flights: vec![],
            crushed: None,
            deepest: depth,
            worst_pitch: 0.0,
            events: vec![],
            rest: 0.0,
            used: 0.0,
            aimed: 0.0,
            lost: None,
            trail: vec![],
            swing: Swing::default(),
            days: 0.0,
            trouble: None,
            due: None,
            gap: None,
            stuck: false,
            push: 0.0,
            blew: false,
            roof: false,
            more: None,
            project: project.clone(),
            sheet,
        };
        t.aim = t.depth;
        t
    }
    /// Stawia okret od razu w zanurzeniu.
    pub fn submerge(&mut self, axis: f64) {
        (self.depth, self.aim, self.orders.depth, self.deepest) = (axis, axis, axis, axis);
        self.trapped = 0.0;
        self.w = 0.0;
        self.pitch = self.rest_pitch();
    }
    /// Kat, w ktorym okret zawisnie, dopoki trym go nie wyrowna.
    fn rest_pitch(&self) -> f64 { if self.sheet.trim_rate > 0.0 { 0.0 } else { self.sheet.trim } }

    /// Czesc balastu zajeta przez wode.
    pub fn flooded(&self) -> f64 { 1.0 - (self.trapped / (pressure(self.depth) / 100.0) / self.sheet.ballast.max(1e-6)).clamp(0.0, 1.0) }
    pub fn surfaced(&self) -> bool { self.depth < self.sheet.outer / 2.0 }
    /// Glebokosc pokrywy.
    pub fn hatch(&self) -> f64 { self.sheet.hatch(self.depth) }
    /// Kolysanie od fali [rad].
    pub fn sway(&self) -> f64 {
        self.swell().tilt(self.sheet.length, (self.depth - self.sheet.outer / 2.0).max(0.0)) * (std::f64::consts::TAU * self.time / self.sea.wave.period).sin()
    }
    /// Pelny kat na ekranie.
    pub fn angle(&self) -> f64 { self.pitch + self.sway() }
    /// O ile ton okret jest ciezszy niz przed proba, razem z momentem.
    pub fn load(&self) -> (f64, f64) {
        let s = &self.sheet;
        let mass = s.rocket.mass / 1e3;
        let mut sum = (0.0, 0.0);
        for (t, x) in self.tubes.iter().zip(&s.tubes) {
            if let TubeState::Empty { water } = t { let m = water - mass; sum = (sum.0 + m, sum.1 + m * x) }
        }
        for (h, r) in self.holds.iter().zip(&s.rooms) { sum = (sum.0 + h.water, sum.1 + h.water * (r.bow + r.stern) / 2.0) }
        sum
    }
    pub fn bore(&self) -> f64 { std::f64::consts::PI * self.sheet.tube[0].powi(2) / 4.0 * self.sheet.tube[1] }
    /// Powietrze na jeden wyrzut tym nadcisnieniem [bar m3].
    pub fn need(&self, over: f64) -> f64 { (pressure(self.hatch()) + over) / 100.0 * self.bore() }
    /// Woda, ktora wypelni rure po strzale [t].
    fn refill(&self) -> f64 { self.sheet.after + self.sheet.rocket.mass / 1e3 }
    pub fn noise(&self) -> [(&'static str, f64); 4] { self.sheet.noise(&self.project, self.v, self.depth) }

    pub fn fire(&mut self, tube: usize) {
        if self.tubes.get(tube) == Some(&TubeState::Ready) && !self.queue.contains(&tube) { self.queue.push(tube) }
    }
    /// Cala salwa w ustalonej kolejnosci.
    pub fn salvo(&mut self) { for i in self.project.salvo.order.clone() { self.fire(i) } }
    /// Dlugi rejs: rakiety starzeja sie w rurach. Ile sie zepsulo, mowi `Rocket::ready`, a ktore, zalezy tylko od numeru rury,
    /// wiec drugi rejs psuje nastepne, a powtorzona proba daje to samo.
    pub fn voyage(&mut self, days: f64) {
        self.days += days;
        let n = self.tubes.len();
        let mut order: Vec<usize> = (0..n).collect();
        order.sort_by(|a, b| { let k = |i: usize| ((i + 1) as f64 * 0.618034).fract(); k(*a).total_cmp(&k(*b)) });
        for &i in order.iter().take(n - self.project.rocket.ready(n as u32, self.days) as usize) { if self.tubes[i] == TubeState::Ready { self.tubes[i] = TubeState::Dead } }
        self.say(Event::Voyage);
    }
    /// Sila potrzebna do przebicia lodu [t].
    pub fn hard(&self) -> f64 { 100.0 * self.sea.ice.powi(2) }
    /// Czy w tym miejscu drogi nad woda nie ma lodu.
    pub fn open(&self, x: f64) -> bool { self.sea.ice <= 0.0 || !(self.sea.strip[0]..=self.sea.strip[1]).contains(&x) || self.gap.is_some_and(|g| (g[0]..=g[1]).contains(&x)) }
    /// Fala w tym miejscu: przy lodzie gasnie.
    pub fn swell(&self) -> Wave {
        let (w, [a, b]) = (self.sea.wave, self.sea.strip);
        if self.sea.ice <= 0.0 { return w }
        let off = (a - self.x).max(self.x - b).max(0.0) - self.sheet.length / 2.0;
        Wave { height: w.height * (off / 300.0).clamp(0.0, 1.0), ..w }
    }
    /// Czy fala ma tu pelna wysokosc; przy pasie lodu jest za mala.
    pub fn full(&self, wave: f64) -> bool { self.sea.strip == WIDE || wave >= 0.9 * self.sea.wave.height }
    /// Od rufy do dziobu, liczac od srodka czesci walcowej.
    fn ends(&self) -> [f64; 2] { let half = (self.sheet.length - 3.5 * self.sheet.outer) / 2.0; [-half - 2.2 * self.sheet.outer, half + 1.3 * self.sheet.outer] }
    /// Lod w tym miejscu drogi, do rysowania: gorna i dolna krawedz [m pod lustrem]. W przereblu plywaja kawalki kry.
    pub fn floe(&self, x: f64) -> Option<[f64; 2]> {
        let h = self.sea.ice;
        if h <= 0.0 { return None }
        // Obok pasa lodu plywa troche kry.
        if x < self.sea.strip[0] - 60.0 || x > self.sea.strip[1] + 60.0 { return None }
        let rough = 0.12 * (x * 0.31).sin() + 0.10 * (x * 0.83 + 1.0).sin();
        if self.open(x) {
            let e = self.ends();
            if self.depth - self.sheet.outer / 2.0 - self.sheet.sail() < h + 1.0 && (e[0] - 1.0..e[1] + 1.0).contains(&(x - self.x)) { return None }
            let (i, at) = ((x / 3.2).floor(), (x / 3.2).rem_euclid(1.0));
            let dice = (i * 0.618034).rem_euclid(1.0);
            let bob = 0.12 * (self.time * 1.1 + i).sin() + 0.25 * (dice - 0.3) * (at - 0.5);
            return (dice < 0.6 && (0.06..0.7 + 0.24 * dice).contains(&at)).then_some([bob - 0.15 * h, bob + 0.75 * h]);
        }
        Some([-0.12 * h + 0.3 * rough, 0.9 * h + rough])
    }
    /// Lod nad okretem: podpiera kiosk, dopoki wypor go nie zlamie.
    fn ice(&mut self, push: f64) {
        self.push = push;
        let was = std::mem::take(&mut self.stuck);
        if self.sea.ice <= 0.0 { return }
        if self.sea.strip != WIDE && self.roof != (self.sea.strip[0]..=self.sea.strip[1]).contains(&self.x) {
            self.roof = !self.roof;
            self.say(if self.roof { Event::Roof } else { Event::Clear });
        }
        // Okret nie ma biegu wstecz, wiec ostrzega, poki jeszcze zdazy sie zatrzymac.
        let last = self.sea.strip[1] - THIN;
        if self.gap.is_none() && self.x >= last && self.x - self.v * DT < last { self.say(Event::Thin) }
        let (ends, half) = (self.ends(), self.sheet.outer / 2.0);
        // W przereblu okret nie ma dokad plynac: krawedz lodu go zatrzymuje, chyba ze przerebel siega otwartego morza.
        if let Some(g) = self.gap.filter(|g| self.depth - half - self.sheet.sail() < self.sea.ice && (g[0] - self.x - ends[0]).abs() < 20.0 && g[1] < self.sea.strip[1]) {
            self.v = (self.v * 0.98 - 0.01).max(0.0);
            let at = self.x.clamp(g[0] - ends[0], g[1] - ends[1]);
            if at != self.x { (self.x, self.v) = (at, 0.0) }
            // Okret hamuje, zanim dotknie krawedzi, wiec mowi o tym, gdy juz stoi mimo rozkazu.
            if self.orders.speed > KNOT && self.v < 0.1 && !self.events.iter().rev().take_while(|e| e.1 != Event::Cracked).any(|e| e.1 == Event::Edge) { self.say(Event::Edge) }
        }
        if ends.iter().all(|e| self.open(self.x + e)) {
            return;
        }
        let roof = 0.9 * self.sea.ice + half + self.sheet.sail();
        if self.depth > roof + if was { 0.05 } else { 0.0 } { return }
        // Za plytko, zeby wejsc pod krawedz: okret sie na niej zatrzymuje.
        if self.depth < roof - 0.5 {
            if self.v > 0.5 { self.say(Event::Edge) }
            (self.x, self.v) = (self.x - self.v * DT, 0.0);
            return;
        }
        if push >= self.hard() {
            self.gap = Some([self.x + ends[0] - 5.0, self.x + ends[1] + 5.0]);
            self.say(Event::Cracked);
            if !self.project.boat.sail_ice { self.say(Event::Bent) }
            return;
        }
        (self.depth, self.w, self.stuck) = (roof.max(self.depth), self.w.max(0.0), true);
        if !was { self.say(Event::Stuck) }
    }
    /// Zaczyna awarie. Naprawia sie sama, jezeli okret tyle wytrzyma.
    pub fn strike(&mut self, q: Trouble) {
        if self.trouble.is_some() || self.crushed.is_some() { return }
        if let Trouble::Breach(i) = q { if let Some(h) = self.holds.get_mut(i) { h.hole = h.hole.max(BREACH) } }
        self.trouble = Some((q, match q { Trouble::Breach(_) => PATCH, Trouble::Planes => FREE, Trouble::Lid(_) => PRY }));
        self.say(Event::Trouble(q));
    }
    /// Losuje awarie z numeru podejscia: to samo podejscie daje zawsze to samo.
    pub fn plot(&mut self, seed: u64) {
        let k = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 32;
        let q = match seed % 3 {
            // Pokrywa zacina sie przy pierwszym, drugim albo trzecim otwarciu; numer rury okaze sie wtedy.
            0 => { self.due = Some((Trouble::Lid(0), (k % 3) as f64)); return }
            1 => Trouble::Planes,
            _ => Trouble::Breach((k % self.holds.len().max(1) as u64) as usize),
        };
        self.due = Some((q, 30.0 + (k / 7 % 60) as f64));
    }
    /// Dwie rozne awarie: w drodze przeciek albo stery, a potem najczesciej pokrywa.
    pub fn plot_two(&mut self, seed: u64) {
        self.plot(seed * 3 + 1 + seed % 2);
        self.more = Some(if seed % 3 == 0 { seed * 3 + 2 - seed % 2 } else { seed * 3 });
    }
    fn mend(&mut self) {
        // Nie w czasie strzalow, nie przy powierzchni i nie tam, gdzie kadlub juz prawie trzeszczy.
        let calm = self.hatch() > 10.0 && self.depth < 0.6 * self.sheet.crush && self.queue.is_empty() && !self.tubes.iter().any(|q| matches!(q, TubeState::Busy { .. })) && self.flights.iter().all(|f| matches!(f.phase, Phase::Done(_)));
        if let Some((q, left)) = &mut self.due { if calm && !matches!(q, Trouble::Lid(_)) { *left -= DT; if *left <= 0.0 { let q = *q; self.due = None; self.strike(q) } } }
        let Some((q, left)) = &mut self.trouble else { return };
        *left -= DT;
        if *left > 0.0 { return }
        let q = *q;
        self.trouble = None;
        // Dziura od cisnienia zostaje: na nia pomaga tylko mniejsza glebokosc.
        if let Trouble::Breach(i) = q { if !self.seen(Event::Leak(i)) && self.crushed.is_none() { self.holds[i].hole = 0.0 } }
        self.say(Event::Fixed(q));
        if let Some(seed) = self.more.take() { self.plot(seed); if let Some((q, left)) = &mut self.due { if !matches!(q, Trouble::Lid(_)) { *left += 900.0 } } }
    }
    /// Ile rakiet zepsulo sie w rejsie.
    pub fn dead(&self) -> usize { self.tubes.iter().filter(|q| **q == TubeState::Dead).count() }
    /// Dlaczego odpalenie teraz moze sie nie udac.
    pub fn warning(&self) -> Option<String> {
        let (_, _, t) = self.project.tubes()?;
        if t.launch == Launch::Lift {
            if self.hatch() > 0.0 { return Some("Winda działa tylko na powierzchni".into()) }
            // Kolysanie nie szkodzi, bo rakieta czeka na poziom; staly przechyl nie minie sam.
            if self.pitch.abs() > LEVEL { return Some("Za duży przechył do startu z windy".into()) }
            return None;
        }
        if t.launch == Launch::Air && self.need(t.pressure) > self.air { return Some("Za mało powietrza w butlach. Naładujesz je na powierzchni".into()) }
        if !self.open(self.x) { return Some("Nad wyrzutniami jest lód".into()) }
        if !self.full(self.swell().height) { return Some("Przy lodzie fala jest za mała i strzał się nie liczy. Odpłyń dalej".into()) }
        if self.hatch() < 0.0 { return None }
        let s = eject(&self.sheet.slug, self.hatch(), t.pressure, self.v, &self.swell());
        if s.g > 10.0 { return Some("Rakieta pęknie w rurze".into()) }
        if !s.out { return Some("Rakieta nie wyjdzie z wody".into()) }
        if self.dummy { return None }
        if s.ignition < 5.0 { return Some("Rakieta ledwie wyskoczy z wody".into()) }
        // Wzor jest ostrozny, wiec o przewroceniu rozstrzyga ten sam rachunek co w probie.
        let falls = || self.again(&self.shot(0), |_| ()).phase == Phase::Done(Fate::Toppled);
        if s.tilt + self.angle().abs() > 25f64.to_radians() && falls() { return Some("Prąd przewróci rakietę. Zwolnij".into()) }
        None
    }
    /// Rakieta jadaca winda: wysokosc jej dolu nad osia kadluba.
    pub fn lift(&self, tube: usize) -> Option<f64> {
        let TubeState::Busy { left, all } = self.tubes[tube] else { return None };
        if self.project.tubes()?.2.launch != Launch::Lift { return None }
        // Najpierw pokrywa, na koncu blokada stolu.
        let k = ((all - left - 20.0) / (all - 35.0)).clamp(0.0, 1.0);
        let deck = self.sheet.outer / 2.0 + self.sheet.hump;
        Some(deck - self.sheet.tube[1] * (1.0 - k))
    }
    fn say(&mut self, e: Event) { self.events.push((self.time, e)) }
    pub fn seen(&self, e: Event) -> bool { self.events.iter().any(|q| q.1 == e) }

    pub fn step(&mut self, dt: f64) {
        self.rest += dt;
        while self.rest >= DT - 1e-9 { self.rest -= DT; self.tick() }
    }

    fn tick(&mut self) {
        self.time += DT;
        if self.crushed.is_none() { self.aimed = self.aimed.max(self.orders.depth) }
        self.mend();
        self.tanks();
        if self.fixed { self.v = self.orders.speed } else { self.motion() }
        self.hull();
        self.launches();
        let mut flights = std::mem::take(&mut self.flights);
        for f in &mut flights { self.fly(f) }
        self.flights = flights;
        self.track();
    }

    /// Po takiej przerwie salwa jest skonczona [s]. Czekanie na zacieta pokrywe jej nie konczy, a mokra rura otwiera sie prawie minute przed strzalem.
    fn pause(&self) -> f64 { SETTLE + if self.events.iter().rev().take_while(|e| e.0 >= self.swing.first - 60.0).any(|e| matches!(e.1, Event::Trouble(Trouble::Lid(_)))) { 2.0 * PRY } else { 0.0 } }
    /// Zapisuje slad drogi i ruch okretu w czasie salwy.
    fn track(&mut self) {
        let pause = self.pause();
        let q = &mut self.swing;
        if q.shots > 0 && self.time - q.last <= pause && self.crushed.is_none() { (q.low, q.high, q.pitch) = (q.low.max(self.depth), q.high.min(self.depth), q.pitch.max(self.pitch.abs())) }
        // Predkosc zmienia sie wolno, wystarczy sluchac piec razy na sekunde.
        if self.fixed || (self.time / DT).round() as u64 % 10 != 0 { return }
        let (heard, up) = (heard(total(&self.noise())), self.hatch() < 0.0);
        while self.trail.len() as f64 * LEG <= self.x { self.trail.push(Leg { time: self.time, heard, up }) }
        if let Some(q) = self.trail.last_mut() { (q.heard, q.up) = (q.heard.max(heard), q.up || up) }
    }

    fn tanks(&mut self) {
        let (vb, bar) = (self.sheet.ballast, pressure(self.depth) / 100.0);
        let was = self.trapped;
        (self.vented, self.spilled, self.blown) = (0.0, 0.0, 0.0);
        self.venting = self.orders.depth > 0.0 && !self.orders.blow && self.trapped > 0.0;
        if self.venting {
            let out = (vb * bar / 60.0 * DT).min(self.trapped);
            self.trapped -= out;
            self.vented = out / bar / DT;
        }
        if self.orders.blow && self.air > 0.0 {
            let most = self.sheet.air.max(1.0);
            let n = (60.0 * most / 250.0 * (self.air / most).max(0.05) * DT).min(self.air);
            self.air -= n;
            self.used += n;
            self.trapped += n;
            self.blown = n / bar / DT;
        } else if self.orders.depth <= 0.0 && self.depth < self.sheet.outer * 0.75 && self.trapped < vb * bar {
            // Dmuchawa na powierzchni.
            self.trapped += vb / 90.0 * bar * DT;
            self.blown = vb / 90.0;
            if self.surfaced() { self.air = (self.air + 250.0 / 60.0 * DT).min(self.sheet.air) }
        }
        if self.trapped > vb * bar {
            // Rozprezone powietrze ucieka dolem.
            self.spilled = (self.trapped - vb * bar) / bar / DT;
            self.trapped = vb * bar;
        }
        if was > 0.0 && self.trapped <= 0.0 { self.say(Event::Dived) }
    }

    fn motion(&mut self) {
        let s = &self.sheet;
        let (m, l, r) = (s.mass, s.length, s.outer / 2.0);
        let under = segment(self.depth / r);
        let afloat = under < 0.999;
        let surface = self.orders.depth <= 0.0;
        // Predkosc.
        let most = s.speed * if afloat { 0.7 } else { 1.0 };
        let want = self.orders.speed.clamp(0.0, most);
        let drag = 0.5 * RHO * s.drag * self.v * self.v.abs() * if afloat { 2.0 } else { 1.0 };
        let engine = 0.75 * s.power * 1e3 / self.v.max(2.0);
        let push = (0.5 * RHO * s.drag * want * want * if afloat { 2.0 } else { 1.0 } + (want - self.v) * m * 0.05).clamp(-0.4 * engine, engine);
        self.v += (push - drag) / (1.1 * m) * DT;
        self.x += self.v * DT;

        // Glebokosc zadana dochodzi do celu stopniowo.
        let goal = if surface { 0.0 } else { self.orders.depth };
        let pace = (0.5 + 0.12 * self.v).min(1.5);
        let rate = ((goal - self.aim) * 0.1).clamp(-pace, pace);
        if (self.aim - self.depth).abs() < 12.0 { self.aim += rate * DT }
        let (z, w) = (self.depth - self.aim, self.w - rate);

        let (load, moment) = self.load();
        // Stery.
        let most = 0.5 * RHO * 30.0 * 0.6 * self.v * self.v;
        let planes = if matches!(self.trouble, Some((Trouble::Planes, _))) { 0.5 * most } else if self.orders.blow { 0.0 } else { (-(0.02 * z + 0.6 * w) * m * 0.05 * G).clamp(-most, most) };
        // Zbiornik kompensacyjny.
        let tank = s.comp;
        // Na rozkaz wynurzenia pompuje za burte wszystko, wiec okret idzie w gore takze bez predkosci.
        let fix = if surface && !afloat { tank.volume * RHO } else if surface || !(self.project.boat.hover || self.v < 3.0) { 0.0 } else { (0.3 * z + 15.0 * w).clamp(-40.0, 40.0) };
        let cmd = (load + (m - s.lift) + fix).clamp(tank.water - tank.volume * RHO, tank.water);
        self.pumped += (cmd - self.pumped).clamp(-tank.pump * DT, tank.pump * DT);
        let lift = RHO * under * (s.solid + s.ballast * (1.0 - self.flooded()));
        let net = (m + load - self.pumped - lift) * G + planes;
        let rub = 0.5 * RHO * 0.85 * l * s.outer * self.w * self.w.abs() + if afloat { 0.35 * m * self.w } else { 0.0 };
        self.w += (net - rub) / (2.0 * m) * DT;
        self.depth += self.w * DT;
        let push = lift - (m + load - self.pumped);
        self.blew |= self.orders.blow && self.gap.is_none();
        self.ice(push);
        let s = &self.sheet;

        // Trym.
        let inertia = 2.0 * m * l * l / 16.0;
        let stiff = m * G * s.bg.max(0.02);
        let lean = if self.v > 0.5 && !surface { (rate / self.v.max(2.0)).clamp(-0.12, 0.12) } else { 0.0 };
        let base = moment - self.pumped * tank.x + m * s.x;
        let want = (base + m * s.bg.max(0.02) * ((self.pitch - lean).sin() + 20.0 * self.spin)).clamp(-s.trim_most, s.trim_most);
        self.trimmed += (want - self.trimmed).clamp(-s.trim_rate * DT, s.trim_rate * DT);
        let mut turn = (base - self.trimmed) * G - stiff * self.pitch.sin() - 0.5 * (inertia * stiff).sqrt() * self.spin;
        let power = most * l * 0.4;
        turn += ((lean - self.pitch) * stiff * 3.0 - self.spin * inertia * 0.2).clamp(-power, power);
        if afloat {
            // Dluga linia wody trzyma kadlub poziomo.
            let wide = 2.0 * (r * r - self.depth * self.depth).max(0.0).sqrt();
            let k = RHO * G * wide * (0.8 * l).powi(3) / 12.0;
            turn -= k * self.pitch + 0.6 * (inertia * k).sqrt() * self.spin;
        }
        self.spin += turn / inertia * DT;
        self.pitch = (self.pitch + self.spin * DT).clamp(-1.3, 1.3);
        if self.depth + r > self.sea.bottom {
            (self.depth, self.w) = (self.sea.bottom - r, 0.0);
            if !self.seen(Event::Bottom) { self.say(Event::Bottom) }
        }
        self.worst_pitch = self.worst_pitch.max(if afloat { 0.0 } else { self.pitch.abs() });
        if self.depth > self.deepest { self.deepest = self.depth }
        if afloat && surface && self.flooded() < 0.02 && self.events.iter().rev().find(|e| matches!(e.1, Event::Dived | Event::Surfaced)).is_some_and(|e| e.1 == Event::Dived) { self.say(Event::Surfaced) }
    }

    /// Najdluzszy przedzial peka pierwszy.
    fn weak(&self) -> usize {
        let long = |i: &usize| { let r = &self.sheet.rooms[*i]; r.bow - r.stern };
        (0..self.sheet.rooms.len()).max_by(|a, b| long(a).total_cmp(&long(b))).unwrap_or(0)
    }

    fn hull(&mut self) {
        let k = self.depth / self.sheet.crush;
        if k > CREAK && !self.seen(Event::Creak) { self.say(Event::Creak) }
        if self.holds.is_empty() { return }
        let i = self.weak();
        if k > LEAK && self.holds[i].hole == 0.0 { self.holds[i].hole = 0.1; self.say(Event::Leak(i)) }
        if k > 1.0 && self.crushed.is_none() {
            self.crushed = Some(i);
            self.lost = Some(Lost { time: self.time, depth: self.depth, worst_pitch: self.worst_pitch, heavy: self.sheet.mass + self.load().0 - self.pumped - self.sheet.lift });
            for h in &mut self.holds { h.hole = 1.0 }
            self.holds[i].hole = 4.0;
            self.say(Event::Crushed(i));
        }
        for i in 0..self.holds.len() { if self.ruined(i).is_some() { self.holds[i].hole = 4.0 } }
        for (h, r) in self.holds.iter_mut().zip(&self.sheet.rooms) {
            let room = 0.6 * self.sheet.area * (r.bow - r.stern) * RHO;
            // Powietrze w przedziale spreza sie i hamuje wode.
            let inside = P0 / (1.0 - h.water / room).max(0.02);
            let over = (pressure(self.depth) - inside).max(0.0);
            let q = 0.6 * std::f64::consts::PI * h.hole * h.hole / 4.0 * (2.0 * over / RHO).sqrt() * RHO;
            h.water = (h.water + (q - if h.water > 0.0 { 0.03 } else { 0.0 }) * DT).clamp(0.0, room);
        }
    }

    /// Ile sekund temu zgniotlo ten przedzial.
    pub fn ruined(&self, room: usize) -> Option<f64> {
        let (first, lost) = (self.crushed?, self.lost?);
        Some(self.time - lost.time - ruin(room.abs_diff(first))).filter(|a| *a >= 0.0)
    }

    /// Strumien przecieku w przedziale [m3/s].
    pub fn leak(&self, i: usize) -> f64 {
        let h = &self.holds[i];
        0.6 * std::f64::consts::PI * h.hole * h.hole / 4.0 * (2.0 * G * self.depth.max(0.0)).sqrt()
    }

    fn launches(&mut self) {
        let Some((_, _, tube)) = self.project.tubes() else { return };
        let tube = tube.clone();
        let (mass, refill) = (self.sheet.rocket.mass / 1e3, self.refill());
        self.wait = (self.wait - DT).max(0.0);
        if self.wait <= 0.0 && self.crushed.is_none() {
            if let Some(&i) = self.queue.first() {
                self.queue.remove(0);
                let all = match tube.launch { Launch::Lift => 240.0, _ if tube.wet => 50.0, _ => 5.0 };
                self.tubes[i] = TubeState::Busy { left: all, all };
                self.wait = if tube.launch == Launch::Lift { all + 1.0 } else { self.project.salvo.gap.max(1.0) };
                self.say(Event::Open(i));
                if let Some((Trouble::Lid(_), n)) = &mut self.due { if *n < 1.0 { self.due = None; self.strike(Trouble::Lid(i)) } else { *n -= 1.0 } }
            }
        }
        for i in 0..self.tubes.len() {
            match self.tubes[i] {
                TubeState::Busy { .. } if matches!(self.trouble, Some((Trouble::Lid(q), _)) if q == i) => {}
                TubeState::Busy { left, all } if left > DT => self.tubes[i] = TubeState::Busy { left: left - DT, all },
                // Rakieta stoi juz na pokladzie: zaloga odpala ja, gdy fala przechodzi przez poziom.
                TubeState::Busy { .. } if tube.launch == Launch::Lift && self.hatch() <= 0.0 && self.angle().abs() > LEVEL && self.pitch.abs() <= LEVEL => {}
                TubeState::Busy { .. } => self.launch(i, &tube, mass),
                // Po strzalach z powierzchni zaloga zalewa puste rury przed zanurzeniem, inaczej okret bylby za lekki.
                TubeState::Empty { water } if tube.launch != Launch::Lift && (self.hatch() > 0.0 || self.orders.depth > 0.0) => {
                    self.tubes[i] = TubeState::Empty { water: (water + refill / if tube.wet { 1.0 } else { 5.0 } * DT).min(refill) }
                }
                _ => {}
            }
        }
    }

    /// Rakieta w rurze, tuz przed wyrzutem.
    fn shot(&self, i: usize) -> Flight {
        let (s, x, axis, angle) = (self.sheet.slug, self.sheet.tubes[i], self.depth, self.angle());
        let over = self.project.tubes().map_or(0.0, |q| q.2.pressure);
        Flight {
            tube: i, phase: Phase::Tube, x: self.x + x, y: -axis, vx: self.v, vy: 0.0, tilt: -angle, spin: 0.0, mass: s.mass, gimbal: 0.0, age: 0.0, top: -axis, most: 0.0, muzzle: 0.0, ignition: 0.0,
            time: self.time, hatch: self.hatch(), speed: self.v, angle, over, air: self.air, days: self.days, wave: self.swell().height,
        }
    }
    fn launch(&mut self, i: usize, tube: &Tube, mass: f64) {
        let s = self.sheet.slug;
        let x = self.sheet.tubes[i];
        let mut f = Flight { over: 0.0, ..self.shot(i) };
        self.say(Event::Fired(i));
        if self.swing.shots == 0 || self.time - self.swing.last > self.pause() + 1.0 { self.swing = Swing { first: self.time, depth: self.depth, low: self.depth, high: self.depth, ..Default::default() } }
        (self.swing.shots, self.swing.last) = (self.swing.shots + 1, self.time);
        if tube.launch == Launch::Lift {
            // Rakieta stoi na stole nad pokladem.
            f.y = -self.hatch() + s.length / 2.0;
            f.phase = Phase::Burn { t: 0.0 };
            if self.hatch() > 0.0 { f.phase = Phase::Done(Fate::Sank) }
            self.tubes[i] = TubeState::Empty { water: 0.0 };
            if f.tilt.abs() > LEVEL { f.spin = f.tilt.signum() * 0.35 }
            self.say(if f.phase == Phase::Done(Fate::Sank) { Event::Ended(i, Fate::Sank) } else { Event::Ignited(i) });
            self.flights.push(f);
            return;
        }
        let mut over = tube.pressure;
        if tube.launch == Launch::Air {
            // Powietrza moze zabraknac.
            let volume = self.bore();
            let need = self.need(over);
            if need > self.air { over = (self.air / volume * 100.0 - pressure(self.hatch())).max(0.0) }
            self.used += need.min(self.air);
            self.air = (self.air - need).max(0.0);
        }
        f.over = over;
        let a = s.push(over);
        f.muzzle = (2.0 * a * s.length).max(0.0).sqrt();
        self.tubes[i] = TubeState::Empty { water: 0.0 };
        if a / G > 10.0 {
            f.phase = Phase::Done(Fate::Broke);
            self.say(Event::Ended(i, Fate::Broke));
        } else if f.muzzle <= 0.5 {
            // Nie ruszyla: zostaje w rurze i ja zatyka.
            f.phase = Phase::Done(Fate::Sank);
            self.tubes[i] = TubeState::Empty { water: mass };
            self.say(Event::Ended(i, Fate::Sank));
        } else if !self.fixed {
            let kick = mass * f.muzzle;
            self.w += kick / (2.0 * self.sheet.mass);
            self.spin += kick * x / (2.0 * self.sheet.mass * self.sheet.length.powi(2) / 16.0);
        }
        self.flights.push(f);
    }

    /// Nowe makiety w pustych rurach. Tylko w Basenie prob, gdzie okret stoi na uwiezi.
    pub fn reload(&mut self) {
        if self.fixed && self.dummy { for t in &mut self.tubes { if matches!(t, TubeState::Empty { .. }) { *t = TubeState::Ready } } }
    }
    /// Ten sam strzal jeszcze raz, w tej samej chwili fali, ale z tym, co zmieni `change`: predkoscia `v`, glebokoscia,
    /// katem, wyrzutnia albo rakieta. Okret trzyma predkosc i kat, powietrza nie brakuje. Kosztuje do ok. 1 ms: nie co klatke.
    pub fn again(&self, f: &Flight, change: impl Fn(&mut Trial)) -> Flight {
        // Rachunek dotyczy samej wody i lotu, bez lodu.
        let mut t = Trial::new(&self.project, Sea { ice: 0.0, ..self.sea });
        t.sheet = self.sheet.clone();
        (t.dummy, t.fixed, t.time, t.v, t.air) = (self.dummy, true, f.time, f.speed, f64::MAX);
        t.depth = f.hatch + t.sheet.outer / 2.0 + t.sheet.hump;
        t.pitch = f.angle - t.sway();
        if let Some((_, _, q)) = t.project.tubes_mut() { q.pressure = f.over }
        change(&mut t);
        let Some(tube) = t.project.tubes().map(|q| q.2.clone()) else { return *f };
        t.launch(f.tube, &tube, t.sheet.rocket.mass / 1e3);
        let Some(mut q) = t.flights.pop() else { return *f };
        while !matches!(q.phase, Phase::Done(_)) && q.age < 300.0 { t.time += DT; t.fly(&mut q) }
        q
    }

    fn fly(&mut self, f: &mut Flight) {
        let s = self.sheet.slug;
        f.age += DT;
        let was = f.phase;
        let n = 10;
        let dt = DT / n as f64;
        for _ in 0..n {
            match f.phase {
                Phase::Tube => {
                    // Rura jedzie razem z okretem.
                    let a = f.muzzle * f.muzzle / (2.0 * s.length);
                    f.vy += a * dt;
                    f.y += f.vy * dt;
                    f.x += self.v * dt;
                    f.tilt = -self.angle();
                    let out = -self.hatch() + s.length / 2.0;
                    if f.vy >= f.muzzle { (f.phase, f.y, f.vy) = (Phase::Water, out, f.muzzle) }
                }
                Phase::Water => {
                    let mut q = Ride { depth: -f.y, v: f.vy, tilt: f.tilt, spin: f.spin };
                    q.step(&s, self.v, &self.swell(), dt);
                    (f.y, f.vy, f.tilt, f.spin) = (-q.depth, q.v, q.tilt, q.spin);
                    f.vx -= f.vx * 0.8 * dt;
                    f.x += (f.vx - f.vy * f.tilt.sin()) * dt;
                    if f.y + s.length / 2.0 > -0.9 * self.sea.ice && !self.open(f.x) { f.phase = Phase::Done(Fate::Ice) }
                    else if f.y - s.length / 2.0 >= 0.0 { f.phase = Phase::Coast { t: 0.0 }; f.vx -= f.vy * f.tilt.sin() }
                    else if f.vy <= 0.0 { f.phase = Phase::Done(Fate::Sank) }
                }
                Phase::Coast { t } => {
                    f.vy -= G * dt;
                    f.y += f.vy * dt;
                    f.x += f.vx * dt;
                    f.tilt += f.spin * dt;
                    f.phase = Phase::Coast { t: t + dt };
                    if !self.dummy && t >= WAIT { f.phase = Phase::Burn { t: 0.0 }; f.ignition = f.vy }
                    else if f.vy < 0.0 && f.y < s.length * 0.3 { f.phase = Phase::Done(Fate::Splash) }
                }
                Phase::Burn { t } => {
                    let r = &self.sheet.rocket.stages[0];
                    let burn = self.project.rocket.stages[0].burn;
                    f.mass = s.mass - r.fuel * (t / burn).min(1.0);
                    let push = r.thrust / f.mass;
                    // Najpierw pion, potem lagodny skret w strone poligonu.
                    let goal = -((t - 4.0).max(0.0) * 0.8f64.to_radians()).min(0.7);
                    f.gimbal = ((f.tilt - goal) * 1.2 + f.spin * 1.0).clamp(-GIMBAL, GIMBAL);
                    f.spin -= 6.0 * push * f.gimbal.sin() / s.length * dt;
                    f.tilt += f.spin * dt;
                    f.vy += (push * f.tilt.cos() - G) * dt;
                    f.vx -= push * f.tilt.sin() * dt;
                    f.y += f.vy * dt;
                    f.x += f.vx * dt;
                    f.phase = Phase::Burn { t: t + dt };
                    f.most = f.most.max(f.tilt.abs() * if t < 4.0 { 1.0 } else { 0.0 });
                    if f.y > 2000.0 { f.phase = Phase::Done(Fate::Flew) }
                    // Rakieta z windy stoi na stole, dopoki nie ruszy.
                    else if t < 6.0 && f.tilt.abs() > 1.0 || f.y < s.length * 0.4 * f.tilt.cos().abs() && f.vy < 0.0 { f.phase = Phase::Done(Fate::Toppled) }
                }
                Phase::Done(_) => break,
            }
            f.top = f.top.max(f.y);
        }
        match (was, f.phase) {
            (Phase::Water, Phase::Coast { .. }) => self.say(Event::Broached(f.tube)),
            (Phase::Coast { .. }, Phase::Burn { .. }) => self.say(Event::Ignited(f.tube)),
            (Phase::Done(_), _) => {}
            (_, Phase::Done(e)) => self.say(Event::Ended(f.tube, e)),
            _ => {}
        }
    }
}
