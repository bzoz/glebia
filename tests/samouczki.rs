//! Kazdy samouczek da sie przejsc, klikajac tylko to, co wskazuje ramka, na duzym ekranie i na telefonie trzymanym pionowo i poziomo.
use glebia::{app::*, model::{Project, KNOT}, screens::lesson, ui::*};

const DT: f32 = 1.0 / 30.0;
struct Hand { a: App, i: Input, size: [f32; 2] }
impl Hand {
    fn new(size: [f32; 2], dpi: f32) -> Hand {
        let mut a = App::new();
        a.dpi = dpi;
        a.real = false;
        // Przyciski nazywaja sie w srodku po polsku, a na ekranie wszystko jest po angielsku.
        a.speak(true);
        Hand { a, i: Input { mouse: [-1.0; 2], ..Default::default() }, size }
    }
    fn frame(&mut self) { self.a.frame(&self.i, self.size[0], self.size[1], DT); self.i.settle(); assert_eq!(self.a.untold(), Vec::<String>::new()) }
    fn find(&self, name: &str) -> Option<R> { self.a.marks.iter().find(|m| m.1.starts_with(name)).map(|m| m.0) }
    /// Klika w ulamek szerokosci przycisku; najpierw przewija panel, jezeli trzeba.
    fn click(&mut self, name: &str, part: f32) {
        for _ in 0..40 {
            let Some(r) = self.find(name) else { return };
            let y = r[1] + r[3] / 2.0;
            // Na niskim ekranie panele sa krotkie, wiec trzeba przewijac w obie strony.
            let (top, foot, at) = if self.size[1] < 900.0 { (100.0, 590.0, 500.0) } else { (0.0, self.size[1] - 130.0, self.size[1] * 0.8) };
            if (top..foot).contains(&y) { break }
            (self.i.mouse, self.i.wheel) = ([r[0] + r[2] / 2.0, at], if y < top { 1.0 } else { -1.0 });
            self.frame();
        }
        // Karta wyniku mogla go wlasnie zaslonic.
        let Some(r) = self.find(name) else { return };
        (self.i.mouse, self.i.left, self.i.pressed) = ([r[0] + r[2] * part, r[1] + r[3] / 2.0], true, true);
        self.frame();
        (self.i.left, self.i.released) = (false, true);
        self.frame();
        self.i.mouse = [-1.0; 2];
    }
    /// Ulamek szerokosci suwaka dla ulamka zakresu: uchwyt wystaje o 8 jednostek z kazdej strony.
    fn dial(&self, name: &str, k: f32) -> f32 { let r = self.find(name).unwrap(); let e = 8.0 * r[3] / 20.0; (e + (r[2] - 2.0 * e) * k) / r[2] }
    fn at(&self) -> Option<usize> { self.a.lesson.as_ref().map(|r| r.step) }
}

/// Liczba z tekstu kroku, ktora trzeba ustawic suwakiem, jako ulamek jego zakresu.
fn dial(h: &Hand, id: &str, n: usize, name: &str) -> Option<f64> {
    let t = || &h.a.trial.as_ref().unwrap().t;
    Some(match name {
        "Głębokość" => { let deep = (t().sheet.crush * 1.15).min(t().sea.bottom); (match (id, n) { ("projekt", _) => 155.0, ("cisza", 0) => 30.0, ("cisza", _) => 100.0, _ => 60.0f64 } / deep).sqrt() }
        "Prędkość" => (match (id, n) { ("strzal", 1) => 16.0, ("strzal", _) => 0.0, ("cisza", 1) => 12.0, ("cisza", _) => 8.0, _ => 5.0 }) * KNOT / t().sheet.speed,
        "Odstęp" => (30.0 - 5.0) / 55.0,
        "Grubość poszycia" => (22.0 - 12.0) / 68.0,
        "Moc cieplna" => (36.0 - 30.0) / 220.0,
        "Długość części walcowej" => (if id == "budzet" { 50.0 } else { 60.0 } - 30.0) / 120.0,
        "Długość paliwa" => (4.0 - 0.3) / 8.7,
        _ => return None,
    })
}

