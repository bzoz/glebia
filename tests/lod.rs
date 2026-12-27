//! Pod lodem: kiosk przebija kre samym wyporem.
use glebia::model::{boat::Owner, order::*, report::*, trial::*, *};

fn order() -> &'static Order { ALL.iter().find(|o| o.id == "lod").unwrap() }
struct Try { t: Trial, run: Run }
impl Try {
    fn new(p: &Project) -> Try { let t = order().trial(p); assert!(t.gap.is_none() && t.depth == 40.0); Try { t, run: Run::new(order()) } }
    fn go(&mut self, secs: f64, end: impl Fn(&Trial) -> bool) -> bool {
        let to = self.t.time + secs;
        while self.t.time < to { self.t.step(1.0 / 30.0); self.run.update(&self.t); if self.t.surfaced() { self.t.orders.blow = false } if end(&self.t) { return true } }
        false
    }
    fn up(&mut self, blow: bool) -> bool {
        self.t.orders.depth = 0.0;
        self.go(900.0, |t| t.stuck || t.gap.is_some());
        self.go(400.0, |t| t.gap.is_some());
        if blow { self.t.orders.blow = true }
        self.go(900.0, |t| t.surfaced() && t.flooded() < 0.02)
    }
    fn rest(&mut self) {
        self.t.salvo();
        self.go(400.0, |t| t.flights.len() == t.tubes.len() && t.flights.iter().all(|f| matches!(f.phase, Phase::Done(_))));
        self.t.orders.depth = 50.0;
        self.go(900.0, |t| t.depth > 49.8);
    }
}
fn tank(p: &mut Project, m3: f64) { for q in &mut p.boat.bilge { if let DeviceKind::Compensation { volume, .. } = &mut q.kind { *volume = m3 } } }

#[test]
fn gotowiec_przebija_lod_po_szasowaniu() {
    let p = order().starter();
    let s = p.sheet();
    println!("cena {:.0} zasieg {:.0} dlugosc wolna {:.1} woda {:.0} t {:?}", s.price, s.rocket.range, s.free, s.comp.water, s.notes);
    assert!(s.notes.is_empty() && s.rocket.range > 2500.0);
    // Bez szasowania stoi pod krą.
    let mut q = Try::new(&p);
    assert!(!q.up(false) && q.t.stuck && q.t.push < q.t.hard() && !q.t.surfaced());
    let r = Report::of(&q.t, Some(&q.run));
    assert!(r.cause == Cause::Goal && r.why.contains("Wypór pchał"), "{}", r.text());
    let mut q = Try::new(&p);
    assert!(q.up(true), "{} {}", q.t.depth, q.t.push);
    q.rest();
    println!("{:?} {:.0} s {}", q.run.goals, q.t.time, q.run.verdict(&q.t));
    assert_eq!(q.run.medals(&q.t), Medals { passed: true, thrifty: false, feat: false }, "{:?}", q.t.flights.iter().map(|f| f.phase).collect::<Vec<_>>());
}
#[test]
fn duzy_zbiornik_przebija_lod_sam() {
    let mut p = order().starter();
    tank(&mut p, 200.0);
    p.balance().unwrap();
    let mut q = Try::new(&p);
    assert!(q.up(false), "{} {}", q.t.depth, q.t.push);
    q.rest();
    assert_eq!(q.run.medals(&q.t), Medals { passed: true, thrifty: false, feat: true }, "{} mln {:?}", q.t.sheet.price, q.run);
}
#[test]
fn zwykly_kiosk_sie_gniecie() {
    let mut p = order().starter();
    p.boat.sail_ice = false;
    p.balance().unwrap();
    let mut q = Try::new(&p);
    q.up(true);
    let r = Report::of(&q.t, Some(&q.run));
    assert!(!q.run.goals[0].done() && r.owner == Some(Owner::Hull) && r.why.contains("kiosk"), "{}", r.text());
}
#[test]
fn pod_lodem_nie_da_sie_strzelac() {
    let mut q = Try::new(&order().starter());
    assert!(q.t.warning().unwrap().contains("lód"));
    q.t.submerge(31.0);
    q.t.fire(0);
    q.go(60.0, |_| false);
    assert_eq!(q.t.flights[0].phase, Phase::Done(Fate::Ice));
    assert!(Report::of(&q.t, Some(&q.run)).why.contains("lód"));
}
/// W przereblu okret stoi, a obok dalej jest lod.
#[test]
fn przerebel_zostaje_w_miejscu() {
    let mut q = Try::new(&order().starter());
    q.t.orders.speed = 3.0;
    q.up(true);
    let (gap, x) = (q.t.gap.unwrap(), q.t.x);
    q.go(120.0, |_| false);
    assert!((q.t.x - x).abs() < 5.0 && q.t.open(q.t.x) && !q.t.open(gap[0] - 1.0) && !q.t.open(gap[1] + 1.0), "{} {}", x, q.t.x);
}
/// Zupelnie inny okret: krotki, z lekkim napedem i tania stala.
#[test]
fn tani_okret_tez_przebija() {
    let mut p = order().starter();
    (p.boat.hull.diameter, p.boat.hull.plate, p.boat.hull.steel, p.boat.hover) = (8.5, 0.018, Steel::A, false);
    for q in &mut p.boat.sections { match &mut q.kind { SectionKind::Reactor { kind, heat } => (*kind, *heat) = (Grade::Light, 40.0), SectionKind::Engine { kind } => *kind = Grade::Light, _ => {} } }
    p.boat.hull.length += 0.5 - p.sheet().free;
    p.balance().unwrap();
    assert!(p.sheet().notes.is_empty(), "{:?}", p.sheet().notes);
    let mut q = Try::new(&p);
    assert!(q.up(true));
    q.rest();
    assert_eq!(q.run.medals(&q.t), Medals { passed: true, thrifty: true, feat: false }, "{}", q.t.sheet.price);
}
/// Pas lodu: z powierzchni nie da sie pod niego wplynac, pod woda tak, a fala przy nim gasnie.
#[test]
fn krawedz_lodu_zatrzymuje_na_powierzchni() {
    let o = ALL.iter().find(|o| o.id == "mistrz").unwrap();
    let sail = |depth: f64| {
        let mut t = o.trial(&o.starter());
        t.x = o.sea.strip[0] - 700.0;
        assert_eq!(t.swell().height, 5.0);
        t.submerge(depth);
        t.orders.speed = 5.0;
        for _ in 0..400 { t.step(1.0) }
        t
    };
    let t = sail(0.0);
    assert!(t.x < o.sea.strip[0] && t.x > o.sea.strip[0] - 100.0 && t.v < 0.1 && t.surfaced() && !t.seen(Event::Roof) && t.events.iter().filter(|e| e.1 == Event::Edge).count() == 1, "{} {}", t.x, t.v);
    let t = sail(60.0);
    assert!(t.x > o.sea.strip[0] + 500.0 && t.seen(Event::Roof) && t.gap.is_none() && t.swell().height == 0.0);
}
