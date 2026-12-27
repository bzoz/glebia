//! Niespodzianki: kazdy gotowiec da sie uratowac, a ten sam przeciek jeden okret znosi, a drugi nie.
use glebia::{app::*, model::{order::*, report::*, trial::*, *}, ui::Input};

fn order(id: &str) -> &'static Order { ALL.iter().find(|o| o.id == id).unwrap() }
/// Awaria na tej glebokosci i predkosci [wezly]; po 8 s gracz robi `act`.
fn hit(id: &str, q: Trouble, depth: f64, knots: f64, act: fn(&mut Orders)) -> Trial {
    let mut t = order(id).trial(&order(id).starter());
    t.submerge(depth);
    (t.orders.speed, t.v) = (knots * KNOT, knots * KNOT);
    for _ in 0..500 { t.step(0.02) }
    t.strike(q);
    for i in 0..400 * 50 {
        if i == 400 { act(&mut t.orders) }
        if t.surfaced() { t.orders.blow = false }
        t.step(0.02);
    }
    t
}
fn blow(o: &mut Orders) { (o.depth, o.blow) = (0.0, true) }

#[test]
fn kazdy_gotowiec_da_sie_uratowac() {
    for o in ALL.iter().filter(|o| o.rough()) {
        let s = o.starter().sheet();
        for q in (0..s.rooms.len()).map(Trouble::Breach).chain([Trouble::Planes]) { for depth in [35.0, 0.59 * s.crush] { for v in [0.0, 20.0] {
            let t = hit(o.id, q, depth, v, blow);
            assert!(t.crushed.is_none() && t.surfaced() && t.trouble.is_none() && !t.seen(Event::Leak(0)), "{} {q:?} {depth:.0} m {v} w.: {:.0} m", o.id, t.depth);
        } } }
    }
}
#[test]
fn rozne_okrety_potrzebuja_innego_ruchu() {
    // Mocna pompa trzyma glebokosc, slaba nie, a im glebiej, tym gorzej.
    let stay = |_: &mut Orders| ();
    let (big, small) = (hit("szesnascie", Trouble::Breach(0), 100.0, 5.0, stay), hit("osiem", Trouble::Breach(0), 100.0, 5.0, stay));
    assert!(big.deepest < 103.0 && small.deepest > 200.0, "{} {}", big.deepest, small.deepest);
    assert!(hit("osiem", Trouble::Breach(0), 35.0, 5.0, stay).deepest < 38.0);
    let lost = hit("osiem", Trouble::Breach(0), 200.0, 5.0, stay);
    let r = Report::of(&lost, None);
    assert!(lost.crushed.is_some() && r.cause == Cause::Sunk && r.why.contains("Przeciek"), "{}", r.text());
}
#[test]
fn przy_zacietych_sterach_pomaga_zwolnienie() {
    let (go, stop) = (hit("osiem", Trouble::Planes, 100.0, 20.0, |_| ()), hit("osiem", Trouble::Planes, 100.0, 20.0, |o| o.speed = 0.0));
    assert!(go.deepest > stop.deepest + 20.0 && stop.crushed.is_none(), "{} {}", go.deepest, stop.deepest);
}
#[test]
fn awaria_przychodzi_dopiero_po_medalu() {
    let i = ALL.iter().position(|o| o.id == "osiem").unwrap();
    let mut a = App::new();
    a.open(ALL[i].starter());
    a.take(Some(i));
    a.go(Tab::Trial);
    assert!(a.trial.as_ref().unwrap().t.due.is_none());
    a.progress = Progress::read(r#"{"version":1,"marks":[{"id":"osiem","medals":{"passed":true}}]}"#);
    let mut kinds = vec![];
    for _ in 0..2 {
        a.trial = None;
        a.go(Tab::Trial);
        let t = &mut a.trial.as_mut().unwrap().t;
        kinds.push(std::mem::discriminant(&t.due.unwrap().0));
        // Ten sam numer daje to samo, a na powierzchni nic sie nie dzieje.
        let mut same = t.clone();
        same.plot(a.tries);
        assert_eq!(same.due, t.due);
        for _ in 0..200 { t.step(1.0) }
        assert!(t.trouble.is_none() && t.due.is_some());
        t.submerge(40.0);
        for _ in 0..100 { t.step(1.0) }
        assert!(t.events.iter().any(|e| matches!(e.1, Event::Trouble(_))) && t.due.is_none());
        a.frame(&Input::default(), 1920.0, 1080.0, 0.03);
    }
    assert!(kinds[0] != kinds[1]);
}