fn play(id: &str, size: [f32; 2], dpi: f32) {
    let which = lesson::ALL.iter().position(|l| l.id == id).unwrap();
    let mut h = Hand::new(size, dpi);
    let mine = Project::sixteen();
    h.a.open(mine.clone());
    h.a.go(Tab::Orders);
    h.frame();
    lesson::start(&mut h.a, which);
    let l = &lesson::ALL[which];
    for (n, step) in l.steps.iter().enumerate() {
        h.frame();
        assert_eq!(h.at(), Some(n), "{id}: zgubiony krok");
        assert!(h.a.store().is_none(), "okret z samouczka nie moze nadpisac okretu gracza");
        assert!(!h.a.learned[which]);
        let mut tries = 0;
        for f in 0..30 * 400 {
            if h.at() != Some(n) { break }
            assert!(h.a.trial.as_ref().is_none_or(|v| v.card.is_none()), "wynik podaje karta samouczka");
            if step.done.is_none() { if h.find("Dalej").is_some() { h.click("Dalej", 0.5) } else { h.frame() } continue }
            if step.done.is_some_and(|d| d(&h.a)) || f % 90 != 0 { h.frame(); continue }
            // Gdy zostalo czekanie, ramka przechodzi na przyspieszenie czasu.
            let show = if step.wait.is_some_and(|w| w(&h.a)) { &["20×"][..] } else { step.show };
            let Some(name) = show.iter().find(|s| h.find(s).is_some()) else { h.frame(); continue };
            // Przy czekaniu na zegar stukniecie w 20× nic nie zepsuje.
            if *name != "20×" { tries += 1 }
            assert!(tries < 20, "{id} krok {}: {name} nic nie daje", n + 1);
            let part = dial(&h, id, n, name).map_or(0.5, |k| h.dial(name, k as f32));
            h.click(name, part);
        }
        assert_ne!(h.at(), Some(n), "{id} krok {} nie konczy sie", n + 1);
        println!("{id} krok {}: klikniec {tries}", n + 1);
    }
    // Karta koncowa: samouczek jest zaliczony, zanim gracz cokolwiek stuknie.
    h.frame();
    assert!(h.at() == Some(l.steps.len()) && h.a.learned[which]);
    assert!(h.a.store().is_none());
    let card = h.a.lesson.as_ref().unwrap().card;
    for name in ["Jeszcze raz", "Lista zadań", "Następny samouczek"] { let r = h.find(name).unwrap(); assert!(r[0] >= card[0] && r[0] + r[2] <= card[0] + card[2] && r[1] + r[3] <= card[1] + card[3], "{name} wystaje z karty") }
    h.click("Lista zadań", 0.5);
    assert!(h.a.lesson.is_none() && h.a.tab == Tab::Orders);
    assert!(h.a.project == mine, "wraca okret gracza");
    assert_eq!(h.a.store_lessons().as_deref(), Some(id));
}
const BIG: [f32; 2] = [1920.0, 1080.0];
const PHONE: [f32; 2] = [780.0, 1688.0];
const WIDE: [f32; 2] = [1688.0, 780.0];
#[test] fn zanurzenie_na_duzym() { play("zanurzenie", BIG, 1.0) }
#[test] fn projekt_na_duzym() { play("projekt", BIG, 1.0) }
#[test] fn strzal_na_duzym() { play("strzal", BIG, 1.0) }
#[test] fn budzet_na_duzym() { play("budzet", BIG, 1.0) }
#[test] fn rakieta_na_duzym() { play("rakieta", BIG, 1.0) }
#[test] fn cisza_na_duzym() { play("cisza", BIG, 1.0) }
#[test] fn salwa_na_duzym() { play("salwa", BIG, 1.0) }
#[test] fn zanurzenie_na_telefonie() { play("zanurzenie", PHONE, 2.0) }
#[test] fn projekt_na_telefonie() { play("projekt", PHONE, 2.0) }
#[test] fn strzal_na_telefonie() { play("strzal", PHONE, 2.0) }
#[test] fn budzet_na_telefonie() { play("budzet", PHONE, 2.0) }
#[test] fn rakieta_na_telefonie() { play("rakieta", PHONE, 2.0) }
#[test] fn cisza_na_telefonie() { play("cisza", PHONE, 2.0) }
#[test] fn salwa_na_telefonie() { play("salwa", PHONE, 2.0) }
#[test] fn zanurzenie_na_telefonie_poziomo() { play("zanurzenie", WIDE, 2.0) }
#[test] fn projekt_na_telefonie_poziomo() { play("projekt", WIDE, 2.0) }
#[test] fn strzal_na_telefonie_poziomo() { play("strzal", WIDE, 2.0) }
#[test] fn budzet_na_telefonie_poziomo() { play("budzet", WIDE, 2.0) }
#[test] fn rakieta_na_telefonie_poziomo() { play("rakieta", WIDE, 2.0) }
#[test] fn cisza_na_telefonie_poziomo() { play("cisza", WIDE, 2.0) }
#[test] fn salwa_na_telefonie_poziomo() { play("salwa", WIDE, 2.0) }

