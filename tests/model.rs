//! Testy kontrolne K1-K31 z docs/projekt.md, czesc 4.10.
use glebia::model::{boat::*, rocket::*, shot::*, trial::*, *};
use std::f64::consts::PI;

#[track_caller]
fn near(got: f64, want: f64, tol: f64) { assert!((got - want).abs() <= tol * want.abs(), "jest {got}, ma byc {want}") }

fn pike(payload: f64) -> RocketSheet { Rocket { payload, ..Project::sixteen().rocket }.sheet() }
const SWELL: Wave = Wave { height: 2.0, period: 7.0 };

#[test]
fn k1_k6_kadlub() {
    let s = Project::sixteen().sheet();
    near(s.area * 77.0 + PI * 1000.0 / 12.0, 6309.0, 1e-3);
    near(s.crush, 328.0, 5e-3);
    near(s.test, 219.0, 5e-3);
    near(crush(Steel::A, 0.0185, 4.7), 266.0, 5e-3);
    for (test, share) in [(200.0, 0.118), (400.0, 0.235)] { near(1.4 * 2.0 * 7.85 / RHO * RHO * G * test * 1.5 / 550e3, share, 1e-2) }
    for (d, mm) in [(8.0, 21.9), (10.0, 27.4), (12.8, 35.1)] { near(crush(Steel::B, mm / 1e3, d) / 1.5, 200.0, 1e-2) }
    near(segment(-0.55), 0.168, 1e-2);
}
#[test]
fn k7_k13_trym_predkosc_halas() {
    for (x, deg) in [(5.0, 1.47), (30.0, 8.75)] { near((10.0 * x / (6500.0 * 0.30f64)).atan().to_degrees(), deg, 1e-2) }
    near(draft(0.88), 0.822, 1e-2);
    near(784.0 * pressure(30.0) / 100.0, 3160.0, 1e-2);
    near(784.0 * pressure(200.0) / 100.0, 16550.0, 1e-2);
    near(speed(11.0, 0.0033 * 3050.0) / KNOT, 22.7, 1e-2);
    near(speed(22.0, 0.0033 * 3050.0) / KNOT, 28.6, 1e-2);
    near(speed(0.4, 0.0033 * 3050.0) / KNOT, 7.5, 1e-2);
    for (p, h, v) in [(Propeller::Plain, 50.0, 12.0), (Propeller::Plain, 100.0, 16.2), (Propeller::Skewed, 50.0, 17.8), (Propeller::Skewed, 100.0, 24.1)] { near(cavitation(p, h) / KNOT, v, 1e-2) }
    for (db, r) in [(110.0, 100.0), (130.0, 1000.0), (150.0, 10000.0)] { near(heard(db), r, 1e-2) }
    let mut t = Trial::new(&Project::sixteen(), Sea::default());
    t.submerge(200.0);
    t.holds[0].hole = 0.1;
    near(t.leak(0) * RHO * 1e3, 303.0, 1e-2);
}
#[test]
fn k14_k17_rakieta() {
    for (v, km) in [(1500.0, 234.0), (3000.0, 990.0), (5000.0, 3220.0), (7000.0, 8928.0)] { near(range(v), km, 5e-3) }
    near(240.0 * G * (14.4f64 / 6.18).ln(), 1992.0, 5e-3);
    let r = pike(500.0);
    near(r.mass, 14960.0, 5e-3);
    near(r.length, 8.70, 5e-3);
    near(r.dv, 5179.0, 5e-3);
    near(r.range, 2432.0, 5e-3);
    near(r.lift, 2.50, 5e-3);
    near(pike(300.0).range, 2903.0, 1e-2);
    near(pike(1000.0).range, 1700.0, 1e-2);
}
#[test]
fn k18_k22_wyrzut() {
    let s = Slug::of(&pike(500.0));
    let r = eject(&s, 30.0, 900.0, 1.0, &SWELL);
    near(r.muzzle, 38.0, 2e-2);
    near(r.nose, 31.5, 2e-2);
    near(r.tail, 28.4, 2e-2);
    near(r.ignition, 24.5, 2e-2);
    near(r.tilt.to_degrees(), 10.4, 2e-2);
    near(r.g, 8.4, 2e-2);
    near(r.gas, 13.0, 2e-2);
    let r = eject(&s, 30.0, 300.0, 1.0, &SWELL);
    assert!(r.out);
    near(r.ignition, 6.1, 5e-2);
    assert!(!eject(&s, 30.0, 200.0, 1.0, &SWELL).out);
    for (u, deg) in [(0.0, 2.45), (2.0, 18.9), (4.0, 37.8)] { near(eject(&s, 30.0, 900.0, u, &SWELL).tilt.to_degrees(), deg, 5e-2) }
    for (h, deg) in [(15.0, 4.9), (30.0, 15.1), (45.0, 29.2)] { near(eject(&s, h, 900.0, 1.0, &Wave { height: 5.0, period: 12.0 }).tilt.to_degrees(), deg, 5e-2) }
}
#[test]
fn k23_k27_fala_i_masa() {
    let w = Wave { height: 3.0, period: 10.0 };
    near(w.length(), 156.0, 3e-2);
    near(w.tilt(84.0, 0.0).to_degrees(), 2.03, 3e-2);
    assert!((w.tilt(157.0, 0.0).to_degrees() - 0.02).abs() < 0.05);
    let mut p = Project::sixteen();
    assert!((p.sheet().after - 7.6).abs() < 0.1);
    p.tubes_mut().unwrap().2.wet = true;
    assert!((p.sheet().after + 2.3).abs() < 0.1);
    near((7.6f64 * 20.0 / (6532.0 * 0.64)).atan().to_degrees(), 2.1, 2e-2);
    near((102.5f64 * G / (0.5 * RHO * 0.85 * 112.0 * 10.0)).sqrt(), 1.44, 2e-2);
    let mut r = p.rocket.clone();
    for (f, n) in [(Fuel::Liquid1, 5), (Fuel::Solid1, 8), (Fuel::Liquid2, 8)] { r.stages[0].fuel = f; r.stages.truncate(1); assert_eq!(r.ready(8, 90.0), n) }
}
#[test]
fn okret_nr_8() {
    let s = Project::sixteen().sheet();
    near(s.lift, 6532.0, 1e-2);
    near(s.ballast, 770.0, 2e-2);
    near(s.speed / KNOT, 22.7, 2e-2);
    near(s.bg, 0.64, 0.1);
    near(s.price, 534.0, 0.08);
    assert_eq!(s.crew, 111);
    assert!((s.mass - s.lift).abs() < 0.5 && s.x.abs() < 0.05, "{} {} {}", s.mass, s.lift, s.x);
    assert!(s.notes.is_empty(), "{:?}", s.notes);
}
#[test]
fn gotowce_sa_poprawne() {
    for p in [Project::first(), Project::under(), Project::sixteen()] { let s = p.sheet(); println!("{} m {:.0} cena {:.0} v {:.1} bg {:.2} test {:.0} luz {:.1}", p.name, s.mass, s.price, s.speed / KNOT, s.bg, s.test, s.free); assert!(!s.blocked() && s.notes.is_empty(), "{}: {:?}", p.name, s.notes) }
}

