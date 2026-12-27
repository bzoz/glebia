//! Zamowienia i raport: kazde zamowienie da sie zaliczyc dwoma projektami, a raport podaje prawdziwa przyczyne.
use glebia::model::{boat::*, order::*, report::*, trial::*, *};

/// Numer zamowienia na liscie.
fn nr(id: &str) -> usize { ALL.iter().position(|o| o.id == id).unwrap() }

struct Try { t: Trial, run: Run }
impl Try {
    fn new(id: &str, p: &Project) -> Try { let o = &ALL[nr(id)]; Try { t: o.trial(p), run: Run::new(o) } }
    /// Plynie, az `end` albo minie czas; pyta o cele jak ekran, 30 razy na sekunde.
    fn go(&mut self, secs: f64, end: impl Fn(&Trial) -> bool) -> bool {
        let to = self.t.time + secs;
        while self.t.time < to { self.t.step(1.0 / 30.0); self.run.update(&self.t); if end(&self.t) { return true } }
        false
    }
    fn dive(&mut self, axis: f64, v: f64) -> bool { (self.t.orders.depth, self.t.orders.speed) = (axis, v); self.go(900.0, |t| (t.depth - axis).abs() < 0.3 && t.w.abs() < 0.02) }
    fn hatch(&mut self, h: f64, v: f64) -> bool { let a = h + self.t.sheet.outer / 2.0 + self.t.sheet.hump; self.dive(a, v) }
    fn surface(&mut self) -> bool { self.t.orders.depth = 0.0; self.go(1500.0, |t| t.surfaced() && t.flooded() < 0.02) }
    fn shoot(&mut self, i: usize) { self.t.fire(i); self.rest() }
    /// Az wszystkie rakiety skoncza.
    fn rest(&mut self) { self.go(1.0, |_| false); assert!(self.go(900.0, |t| t.queue.is_empty() && !t.tubes.iter().any(|q| matches!(q, TubeState::Busy { .. })) && t.flights.iter().all(|f| matches!(f.phase, Phase::Done(_)))), "{:?}", self.t.flights) }
    fn report(&self) -> Report { let r = Report::of(&self.t, Some(&self.run)); println!("{:?}: {} | {:?} | {:.0} m {:.0}% {:.1} st, powietrze {:.0} z {:.0} | {:?}", r.cause, r.text(), r.owner, r.deepest, 100.0 * r.share, r.pitch.to_degrees(), r.air, r.bottles, r.shots.iter().map(|s| &s.text).collect::<Vec<_>>()); r }
    fn medals(&self) -> Medals { println!("{} {:?} {}", self.t.project.name, self.run.medals(&self.t), self.run.verdict(&self.t)); self.run.medals(&self.t) }
}
/// Projekt gracza: inna moc, kadlub i poszycie. Dlugosc najmniejsza, przy ktorej wszystko sie miesci i rownowazy.
fn build(mut p: Project, heat: f64, diameter: f64, mm: f64) -> Project {
    for s in &mut p.boat.sections { if let SectionKind::Reactor { heat: h, .. } = &mut s.kind { *h = heat } }
    (p.boat.hull.diameter, p.boat.hull.plate, p.name) = (diameter, mm / 1e3, "Moj".into());
    let mut l = 30.0;
    loop {
        p.boat.hull.length = l;
        for q in &mut p.boat.bilge { if let DeviceKind::Trim { arm, .. } = &mut q.kind { *arm = l * 0.7 } }
        if p.balance().is_ok() && p.sheet().notes.is_empty() { return p }
        l += 0.5;
        assert!(l < 100.0, "{:?}", p.sheet().notes);
    }
}
fn pressure_of(p: &mut Project, kpa: f64) { p.tubes_mut().unwrap().2.pressure = kpa }
fn first(p: &Project, deep: f64) -> Try {
    let mut q = Try::new("zanurzenie", p);
    q.dive(deep, 2.0);
    q.surface();
    q.shoot(0);
    q
}
fn cork(p: &Project) -> Try {
    let mut q = Try::new("korek", p);
    for _ in 0..3 { q.shoot(0); q.t.reload() }
    q
}
fn wave(p: &Project, hatch: f64, v: f64) -> Try {
    let mut q = Try::new("fala", p);
    assert!(q.hatch(hatch, v), "{}", q.t.depth);
    q.t.salvo();
    q.rest();
    q
}

