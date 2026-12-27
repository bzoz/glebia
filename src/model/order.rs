//! Zamowienia: cele, budzet, medale i postep gracza. Czesc 5 z docs/projekt.md.
//! Cele czyta sie z samej proby (`Trial`), wiec wynik nie zalezy od tego, jak czesto ekran pyta.

use super::{boat::{Owner, Sheet}, rocket::RocketSheet, shot::{eject, Wave}, trial::*, *};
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
    /// Proba glebokosci: ta glebokosc przy tej predkosci [wezly], a kadlub ani razu nie trzeszczy.
    Proof { depth: f64, knots: f64 },
    /// Rakiety z windy, ktora ruszyla po wynurzeniu: zasieg, ladunek [kg] i ile sekund od wynurzenia.
    Deck { count: usize, km: f64, payload: f64, within: f64 },
    /// Tyle udanych strzalow w tylu sekundach. Pierwszy z tej glebokosci pokrywy, nastepne wolno strzelac o `drift` plycej.
    Volley { count: usize, hatch: f64, drift: f64, km: f64, within: f64 },
    /// Pochylenie [stopnie] i odchylka glebokosci [m] przez cala salwe i `SETTLE` sekund po niej, a sama salwa w tylu sekundach.
    Steady { count: usize, pitch: f64, drift: f64, within: f64 },
    /// Dowolne kolejne km pod woda w tylu sekundach, na ktorych slychac bylo okret najwyzej z tylu metrow.
    Passage { km: f64, within: f64, heard: f64 },
    /// Tyle dni rejsu.
    Voyage { days: f64 },
    /// Tyle udanych strzalow po tylu dniach rejsu.
    Aged { count: usize, days: f64, hatch: f64, km: f64 },
    /// Wzmocniony kiosk przebija lod; `soft` oznacza, ze bez szasowania.
    Crack { soft: bool },
    /// Tyle udanych strzalow z przerebla w tylu sekundach.
    Hole { count: usize, km: f64, within: f64 },
    /// Powrot pod lod na te glebokosc po tylu strzalach.
    Under { depth: f64, count: usize },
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
    /// Zamowienie, ktore trzeba zaliczyc wczesniej. „Trzy z kiosku” doszly pozniej i niczego nie zamykaja,
    /// zeby zapisany postep dalej otwieral to samo.
    pub after: Option<&'static str>,
    /// Basen prob: makiety, okret na uwiezi z pokrywa na tej glebokosci.
    pub basin: Option<f64>,
}