fn salvo(wet: bool, gap: f64, pump: f64) -> (f64, f64) {
    let mut p = Project::sixteen();
    p.tubes_mut().unwrap().2.wet = wet;
    p.salvo.gap = gap;
    for q in &mut p.boat.bilge {
        if let DeviceKind::Compensation { pump: u, .. } = &mut q.kind { *u = pump }
        if let DeviceKind::Trim { pump: u, arm, .. } = &mut q.kind { *u = 6.0 / *arm }
    }
    let _ = p.balance();
    let mut t = Trial::new(&p, Sea { wave: SWELL, bottom: 5000.0, ice: 0.0, strip: WIDE });
    t.submerge(35.0);
    t.orders.speed = 1.5;
    t.v = 1.5;
    t.sheet.crush = 1e9;
    t.salvo();
    let mut high = 0.0f64;
    for _ in 0..((16.0 * gap + 180.0) * 50.0) as usize { t.step(0.02); high = high.max(35.0 - t.depth) }
    (t.deepest - 35.0, high)
}
#[test]
fn k29_k31_salwa() {
    let a = salvo(false, 30.0, 0.8);
    let b = salvo(false, 15.0, 0.3);
    let c = salvo(true, 30.0, 0.8);
    println!("{a:?} {b:?} {c:?}");
    near(a.0, 5.5, 0.25);
    assert!(b.0 > 200.0);
    assert!(c.0 < 1.5 && c.1 < 1.5);
}
#[test]
fn proba_od_portu_do_strzalu() {
    let mut t = Trial::new(&Project::under(), Sea::default());
    for _ in 0..3000 { t.step(0.02) }
    assert!(t.surfaced() && t.pitch.abs() < 0.02 && t.w.abs() < 0.05, "{} {} {}", t.depth, t.pitch, t.w);
    (t.orders.depth, t.orders.speed) = (30.0, 1.0);
    for i in 0..15000 { t.step(0.02); if i % 1500 == 0 { println!("{:.0} s gleb {:.1} w {:.2} v {:.1} trym {:.1} woda {:.2}", t.time, t.depth, t.w, t.v, t.pitch.to_degrees(), t.flooded()) } }
    assert!((t.depth - 30.0).abs() < 1.0 && t.pitch.abs() < 0.03, "{} {}", t.depth, t.pitch);
    assert_eq!(t.warning(), None);
    t.fire(0);
    for _ in 0..3000 { t.step(0.02) }
    println!("{:?}", t.events);
    assert!(t.seen(Event::Ended(0, Fate::Flew)));
    t.orders.depth = 0.0;
    for i in 0..30000 { t.step(0.02); if i % 3000 == 0 { println!("{:.0} s gleb {:.1} woda {:.2}", t.time, t.depth, t.flooded()) } }
    assert!(t.seen(Event::Surfaced), "{} {}", t.depth, t.flooded());
}
#[test]
fn winda_dziala_na_powierzchni() {
    let mut t = Trial::new(&Project::first(), Sea { wave: Wave { height: 0.4, period: 5.0 }, bottom: 500.0, ice: 0.0, strip: WIDE });
    t.fire(0);
    for _ in 0..16000 { t.step(0.02) }
    println!("{:?} {:?}", t.events, t.flights);
    assert!(t.seen(Event::Ended(0, Fate::Flew)));
}
#[test]
fn makieta_z_basenu() {
    let mut p = Project::under();
    p.rocket = Rocket { diameter: 1.3, stages: vec![Stage { fuel: Fuel::Solid1, length: 5.6, burn: 55.0 }], payload: 700.0, fuel_at_sea: false };
    let hop = |kpa: f64| {
        let mut p = p.clone();
        p.tubes_mut().unwrap().2.pressure = kpa;
        let mut t = Trial::new(&p, Sea { wave: Wave::CALM, bottom: 100.0, ice: 0.0, strip: WIDE });
        (t.dummy, t.fixed) = (true, true);
        t.submerge(15.0 + t.sheet.outer / 2.0 + t.sheet.hump);
        t.fire(0);
        for _ in 0..1500 { t.step(0.02) }
        t.flights[0].top - t.sheet.rocket.length / 2.0
    };
    println!("{} {} {} {}", hop(150.0), hop(200.0), hop(300.0), hop(400.0));
    assert!(hop(150.0) < 0.0 && hop(300.0) > 5.0 && hop(400.0) > 11.0);
}
#[test]
fn za_glebokie_zanurzenie_zgniata() {
    let mut t = Trial::new(&Project::under(), Sea::default());
    t.submerge(50.0);
    t.orders.speed = 5.0;
    t.orders.depth = 400.0;
    for _ in 0..40000 { t.step(0.02) }
    println!("{:?} {}", t.events, t.sheet.crush);
    assert!(t.crushed.is_some() && t.seen(Event::Creak));
}