#[test]
fn pierwsze_zanurzenie() {
    let q = first(&ALL[nr("zanurzenie")].starter(), 60.0);
    assert_eq!(q.medals(), Medals { passed: true, thrifty: false, feat: false });
    assert_eq!(q.report().cause, Cause::Good);
    // Maly reaktor: Oszczedny. Grubsze poszycie: Popis w tym samym budzecie.
    let q = first(&build(Project::first(), 32.0, 7.0, 14.0), 60.0);
    assert_eq!(q.medals(), Medals { passed: true, thrifty: true, feat: false });
    let q = first(&build(Project::first(), 46.0, 7.5, 19.0), 150.0);
    assert_eq!(q.medals(), Medals { passed: true, thrifty: false, feat: true });
}
#[test]
fn korek() {
    let p = ALL[nr("korek")].starter();
    let s = p.sheet();
    println!("Korek: cena {:.1} luz {:.1} {:?}", s.price, s.free, s.notes);
    assert!(s.notes.is_empty() && s.trim.abs() < 0.01);
    let q = cork(&p);
    assert_eq!(q.medals(), Medals { passed: true, thrifty: false, feat: false });
    assert_eq!(q.report().cause, Cause::Good);
    let mut p = build(p, 30.0, 7.5, 14.0);
    pressure_of(&mut p, 350.0);
    assert_eq!(cork(&p).medals(), Medals { passed: true, thrifty: true, feat: true });
    // Dwa skoki to za malo, a cisnienie za male daje podpowiedz, ktora dziala.
    let mut q = Try::new("korek", &p);
    for _ in 0..2 { q.shoot(0); q.t.reload() }
    assert!(q.run.goals[1].done() && !q.run.done());
    pressure_of(&mut p, 250.0);
    let q = cork(&p);
    let r = q.report();
    assert!(r.cause == Cause::Goal && !q.run.goals[0].done() && q.run.goals[0].share() > 0.2);
    pressure_of(&mut p, number(&r.hint, 0) * 1e3);
    assert!(cork(&p).run.done());
}
#[test]
fn spod_fali() {
    let q = wave(&ALL[nr("fala")].starter(), 25.0, 1.0);
    assert_eq!(q.medals(), Medals { passed: true, thrifty: false, feat: false });
    assert_eq!(q.report().cause, Cause::Good);
    let q = wave(&build(Project::under(), 32.0, 7.5, 18.0), 25.0, 1.0);
    assert_eq!(q.medals(), Medals { passed: true, thrifty: true, feat: false });
    let q = wave(&build(Project::under(), 60.0, 8.0, 24.0), 45.0, 0.5);
    assert_eq!(q.medals(), Medals { passed: true, thrifty: false, feat: true });
}
/// Dwadziescia wezlow na 150 m, tyle rejsow po 90 dni i cala salwa.
fn cruise(p: &Project, voyages: usize) -> Try {
    let mut q = Try::new("rejs", p);
    q.dive(150.0, 20.0 * KNOT);
    q.go(200.0, |t| t.v > 19.7 * KNOT);
    assert!(q.hatch(25.0, 5.0 * KNOT), "{}", q.t.depth);
    for _ in 0..voyages { q.t.voyage(90.0) }
    q.t.salvo();
    q.rest();
    q
}
fn fuel(p: &mut Project, fuel: Fuel, lengths: [f64; 2]) { for (s, l) in p.rocket.stages.iter_mut().zip(lengths) { (s.fuel, s.length) = (fuel, l) } }
#[test]
fn dziewiecdziesiat_dni() {
    let p = ALL[nr("rejs")].starter();
    let s = p.sheet();
    println!("Rejs: cena {:.1} zasieg {:.0} predkosc {:.1} {:?}", s.price, s.rocket.range, s.speed / KNOT, s.notes);
    assert!(s.notes.is_empty() && s.trim.abs() < 0.01);
    let q = cruise(&p, 1);
    assert_eq!(q.medals(), Medals { passed: true, thrifty: false, feat: false }, "{:?}", q.run);
    assert_eq!(q.report().cause, Cause::Good);
    // Stale I po dwoch rejsach zostawia 7 z 8 rakiet: zadanie zaliczone, Popis nie.
    let q = cruise(&p, 2);
    assert!(q.t.dead() == 1 && q.medals() == Medals { passed: true, thrifty: false, feat: false }, "{:?}", q.run);
    // Ciekle II wytrzymuje i jest lzejsze, wiec okret jest tez tani.
    let mut p = p;
    fuel(&mut p, Fuel::Liquid2, [2.8, 1.3]);
    pressure_of(&mut p, 500.0);
    let q = cruise(&build(p, 60.0, 9.0, 24.0), 2);
    assert!(q.t.dead() == 0 && q.t.sheet.price < 400.0, "{} {:?}", q.t.sheet.price, q.t.sheet.rocket);
    assert_eq!((q.medals().passed, q.medals().feat), (true, true), "{:?}", q.run);
}
#[test]
fn tani_okret_na_rejs() {
    let mut p = ALL[nr("rejs")].starter();
    for s in &mut p.boat.sections { match &mut s.kind { SectionKind::Reactor { kind, .. } | SectionKind::Engine { kind } => *kind = Grade::Light, _ => {} } }
    fuel(&mut p, Fuel::Solid2, [2.6, 1.2]);
    pressure_of(&mut p, 300.0);
    let q = cruise(&build(p, 50.0, 8.0, 20.0), 1);
    println!("zasieg {:.0} predkosc {:.1} trzask {:.0}", q.t.sheet.rocket.range, q.t.sheet.speed / KNOT, CREAK * q.t.sheet.crush);
    assert_eq!(q.medals(), Medals { passed: true, thrifty: true, feat: false }, "{:?}", q.run);
}
#[test]
fn zle_paliwo_psuje_sie_w_rejsie() {
    let mut p = ALL[nr("rejs")].starter();
    fuel(&mut p, Fuel::Liquid1, [9.0, 4.0]);
    let _ = p.balance();
    let mut t = ALL[nr("rejs")].trial(&p);
    t.submerge(31.0);
    t.voyage(90.0);
    let dead: Vec<bool> = t.tubes.iter().map(|q| *q == TubeState::Dead).collect();
    assert_eq!(t.dead(), 3);
    // Niesprawna rakieta nie odpala, a drugi rejs psuje nastepne i zadnej nie naprawia.
    t.salvo();
    assert_eq!(t.queue.len(), 5);
    t.queue.clear();
    t.voyage(90.0);
    assert!(t.dead() > 3 && dead.iter().zip(&t.tubes).all(|(d, q)| !d || *q == TubeState::Dead));
    let r = Report::of(&t, None);
    assert_eq!(r.cause, Cause::Quiet);
    let q = cruise(&p, 1);
    let r = q.report();
    assert!(!q.run.done() && r.cause == Cause::Goal && matches!(r.owner, Some(Owner::Section(_))), "{:?} {}", r.cause, r.text());
}
#[test]
fn strzaly_przed_rejsem_sie_nie_licza() {
    let mut q = cruise(&ALL[nr("rejs")].starter(), 0);
    assert!(q.run.goals[0].done() && !q.run.goals[1].done() && !q.run.goals[2].done());
    q.t.voyage(90.0);
    q.go(1.0, |_| false);
    assert!(q.run.goals[1].done() && !q.run.goals[2].done());
    assert!(q.report().text().contains("przed rejsem"));
}
#[test]
fn strzal_z_powierzchni_nie_zalicza() {
    let mut q = Try::new("fala", &Project::under());
    q.t.salvo();
    q.rest();
    assert!(q.t.flights.iter().all(|f| f.phase == Phase::Done(Fate::Flew)), "{:?}", q.t.flights);
    assert!(q.run.goals.iter().all(|g| !g.done()));
    assert_eq!(q.report().cause, Cause::Goal);
    // Z wyrzutni pod woda nie da sie tez zaliczyc windy z pierwszego zamowienia.
    let q = first(&Project::under(), 60.0);
    assert!(q.run.goals[1].done() && !q.run.goals[2].done());
}
#[test]
fn drugi_strzal_za_pozno() {
    let mut q = Try::new("fala", &Project::under());
    q.hatch(25.0, 1.0);
    q.shoot(0);
    q.go(60.0, |_| false);
    println!("{:?}", q.run.goals);
    assert!(q.run.goals[1].done() && !q.run.goals[2].done() && q.run.goals[2].text().contains("zostało"));
    q.go(300.0, |_| false);
    q.shoot(1);
    assert!(!q.run.done());
    assert!(q.report().why.contains("Drugi strzał"));
}
#[test]
fn drogi_projekt_bez_medali() {
    // W budzecie, ale ponad progiem; potem ponad budzetem.
    assert!(!first(&Project::first(), 60.0).medals().thrifty);
    let q = first(&build(Project::first(), 80.0, 7.5, 18.0), 60.0);
    assert!(q.run.done() && q.medals() == Medals::default() && q.run.verdict(&q.t).contains("budżet"));
}
#[test]
fn zaliczony_cel_zostaje() {
    let mut q = Try::new("zanurzenie", &Project::first());
    q.dive(30.0, 2.0);
    println!("{:?}", q.run.goals);
    assert!((0.5..0.6).contains(&q.run.goals[0].share()) && q.run.goals[1] == State::Todo);
    q.dive(60.0, 2.0);
    assert!(q.run.goals[0].done());
    q.surface();
    q.dive(20.0, 2.0);
    assert!(q.run.goals[0].done() && q.run.goals[1].done() && !q.run.goals[2].done());
}

