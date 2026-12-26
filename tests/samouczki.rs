//! Kazdy samouczek da sie przejsc, klikajac tylko to, co wskazuje ramka, na duzym ekranie i na telefonie.
use glebia::{app::*, model::Project, screens::lesson, ui::*};

const DT: f32 = 1.0 / 30.0;
struct Hand { a: App, i: Input, size: [f32; 2] }
impl Hand {
    fn new(size: [f32; 2], dpi: f32) -> Hand {
        let mut a = App::new();
        a.dpi = dpi;
        a.real = false;
        Hand { a, i: Input { mouse: [-1.0; 2], ..Default::default() }, size }
    }
    fn frame(&mut self) { self.a.frame(&self.i, self.size[0], self.size[1], DT); self.i.settle() }
    fn find(&self, name: &str) -> Option<R> { self.a.marks.iter().find(|m| m.1.starts_with(name)).map(|m| m.0) }
    /// Klika w ulamek szerokosci przycisku; najpierw przewija panel, jezeli trzeba.
    fn click(&mut self, name: &str, part: f32) {
        for _ in 0..40 {
            let Some(r) = self.find(name) else { return };
            let y = r[1] + r[3] / 2.0;
            if y < self.size[1] - 130.0 { break }
            (self.i.mouse, self.i.wheel) = ([r[0] + r[2] / 2.0, self.size[1] * 0.8], -1.0);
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
    fn at(&self) -> Option<usize> { self.a.lesson.as_ref().map(|r| r.step) }
}

fn play(which: usize, size: [f32; 2], dpi: f32) {
    let mut h = Hand::new(size, dpi);
    let mine = Project::sixteen();
    h.a.open(mine.clone());
    h.a.go(Tab::Orders);
    h.frame();
    lesson::start(&mut h.a, which);
    let l = &lesson::ALL[which];
    for (n, step) in l.steps.iter().enumerate() {
        h.frame();
        assert_eq!(h.at(), Some(n), "{}: zgubiony krok", l.id);
        assert!(h.a.store().is_none(), "okret z samouczka nie moze nadpisac okretu gracza");
        let mut tries = 0;
        for f in 0..30 * 400 {
            if h.at() != Some(n) { break }
            // Karta z wynikiem: zwykly gracz ja zamyka.
            if h.a.trial.as_ref().is_some_and(|v| v.card.is_some()) && h.a.tab == Tab::Trial { h.click("Płyń dalej", 0.5); continue }
            if step.done.is_none() {
                // Karta wyniku mogla ja wlasnie zaslonic.
                let name = if n + 1 == l.steps.len() { "Gotowe" } else { "Dalej" };
                if h.find(name).is_some() { h.click(name, 0.5) } else { h.frame() }
            } else if step.done.is_some_and(|d| d(&h.a)) || f % 90 != 0 { h.frame() } else if let Some(name) = step.show.iter().find(|s| h.find(s).is_some()) {
                tries += 1;
                assert!(tries < 40, "{} krok {}: {name} nic nie daje", l.id, n + 1);
                // Suwaki: ulamek dajacy liczbe z tekstu, z marginesem 8 jednostek po bokach.
                let part = match (which, *name) {
                    (_, "Głębokość") => { let v = h.a.trial.as_ref().unwrap(); let deep = (v.t.sheet.crush * 1.15).min(v.t.sea.bottom); let k = ((if which == 1 { 155.0 } else { 60.0 }) / deep).sqrt() as f32; (8.0 + 183.0 * k) / 199.0 }
                    (_, "Grubość poszycia") => (8.0 + 239.0 * (22.2 - 12.0) / 68.0) / 255.0,
                    _ => 0.5,
                };
                h.click(name, part);
            } else { h.frame() }
        }
        assert_ne!(h.at(), Some(n), "{} krok {} nie konczy sie", l.id, n + 1);
        println!("{} krok {}: klikniec {tries}", l.id, n + 1);
    }
    h.frame();
    assert!(h.a.lesson.is_none() && h.a.learned[which] && h.a.tab == Tab::Orders);
    assert!(h.a.project == mine, "wraca okret gracza");
    assert_eq!(h.a.store_lessons().as_deref(), Some(l.id));
}
#[test] fn zanurzenie_na_duzym() { play(0, [1920.0, 1080.0], 1.0) }
#[test] fn projekt_na_duzym() { play(1, [1920.0, 1080.0], 1.0) }
#[test] fn strzal_na_duzym() { play(2, [1920.0, 1080.0], 1.0) }
#[test] fn zanurzenie_na_telefonie() { play(0, [780.0, 1688.0], 2.0) }
#[test] fn projekt_na_telefonie() { play(1, [780.0, 1688.0], 2.0) }
#[test] fn strzal_na_telefonie() { play(2, [780.0, 1688.0], 2.0) }

#[test]
fn przerwany_oddaje_okret() {
    let mut h = Hand::new([1920.0, 1080.0], 1.0);
    let mine = h.a.project.clone();
    lesson::start(&mut h.a, 0);
    h.frame();
    h.click("Zakończ", 0.5);
    assert!(h.a.lesson.is_none() && h.a.project == mine && !h.a.learned[0]);
}
#[test]
fn zgnieciony_okret_mozna_zaczac_od_nowa() {
    let mut h = Hand::new([1920.0, 1080.0], 1.0);
    lesson::start(&mut h.a, 0);
    h.frame();
    h.click("Dalej", 0.5);
    let v = h.a.trial.as_mut().unwrap();
    let deep = v.t.sheet.crush + 2.0;
    v.t.submerge(deep);
    v.aim_depth = deep;
    for _ in 0..90 { h.frame() }
    assert!(h.a.trial.as_ref().unwrap().t.crushed.is_some());
    assert_eq!(h.at(), Some(1));
    h.click("Od nowa", 0.5);
    h.frame();
    assert!(h.a.trial.as_ref().unwrap().t.crushed.is_none() && h.at() == Some(1));
}
#[test]
fn zapis_samouczkow() {
    let mut a = App::new();
    a.restore_lessons("strzal cos_nowego");
    assert_eq!(a.learned, [false, false, true]);
    assert!(a.store_lessons().is_none());
    a.learn(0);
    assert_eq!(a.store_lessons().as_deref(), Some("zanurzenie strzal"));
}