/// Rozkaz wynurzenia dziala takze bez predkosci i bez szasowania.
#[test]
fn wynurza_sie_z_miejsca() {
    for p in [Project::first(), Project::under(), Project::sixteen()] {
        let mut t = Trial::new(&p, Sea::default());
        t.submerge(60.0);
        t.orders.depth = 0.0;
        for _ in 0..300 { t.step(1.0) }
        assert!(t.surfaced() && t.flooded() < 0.02, "{}: {:.0} m", p.name, t.depth);
    }
}

/// Zapowiedz salwy zgadza sie z prawdziwa salwa, a kolejnosc zmienia pochylenie.
#[test]
fn zapowiedz_salwy() {
    use glebia::model::salvo::*;
    let mut p = Project::sixteen();
    p.salvo.gap = 15.0;
    let mut start = Trial::new(&p, Sea { wave: SWELL, bottom: 400.0, ice: 0.0, strip: WIDE });
    start.submerge(40.0);
    start.orders.depth = 40.0;
    let mut seen = vec![];
    for (name, order) in NAMES.iter().zip(orders(&start.sheet.tubes)) {
        let mut all = order.clone();
        all.sort();
        assert_eq!(all, (0..16).collect::<Vec<_>>(), "{name}");
        start.project.salvo.order = order;
        let clock = std::time::Instant::now();
        let f = forecast(&start);
        println!("{name}: {f:?} {:?}", clock.elapsed());
        let mut t = start.clone();
        t.salvo();
        let (mut pitch, mut down) = (0.0f64, 0.0f64);
        while t.time - start.time < f.time + 60.0 { t.step(0.1); pitch = pitch.max(t.pitch.abs()); down = down.max(t.depth - 40.0) }
        assert_eq!(t.tubes.iter().filter(|q| matches!(q, TubeState::Empty { .. })).count(), 16);
        assert!((pitch - f.pitch).abs() < 1e-3 && (down - f.down).abs() < 0.05, "{name}: {pitch} {down} {f:?}");
        seen.push(f.pitch);
    }
    assert!(seen[2] < 0.5 * seen[0].min(seen[1]), "strzaly na zmiane powinny pochylac najmniej: {seen:?}");
}

#[test]
fn po_peknieciu_zgniata_caly_okret() {
    for p in [Project::first(), Project::sixteen()] {
        let mut t = Trial::new(&p, Sea::default());
        t.submerge(t.sheet.crush + 1.0);
        t.orders.depth = t.sheet.crush + 1.0;
        t.step(0.1);
        let (first, n) = (t.crushed.expect("mial peknac"), t.sheet.rooms.len());
        assert!((0..n).all(|i| t.ruined(i).is_some() == (i == first)), "na poczatku tylko najslabszy");
        t.step(ruin(1));
        assert!((0..n).all(|i| t.ruined(i).is_some() == (i.abs_diff(first) <= 1)), "potem sasiedzi");
        t.step(ruin(n));
        assert!((0..n).all(|i| t.ruined(i).is_some()), "na koncu wszystkie");
    }
}