/// Progi Oszczedny: najtanszy znaleziony projekt, ktory spelnia liczby celow przy najmniejszym reaktorze 30 MW, poszyciu 12 mm
/// i zezie z gotowca, plus jedna trzecia roznicy do gotowca, w gore do 5 mln. Najtanszy i gotowiec: 151 i 188, 183 i 246 (kiosk),
/// 152 i 187, 159 i 238, 186 i 310 (cisza), 260 i 377 (osiem), 238 i 402 (rejs), 405 i 535 (szesnascie, do 19,5 w.),
/// 410 i 638 (daleko).
/// O cenie decyduje reaktor: 1 MW to ok. 1,6 mln razem z maszynownia i krotszym kadlubem.
pub const ALL: [Order; 12] = [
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
        sea: Sea { wave: Wave { height: 0.8, period: 6.0 }, bottom: 400.0, ice: 0.0, strip: WIDE },
        after: None,
        basin: None,
    },
    Order {
        id: "kiosk",
        name: "Trzy z kiosku",
        brief: "Rakieta z ładunkiem 1000 kg nie mieści się w kadłubie, więc wystaje w garbie. Na powierzchni okręt jest widoczny, dlatego liczy się każda minuta.",
        goals: [
            Goal { text: "Zejdź na 140 m, a kadłub nie trzeszczy", need: Need::Proof { depth: 140.0, knots: 0.0 } },
            Goal { text: "Wynurz się i wyślij 3 rakiety: 1000 kg na 600 km", need: Need::Deck { count: 3, km: 600.0, payload: 1000.0, within: f64::INFINITY } },
            Goal { text: "Zmieść trzy starty w 15 min od wynurzenia", need: Need::Deck { count: 3, km: 600.0, payload: 1000.0, within: 900.0 } },
        ],
        // Same windy jada 3 razy po 241 s, czyli 12 min 3 s.
        feat: Goal { text: "Wszystkie trzy starty w 13 min", need: Need::Deck { count: 3, km: 600.0, payload: 1000.0, within: 780.0 } },
        budget: 265.0,
        thrifty: 205.0,
        sea: Sea { wave: Wave { height: 3.0, period: 10.0 }, bottom: 400.0, ice: 0.0, strip: WIDE },
        after: Some("zanurzenie"),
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
        sea: Sea { wave: Wave::CALM, bottom: 100.0, ice: 0.0, strip: WIDE },
        after: Some("zanurzenie"),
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
        sea: Sea { wave: Wave { height: 2.5, period: 8.0 }, bottom: 400.0, ice: 0.0, strip: WIDE },
        after: Some("korek"),
        basin: None,
    },
    Order {
        id: "cisza",
        name: "Cisza w cieśninie",
        brief: "W cieśninie stoją boje nasłuchowe Urzędu Prób. Przepłyń obok nich dość szybko i dość cicho, a potem wystrzel jedną rakietę.",
        goals: [
            Goal { text: "Przepłyń pod wodą 20 km w 75 min", need: Need::Passage { km: 20.0, within: 4500.0, heard: f64::INFINITY } },
            Goal { text: "Przepłyń tak, by nie było Cię słychać z 600 m", need: Need::Passage { km: 20.0, within: 4500.0, heard: 600.0 } },
            Goal { text: "Wyślij rakietę na 1000 km, pokrywa na 25 m", need: Need::Range { hatch: 25.0, km: 1000.0 } },
        ],
        feat: Goal { text: "Ta sama droga po cichu w 60 min", need: Need::Passage { km: 20.0, within: 3600.0, heard: 600.0 } },
        budget: 335.0,
        thrifty: 230.0,
        sea: Sea { wave: Wave { height: 1.5, period: 7.0 }, bottom: 400.0, ice: 0.0, strip: WIDE },
        after: Some("fala"),
        basin: None,
    },
    Order {
        id: "osiem",
        name: "Osiem w rzędzie",
        brief: "Po każdym strzale do rury wlewa się woda, więc okręt robi się cięższy z jednej strony. Dobierz kolejność i odstęp tak, żeby został na miejscu.",
        goals: [
            Goal { text: "Zejdź na 200 m, a kadłub nie trzeszczy", need: Need::Proof { depth: 200.0, knots: 0.0 } },
            Goal { text: "Wyślij 8 rakiet na 1400 km w 6 min, z 25 m", need: Need::Volley { count: 8, hatch: 25.0, drift: 5.0, km: 1400.0, within: 360.0 } },
            Goal { text: "W czasie salwy pochylenie do 3°, głębokość ±5 m", need: Need::Steady { count: 8, pitch: 3.0, drift: 5.0, within: f64::INFINITY } },
        ],
        // Od dziobu okret pochyla sie o 0,65 stopnia, na zmiane o 0,33. Pompa 0,5 t/s gubi wtedy ponad 5 m nawet przy 12 wezlach.
        feat: Goal { text: "Cała salwa w 40 s, pochylenie do 0,5°", need: Need::Steady { count: 8, pitch: 0.5, drift: 5.0, within: 40.0 } },
        budget: 405.0,
        thrifty: 300.0,
        sea: Sea { wave: Wave { height: 2.0, period: 7.0 }, bottom: 400.0, ice: 0.0, strip: WIDE },
        after: Some("cisza"),
        basin: None,
    },
    Order {
        id: "rejs",
        name: "Dziewięćdziesiąt dni",
        brief: "Okręt wypływa na trzy miesiące, a rakiety czekają w rurach. Jedno paliwo czeka spokojnie, a inne psuje rakiety, zanim przyjdzie pora na strzał.",
        goals: [
            Goal { text: "Płyń 20 w. na 150 m, a kadłub nie trzeszczy", need: Need::Proof { depth: 150.0, knots: 20.0 } },
            Goal { text: "Popłyń w rejs na 90 dni", need: Need::Voyage { days: 90.0 } },
            Goal { text: "Po rejsie wyślij 7 rakiet na 2500 km, z 25 m", need: Need::Aged { count: 7, days: 90.0, hatch: 25.0, km: 2500.0 } },
        ],
        // Po 180 dniach ze Stalego I zostaje 7 z 8 rakiet. Trzeba Cieklego II, Stalego II albo zapasowych rur.
        feat: Goal { text: "Po 180 dniach rejsu wyślij 8 rakiet", need: Need::Aged { count: 8, days: 180.0, hatch: 25.0, km: 2500.0 } },
        budget: 430.0,
        thrifty: 295.0,
        sea: Sea { wave: Wave { height: 2.0, period: 7.0 }, bottom: 400.0, ice: 0.0, strip: WIDE },
        after: Some("osiem"),
        basin: None,
    },
    Order {
        id: "szesnascie",
        name: "Szesnaście",
        brief: "Duży okręt z szesnastoma rakietami. Musi być szybki, wytrzymały i spokojny w czasie długiej salwy.",
        goals: [
            Goal { text: "Płyń 20 w. na 210 m, a kadłub nie trzeszczy", need: Need::Proof { depth: 210.0, knots: 20.0 } },
            Goal { text: "Wyślij 16 rakiet na 2200 km w 10 min, z 30 m", need: Need::Volley { count: 16, hatch: 30.0, drift: 5.0, km: 2200.0, within: 600.0 } },
            Goal { text: "W czasie salwy trzymaj głębokość ±5 m", need: Need::Steady { count: 16, pitch: f64::INFINITY, drift: 5.0, within: f64::INFINITY } },
        ],
        feat: Goal { text: "Przepłyń 20 km w 75 min, słychać najwyżej z 600 m", need: Need::Passage { km: 20.0, within: 4500.0, heard: 600.0 } },
        budget: 575.0,
        thrifty: 450.0,
        sea: Sea { wave: Wave { height: 2.0, period: 7.0 }, bottom: 500.0, ice: 0.0, strip: WIDE },
        after: Some("osiem"),
        basin: None,
    },
    Order {
        id: "lod",
        name: "Pod lodem",
        brief: "Nad okrętem leży metr lodu. Kiosk musi go przebić samym wyporem, więc okręt ma być wystarczająco lekki w dobrej chwili, a kiosk wzmocniony.",
        goals: [
            Goal { text: "Przebij kioskiem 1 m lodu", need: Need::Crack { soft: false } },
            Goal { text: "Z przerębla wyślij 4 rakiety na 2500 km w 6 min", need: Need::Hole { count: 4, km: 2500.0, within: 360.0 } },
            Goal { text: "Wróć pod lód, na 50 m", need: Need::Under { depth: 50.0, count: 4 } },
        ],
        // Zbiornik kompensacyjny gotowca oddaje za malo wody; potrzeba co najmniej 100 t.
        feat: Goal { text: "Przebij lód samymi pompami, bez szasowania", need: Need::Crack { soft: true } },
        budget: 350.0,
        thrifty: 225.0,
        sea: Sea { wave: Wave::CALM, bottom: 400.0, ice: 1.0, strip: WIDE },
        after: Some("szesnascie"),
        basin: None,
    },
    Order {
        id: "daleko",
        name: "Daleki kwadrat",
        brief: "Kwadrat poligonu leży 4500 km stąd, a strzelać trzeba głębiej niż dotąd. Potrzebujesz lepszego paliwa i mocniejszej stali.",
        goals: [
            Goal { text: "Zejdź na 300 m, a kadłub nie trzeszczy", need: Need::Proof { depth: 300.0, knots: 0.0 } },
            Goal { text: "Wyślij 16 rakiet na 4500 km w 10 min, z 40 m", need: Need::Volley { count: 16, hatch: 40.0, drift: 5.0, km: 4500.0, within: 600.0 } },
            Goal { text: "W czasie salwy trzymaj głębokość ±5 m", need: Need::Steady { count: 16, pitch: f64::INFINITY, drift: 5.0, within: f64::INFINITY } },
        ],
        // Odstep 10 s: od dziobu okret pochyla sie o 0,57 stopnia, na zmiane o 0,13. Glebokosc trzyma dopiero przy ok. 10 wezlach.
        feat: Goal { text: "Cała salwa w 3 min, pochylenie do 0,3°", need: Need::Steady { count: 16, pitch: 0.3, drift: 5.0, within: 180.0 } },
        budget: 690.0,
        thrifty: 490.0,
        sea: Sea { wave: Wave { height: 3.0, period: 8.0 }, bottom: 500.0, ice: 0.0, strip: WIDE },
        after: Some("szesnascie"),
        basin: None,
    },
    Order {
        id: "olbrzym",
        name: "Cichy olbrzym",
        brief: "Największy okręt w grze, z rakietami na pół świata. Ma ich 24, a mimo to nie wolno go usłyszeć nawet z bliska.",
        goals: [
            Goal { text: "Zejdź na 280 m, a kadłub nie trzeszczy", need: Need::Proof { depth: 280.0, knots: 0.0 } },
            Goal { text: "Przepłyń 10 km w 66 min, słychać najwyżej z 160 m", need: Need::Passage { km: 10.0, within: 3960.0, heard: 160.0 } },
            Goal { text: "Wyślij 24 rakiety na 7500 km w 12 min, z 40 m", need: Need::Volley { count: 24, hatch: 40.0, drift: 5.0, km: 7500.0, within: 720.0 } },
        ],
        // Garb nad wyrzutniami dodaje 4 dB: bez niego trzeba szerszego i drozszego kadluba.
        feat: Goal { text: "Te same 10 km, słychać najwyżej z 125 m", need: Need::Passage { km: 10.0, within: 3960.0, heard: 125.0 } },
        budget: 1065.0,
        thrifty: 850.0,
        sea: Sea { wave: Wave { height: 3.0, period: 8.0 }, bottom: 500.0, ice: 0.0, strip: WIDE },
        after: Some("daleko"),
        basin: None,
    },
    Order {
        id: "mistrz",
        name: "Rejs mistrzowski",
        brief: "Jeden rejs i wszystko, co już umiesz: cicha droga, pas lodu między 30. a 34. km i salwa przy fali 5 m. Po drodze zepsują się dwie rzeczy.",
        goals: [
            Goal { text: "Przepłyń 20 km w 75 min, słychać najwyżej z 500 m", need: Need::Passage { km: 20.0, within: 4500.0, heard: 500.0 } },
            Goal { text: "Przebij kioskiem 1 m lodu", need: Need::Crack { soft: false } },
            Goal { text: "Wyślij 16 rakiet na 7000 km w 10 min, z 40 m", need: Need::Volley { count: 16, hatch: 40.0, drift: 5.0, km: 7000.0, within: 600.0 } },
        ],
        // Wymaga cichego napedu i kadluba bez garbu.
        feat: Goal { text: "Te same 20 km, słychać najwyżej z 330 m", need: Need::Passage { km: 20.0, within: 4500.0, heard: 330.0 } },
        budget: 825.0,
        thrifty: 650.0,
        sea: Sea { wave: Wave { height: 5.0, period: 9.0 }, bottom: 600.0, ice: 1.0, strip: [30e3, 34e3] },
        after: Some("olbrzym"),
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

/// Udane starty z windy: ktory lot i ile sekund od wynurzenia. Winda, ktora ruszyla pod woda, sie nie liczy.
pub fn deck(t: &Trial) -> Vec<(usize, f64)> {
    let before = |f: &Flight, e: Event| t.events.iter().rev().find(|q| q.1 == e && q.0 <= f.time).map(|q| q.0);
    t.flights.iter().enumerate().filter(|(_, f)| flew(f)).filter_map(|(i, f)| { let up = before(f, Event::Surfaced)?; (before(f, Event::Open(f.tube))? >= up).then_some((i, f.time - up)) }).collect()
}
/// Cicha droga: najkrotszy i ostatni czas na `km` kilometrach [s], ile km cicho ma okret teraz za soba, z ilu metrow go slychac.
#[derive(Clone, Copy, Debug)]
pub struct Way { pub best: f64, pub last: f64, pub run: f64, pub now: f64, pub up: bool }
pub fn passage(t: &Trial, km: f64, heard: f64) -> Way {
    let n = (km * 1e3 / LEG).round() as usize;
    let mut w = Way { best: f64::INFINITY, last: f64::INFINITY, run: 0.0, now: 0.0, up: false };
    let mut start = 0;
    for (i, q) in t.trail.iter().enumerate() {
        if i >= start + n { w.last = q.time - t.trail[i - n].time; w.best = w.best.min(w.last) }
        if q.up || q.heard > heard { start = i + 1; w.last = f64::INFINITY }
        (w.now, w.up) = (q.heard, q.up);
    }
    w.run = ((t.x - start as f64 * LEG) / 1e3).max(0.0);
    w
}

impl Need {
    /// Stan celu wprost z proby; `Proof` patrzy na biezaca chwile, reszta na caly zapis. Tanie, mozna wolac w kazdej klatce.
    pub fn state(&self, t: &Trial) -> State {
        let lift = t.project.tubes().is_some_and(|q| q.2.launch == Launch::Lift);
        let up = t.surfaced() && t.flooded() < 0.02 && t.crushed.is_none();
        let live = t.flights.iter().rev().find(|f| !matches!(f.phase, Phase::Done(_)));
        let flying = |f: &Flight| doing(0.5 + 0.5 * f.y / 2000.0, format!("rakieta leci, {} m", num(f.y.max(0.0), 0)));
        // Dopoki okret nie zszedl dosc gleboko, licza sie metry pokrywy.
        let sink = |want: f64| {
            let h = t.hatch();
            if h < 0.0 { State::Todo } else if h < want - SLACK { doing(0.5 * h / want, format!("pokrywa na {} m z {}", num(h, 0), num(want, 0))) } else { doing(0.5, format!("pokrywa na {} m, głębokość dobra", num(h, 0))) }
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
            Need::Proof { depth, knots } => {
                let d = deepest(t);
                if t.seen(Event::Creak) { return doing(0.0, format!("kadłub trzeszczy od {} m", num(CREAK * t.sheet.crush, 0))) }
                let there = t.depth >= depth - SLACK;
                // Wskaznik pokazuje pelne wezly.
                if there && t.v >= (knots - 0.5) * KNOT { return State::Done }
                if there { return doing(0.5 + 0.5 * t.v / KNOT / knots, format!("{} w. z {}", num(t.v / KNOT, 0), num(knots, 0))) }
                if d < t.sheet.outer { State::Todo } else { doing(if knots > 0.0 { 0.5 } else { 1.0 } * t.depth.max(0.0) / depth, format!("{} m z {}", num(t.depth.max(0.0), 0), num(depth, 0))) }
            }
            Need::Deck { count, km, payload, within } => {
                if !lift { return State::Todo }
                let far = t.sheet.rocket.range;
                let good = deck(t).into_iter().filter(|q| q.1 <= within).count();
                if t.flights.iter().any(flew) {
                    if far < km { return doing(0.0, format!("zasięg {} km z {}", num(far, 0), num(km, 0))) }
                    if t.project.rocket.payload < payload { return doing(0.0, format!("ładunek {} kg z {}", num(t.project.rocket.payload, 0), num(payload, 0))) }
                    if good >= count { return State::Done }
                }
                let Some(up) = t.events.iter().rev().find(|e| e.1 == Event::Surfaced).map(|e| e.0) else { return State::Todo };
                let left = within - (t.time - up);
                if left < 0.0 { return doing(0.0, format!("minęło {} od wynurzenia", clock(t.time - up))) }
                doing(good as f64 / count as f64, if within.is_finite() { format!("{good} z {count}, zostało {}", clock(left)) } else { format!("{good} z {count}") })
            }
            Need::Volley { count, hatch, drift, km, within } => {
                let far = t.sheet.rocket.range;
                let good: Vec<&Flight> = t.flights.iter().filter(|f| flew(f) && !lift && from(f, hatch - drift) && t.full(f.wave)).collect();
                if good.is_empty() && t.flights.iter().any(|f| !t.full(f.wave)) { return doing(0.0, "strzelaj dalej od lodu, przy pełnej fali".into()) }
                if !good.is_empty() && far < km { return doing(0.0, format!("zasięg {} km z {}", num(far, 0), num(km, 0))) }
                if good.windows(count).any(|q| from(q[0], hatch) && q[count - 1].time - q[0].time <= within) { return State::Done }
                let Some(first) = t.flights.iter().find(|f| from(f, hatch) && t.full(f.wave)) else { return sink(hatch) };
                let left = within - (t.time - first.time);
                doing(good.len() as f64 / count as f64, if left >= 0.0 && good.len() < count { format!("{} z {count}, zostało {}", good.len(), clock(left)) } else { format!("{} z {count} na czas", good.iter().filter(|f| f.time - first.time <= within).count()) })
            }
            Need::Steady { count, pitch, drift, within } => {
                let q = &t.swing;
                let (deg, off) = (q.pitch.to_degrees(), q.drift());
                if q.shots == 0 || lift { return State::Todo }
                if deg > pitch { return doing(0.0, format!("pochylenie {}°, wolno {}°", num(deg, 1), num(pitch, if pitch < 1.0 { 1 } else { 0 }))) }
                if off > drift { return doing(0.0, format!("głębokość zmieniła się o {} m, wolno {}", num(off, 1), num(drift, 0))) }
                if q.last - q.first > within { return doing(0.0, format!("salwa trwa już {} s, wolno {}", num(q.last - q.first, 0), num(within, 0))) }
                if q.shots >= count && t.time - q.last >= SETTLE { return State::Done }
                if q.shots >= count { return doing(0.9, format!("utrzymaj głębokość jeszcze {} s", num((SETTLE - t.time + q.last).max(1.0), 0))) }
                doing(0.9 * q.shots as f64 / count as f64, format!("{} z {count}, pochylenie {}°, głębokość ±{} m", q.shots.min(count), num(deg, 1), num(off, 1)))
            }
            Need::Voyage { days } => if t.days >= days { State::Done } else if t.days > 0.0 { doing(t.days / days, format!("{} dni z {}", num(t.days, 0), num(days, 0))) } else { State::Todo },
            Need::Aged { count, days, hatch, km } => {
                if t.days < days { return if t.days > 0.0 { doing(0.4 * t.days / days, format!("{} dni z {}", num(t.days, 0), num(days, 0))) } else { State::Todo } }
                let good = t.flights.iter().filter(|f| flew(f) && !lift && f.days >= days && from(f, hatch)).count();
                let far = t.sheet.rocket.range;
                if good > 0 && far < km { return doing(0.0, format!("zasięg {} km z {}", num(far, 0), num(km, 0))) }
                if good >= count { return State::Done }
                let live = t.tubes.len() - t.dead();
                if live < count { return doing(0.0, format!("sprawne rakiety: {live}, trzeba {count}")) }
                if good == 0 && !t.flights.iter().any(|f| f.days >= days && from(f, hatch)) { return sink(hatch) }
                doing(0.5 + 0.5 * good as f64 / count as f64, format!("{good} z {count}"))
            }
            Need::Crack { soft } => {
                if t.seen(Event::Bent) { return doing(0.0, "kiosk się zgniótł".into()) }
                if soft && t.blew { return doing(0.0, "balast był szasowany".into()) }
                if t.gap.is_some() { return State::Done }
                if t.sea.strip[0] > t.x { return doing(0.0, format!("do lodu {} km", num((t.sea.strip[0] - t.x) / 1e3, 1))) }
                if t.x > t.sea.strip[1] { return doing(0.0, "lód został za rufą, zacznij od nowa".into()) }
                if t.stuck { doing(0.5 + 0.5 * t.push / t.hard(), format!("wypór pcha z siłą {} t, trzeba {}", num(t.push.max(0.0), 0), num(t.hard(), 0))) } else { State::Todo }
            }
            Need::Hole { count, km, within } => {
                let far = t.sheet.rocket.range;
                let good: Vec<f64> = t.flights.iter().filter(|f| flew(f) && t.gap.is_some()).map(|f| f.time).collect();
                if !good.is_empty() && far < km { return doing(0.0, format!("zasięg {} km z {}", num(far, 0), num(km, 0))) }
                if good.windows(count).any(|q| q[count - 1] - q[0] <= within) { return State::Done }
                let Some(first) = good.first() else { return if t.gap.is_some() && t.surfaced() { doing(0.1, "przerębel gotowy, można strzelać".into()) } else { State::Todo } };
                let left = within - (t.time - first);
                doing(good.len() as f64 / count as f64, if left >= 0.0 { format!("{} z {count}, zostało {}", good.len(), clock(left)) } else { format!("{} z {count} na czas", good.iter().filter(|q| *q - first <= within).count()) })
            }
            Need::Under { depth, count } => {
                if t.gap.is_none() || t.flights.iter().filter(|f| flew(f)).count() < count { return State::Todo }
                if t.depth >= depth - SLACK && t.crushed.is_none() { State::Done } else { doing(t.depth.max(0.0) / depth, format!("{} m z {}", num(t.depth.max(0.0), 0), num(depth, 0))) }
            }
            Need::Passage { km, within, heard } => {
                let q = passage(t, km, heard);
                if q.best <= within { return State::Done }
                if t.trail.len() < 2 { return State::Todo }
                if q.up { return doing(0.0, "płyń pod wodą".into()) }
                if q.now > heard { return doing(0.0, format!("słychać Cię z {} m, wolno z {}", num(q.now, 0), num(heard, 0))) }
                if q.run >= km { return doing(0.9 * within / q.last, format!("ostatnie {} km w {} min, trzeba w {}", num(km, 0), num((q.last / 60.0).ceil(), 0), num(within / 60.0, 0))) }
                doing(0.99 * q.run / km, format!("{} km z {}, teraz {} w.", num(q.run, 1), num(km, 0), num(t.v / KNOT, 1)))
            }
        }
    }
}

/// Liczba z zadania, ktora widac juz w projekcie, przed proba.
#[derive(Clone, Debug)]
pub struct Want { pub name: &'static str, pub value: String, pub ok: bool, pub owner: Owner }

/// Najtansza zmiana rakiety, z ktora doleci na `km`, a gdy zadna nie wystarczy, to ta, z ktora doleci najdalej.
fn farther(p: &Rocket, km: f64) -> Option<String> {
    let mut all: Vec<(String, RocketSheet)> = [Fuel::Liquid1, Fuel::Liquid2, Fuel::Solid1, Fuel::Solid2, Fuel::Solid3].into_iter().filter(|f| p.stages.iter().any(|s| s.fuel != *f)).map(|f| {
        let mut q = p.clone();
        for s in &mut q.stages { s.fuel = f }
        (format!("Z paliwem {}", f.name()), q.sheet())
    }).collect();
    if p.stages.len() < 3 { if let Some(s) = p.stages.last().copied() {
        let mut q = p.clone();
        q.stages.push(Stage { length: s.length / 2.0, ..s });
        all.push(("Z kolejnym członem".into(), q.sheet()));
    } }
    let now = p.sheet().range;
    all.retain(|q| q.1.lift >= 1.3 && q.1.range > 1.1 * now);
    let best = all.iter().filter(|q| q.1.range >= km).min_by(|a, b| a.1.price.total_cmp(&b.1.price)).or(all.iter().max_by(|a, b| a.1.range.total_cmp(&b.1.range)))?;
    Some(format!("{} rakieta doleci na {} km.", best.0, num(best.1.range, 0)))
}

impl Order {
    /// Rada do wymagania, ktorego okret nie spelnia: przy zasiegu paliwo albo czlon, a przy cenie to, na czym oszczedzic.
    pub fn tip(&self, w: &Want, p: &Project, s: &Sheet) -> Option<String> {
        if w.ok { return None }
        match w.name {
            "Zasięg" => {
                let km = self.goals.iter().fold(0f64, |k, g| match g.need { Need::Lift(m) | Need::Deck { km: m, .. } | Need::Range { km: m, .. } | Need::Volley { km: m, .. } | Need::Aged { km: m, .. } | Need::Hole { km: m, .. } => k.max(m), _ => k });
                farther(&p.rocket, km)
            }
            "Słychać z" => {
                let loud = p.boat.sections.iter().any(|q| matches!(q.kind, SectionKind::Reactor { kind, .. } | SectionKind::Engine { kind } if kind != Grade::Quiet));
                Some(if loud { "Weź cichy reaktor i cichą maszynownię.".into() }
                    else if s.free >= 2.0 { format!("Skróć kadłub: {} m pustego miejsca zwiększa opór i hałas.", num(s.free, 0)) }
                    else { "Zmniejsz kadłub, wtedy maszyny pracują lżej i ciszej.".into() })
            }
            "Koszt" if s.free >= 2.0 => Some(format!("W kadłubie jest {} m pustego miejsca. Skróć go, będzie tańszy.", num(s.free, 0))),
            "Koszt" => s.parts.iter().max_by(|a, b| a.price.total_cmp(&b.price)).map(|q| format!("Najwięcej kosztuje: {}, {} mln.", q.name, num(q.price, 0))),
            _ => None,
        }
    }
    /// Czego zadanie wymaga od samego projektu. Reszta zalezy od tego, jak gracz poplynie.
    pub fn wants(&self, p: &Project, s: &Sheet) -> Vec<Want> {
        let (mut calm, mut dry, mut knots, mut count, mut km, mut load, mut ice, mut lift, mut wet) = (0f64, 0f64, 0f64, 0, 0f64, 0f64, false, false, false);
        let mut quiet: Option<(f64, f64)> = None;
        let mut aged: Option<(usize, f64)> = None;
        let mut from = 0f64;
        for g in &self.goals {
            if let Need::Range { hatch, .. } | Need::Pair { hatch, .. } | Need::Volley { hatch, .. } | Need::Aged { hatch, .. } = g.need { from = from.max(hatch) }
            if let Need::Aged { count: n, days, .. } = g.need { aged = Some((n, days)) }
            match g.need {
                Need::Deep(m) | Need::Back(m) | Need::Dry(m) | Need::Under { depth: m, .. } => dry = dry.max(m),
                Need::Proof { depth, knots: k } => (calm, knots) = (calm.max(depth), knots.max(k)),
                Need::Lift(m) => (lift, count, km) = (true, count.max(1), km.max(m)),
                Need::Deck { count: n, km: m, payload, .. } => (lift, count, km, load) = (true, count.max(n), km.max(m), load.max(payload)),
                Need::Range { km: m, .. } => (wet, count, km) = (true, count.max(1), km.max(m)),
                Need::Pair { .. } => (wet, count) = (true, count.max(2)),
                Need::Volley { count: n, km: m, .. } | Need::Aged { count: n, km: m, .. } => (wet, count, km) = (true, count.max(n), km.max(m)),
                // Winda wynosi rakiete co cztery minuty, wiec w przereblu nie zdazy.
                Need::Hole { count: n, km: m, .. } => (wet, count, km) = (true, count.max(n), km.max(m)),
                Need::Passage { km: m, within, heard } => {
                    let pace = m * 1e3 / within;
                    knots = knots.max(pace / KNOT);
                    // Suwak predkosci chodzi co wezel, wiec halas liczy sie przy pelnym wezle w gore.
                    if heard.is_finite() { quiet = Some(((pace / KNOT).ceil() * KNOT, heard)) }
                }
                Need::Crack { .. } => ice = true,
                Need::Hops { .. } | Need::Exit { .. } => wet = true,
                _ => {}
            }
        }
        let tubes = p.boat.sections.iter().find(|q| matches!(q.kind, SectionKind::Tubes { .. })).map_or(Owner::Hull, |q| Owner::Section(q.id));
        let engine = p.boat.sections.iter().find(|q| matches!(q.kind, SectionKind::Reactor { .. })).map_or(Owner::Hull, |q| Owner::Section(q.id));
        let mut out = vec![];
        let mut add = |name, value: String, ok, owner| out.push(Want { name, value, ok, owner });
        let of = |a: f64, b: f64, unit: &str| format!("{}{unit}, trzeba {}", num(a, 0), num(b, 0));
        // Zaokraglenie w dol, zeby „300 z 300 m” nie swiecilo jako za malo.
        if calm > 0.0 { let d = CREAK * s.crush; add("Bez trzasków do", of(d.floor(), calm, " m"), d >= calm, Owner::Hull) }
        else if dry > 0.0 { let d = LEAK * s.crush; add("Bez przecieku do", of(d.floor(), dry, " m"), d >= dry, Owner::Hull) }
        if knots > 0.0 { let v = s.speed / KNOT; add("Prędkość", format!("{} w., trzeba {}", num((v * 10.0).floor() / 10.0, 1), num((knots * 10.0).ceil() / 10.0, 1)), v >= knots, engine) }
        if let Some((pace, heard)) = quiet {
            // Srube ucisza glebokosc, wiec liczy sie najlepsza, na ktora okret schodzi spokojnie.
            let m = super::boat::heard(super::boat::total(&s.noise(p, pace, (0.95 * CREAK * s.crush).min(150.0))));
            add("Słychać z", format!("{} m, wolno {}", num(m.ceil(), 0), num(heard, 0)), m <= heard, engine);
        }
        if count > 0 { add("Rakiety", of(s.tubes.len() as f64, count as f64, ""), s.tubes.len() >= count, tubes) }
        if let Some((n, days)) = aged { let k = p.rocket.ready(s.tubes.len() as u32, days) as usize; add("Sprawne po rejsie", of(k as f64, n as f64, ""), k >= n, tubes) }
        if km > 0.0 { add("Zasięg", of(s.rocket.range.floor(), km, " km"), s.rocket.range >= km, tubes) }
        if load > 0.0 { add("Ładunek", of(p.rocket.payload, load, " kg"), p.rocket.payload >= load, tubes) }
        if let Some((_, _, t)) = p.tubes() {
            if lift && t.launch != Launch::Lift { add("Wyrzut", "potrzebna winda".into(), false, tubes) }
            if wet && t.launch == Launch::Lift { add("Wyrzut", "powietrze albo gaz".into(), false, tubes) }
            // Ten sam prog co na ekranie rakiety: 5 m/s przy zaplonie.
            if from > 0.0 && t.launch != Launch::Lift {
                let q = eject(&s.slug, from, t.pressure, 0.0, &self.sea.wave);
                let ok = q.out && q.ignition >= 5.0;
                // Uwaga w projekcie liczy strzaly z 20 m; glebiej kazdy bierze wiecej powietrza.
                let one = 1.1 * (pressure(from) + t.pressure) / 100.0 * std::f64::consts::PI * s.tube[0].powi(2) / 4.0 * s.tube[1];
                let shots = (s.air / one).floor() as usize;
                if t.launch == Launch::Air && shots < count { add("Powietrze na strzały", of(shots as f64, count as f64, ""), false, p.boat.bilge.iter().find(|q| matches!(q.kind, DeviceKind::Air { .. })).map_or(Owner::Hull, |q| Owner::Device(q.id))) }
                add("Wyrzut", if ok { format!("z {} m wyjdzie", num(from, 0)) } else { format!("z {} m za słaby", num(from, 0)) }, ok, tubes);
            }
        }
        if ice { add("Kiosk do lodu", if p.boat.sail_ice { "jest" } else { "brak" }.into(), p.boat.sail_ice, Owner::Hull) }
        add("Koszt", format!("{} mln, budżet {}", num(s.price, 0), num(self.budget, 0)), self.affordable(s.price), engine);
        out
    }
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
            "kiosk" => Project::base(
                self.name,
                Hull { diameter: 8.0, length: 60.0, plate: 0.026, steel: Steel::A, gap: 0.0, bulkheads: 5 },
                70.0,
                Grade::Light,
                (1, 3, Tube { launch: Launch::Lift, wet: false, pressure: 300.0 }),
                Rocket { diameter: 1.3, stages: vec![Stage { fuel: Fuel::Liquid1, length: 6.6, burn: 90.0 }], payload: 1000.0, fuel_at_sea: false },
                [20.0, 0.2, 15.0, 60.0],
            ),
            "cisza" => {
                let u = Project::under();
                let mut p = Project::base(
                    self.name,
                    Hull { diameter: 8.5, length: 68.0, plate: 0.028, steel: Steel::A, gap: 0.0, bulkheads: 5 },
                    70.0,
                    Grade::Standard,
                    (1, 2, Tube { launch: Launch::Air, wet: false, pressure: 700.0 }),
                    u.rocket,
                    [40.0, 0.3, 15.0, 60.0],
                );
                p.boat.big_sonar = true;
                p.boat.propeller = Propeller::Skewed;
                let _ = p.balance();
                p
            }
            "osiem" => {
                let mut p = Project::base(
                    self.name,
                    Hull { diameter: 9.0, length: 71.0, plate: 0.026, steel: Steel::B, gap: 0.0, bulkheads: 6 },
                    70.0,
                    Grade::Standard,
                    (2, 4, Tube { launch: Launch::Air, wet: false, pressure: 800.0 }),
                    Rocket { diameter: 1.37, stages: vec![Stage { fuel: Fuel::Solid1, length: 4.0, burn: 55.0 }, Stage { fuel: Fuel::Solid1, length: 1.8, burn: 60.0 }], payload: 600.0, fuel_at_sea: false },
                    [80.0, 0.5, 15.0, 100.0],
                );
                p.boat.hover = true;
                p.salvo.gap = 45.0;
                let _ = p.balance();
                p
            }
            "rejs" => {
                let mut p = Project::base(
                    self.name,
                    Hull { diameter: 9.5, length: 72.0, plate: 0.026, steel: Steel::B, gap: 0.0, bulkheads: 6 },
                    75.0,
                    Grade::Standard,
                    (2, 4, Tube { launch: Launch::Air, wet: false, pressure: 800.0 }),
                    Rocket { diameter: 1.4, stages: vec![Stage { fuel: Fuel::Solid1, length: 5.0, burn: 55.0 }, Stage { fuel: Fuel::Solid1, length: 2.2, burn: 60.0 }], payload: 600.0, fuel_at_sea: false },
                    [80.0, 0.5, 15.0, 100.0],
                );
                p.boat.hover = true;
                let _ = p.balance();
                p
            }
            "lod" => {
                let mut p = Project::base(
                    self.name,
                    Hull { diameter: 9.0, length: 62.0, plate: 0.024, steel: Steel::B, gap: 0.0, bulkheads: 5 },
                    64.0,
                    Grade::Standard,
                    (2, 2, Tube { launch: Launch::Air, wet: false, pressure: 800.0 }),
                    Rocket { diameter: 1.4, stages: vec![Stage { fuel: Fuel::Solid2, length: 3.2, burn: 55.0 }, Stage { fuel: Fuel::Solid2, length: 1.4, burn: 55.0 }], payload: 600.0, fuel_at_sea: false },
                    [80.0, 0.5, 15.0, 80.0],
                );
                p.boat.sail_ice = true;
                p.boat.hover = true;
                let _ = p.balance();
                p
            }
            "szesnascie" => Project::sixteen(),
            "daleko" => {
                let mut p = Project::base(
                    self.name,
                    Hull { diameter: 10.5, length: 73.0, plate: 0.035, steel: Steel::C, gap: 0.0, bulkheads: 6 },
                    80.0,
                    Grade::Standard,
                    (2, 8, Tube { launch: Launch::Gas, wet: false, pressure: 1100.0 }),
                    Rocket { diameter: 1.4, stages: vec![Stage { fuel: Fuel::Solid2, length: 5.5, burn: 60.0 }, Stage { fuel: Fuel::Solid2, length: 1.9, burn: 60.0 }], payload: 600.0, fuel_at_sea: false },
                    [150.0, 0.8, 20.0, 100.0],
                );
                p.boat.big_sonar = true;
                p.boat.hover = true;
                let _ = p.balance();
                p
            }
            "olbrzym" => {
                let mut p = Project::base(
                    self.name,
                    Hull { diameter: 10.5, length: 104.0, plate: 0.038, steel: Steel::C, gap: 0.0, bulkheads: 7 },
                    80.0,
                    Grade::Quiet,
                    (2, 12, Tube { launch: Launch::Gas, wet: false, pressure: 1100.0 }),
                    Rocket { diameter: 1.6, stages: [4.0, 2.0, 0.8].into_iter().map(|length| Stage { fuel: Fuel::Solid3, length, burn: 60.0 }).collect(), payload: 800.0, fuel_at_sea: false },
                    [250.0, 1.0, 25.0, 120.0],
                );
                // Zostaje czas na zacieta pokrywe.
                p.salvo.gap = 25.0;
                p.boat.big_sonar = true;
                p.boat.hover = true;
                let _ = p.balance();
                p
            }
            "mistrz" => {
                let mut p = Project::base(
                    self.name,
                    Hull { diameter: 10.5, length: 84.0, plate: 0.035, steel: Steel::C, gap: 0.0, bulkheads: 6 },
                    90.0,
                    Grade::Standard,
                    (2, 8, Tube { launch: Launch::Gas, wet: false, pressure: 1100.0 }),
                    Rocket { diameter: 1.6, stages: [4.0, 1.5, 0.8].into_iter().map(|length| Stage { fuel: Fuel::Solid3, length, burn: 60.0 }).collect(), payload: 800.0, fuel_at_sea: false },
                    [220.0, 1.0, 20.0, 100.0],
                );
                for s in &mut p.boat.sections { if let SectionKind::Engine { kind } = &mut s.kind { *kind = Grade::Quiet } }
                (p.boat.big_sonar, p.boat.hover, p.boat.sail_ice) = (true, true, true);
                let _ = p.balance();
                p
            }
            _ => Project::under(),
        }
    }
    /// Proba w warunkach z zamowienia: fala, dno, a dla Korka uwiez, makiety i od razu wlasciwa glebokosc.
    pub fn trial(&self, p: &Project) -> Trial {
        let mut t = Trial::new(p, self.sea);
        // Pod lod wplywa sie z otwartego morza, wiec proba zaczyna sie juz pod nim.
        if self.sea.ice > 0.0 && self.sea.strip == WIDE { t.submerge(40.0) }
        if let Some(h) = self.basin {
            (t.dummy, t.fixed) = (true, true);
            t.submerge(h + t.sheet.outer / 2.0 + t.sheet.hump);
        }
        t
    }
    /// Czy w nastepnych podejsciach zdarzaja sie awarie: od osmiu rakiet w gore.
    pub fn rough(&self) -> bool { matches!(self.id, "osiem" | "rejs" | "szesnascie" | "daleko" | "olbrzym" | "mistrz") }
    /// Ile awarii czeka w tym podejsciu.
    pub fn surprises(&self, passed: bool) -> usize { if self.id == "mistrz" { 2 } else { (self.rough() && passed) as usize } }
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
    /// Cel, o ktorym teraz mowic: najpierw ten, ktory po salwie odlicza minute spokoju, potem pierwszy niezrobiony.
    pub fn first(&self) -> Option<usize> {
        let calm = |i: &usize| !self.goals[*i].done() && self.goals[*i].share() >= 0.9 && matches!(self.order.goals[*i].need, Need::Steady { .. });
        (0..self.goals.len()).find(calm).or(self.goals.iter().position(|g| !g.done()))
    }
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
    /// Zamowienie jest otwarte, gdy zaliczone jest to z pola `after`.
    pub fn open(&self, i: usize) -> bool { ALL.get(i).is_some_and(|o| self.medals(i).passed || o.after.is_none_or(|a| self.mark(a).is_some_and(|m| m.medals.passed))) }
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
