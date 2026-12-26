//! Gra: ekrany i to, co je laczy.

use crate::model::{boat::{Owner, Sheet}, *};
use crate::paint::{alpha, Frame, Paint, Press, Weight::*};
use crate::screens::{design, rocket, trial};
use crate::shape::Shape;
use crate::ui::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tab { Design, Rocket, Trial }

pub struct App {
    paint: Option<Paint>,
    pub time: f32,
    pub held: Option<u32>,
    pub marks: Vec<(R, String)>,
    pub tab: Tab,
    pub project: Project,
    pub sheet: Sheet,
    pub shape: Shape,
    /// Stan projektu przed ostatnia zmiana.
    settled: Project,
    undo: Vec<Project>,
    redo: Vec<Project>,
    pub design: design::State,
    pub trial: Option<trial::View>,
    /// Krotki komunikat i ile jeszcze ma byc widoczny.
    pub toast: Option<(String, f32)>,
}
impl Default for App {
    fn default() -> Self { Self::new() }
}
impl App {
    pub fn new() -> Self {
        let project = Project::under();
        let sheet = project.sheet();
        App {
            paint: Some(Paint::new()), time: 0.0, held: None, marks: vec![], tab: Tab::Design,
            shape: Shape::of(&project, &sheet), sheet, settled: project.clone(), project, undo: vec![], redo: vec![],
            design: Default::default(), trial: None, toast: None,
        }
    }
    pub fn open(&mut self, p: Project) { self.undo.push(self.settled.clone()); self.project = p; self.settled = self.project.clone(); self.refresh(); self.design.chosen = None }
    pub fn refresh(&mut self) { self.sheet = self.project.sheet(); self.shape = Shape::of(&self.project, &self.sheet) }
    pub fn say(&mut self, t: impl Into<String>) { self.toast = Some((t.into(), 5.0)) }
    fn swap(&mut self, back: bool) {
        let (from, to) = if back { (&mut self.undo, &mut self.redo) } else { (&mut self.redo, &mut self.undo) };
        let Some(p) = from.pop() else { return };
        to.push(std::mem::replace(&mut self.project, p));
        self.settled = self.project.clone();
        self.refresh();
    }

    /// Cala klatka: ruch, swiat i interfejs.
    pub fn draw(&mut self, press: &mut Press, input: &Input, w: u32, h: u32, dt: f32, out: &wgpu::TextureView) {
        let f = self.frame(input, w as f32, h as f32, dt);
        press.draw(self.paint.as_mut().unwrap(), &f, out, false);
    }
    /// Polecenia nagrywarki i testow.
    pub fn command(&mut self, name: &str, rest: &str) {
        match name {
            "gotowiec" => self.open(match rest { "pierwszy" => Project::first(), "fala" => Project::under(), _ => Project::sixteen() }),
            "wybierz" => self.design.chosen = self.sheet.parts.iter().find(|p| p.name == rest).map(|p| p.owner),
            // Sama proba bez rysowania, tyle sekund.
            "skok" => { let v = self.trial.as_mut().expect("proba"); v.t.orders.depth = v.aim_depth; for _ in 0..(rest.parse::<f32>().unwrap() * 50.0) as u32 { v.t.step(0.02) } }
            _ => panic!("nieznane polecenie {name}"),
        }
    }

    pub fn frame(&mut self, input: &Input, w: f32, h: f32, dt: f32) -> Frame {
        self.time += dt;

        if !input.left { self.held = None }
        let s = (h / 1080.0).min(w / 1920.0).max(0.5);
        if input.ctrl && input.key(Key::Z) { self.swap(!input.shift) }
        if input.ctrl && input.key(Key::Y) { self.swap(false) }
        // Ekran wypozycza czcionke i trzymany suwak na czas klatki.
        let mut paint = self.paint.take().unwrap();
        paint.shapes.clear();
        let mut held = self.held;
        let l = if self.tab == Tab::Trial { NIGHT } else { SHEET };
        let mut u = Ui { p: &mut paint, i: input, s, l, held: &mut held, busy: false, marks: vec![] };
        match self.tab {
            Tab::Design => design::show(self, &mut u, w, h),
            Tab::Rocket => rocket::show(self, &mut u, w, h),
            Tab::Trial => trial::show(self, &mut u, w, h, dt),
        }
        self.bar(&mut u, w);
        if let Some((t, left)) = &mut self.toast {
            *left -= dt;
            let k = left.min(1.0).max(0.0);
            let wide = u.p.width(t, 15.0 * s, Medium) + 36.0 * s;
            let r = [(w - wide) / 2.0, h - 92.0 * s, wide, 38.0 * s];
            u.p.rect(r[0], r[1], r[2], r[3], 9.0 * s, alpha(ACCENT, k));
            u.p.center(w / 2.0, r[1] + 24.5 * s, t, 15.0 * s, Medium, alpha(INK, k));
            if *left <= 0.0 { self.toast = None }
        }
        self.marks = u.marks;
        self.paint = Some(paint);
        self.held = held;
        if self.held.is_none() && !input.left && self.project != self.settled {
            self.undo.push(std::mem::replace(&mut self.settled, self.project.clone()));
            self.redo.clear();
        }
        Frame { screen: [w, h], zoom: 1.0, time: self.time, white: 1.0, ..Default::default() }
    }

    fn bar(&mut self, u: &mut Ui, w: f32) {
        let s = u.s;
        u.panel_flat([0.0, 0.0, w, 54.0 * s]);
        let x = u.text(24.0 * s, 35.0 * s, "Głębina", 21.0, Bold, u.l.text);
        let name = self.project.name.clone();
        u.text(x + 17.0 * s, 35.0 * s, &name, 16.0, Regular, u.l.sub);
        let tabs = [(Tab::Design, "Projekt"), (Tab::Rocket, "Rakieta"), (Tab::Trial, "Próba")];
        let (tw, th) = (110.0 * s, 33.0 * s);
        let x0 = (w - tw * tabs.len() as f32) / 2.0;
        u.p.rect(x0, 11.0 * s, tw * tabs.len() as f32, th, th / 2.0, u.l.deep);
        for (i, (t, n)) in tabs.into_iter().enumerate() {
            let r = [x0 + tw * i as f32, 11.0 * s, tw, th];
            let on = self.tab == t;
            if on { u.p.rect(r[0], r[1], r[2], r[3], th / 2.0, ACCENT) } else if u.over(r) { u.p.rect(r[0], r[1], r[2], r[3], th / 2.0, u.l.edge) }
            u.p.center(r[0] + tw / 2.0, r[1] + 22.0 * s, n, 15.5 * s, Medium, if on { INK } else { u.l.text });
            if u.hit(r, n) && !on { self.go(t) }
        }
    }
    pub fn go(&mut self, t: Tab) {
        if t == Tab::Trial {
            if self.sheet.blocked() {
                let why = self.sheet.notes.iter().find(|n| n.block).unwrap().text.clone();
                return self.say(why);
            }
            if self.trial.as_ref().is_none_or(|v| v.t.project != self.project) { self.trial = Some(trial::View::new(&self.project)) }
        }
        self.tab = t;
    }
    pub fn pick(&mut self, o: Option<Owner>) { self.design.chosen = o }
}
