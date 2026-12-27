//! Bledy z przegladu: gracz prowadzony samymi przyciskami nie moze zgubic lodu, cichego odcinka ani salwy.
use glebia::{app::*, model::{order::*, report::*, trial::*, *}, ui::Input};

fn order(id: &str) -> usize { ALL.iter().position(|o| o.id == id).unwrap() }
struct Play { a: App, i: Input }
impl Play {
    fn new(id: &str) -> Play {
        let mut a = App::new();
        a.open(ALL[order(id)].starter());
        a.take(Some(order(id)));
        a.go(Tab::Trial);
        a.trial.as_mut().unwrap().t.due = None;
        a.trial.as_mut().unwrap().t.more = None;
        let mut p = Play { a, i: Input::default() };
        p.frame();
        p
    }
    fn t(&mut self) -> &mut Trial { &mut self.a.trial.as_mut().unwrap().t }
    fn frame(&mut self) { self.a.frame(&self.i, 1920.0, 1080.0, 0.03); }
    fn has(&self, name: &str) -> bool { self.a.marks.iter().any(|m| m.1 == name) }
    fn click(&mut self, name: &str) {
        let r = self.a.marks.iter().find(|m| m.1 == name).unwrap_or_else(|| panic!("brak przycisku {name}")).0;
        (self.i.mouse, self.i.left, self.i.pressed) = ([r[0] + r[2] / 2.0, r[1] + r[3] / 2.0], true, true);
        self.frame();
        (self.i.left, self.i.pressed, self.i.released) = (false, false, true);
        self.frame();
        self.i = Input::default();
        self.frame();
    }
    fn go(&mut self, secs: f64, end: impl Fn(&Trial) -> bool) -> bool {
        let v = self.a.trial.as_mut().unwrap();
        let to = v.t.time + secs;
        while v.t.time < to {
            v.t.step(0.1);
            if let Some(r) = &mut v.run { r.update(&v.t) }
            if end(&v.t) { break }
        }
        let ok = end(&v.t);
        self.frame();
        ok
    }
    fn set(&mut self, depth: f64, knots: f64) { let v = self.a.trial.as_mut().unwrap(); (v.aim_depth, v.t.orders.depth, v.t.orders.speed) = (depth, depth, knots * KNOT) }
    fn goal(&self, i: usize) -> State { self.a.trial.as_ref().unwrap().run.as_ref().unwrap().goals[i].clone() }
    fn report(&self) -> Report { let v = self.a.trial.as_ref().unwrap(); Report::of(&v.t, v.run.as_ref()) }
    /// Przewija, az zdarzy sie to zdarzenie.
    fn skip_to(&mut self, e: Event) { for _ in 0..30 { if self.t().seen(e) { return } if self.has("Przewiń rejs") { self.click("Przewiń rejs") } else { self.go(30.0, |_| false); } } panic!("nie doszlo do {e:?}") }
}