/// Liczba nr `i` z tekstu.
fn number(t: &str, i: usize) -> f64 { t.split(|c: char| !c.is_ascii_digit() && c != ',').filter_map(|q| q.trim_matches(',').replace(',', ".").parse().ok()).nth(i).unwrap() }

#[test]
fn raport_przewrocona_od_predkosci() {
    let q = wave(&Project::under(), 25.0, 24.0 * KNOT);
    let r = q.report();
    assert_eq!((r.cause, r.owner), (Cause::Speed, None));
    assert!(r.why.contains("24 w."));
    // Podana predkosc naprawde wystarcza, a dwa wezly wiecej juz nie.
    let most = number(&r.hint, 1);
    assert!(wave(&Project::under(), 25.0, most * KNOT).run.done());
    assert_eq!(wave(&Project::under(), 25.0, (most + 2.0) * KNOT).report().cause, Cause::Speed);
}
#[test]
fn raport_pekniecie() {
    let mut p = Project::under();
    p.tubes_mut().unwrap().2.launch = Launch::Gas;
    pressure_of(&mut p, 1500.0);
    let q = wave(&p, 25.0, 1.0);
    let r = q.report();
    assert_eq!(r.cause, Cause::Broke);
    assert_eq!(r.owner, p.boat.sections.iter().find(|s| matches!(s.kind, SectionKind::Tubes { .. })).map(|s| Owner::Section(s.id)));
    pressure_of(&mut p, number(&r.hint, 1) * 1e3);
    assert!(wave(&p, 25.0, 1.0).run.done());
}
#[test]
fn raport_za_slaby_wyrzut() {
    let mut p = Project::under();
    pressure_of(&mut p, 200.0);
    let r = wave(&p, 25.0, 1.0).report();
    assert_eq!(r.cause, Cause::Weak);
    pressure_of(&mut p, number(&r.hint, 0) * 1e3);
    assert!(wave(&p, 25.0, 1.0).run.goals[1].done());
    pressure_of(&mut p, 200.0);
    let q = wave(&p, number(&r.hint, 1), 1.0);
    assert!(q.t.flights.iter().all(|f| f.phase == Phase::Done(Fate::Flew)), "{:?}", q.t.flights);
}
#[test]
fn raport_zgniecenie_i_przeciek() {
    let p = Project::under();
    let mut q = Try::new("fala", &p);
    (q.t.orders.depth, q.t.orders.speed) = (300.0, 5.0);
    q.go(900.0, |t| t.crushed.is_some());
    q.go(200.0, |_| false);
    let r = q.report();
    assert_eq!((r.cause, r.owner), (Cause::Crushed, Some(Owner::Hull)));
    assert!((r.share - 1.0).abs() < 0.01 && (r.deepest - q.t.sheet.crush).abs() < 1.0 && r.pitch < 0.3);
    // Proponowane poszycie ma na tej glebokosci pelny zapas.
    let mm = number(&r.hint, 2);
    assert!(crush(Steel::A, mm / 1e3, 8.0) / 1.5 >= 300.0 && crush(Steel::A, (mm - 1.0) / 1e3, 8.0) / 1.5 < 300.0, "{mm}");

    let mut q = Try::new("zanurzenie", &Project::first());
    q.t.orders.depth = 149.0;
    q.t.orders.speed = 5.0;
    q.go(900.0, |t| t.events.iter().any(|e| matches!(e.1, Event::Leak(_))));
    let r = q.report();
    assert!(r.cause == Cause::Leak && r.share > 0.9 && r.share < 0.95);
}
#[test]
fn raport_opadl_po_salwie() {
    let mut p = Project::sixteen();
    for q in &mut p.boat.bilge { if let DeviceKind::Compensation { pump, .. } = &mut q.kind { *pump = 0.1 } }
    p.salvo.gap = 5.0;
    let mut t = Trial::new(&p, ALL[nr("fala")].sea);
    t.sea.bottom = 1000.0;
    t.submerge(40.0);
    t.orders.speed = 0.0;
    t.salvo();
    for _ in 0..100000 { t.step(0.02) }
    let r = Report::of(&t, None);
    println!("{}", r.text());
    assert!(r.cause == Cause::Sunk && r.owner == Some(Owner::Device(10)), "{:?}", r.cause);
}
#[test]
fn raport_brak_powietrza() {
    let mut p = Project::under();
    for q in &mut p.boat.bilge { if let DeviceKind::Air { volume } = &mut q.kind { *volume = 1.2 } }
    let _ = p.balance();
    let r = wave(&p, 25.0, 1.0).report();
    assert_eq!((r.cause, r.owner), (Cause::NoAir, Some(Owner::Device(12))));
    // Powietrze wydane na szasowanie w glebi.
    let mut q = Try::new("fala", &p);
    q.dive(120.0, 2.0);
    q.t.orders.blow = true;
    q.go(120.0, |_| false);
    let r = q.report();
    assert!(r.cause == Cause::NoAir && r.air > 0.95 * r.bottles, "{:?}", r.cause);
}
#[test]
fn raport_winda_przechyl_i_silnik() {
    let mut q = Try::new("zanurzenie", &Project::first());
    q.dive(30.0, 1.0);
    q.shoot(0);
    assert_eq!(q.report().cause, Cause::Drowned);
    // Okret na uwiezi stoi dziobem w dol; ponizej podanego kata ten sam strzal wychodzi.
    let tilted = |deg: f64| { let mut t = Trial::new(&Project::under(), ALL[nr("fala")].sea); t.fixed = true; t.submerge(30.0); t.pitch = deg.to_radians(); t.fire(0); for _ in 0..4000 { t.step(0.02) } t };
    let t = tilted(70.0);
    let r = Report::of(&t, None);
    println!("{:?} {}", r.cause, r.text());
    assert_eq!(r.cause, Cause::Tilt);
    assert_eq!(tilted(number(&r.hint, 0)).flights[0].phase, Phase::Done(Fate::Flew));
    let mut p = Project::first();
    (p.rocket.payload, p.rocket.stages[0].burn) = (3000.0, 130.0);
    let _ = p.balance();
    let q = first(&p, 60.0);
    let r = q.report();
    assert!(r.cause == Cause::Engine);
    p.rocket.stages[0].burn = number(&r.hint, 1);
    assert_eq!(first(&p, 60.0).t.flights[0].phase, Phase::Done(Fate::Flew));
}
#[test]
fn raport_na_poczatku_nie_zmysla() {
    for o in &ALL {
        let q = Try::new(o.id, &o.starter());
        let r = q.report();
        assert!(r.shots.is_empty() && r.cause == Cause::Goal && r.air == 0.0 && r.pitch == 0.0);
        assert_eq!(Report::of(&q.t, None).cause, Cause::Quiet);
    }
}
#[test]
fn szybkosc() {
    let q = wave(&Project::under(), 25.0, 24.0 * KNOT);
    let mut run = q.run.clone();
    let best = |f: &mut dyn FnMut()| (0..20).map(|_| { let c = std::time::Instant::now(); f(); c.elapsed().as_secs_f64() * 1e3 }).fold(f64::MAX, f64::min);
    let (a, b) = (best(&mut || run.update(&q.t)), best(&mut || { Report::of(&q.t, Some(&q.run)); }));
    let mut p = Project::under();
    pressure_of(&mut p, 200.0);
    let w = wave(&p, 25.0, 1.0);
    println!("cele {a:.4} ms, raport {b:.2} ms, najdluzszy {:.2} ms", best(&mut || { Report::of(&w.t, Some(&w.run)); }));
    assert!(a < 0.5 && b < 100.0);
}
#[test]
fn postep_przezywa_zapis() {
    let mut p = Progress::default();
    assert!(p.open(0) && (1..=ALL.len()).all(|i| !p.open(i)) && p.next() == Some(0));
    // Nieskonczone podejscie nic nie daje.
    let q = Try::new("zanurzenie", &Project::first());
    assert!(!p.note(&q.run, &q.t) && p == Progress::default());
    let q = first(&Project::first(), 60.0);
    assert!(p.note(&q.run, &q.t) && !p.note(&q.run, &q.t));
    assert!(p.open(nr("kiosk")) && p.open(nr("korek")) && !p.open(nr("fala")) && p.next() == Some(nr("kiosk")));
    let cheap = first(&build(Project::first(), 32.0, 7.0, 14.0), 60.0);
    assert!(p.note(&cheap.run, &cheap.t) && !p.note(&q.run, &q.t));
    assert!(p.medals(0) == Medals { passed: true, thrifty: true, feat: false } && (p.best(0).unwrap() - cheap.t.sheet.price).abs() < 1e-9);
    let t = p.text();
    println!("{t}");
    assert_eq!(Progress::read(&t), p);
    for bad in ["", "{", "null", "[]", "7", "{\"version\":1}", "{\"version\":1,\"marks\":[{\"id\":5}]}", "\u{0}zażółć", &t[..t.len() / 2]] { assert_eq!(Progress::read(bad), Progress::default(), "{bad}") }
    // Medal bez zaliczenia i ujemna cena nie przechodza, a nieznane zamowienie zostaje.
    assert_eq!(Progress::read("{\"version\":1,\"marks\":[{\"id\":\"korek\",\"medals\":{\"feat\":true}}]}"), Progress::default());
    let q = Progress::read("{\"version\":9,\"marks\":[{\"id\":\"korek\",\"medals\":{\"passed\":true},\"best\":-3},{\"id\":\"nowe\",\"medals\":{\"passed\":true}}]}");
    assert!(q.open(nr("fala")) && q.best(nr("korek")).is_none() && q.text().contains("nowe"));
}
/// Zapis gracza sprzed nowych zamowien: medale ida za nazwa, nie za numerem, i nic otwartego sie nie zamyka.
#[test]
fn stary_zapis_wskazuje_te_same_medale() {
    let old = r#"{"version":1,"marks":[{"id":"zanurzenie","medals":{"passed":true,"thrifty":true,"feat":false},"best":155.7},{"id":"korek","medals":{"passed":true,"thrifty":false,"feat":true},"best":187.4}]}"#;
    let p = Progress::read(old);
    assert_eq!(p.medals(nr("zanurzenie")), Medals { passed: true, thrifty: true, feat: false });
    assert_eq!(p.medals(nr("korek")), Medals { passed: true, thrifty: false, feat: true });
    assert_eq!((p.best(nr("zanurzenie")), p.best(nr("korek"))), (Some(155.7), Some(187.4)));
    assert_eq!((p.medals(nr("kiosk")), p.best(nr("kiosk"))), (Medals::default(), None));
    assert!(p.open(nr("korek")) && p.open(nr("fala")) && p.open(nr("kiosk")) && !p.open(nr("cisza")));
    assert_eq!(p.text(), old);
    // Kto mial tylko pierwsze zamowienie, dalej ma otwarty Korek.
    let p = Progress::read(r#"{"version":1,"marks":[{"id":"zanurzenie","medals":{"passed":true}}]}"#);
    assert!(p.open(nr("korek")) && p.open(nr("kiosk")) && !p.open(nr("fala")));
    // Kolejnosc z docs/projekt.md, a kazde `after` istnieje i stoi wczesniej.
    assert_eq!(ALL.iter().map(|o| o.id).collect::<Vec<_>>(), ["zanurzenie", "kiosk", "korek", "fala", "cisza", "osiem", "rejs", "szesnascie", "lod", "daleko", "olbrzym", "mistrz"]);
    for (i, o) in ALL.iter().enumerate() { assert!(o.after.is_none_or(|a| nr(a) < i), "{}", o.id) }
}
