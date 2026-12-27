//! Gracz, ktory klika tylko to, co podsuwa ekran, i slucha rad gry, zalicza kazde zadanie gotowym okretem.
use glebia::{app::*, model::{order::*, report::*, *}, ui::Input};

// Predkosc w czasie salwy, ktora poradzil raport.
thread_local! { static KNOTS: std::cell::Cell<Option<f64>> = const { std::cell::Cell::new(None) }; }
const SIZE: [f32; 2] = [1920.0, 1080.0];
struct Player { a: App, log: Vec<String>, slow: bool }
impl Player {
    fn frame(&mut self, i: &Input, dt: f32) { self.a.frame(i, SIZE[0], SIZE[1], dt); }
    fn find(&self, name: &str) -> Option<String> { self.a.marks.iter().map(|m| &m.1).find(|m| m.starts_with(name)).cloned() }
    fn click(&mut self, name: &str) {
        let r = self.a.marks.iter().find(|m| m.1 == name).unwrap().0;
        let mut i = Input { mouse: [r[0] + r[2] / 2.0, r[1] + r[3] / 2.0], left: true, pressed: true, ..Default::default() };
        self.log.push(format!("{:.0} s {name}", self.a.trial.as_ref().unwrap().t.time));
        self.frame(&i, 0.001);
        (i.left, i.pressed, i.released) = (false, false, true);
        self.frame(&i, 0.001);
        self.frame(&Input::default(), 0.001);
    }
    /// Zwykle klatki gry, bo ekran sam laduje makiety i konczy szasowanie.
    fn wait(&mut self, secs: f32) { for _ in 0..(secs * 10.0) as usize { self.frame(&Input::default(), 0.1) } }
    /// Predkosc z tresci celu albo z rady na ekranie.
    fn speed(&mut self, need: Need, steady: bool) {
        let t = &mut self.a.trial.as_mut().unwrap().t;
        let kn = match need {
            Need::Proof { knots, .. } => knots,
            Need::Passage { km, within, .. } => (km * 1e3 / within / KNOT).ceil(),
            Need::Crack { .. } if t.x < t.sea.strip[0] + 500.0 && t.sea.strip[0] > 0.0 => 9.0,
            Need::Volley { .. } | Need::Steady { .. } | Need::Aged { .. } if KNOTS.with(|k| k.get()).is_some() => KNOTS.with(|k| k.get()).unwrap(),
            Need::Volley { .. } if steady || t.sea.ice > 0.0 => 4.0,
            _ => 0.0,
        };
        // Ostrzezenie przy przycisku: prad przewroci rakiete.
        let shoot = matches!(need, Need::Range { .. } | Need::Pair { .. } | Need::Volley { .. } | Need::Aged { .. });
        if !shoot { self.slow = false }
        let kn = if shoot && t.v > 0.5 && t.warning().is_some_and(|w| w.contains("Zwolnij")) { (t.v / KNOT - 1.0).max(0.0) } else if kn > t.v / KNOT && self.slow { t.v / KNOT } else { kn };
        self.slow |= shoot && t.warning().is_some_and(|w| w.contains("Zwolnij"));
        t.orders.speed = (kn * KNOT).min(t.sheet.speed);
    }
}
fn play(id: &str) { sail(id, ALL.iter().find(|o| o.id == id).unwrap().starter()) }
fn sail(id: &str, boat: Project) {
    let i = ALL.iter().position(|o| o.id == id).unwrap();
    let o = &ALL[i];
    let mut p = Player { a: App::new(), log: vec![], slow: false };
    p.a.open(boat);
    p.a.take(Some(i));
    p.a.go(Tab::Trial);
    p.frame(&Input::default(), 0.001);
    let steady = o.goals.iter().any(|g| matches!(g.need, Need::Steady { .. }));
    for _ in 0..400 {
        let v = p.a.trial.as_ref().unwrap();
        let run = v.run.as_ref().unwrap();
        let Some(g) = run.goals.iter().position(|g| !g.done()) else { break };
        let need = o.goals[g].need;
        p.speed(need, steady);
        let t = &p.a.trial.as_ref().unwrap().t;
        assert!(t.crushed.is_none(), "{id}: okret stracony\n{}", p.log.join("\n"));
        let shoot = matches!(need, Need::Lift(_) | Need::Hops { .. } | Need::Exit { .. } | Need::Range { .. } | Need::Pair { .. } | Need::Deck { .. } | Need::Volley { .. } | Need::Aged { .. } | Need::Hole { .. });
        let (safe, slow, stuck, deep) = (t.warning().is_none(), (t.v - t.orders.speed).abs() < 0.3, t.stuck, t.orders.depth);
        let quick = p.find("Pokrywa na ").or(p.find("Zejdź na ")).or(p.find("Wynurz się")).filter(|q| !(q == "Wynurz się" && deep <= 0.0));
        // Przycisk bez celu proponuje cokolwiek, wiec gracz idzie za nim tylko wtedy, gdy zadanie ma jeszcze glebokosc do osiagniecia.
        let next = if stuck && p.find("Szasuj balast").is_some() { p.find("Szasuj balast") }
            else if p.find("Przewiń do celu").is_some() { p.find("Przewiń do celu") }
            else if matches!(need, Need::Voyage { .. }) && p.find("Rejs ").is_some() { p.find("Rejs ") }
            else if quick.is_some() && !matches!(need, Need::Passage { .. }) { quick }
            else if matches!(need, Need::Passage { .. }) && deep <= 0.0 { quick }
            else if !shoot && p.find("Przewiń rejs").is_some() { p.find("Przewiń rejs") }
            else if shoot && safe && slow { p.find("Cała salwa").or(p.find("Odpal ")) }
            else { None };
        match next { Some(n) => { p.click(&n); p.wait(2.0) } None => p.wait(10.0) }
    }
    let v = p.a.trial.as_ref().unwrap();
    let r = v.run.as_ref().unwrap();
    assert!(r.medals(&v.t).passed, "{id}: {:?}\n{}\n{}", r.goals, Report::of(&v.t, Some(r)).text(), p.log.join("\n"));
    println!("{id}: {} klikniec, {:.0} min\n  {}", p.log.len(), v.t.time / 60.0, p.log.join("\n  "));
}
#[test] fn zanurzenie() { play("zanurzenie") }
#[test] fn kiosk() { play("kiosk") }
#[test] fn korek() { play("korek") }
#[test] fn fala() { play("fala") }
#[test] fn cisza() { play("cisza") }
#[test] fn osiem() { play("osiem") }
#[test] fn rejs() { play("rejs") }
#[test] fn szesnascie() { play("szesnascie") }
#[test] fn lod() { play("lod") }
#[test] fn daleko() { play("daleko") }
#[test] fn olbrzym() { play("olbrzym") }
#[test] fn mistrz() { play("mistrz") }
/// Slaby okret w trudnym zadaniu: gra nie wysyla go na zgniecenie, tylko z powrotem do projektu.
#[test]
fn slaby_okret_wraca_do_projektu() {
    let mut p = Player { a: App::new(), log: vec![], slow: false };
    p.a.open(Project::first());
    p.a.take(Some(ALL.iter().position(|o| o.id == "daleko").unwrap()));
    p.a.go(Tab::Trial);
    p.wait(0.5);
    assert!(p.find("Zejdź na").is_none());
    p.click("Popraw okręt");
    assert!(p.a.tab == Tab::Design);
}
/// Stukniecie w wymaganie otwiera ekran, na ktorym da sie je poprawic.
#[test]
fn wymaganie_prowadzi_do_suwaka() {
    let mut p = Player { a: App::new(), log: vec![], slow: false };
    p.a.open(Project::first());
    p.a.take(Some(ALL.iter().position(|o| o.id == "daleko").unwrap()));
    let tap = |p: &mut Player, name: &str| {
        let r = p.a.marks.iter().find(|m| m.1 == name).unwrap_or_else(|| panic!("brak {name}")).0;
        let mut i = Input { mouse: [r[0] + r[2] / 2.0, r[1] + r[3] / 2.0], left: true, pressed: true, ..Default::default() };
        p.frame(&i, 0.001);
        (i.left, i.pressed, i.released) = (false, false, true);
        p.frame(&i, 0.001);
        p.frame(&Input::default(), 0.001);
    };
    p.a.go(Tab::Design);
    p.wait(0.2);
    tap(&mut p, "Rakiety");
    assert!(p.a.tab == Tab::Design && p.find("Kolumny").is_some());
    tap(&mut p, "Zasięg");
    assert!(p.a.tab == Tab::Rocket && p.find("Długość paliwa").is_some());
    tap(&mut p, "Koszt");
    assert!(p.a.tab == Tab::Design && p.find("Moc cieplna").is_some());
}
/// Podpowiedz o olowiu pojawia sie dokladnie wtedy, gdy olow naprawde wyrownuje okret.
#[test]
fn olow_podpowiadany_gdy_pomoze() {
    let (mut yes, mut no) = (0, 0);
    for start in [Project::first(), Project::under(), Project::sixteen()] {
        assert!(!start.sheet().uneven(&start));
        for length in [-15.0, -5.0, 5.0, 20.0] { for plate in [0.0, 0.008, 0.03] {
            let mut p = start.clone();
            p.boat.hull.length += length;
            p.boat.hull.plate += plate;
            let hint = p.sheet().uneven(&p);
            let mut q = p.clone();
            assert_eq!(hint, q.balance().is_ok(), "{length} m, {plate} m");
            if hint { yes += 1; assert!(!q.sheet().uneven(&q)) } else { no += 1 }
        } }
    }
    println!("pomoze {yes}, nie pomoze {no}");
    assert!(yes > 5 && no > 5);
}
/// Budowniczy zaczyna od pierwszego okretu i robi tylko to, o co prosza uwagi i zolte wiersze w projekcie.
fn build(o: &Order) -> (Project, Vec<String>) {
    let mut p = Project::first();
    let mut log = vec![];
    let _ = p.balance();
    for _ in 0..400 {
        let s = p.sheet();
        let w = o.wants(&p, &s);
        let miss = w.iter().find(|w| !w.ok && (w.name != "Koszt" || s.free >= 2.0));
        let tip = miss.and_then(|w| o.tip(w, &p, &s)).unwrap_or_default();
        let note = s.notes.iter().find(|n| n.block).or(s.notes.iter().find(|_| miss.is_none()));
        let what = note.map(|n| n.text.clone()).or(miss.map(|w| w.name.to_string()));
        let Some(what) = what else { break };
        let tag: String = what.chars().take(16).collect();
        if log.last() != Some(&tag) { log.push(tag) }
        let need = o.goals.iter().find_map(|g| match g.need { Need::Volley { count, .. } | Need::Deck { count, .. } | Need::Aged { count, .. } | Need::Hole { count, .. } => Some(count as u32), Need::Pair { .. } => Some(2), _ => None }).unwrap_or(1);
        let load = o.goals.iter().find_map(|g| if let Need::Deck { payload, .. } = g.need { Some(payload) } else { None }).unwrap_or(500.0);
        if what.starts_with("Przedziały") { p.boat.hull.length = (p.boat.hull.length - s.free + 1.0).ceil() }
        else if what == "Rakiety" { for q in &mut p.boat.sections { if let SectionKind::Tubes { columns, rows, .. } = &mut q.kind { (*rows, *columns) = if need > 10 { (2, need.div_ceil(2)) } else { (1, need) } } } p.salvo.order = (0..need as usize).collect() }
        else if what == "Wyrzut" { for q in &mut p.boat.sections { if let SectionKind::Tubes { tube, .. } = &mut q.kind { if tube.launch != Launch::Lift && w.iter().any(|w| w.value.contains("za słaby")) { if tube.pressure < 900.0 || tube.launch == Launch::Gas { tube.pressure += 50.0 } else { tube.launch = Launch::Gas } } else { tube.launch = if tube.launch == Launch::Lift { Launch::Air } else { Launch::Lift } } } } }
        else if what.starts_with("Bez ") { p.boat.hull.plate += 0.002; if p.boat.hull.plate > 0.034 { if p.boat.hull.steel == Steel::A { p.boat.hull.steel = Steel::B; p.boat.hull.plate = 0.02 } else if p.boat.hull.steel == Steel::B { p.boat.hull.steel = Steel::C; p.boat.hull.plate = 0.022 } } }
        else if what == "Koszt" || tip.starts_with("Skróć") { p.boat.hull.length -= s.free.floor() }
        else if what == "Zasięg" && tip.starts_with("Z paliwem") { let f = [Fuel::Liquid1, Fuel::Liquid2, Fuel::Solid1, Fuel::Solid2, Fuel::Solid3].into_iter().rev().find(|f| tip.contains(&format!("{} ", f.name()))).unwrap(); for q in &mut p.rocket.stages { q.fuel = f } }
        else if what == "Zasięg" && tip.starts_with("Z kolejnym") { let l = *p.rocket.stages.last().unwrap(); p.rocket.stages.push(Stage { length: l.length / 2.0, ..l }) }
        else if what == "Zasięg" { let n = p.rocket.stages.len(); let q = p.rocket.stages.iter_mut().min_by(|a, b| a.length.total_cmp(&b.length)).unwrap(); if q.length < 4.5 { q.length += 0.5 } else if n < 3 { let l = p.rocket.stages[0]; p.rocket.stages.push(Stage { length: 1.5, ..l }) } else { p.rocket.diameter += 0.1; if p.rocket.diameter > 2.4 { break } } }
        else if what == "Ładunek" { p.rocket.payload = load }
        else if what == "Prędkość" || what == "Słychać z" { let quiet = what == "Słychać z"; for q in &mut p.boat.sections { match &mut q.kind { SectionKind::Reactor { kind, heat } => if quiet { *kind = Grade::Quiet } else { *heat += 10.0 }, SectionKind::Engine { kind } if quiet => *kind = Grade::Quiet, _ => {} } } if quiet && log.iter().filter(|l| *l == "Słychać z").count() > 6 { break } }
        else if what == "Kiosk do lodu" { p.boat.sail_ice = true }
        else if what.starts_with("Sprawne") { for q in &mut p.rocket.stages { q.fuel = Fuel::Solid1 } }
        else if what.starts_with("Każdy strzał") { for q in &mut p.boat.bilge { if let DeviceKind::Compensation { pump, .. } = &mut q.kind { *pump += 0.05 } } }
        else if what.contains("Poszerz") { p.boat.hull.diameter += 0.5 }
        else if what.starts_with("Silnik") { for q in &mut p.rocket.stages { q.burn -= 2.0 } }
        else if what.starts_with("Wyrzut za") { for q in &mut p.boat.sections { if let SectionKind::Tubes { tube, .. } = &mut q.kind { tube.pressure -= 25.0 } } }
        else if what.starts_with("Powietrz") || what.starts_with("Z próbnej") { for q in &mut p.boat.bilge { if let DeviceKind::Air { volume } = &mut q.kind { *volume += 5.0 } } }
        else if what.starts_with("Po salwie") { for q in &mut p.boat.bilge { if let DeviceKind::Compensation { volume, .. } = &mut q.kind { *volume += 20.0 } } }
        else if p.balance().is_err() { p.boat.hull.length += 2.0 }
    }
    (p, log)
}
/// Plynie, a gdy raport radzi inna predkosc albo wieksze butle, probuje jeszcze raz. Oddaje liczbe podejsc.
fn obey(id: &str, p: &Project) -> usize {
    KNOTS.with(|k| k.set(None));
    let mut p = p.clone();
    for n in 1..7 {
        let q = p.clone();
        let Err(e) = std::panic::catch_unwind(move || sail(id, q)) else { return n };
        let why = e.downcast_ref::<String>().cloned().unwrap_or_default();
        if why.contains("owiększ") && why.contains("butl") {
            for q in &mut p.boat.bilge { if let DeviceKind::Air { volume } = &mut q.kind { *volume = (*volume * 2.5).min(80.0) } }
            p.balance().unwrap();
            continue;
        }
        let old = KNOTS.with(|k| k.get());
        let new = if why.contains("Płyń 4 w.") { 4.0 } else if why.contains("Płyń o 2 w. szybciej") { old.unwrap_or(4.0) + 2.0 } else { panic!("{why}") };
        assert!(old != Some(new), "rada nie pomogla: {why}");
        KNOTS.with(|k| k.set(Some(new)));
    }
    panic!("{id}: szesc podejsc to za malo")
}
#[test]
fn budowa_z_samych_podpowiedzi() {
    std::thread::scope(|sc| for o in &ALL { sc.spawn(move || {
        let (p, log) = build(o);
        let s = p.sheet();
        assert!(s.notes.is_empty() && o.wants(&p, &s).iter().all(|w| w.ok), "{}: {log:?}", o.id);
        println!("{}: {:.0} z {:.0} mln, podejsc {}", o.id, s.price, o.budget, obey(o.id, &p));
    }); });
}