#[test]
fn przerwany_oddaje_okret() {
    let mut h = Hand::new(BIG, 1.0);
    let mine = h.a.project.clone();
    lesson::start(&mut h.a, 0);
    h.frame();
    h.click("Zakończ", 0.5);
    assert!(h.a.lesson.is_none() && h.a.project == mine && !h.a.learned[0]);
}
#[test]
fn zgnieciony_okret_mozna_zaczac_od_nowa() {
    let mut h = Hand::new(BIG, 1.0);
    lesson::start(&mut h.a, 0);
    h.frame();
    h.a.trial.as_mut().unwrap().aim_depth = 60.0;
    for _ in 0..60 { h.frame() }
    assert_eq!(h.at(), Some(1));
    let v = h.a.trial.as_mut().unwrap();
    let deep = v.t.sheet.crush + 2.0;
    v.t.submerge(deep);
    v.aim_depth = deep;
    for _ in 0..90 { h.frame() }
    assert!(h.a.trial.as_ref().unwrap().t.crushed.is_some());
    assert_eq!(h.at(), Some(1), "krok czeka, a karta prosi o Od nowa");
    h.click("Od nowa", 0.5);
    h.frame();
    assert!(h.a.trial.as_ref().unwrap().t.crushed.is_none() && h.at() == Some(0));
}
/// Po poprawce w projekcie nowa proba cofa tylko do poczatku drugiego wyjscia w morze, a nie calego samouczka.
#[test]
fn nowa_proba_po_poprawce_nie_cofa_projektu() {
    let mut h = Hand::new(BIG, 1.0);
    let which = lesson::ALL.iter().position(|l| l.id == "budzet").unwrap();
    lesson::start(&mut h.a, which);
    let sea = lesson::ALL[which].steps.iter().position(|s| s.tab == Tab::Trial).unwrap();
    h.a.go(Tab::Trial);
    h.a.lesson.as_mut().unwrap().step = sea + 1;
    h.a.trial.as_mut().unwrap().t.step(1.0);
    for _ in 0..30 { h.frame() }
    assert_eq!(h.at(), Some(sea + 1));
    h.click("Od nowa", 0.5);
    h.frame();
    assert_eq!(h.at(), Some(sea));
}
#[test]
fn z_karty_koncowej_mozna_isc_dalej() {
    let mut h = Hand::new(PHONE, 2.0);
    let mine = h.a.project.clone();
    lesson::start(&mut h.a, 0);
    h.a.learn(1);
    h.a.lesson.as_mut().unwrap().step = lesson::ALL[0].steps.len();
    h.frame();
    h.click("Następny samouczek", 0.5);
    assert_eq!(h.a.lesson.as_ref().map(|r| (r.which, r.step)), Some((2, 0)), "zrobione samouczki sa pomijane");
    h.frame();
    h.click("Zakończ", 0.5);
    assert!(h.a.project == mine);
    // Gdy wszystkie sa zrobione, zostaje sama lista zadan.
    for i in 0..lesson::ALL.len() { h.a.learn(i) }
    lesson::start(&mut h.a, 6);
    h.a.lesson.as_mut().unwrap().step = lesson::ALL[6].steps.len();
    h.frame();
    assert!(h.find("Następny samouczek").is_none() && h.find("Lista zadań").is_some());
}
#[test]
fn zapis_samouczkow() {
    let mut a = App::new();
    a.restore_lessons("strzal cos_nowego");
    assert_eq!(a.learned.iter().zip(&lesson::ALL).filter(|q| *q.0).map(|q| q.1.id).collect::<Vec<_>>(), ["strzal"]);
    assert!(a.store_lessons().is_none());
    a.learn(0);
    assert_eq!(a.store_lessons().as_deref(), Some("zanurzenie strzal"));
    // Nazwy sa w zapisach graczy: wolno dodac nowa, starej nie wolno zmienic.
    for id in ["zanurzenie", "projekt", "strzal", "rakieta", "cisza", "salwa"] { assert!(lesson::ALL.iter().any(|l| l.id == id), "{id}") }
}

