//! Gra: ekrany i to, co je laczy.

use crate::paint::{Frame, Paint, Press, Weight::*};
use crate::ui::*;

pub struct App {
    pub paint: Paint,
    pub time: f32,
    pub held: Option<u32>,
    pub marks: Vec<(R, String)>,
}
impl Default for App {
    fn default() -> Self { Self::new() }
}
impl App {
    pub fn new() -> Self { App { paint: Paint::new(), time: 0.0, held: None, marks: vec![] } }
    /// Cala klatka: ruch, swiat i interfejs.
    pub fn draw(&mut self, press: &mut Press, input: &Input, w: u32, h: u32, dt: f32, out: &wgpu::TextureView) {
        let f = self.frame(input, w as f32, h as f32, dt);
        press.draw(&mut self.paint, &f, out, false);
    }
    /// Polecenia nagrywarki i testow.
    pub fn command(&mut self, name: &str, _rest: &str) { panic!("nieznane polecenie {name}") }
    pub fn frame(&mut self, input: &Input, w: f32, h: f32, dt: f32) -> Frame {
        self.time += dt;
        self.paint.shapes.clear();
        if !input.left { self.held = None }
        let s = (h / 1080.0).min(w / 1920.0).max(0.5);
        let mut u = Ui { p: &mut self.paint, i: input, s, held: &mut self.held, busy: false, marks: vec![] };
        u.p.rect(0.0, 0.0, w, h, 0.0, BACK);
        u.text(24.0 * s, 34.0 * s, "Głębina", 21.0, Bold, TEXT);
        self.marks = u.marks;
        Frame { screen: [w, h], zoom: 1.0, time: self.time, white: 1.0, ..Default::default() }
    }
}