#[test]
fn przewijanie_ostrzega_przed_koncem_lodu() {
    for v in [9.0, 20.0] {
        let mut p = Play::new("mistrz");
        p.set(100.0, v);
        p.go(600.0, |t| t.depth > 99.5);
        // W drodze przycisk nie wyciaga okretu z wody.
        assert!(p.has("Pokrywa na 40 m") && !p.has("Wynurz się"));
        p.skip_to(Event::Thin);
        assert!(p.t().x < 32.6e3 && !p.t().seen(Event::Clear));
        // Kto wtedy stanie i sie wynurzy, ten przebija lod, nawet z pelnej predkosci.
        p.set(p.a.trial.as_ref().unwrap().aim_depth, 0.0);
        p.click("Wynurz się");
        let ok = p.go(1500.0, |t| t.gap.is_some());
        assert!(ok && p.goal(1).done(), "{v} w.: {}", p.t().x);
    }
}
#[test]
fn miniety_lod_jest_nazwany() {
    let mut p = Play::new("mistrz");
    p.set(100.0, 9.0);
    p.go(9000.0, |t| t.seen(Event::Clear));
    p.go(200.0, |_| false);
    assert!(p.goal(1).text().contains("zacznij od nowa"), "{:?}", p.goal(1));
    p.set(50.0, 5.0);
    p.go(900.0, |_| false);
    p.t().salvo();
    p.go(900.0, |_| false);
    let r = p.report();
    assert!(!r.why.contains("Wynurz się") && !r.text().contains("Wynurz się."), "{}", r.text());
}
#[test]
fn salwa_przy_lodzie_nie_zastepuje_fali() {
    let mut p = Play::new("mistrz");
    p.t().x = 32e3;
    p.t().submerge(60.0);
    p.set(0.0, 0.0);
    assert!(p.go(1500.0, |t| t.surfaced() && t.gap.is_some()));
    let d = 40.0 + p.t().sheet.outer / 2.0 + p.t().sheet.hump;
    p.set(d, 0.0);
    p.go(900.0, |_| false);
    assert!(p.t().warning().unwrap().contains("fala"));
    p.t().salvo();
    p.go(900.0, |_| false);
    assert!(!p.goal(2).done() && p.goal(2).text().contains("fali"), "{:?}", p.goal(2));
    assert!(p.report().text().contains("fala"), "{}", p.report().text());
    // Pol kilometra za lodem ostrzezenia juz nie ma.
    p.t().x = 34.5e3;
    let t = p.t();
    assert!(t.full(t.swell().height));
}
fn hole() -> Play {
    let mut p = Play::new("lod");
    p.set(0.0, 0.0);
    p.go(900.0, |t| t.stuck);
    assert!(!p.has("Pokrywa na 25 m") && !p.has("Zejdź na 50 m"));
    p.t().orders.blow = true;
    assert!(p.go(900.0, |t| t.surfaced() && t.flooded() < 0.02));
    p.t().orders.blow = false;
    p.go(60.0, |_| false);
    assert!(!p.has("Pokrywa na 25 m") && !p.has("Zejdź na 50 m"));
    p
}
#[test]
fn przez_przerebel_wolno_strzelac_takze_spod_wody() {
    let mut p = hole();
    let d = 25.0 + p.t().sheet.outer / 2.0 + p.t().sheet.hump;
    p.set(d, 0.0);
    p.go(900.0, |_| false);
    p.t().salvo();
    p.go(600.0, |_| false);
    assert!(p.goal(1).done(), "{:?}", p.goal(1));
}
#[test]
fn raport_po_wolnej_salwie_mowi_o_czasie() {
    let mut p = hole();
    for i in 0..4 { p.t().fire(i); p.go(150.0, |_| false); }
    let r = p.report();
    assert!(!p.goal(1).done() && r.why.contains("Salwa trwała 450 s"), "{}", r.text());
}
#[test]
fn wstrzymana_salwa_z_mokrych_rur_jest_jedna() {
    for id in ["osiem", "szesnascie"] { for n in 0..3 {
        let o = &ALL[order(id)];
        let mut q = o.starter();
        q.tubes_mut().unwrap().2.wet = true;
        q.salvo.gap = 15.0;
        q.balance().unwrap();
        let mut t = o.trial(&q);
        t.submerge(32.0);
        t.orders.speed = 4.0 * KNOT;
        let go = |t: &mut Trial, secs: f64, end: &dyn Fn(&Trial) -> bool| { let to = t.time + secs; while t.time < to && !end(t) { t.step(0.1) } };
        go(&mut t, 300.0, &|_| false);
        t.due = Some((Trouble::Lid(0), n as f64));
        t.salvo();
        go(&mut t, 900.0, &|t| t.trouble.is_some());
        t.queue.clear();
        go(&mut t, 900.0, &|t| !t.tubes.iter().any(|q| matches!(q, TubeState::Busy { .. })));
        go(&mut t, 10.0, &|_| false);
        t.salvo();
        go(&mut t, 1500.0, &|_| false);
        assert_eq!(t.swing.shots, t.tubes.len(), "{id} {n}");
    } }
}
/// Przerebel siegajacy otwartego morza nie trzyma okretu, a ten w srodku pasa mowi, co go zatrzymalo.
#[test]
fn z_przerebla_na_krawedzi_da_sie_wyplynac() {
    for (x, free) in [(33.98e3, true), (32e3, false)] {
        let o = &ALL[order("mistrz")];
        let mut t = o.trial(&o.starter());
        t.x = x;
        t.submerge(60.0);
        t.orders.depth = 0.0;
        for _ in 0..1500 { t.step(1.0); if t.surfaced() { break } }
        assert!(t.gap.is_some(), "{x}: {} stuck {} push {} {:?}", t.depth, t.stuck, t.push, t.events);
        t.orders.speed = 9.0 * KNOT;
        for _ in 0..600 { t.step(1.0) }
        assert_eq!(t.x > x + 1000.0, free, "{x}: {}", t.x);
        assert_eq!(t.seen(Event::Edge), !free);
    }
}
/// Kto zaczyna od salwy, przez minute po niej ma zostac na miejscu: gra nie wysyla go do innego celu.
#[test]
fn po_salwie_przycisk_nie_psuje_spokoju() {
    let mut p = Play::new("osiem");
    p.t().submerge(30.0);
    p.set(30.0, 4.0);
    p.go(200.0, |_| false);
    p.t().salvo();
    assert!(p.go(900.0, |t| t.swing.shots == 8));
    p.go(20.0, |_| false);
    assert!(!p.goal(2).done() && p.goal(2).text().contains("utrzymaj"), "{:?}", p.goal(2));
    assert!(!p.has("Zejdź na 200 m") && !p.has("Wynurz się"));
    p.go(60.0, |_| false);
    assert!(p.goal(2).done() && p.has("Zejdź na 200 m"));
}