/// Teksty podaja liczby, wiec model musi je potwierdzac, i to dla kazdego ustawienia, ktore krok przyjmuje.
#[test]
fn liczby_z_tekstow() {
    use glebia::model::{boat::*, order, salvo::{forecast, orders}, trial::*, *};
    let find = |id: &str| (lesson::ALL.iter().find(|l| l.id == id).unwrap().start)();
    let good = |p: &mut Project| { p.balance().is_ok() && p.sheet().notes.is_empty() };
    let hang = |p: &Project, depth: f64, knots: f64| { let mut t = Trial::new(p, lesson::SEA); t.submerge(depth); (t.orders.speed, t.v) = (knots * KNOT, knots * KNOT); t };
    let shoot = |p: &Project, knots: f64| {
        let s = p.sheet();
        let mut t = hang(p, 25.0 + s.outer / 2.0 + s.hump, knots);
        let warn = t.warning().is_some();
        t.fire(0);
        while !t.flights.iter().any(|f| matches!(f.phase, Phase::Done(_))) { t.step(0.1) }
        (warn, t.flights[0].phase == Phase::Done(Fate::Flew))
    };

    // Stary kadlub na 155 m cieknie i peka, a po wzmocnieniu tylko trzeszczy.
    let mut p = find("projekt");
    assert_eq!((p.boat.hull.plate * 1e3).round(), 18.0);
    let mut t = hang(&p, 140.0, 0.0);
    t.orders.depth = 155.0;
    for _ in 0..6000 { t.step(0.1) }
    assert!(t.events.iter().any(|e| matches!(e.1, Event::Leak(_))) && t.crushed.is_some());
    for mm in 22..=26 {
        p = find("projekt");
        p.boat.hull.plate = mm as f64 / 1e3;
        assert!(p.sheet().mass - p.sheet().lift > 2.0 && good(&mut p), "{mm} mm");
        assert!(LEAK * p.sheet().crush > 165.0 && !hang(&p, 155.0, 0.0).project.sheet().blocked());
    }
    p = find("projekt");
    p.boat.hull.plate = 0.022;
    let _ = p.balance();
    assert!((CREAK * p.sheet().crush..LEAK * p.sheet().crush).contains(&155.0));
    // To samo wystarcza na Popis z pierwszego zadania.
    assert!(LEAK * p.sheet().crush > 150.0 && order::ALL[0].affordable(p.sheet().price));

    // Strzal w pedzie i po zatrzymaniu.
    let p = find("strzal");
    for knots in [15.0, 16.0, 19.0] { assert_eq!(shoot(&p, knots), (true, false), "{knots} w.") }
    for knots in [0.0, 8.0, 12.0] { assert_eq!(shoot(&p, knots), (false, true), "{knots} w.") }

    // Budzet: gotowiec 238 mln, medal Oszczedny do 190.
    let p = find("budzet");
    let o = order::ALL.iter().find(|o| o.id == "fala").unwrap();
    assert!(p == o.starter() && o.thrifty == 190.0 && p.sheet().price.round() == 238.0 && (p.sheet().speed / KNOT).round() == 26.0);
    let costly = p.sheet().parts.iter().max_by(|a, b| a.price.total_cmp(&b.price)).unwrap().name;
    assert_eq!(costly, "Reaktor");
    for heat in [34.0, 36.0] {
        for long in [48.0, 50.0, 52.0] {
            let mut q = p.clone();
            for s in &mut q.boat.sections { if let SectionKind::Reactor { heat: h, .. } = &mut s.kind { *h = heat } }
            q.boat.hull.length = long;
            assert!(q.sheet().mass - q.sheet().lift < -2.0, "za lekki, zanim gracz go zrownowazy");
            assert!(good(&mut q) && q.sheet().price.round() <= o.thrifty, "{heat} MW, {long} m: {}", q.sheet().price);
            assert_eq!(shoot(&q, 0.0), (false, true));
        }
    }

    // Rakieta: sam olow nie wystarcza, dluzszy kadlub juz tak.
    let mut p = find("rakieta");
    assert_eq!(p.sheet().rocket.range.round(), 1374.0);
    let last = p.rocket.stages[0];
    p.rocket.stages.push(Stage { length: last.length * 0.45, ..last });
    for fuel in [3.8, 4.0, 4.5] {
        let mut q = p.clone();
        q.rocket.stages[0].length = fuel;
        assert!(q.sheet().rocket.range > 2000.0, "{fuel}");
        assert!(q.balance().is_err(), "{fuel}");
        for long in [58.5, 60.0, 62.0] {
            q.boat.hull.length = long;
            assert!(good(&mut q), "{fuel} m paliwa, {long} m kadluba");
            assert_eq!(shoot(&q, 0.0), (false, true));
        }
    }

    let p = find("cisza");
    assert!(!p.sheet().blocked() && p.sheet().trim.to_degrees().abs() < 1.0, "{:?}", p.sheet().trim);
    let far = |p: &Project, depth: f64, knots: f64| { let s = p.sheet(); heard(total(&s.noise(p, knots * KNOT, depth))) };
    assert!(far(&p, 30.0, 12.0) > 7000.0 && (600.0..1000.0).contains(&far(&p, 100.0, 12.0)) && far(&p, 100.0, 8.0) < 600.0);
    // Srube z siedmioma piorami slychac na 30 m tak samo jak na 100 m, czyli bez kawitacji.
    let mut q = p.clone();
    q.boat.propeller = Propeller::Skewed;
    assert_eq!(far(&q, 30.0, 12.0), far(&q, 100.0, 12.0));

    let p = find("salwa");
    let cast = |order: usize, gap: f64, knots: f64| {
        let mut t = hang(&p, 25.0 + p.sheet().outer / 2.0 + p.sheet().hump, 0.0);
        t.orders.speed = knots * KNOT;
        for _ in 0..3000 { t.step(0.1) }
        t.project.salvo.gap = gap;
        t.project.salvo.order = orders(&t.sheet.tubes)[order].clone();
        let f = forecast(&t);
        (f.down, f.pitch.to_degrees())
    };
    let (bow, ends) = (cast(0, 5.0, 0.0), cast(2, 5.0, 0.0));
    assert!(bow.0 > 50.0 && ends.1 < 0.6 * bow.1, "{bow:?} {ends:?}");
    let (slow, sail) = (cast(2, 30.0, 0.0), cast(2, 30.0, 5.0));
    assert!((5.0..20.0).contains(&slow.0) && sail.0 < 2.0, "{slow:?} {sail:?}");
}
