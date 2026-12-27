//! Zamowienia z docs/projekt.md, czesc 5, od "Trzech z kiosku" do "Dalekiego kwadratu": wzorzec i drugi, inny projekt zaliczaja,
//! a oczywisty zly wybor nie.
use glebia::model::{boat::*, order::*, report::*, salvo, trial::*, *};

const NONE: Medals = Medals { passed: false, thrifty: false, feat: false };
fn order(id: &str) -> &'static Order { ALL.iter().find(|o| o.id == id).unwrap() }
fn medals(passed: bool, thrifty: bool, feat: bool) -> Medals { Medals { passed, thrifty, feat } }

struct Try { t: Trial, run: Run }
impl Try {
    fn new(id: &str, p: &Project) -> Try { let o = order(id); Try { t: o.trial(p), run: Run::new(o) } }
    fn go(&mut self, secs: f64, end: impl Fn(&Trial) -> bool) -> bool {
        let to = self.t.time + secs;
        while self.t.time < to { self.t.step(0.1); self.run.update(&self.t); if end(&self.t) { return true } }
        false
    }
    /// Predkosc w wezlach.
    fn dive(&mut self, axis: f64, v: f64) -> bool { (self.t.orders.depth, self.t.orders.speed) = (axis, v * KNOT); self.go(1500.0, |t| (t.depth - axis).abs() < 0.3 && t.w.abs() < 0.02) }
    fn hatch(&mut self, h: f64, v: f64) -> bool { let a = h + self.t.sheet.outer / 2.0 + self.t.sheet.hump; let ok = self.dive(a, v); self.go(200.0, |_| false); ok }
    fn surface(&mut self) -> bool { self.t.orders.depth = 0.0; self.go(2500.0, |t| t.events.last().is_some_and(|e| e.1 == Event::Surfaced)) }
    /// Az ostatnia rakieta skonczy i minie czas na uspokojenie okretu.
    fn salvo(&mut self) {
        self.t.salvo();
        assert!(self.go(1500.0, |t| t.queue.is_empty() && !t.tubes.iter().any(|q| matches!(q, TubeState::Busy { .. })) && t.flights.iter().all(|f| matches!(f.phase, Phase::Done(_)))));
        self.go(SETTLE + 1.0, |_| false);
    }
    fn end(&self) -> (Medals, Report) {
        let (m, r) = (self.run.medals(&self.t), Report::of(&self.t, Some(&self.run)));
        println!("{} | {:.1} mln | {} {:?} | {} | {:?}: {} | salwa {:.2} st, {:.1} m, {:.0} s", self.t.project.name, self.t.sheet.price, self.run.verdict(&self.t), m.all(), self.run.goals.iter().chain([&self.run.feat]).map(|g| if g.text().is_empty() { "-" } else { g.text() }).collect::<Vec<_>>().join(" / "), r.cause, r.text(), self.t.swing.pitch.to_degrees(), self.t.swing.drift(), self.t.swing.last - self.t.swing.first);
        (m, r)
    }
}

/// Projekt gracza: inny kadlub i naped, dlugosc najmniejsza, przy ktorej wszystko sie miesci i rownowazy.
fn build(name: &str, mut p: Project, diameter: f64, mm: f64, heat: f64, reactor: Grade, engine: Grade) -> Project {
    (p.name, p.boat.hull.diameter, p.boat.hull.plate) = (name.into(), diameter, mm / 1e3);
    for s in &mut p.boat.sections { match &mut s.kind { SectionKind::Reactor { heat: h, kind } => (*h, *kind) = (heat, reactor), SectionKind::Engine { kind } => *kind = engine, _ => {} } }
    let mut l = 34.0;
    loop {
        p.boat.hull.length = l;
        for q in &mut p.boat.bilge { match &mut q.kind { DeviceKind::Trim { arm, .. } => *arm = l * 0.7, DeviceKind::Battery { .. } => q.x = l * 0.35, _ => {} } }
        if p.balance().is_ok() && p.sheet().notes.is_empty() { return p }
        l += 0.5;
        assert!(l < 130.0, "{name}: {:?}", p.sheet().notes);
    }
}
fn pump(p: &mut Project, u: f64) { for q in &mut p.boat.bilge { if let DeviceKind::Compensation { pump, .. } = &mut q.kind { *pump = u } } }
/// Kolejnosc jak na przyciskach: 0 od dziobu, 1 od srodka, 2 na zmiane.
fn plan(mut p: Project, order: usize, gap: f64) -> Project { (p.salvo.order, p.salvo.gap) = (salvo::orders(&p.sheet().tubes)[order].clone(), gap); p }

fn kiosk(p: &Project, wait: f64) -> Try {
    let mut q = Try::new("kiosk", p);
    q.dive(140.0, 5.0);
    assert!(q.surface());
    q.go(wait, |_| false);
    q.salvo();
    q
}
fn strait(p: &Project, v: f64) -> Try {
    let mut q = Try::new("cisza", p);
    q.hatch(30.0, v);
    q.go(6000.0, |t| t.x > 24e3);
    q.hatch(25.0, 3.0);
    q.t.fire(0);
    q.go(120.0, |_| false);
    q
}
fn eight(p: &Project, v: f64) -> Try {
    let mut q = Try::new("osiem", p);
    q.dive(200.0, 6.0);
    q.hatch(25.0, v);
    q.salvo();
    q
}
fn sixteen(p: &Project, v: f64) -> Try {
    let mut q = Try::new("szesnascie", p);
    q.dive(210.0, 20.0);
    q.go(300.0, |_| false);
    q.hatch(30.0, v);
    q.salvo();
    q
}
fn far(p: &Project, v: f64) -> Try {
    let mut q = Try::new("daleko", p);
    q.dive(300.0, 6.0);
    q.hatch(40.0, v);
    q.salvo();
    q
}

#[test]
fn budzety_z_modelu() {
    for o in &ALL {
        let s = o.starter().sheet();
        println!("{}: wzorzec {:.1}, budzet {:.0} (+{:.1}%), oszczednie {:.0}, {:?}", o.name, s.price, o.budget, 100.0 * (o.budget / s.price - 1.0), o.thrifty, s.notes);
        assert!(s.notes.is_empty() && o.thrifty < s.price);
        assert!((1.06..=1.10).contains(&(o.budget / s.price)), "{}", o.name);
    }
}
#[test]
fn trzy_z_kiosku() {
    assert_eq!(kiosk(&order("kiosk").starter(), 5.0).end().0, medals(true, false, true));
    let mut p = build("Gruby", order("kiosk").starter(), 9.0, 28.0, 30.0, Grade::Light, Grade::Light);
    p.rocket = Rocket { diameter: 1.5, stages: vec![Stage { fuel: Fuel::Solid1, length: 3.6, burn: 55.0 }], payload: 1000.0, fuel_at_sea: false };
    let p = build("Gruby", p, 9.0, 28.0, 30.0, Grade::Light, Grade::Light);
    // Dwie minuty zwloki: za pozno na Popis.
    assert_eq!(kiosk(&p, 120.0).end().0, medals(true, true, false));
    // Cztery minuty zwloki: za pozno na zaliczenie.
    let q = kiosk(&order("kiosk").starter(), 240.0);
    assert!(q.end().0 == NONE && q.run.goals[1].done() && !q.run.goals[2].done());
    // Lzejszy ladunek i cienki kadlub.
    let mut p = order("kiosk").starter();
    p.rocket.payload = 500.0;
    assert!(p.balance().is_ok());
    assert!(!kiosk(&p, 5.0).run.goals[1].done());
    let (m, r) = kiosk(&build("Cienki", order("kiosk").starter(), 8.0, 20.0, 70.0, Grade::Light, Grade::Light), 5.0).end();
    assert!(m == NONE && r.owner == Some(Owner::Hull) && r.why.contains("trzeszcz"));
}
#[test]
fn winda_ruszona_pod_woda_sie_nie_liczy() {
    let mut q = Try::new("kiosk", &order("kiosk").starter());
    q.dive(140.0, 5.0);
    q.t.orders.depth = 0.0;
    q.go(2500.0, |t| t.depth < 20.0);
    q.salvo();
    let (m, r) = q.end();
    assert!(q.t.flights.iter().filter(|f| flew(f)).count() >= 2 && m == NONE && r.cause == Cause::Goal);
}
#[test]
fn cisza_w_ciesninie() {
    assert_eq!(strait(&order("cisza").starter(), 9.0).end().0, medals(true, false, false));
    let p = build("Cichy", order("cisza").starter(), 9.0, 14.0, 30.0, Grade::Light, Grade::Quiet);
    assert_eq!(strait(&p, 11.0).end().0, medals(true, true, true));
    // Lekka maszyna zdazy, ale slychac ja za daleko, a raport wskazuje maszynownie.
    let p = build("Lekki", order("cisza").starter(), 8.5, 28.0, 70.0, Grade::Light, Grade::Light);
    let q = strait(&p, 9.0);
    let (m, r) = q.end();
    assert!(m == NONE && q.run.goals[0].done() && !q.run.goals[1].done() && q.run.goals[2].done());
    assert_eq!(r.owner, p.boat.sections.iter().find(|s| matches!(s.kind, SectionKind::Engine { .. })).map(|s| Owner::Section(s.id)));
    // Wzorzec za szybko halasuje, a za wolno nie zdazy.
    assert!(!strait(&order("cisza").starter(), 13.0).run.goals[1].done());
    let q = strait(&order("cisza").starter(), 7.0);
    q.end();
    assert!(!q.run.goals[0].done() && !q.run.goals[1].done());
}
#[test]
fn osiem_w_rzedzie() {
    assert_eq!(eight(&order("osiem").starter(), 4.0).end().0, medals(true, false, false));
    // Rakieta jednostopniowa w wezszym kadlubie, lekki naped.
    let mut p = order("osiem").starter();
    p.rocket = Rocket { diameter: 1.4, stages: vec![Stage { fuel: Fuel::Solid1, length: 5.9, burn: 55.0 }], payload: 600.0, fuel_at_sea: false };
    let p = build("Jednostopniowy", p, 8.6, 25.0, 30.0, Grade::Light, Grade::Light);
    assert_eq!(eight(&plan(p, 1, 40.0), 4.0).end().0, medals(true, true, false));
    // Za maly odstep: okret opada. Za duzy: salwa trwa za dlugo.
    let q = eight(&plan(order("osiem").starter(), 2, 10.0), 4.0);
    assert!(q.end().0 == NONE && q.run.goals[1].done() && !q.run.goals[2].done());
    let q = eight(&plan(order("osiem").starter(), 2, 60.0), 4.0);
    assert!(q.end().0 == NONE && !q.run.goals[1].done());
    // Szybka salwa od dziobu bez predkosci przekracza tez pochylenie, na zmiane sie w nim miesci.
    let q = eight(&plan(order("osiem").starter(), 0, 5.0), 0.0);
    assert!(q.end().0 == NONE && q.t.swing.pitch.to_degrees() > 3.0);
    let q = eight(&plan(order("osiem").starter(), 2, 5.0), 0.0);
    assert!(q.end().0 == NONE && q.t.swing.pitch.to_degrees() < 3.0);
}
/// Popis: mocna pompa, predkosc i dobra kolejnosc naraz; sama zla kolejnosc go odbiera.
#[test]
fn osiem_popis_zalezy_od_kolejnosci() {
    let mut p = order("osiem").starter();
    pump(&mut p, 1.0);
    assert!(p.balance().is_ok());
    assert_eq!(eight(&plan(p.clone(), 2, 5.0), 10.0).end().0, medals(true, false, true));
    assert_eq!(eight(&plan(p, 0, 5.0), 10.0).end().0, medals(true, false, false));
    assert!(!eight(&plan(order("osiem").starter(), 2, 5.0), 10.0).run.feat.done());
}
#[test]
fn szesnascie() {
    let mut q = sixteen(&order("szesnascie").starter(), 4.0);
    assert_eq!(q.end().0, medals(true, false, false));
    // Ten sam okret plynie potem po cichu.
    q.t.orders.speed = 9.0 * KNOT;
    q.go(6000.0, |t| t.x > 40e3);
    assert_eq!(q.end().0, medals(true, false, true));
    // Trzeci projekt z tabeli: lekka maszyna, taniej, ale za glosno na Popis.
    let p = build("Lekki", order("szesnascie").starter(), 9.0, 25.0, 52.0, Grade::Light, Grade::Light);
    let mut q = sixteen(&plan(p, 1, 30.0), 4.0);
    q.t.orders.speed = 9.0 * KNOT;
    q.go(6000.0, |t| t.x > 40e3);
    assert_eq!(q.end().0, medals(true, true, false));
    // W miejscu i z malym odstepem okret opada za gleboko.
    let q = sixteen(&plan(order("szesnascie").starter(), 2, 15.0), 0.0);
    assert!(q.end().0 == NONE && q.run.goals[1].done() && !q.run.goals[2].done());
    // Slaby reaktor nie da 20 wezlow, a raport to mowi.
    let p = build("Wolny", order("szesnascie").starter(), 10.0, 30.0, 36.0, Grade::Standard, Grade::Standard);
    let (m, r) = sixteen(&p, 4.0).end();
    assert!(m == NONE && r.owner == p.boat.sections.iter().find(|s| matches!(s.kind, SectionKind::Reactor { .. })).map(|s| Owner::Section(s.id)));
}
#[test]
fn daleki_kwadrat() {
    let o = order("daleko").starter();
    assert_eq!(far(&o, 4.0).end().0, medals(true, false, false));
    // Szybka salwa w ruchu: na zmiane daje Popis, od dziobu tylko zaliczenie.
    assert_eq!(far(&plan(o.clone(), 2, 10.0), 10.0).end().0, medals(true, false, true));
    assert_eq!(far(&plan(o.clone(), 0, 10.0), 10.0).end().0, medals(true, false, false));
    // Krotka rakieta na drogim paliwie miesci sie w waskim kadlubie z tanszej stali.
    let mut p = o.clone();
    p.boat.hull.steel = Steel::B;
    p.boat.big_sonar = false;
    p.rocket = Rocket { diameter: 1.2, stages: vec![Stage { fuel: Fuel::Solid3, length: 4.0, burn: 60.0 }, Stage { fuel: Fuel::Solid3, length: 1.4, burn: 60.0 }], payload: 600.0, fuel_at_sea: false };
    let p = build("Krotka rakieta", p, 9.0, 38.0, 30.0, Grade::Light, Grade::Light);
    assert_eq!(far(&plan(p, 1, 30.0), 4.0).end().0, medals(true, true, false));
    // Okret nr 8 trzeszczy na tej glebokosci, a jego rakieta nie dolatuje.
    let old = order("szesnascie").starter();
    let mut q = Try::new("daleko", &old);
    q.dive(300.0, 6.0);
    assert!(q.end().0 == NONE && !q.run.goals[0].done());
    let mut q = Try::new("daleko", &old);
    q.hatch(40.0, 4.0);
    q.salvo();
    assert!(q.end().0 == NONE && !q.run.goals[1].done());
}
/// Cele licza sie w kazdej klatce, takze po dlugim rejsie i pelnej salwie.
#[test]
fn cele_sa_tanie() {
    let q = strait(&order("cisza").starter(), 9.0);
    for o in &ALL {
        let mut run = Run::new(o);
        let best = (0..20).map(|_| { let c = std::time::Instant::now(); run.update(&q.t); c.elapsed().as_secs_f64() * 1e3 }).fold(f64::MAX, f64::min);
        assert!(best < 0.5, "{}: {best} ms", o.id);
    }
}
/// Proba glebokosci, cichy odcinek i salwa z 40 m.
fn giant(p: &Project) -> Try {
    let mut q = Try::new("olbrzym", p);
    q.dive(280.0, 5.05);
    q.go(4800.0, |_| false);
    q.hatch(40.0, 5.05);
    q.salvo();
    q
}
#[test]
fn cichy_olbrzym() {
    let o = order("olbrzym").starter();
    assert_eq!(giant(&o).end().0, medals(true, false, false));
    // Waski kadlub ze stali B i maly reaktor: tanio, ale garb szumi.
    let p = build("Waski", o.clone(), 9.5, 40.0, 50.0, Grade::Quiet, Grade::Quiet);
    let mut p = p;
    p.boat.hull.steel = Steel::B;
    let p = build("Waski", p, 9.5, 40.0, 50.0, Grade::Quiet, Grade::Quiet);
    assert_eq!(giant(&p).end().0, medals(true, true, false));
    // Szeroki kadlub miesci rakiety bez garbu.
    let p = build("Szeroki", o.clone(), 11.5, 40.0, 50.0, Grade::Quiet, Grade::Quiet);
    assert_eq!(giant(&p).end().0, medals(true, false, true));
    // Zwykly reaktor slychac za daleko i raport to mowi.
    let (m, r) = giant(&build("Zwykly", o, 10.5, 40.0, 80.0, Grade::Standard, Grade::Quiet)).end();
    assert!(m == NONE && r.cause == Cause::Goal, "{}", r.text());
}
/// Cala trasa: cichy odcinek, lod, salwa za lodem. `seed` losuje dwie awarie; gracz tylko zwalnia przy zacietych sterach.
fn master(p: &Project, v: f64, seed: Option<u64>) -> Try {
    let mut q = Try::new("mistrz", p);
    if let Some(s) = seed { q.t.plot_two(s) }
    q.dive(100.0, v);
    while q.t.x < 32e3 && q.t.crushed.is_none() && q.t.time < 20000.0 {
        q.t.orders.speed = if matches!(q.t.trouble, Some((Trouble::Planes, _))) { 3.0 } else { v } * KNOT;
        q.go(1.0, |_| false);
    }
    (q.t.orders.speed, q.t.orders.depth) = (0.0, 0.0);
    q.go(1500.0, |t| t.gap.is_some());
    q.dive(60.0, 0.0);
    q.t.orders.speed = v * KNOT;
    q.go(1500.0, |t| t.x > 34.6e3);
    q.hatch(40.0, 5.0);
    q.salvo();
    q.go(200.0, |_| false);
    q
}
#[test]
fn rejs_mistrzowski() {
    let o = order("mistrz").starter();
    let q = master(&o, 8.8, None);
    assert_eq!(q.end().0, medals(true, false, false));
    assert!(q.t.seen(Event::Roof) && q.t.seen(Event::Cracked) && q.t.seen(Event::Clear));
    // Szesc rejsow, za kazdym razem dwie rozne awarie, a okret i tak daje rade.
    let mut pairs = vec![];
    for seed in 1..=6 {
        let q = master(&o, 8.8, Some(seed));
        let hit: Vec<_> = q.t.events.iter().filter_map(|e| if let Event::Trouble(w) = e.1 { Some(std::mem::discriminant(&w)) } else { None }).collect();
        println!("{seed}: {:?}", q.t.events.iter().filter(|e| matches!(e.1, Event::Trouble(_))).collect::<Vec<_>>());
        assert_eq!(q.end().0, medals(true, false, false), "{seed}");
        assert!(hit.len() == 2 && hit[0] != hit[1], "{seed}");
        if !pairs.contains(&hit) { pairs.push(hit) }
    }
    assert!(pairs.len() >= 3);
    let quiet = |name: &str, d: f64, mm: f64, heat: f64, reactor: Grade| { let mut p = o.clone(); p.boat.hull.steel = Steel::B; build(name, p, d, mm, heat, reactor, Grade::Quiet) };
    // Szeroki okret bez garbu nie szumi.
    assert_eq!(master(&quiet("Szeroki", 11.5, 40.0, 60.0, Grade::Standard), 8.8, Some(1)).end().0, medals(true, false, true));
    assert_eq!(master(&quiet("Tani", 11.0, 30.0, 50.0, Grade::Light), 8.8, Some(2)).end().0, medals(true, true, false));
}
/// Ekran projektu pokazuje wymagania zadania: gotowiec spelnia wszystkie, a pierwszy okret w duzym zadaniu wie, czego mu brakuje.
#[test]
fn wymagania_widac_w_projekcie() {
    for o in &ALL {
        let p = o.starter();
        let q = o.wants(&p, &p.sheet());
        println!("{}: {}", o.id, q.iter().map(|w| format!("{} {}", w.name, w.value)).collect::<Vec<_>>().join(", "));
        assert!(q.iter().all(|w| w.ok), "{}: {:?}", o.id, q.iter().filter(|w| !w.ok).collect::<Vec<_>>());
    }
    let p = Project::first();
    let bad = |id: &str| order(id).wants(&p, &p.sheet()).into_iter().filter(|w| !w.ok).map(|w| w.name).collect::<Vec<_>>();
    for (id, name) in [("szesnascie", "Rakiety"), ("szesnascie", "Bez trzasków do"), ("daleko", "Zasięg"), ("fala", "Wyrzut"), ("lod", "Kiosk do lodu"), ("mistrz", "Słychać z")] { assert!(bad(id).contains(&name), "{id}: {:?}", bad(id)) }
}
