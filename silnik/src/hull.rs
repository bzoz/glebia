//! Kadlub, ktory woda oplywa bokiem: co jest morzem, a co jego srodkiem, i ktore oczka wlasnie za soba zostawil.

use crate::api::*;

/// Najwieksza szerokosc rury, wlazu albo dziury [m]; szersza szczelina miedzy scianami to juz morze.
const NARROW: f32 = 4.0;

#[derive(Default)]
pub struct Hull {
    /// Numer ciala i ulamek jego predkosci, ktory czuje woda.
    pub flow: Option<(i16, f32)>,
    /// Oczka kadluba: teraz i przed ostatnim ruchem.
    now: Vec<bool>,
    was: Vec<bool>,
    above: Vec<bool>,
    /// Prostokat kadluba w oczkach: x0, y0, x1, y1 (bez konca).
    pub rect: [i32; 4],
    /// Najwieksza predkosc scian [cm/s] w poziomie i w pionie.
    pub pace: [i32; 2],
}

impl Hull {
    fn mine(&self, s: &Solid) -> bool {
        s.material == INTERIOR || s.material > 0 && s.material != ROCK && Some(s.body) == self.flow.map(|f| f.0)
    }
    /// Zapomina poprzednie miejsce.
    pub fn rest(&mut self) {
        self.was.clone_from(&self.now);
    }
    /// Znaczy w masce wolne oczka zamkniete w kadlubie: maja `body` 1, morze 0.
    pub fn mark(&mut self, mask: &mut [Solid], size: Size) {
        let (w, h) = (size.w as usize, size.h as usize);
        let first = self.now.is_empty();
        self.now.clear();
        self.now.resize(w * h, false);
        let mut r = [w, h, 0, 0];
        self.pace = [0; 2];
        for y in 0..h {
            for x in 0..w {
                let s = mask[y * w + x];
                if self.mine(&s) {
                    self.now[y * w + x] = true;
                    r = [r[0].min(x), r[1].min(y), r[2].max(x + 1), r[3].max(y + 1)];
                    self.pace = [self.pace[0].max((s.vx as i32).abs()), self.pace[1].max((s.vy as i32).abs())];
                } else if s.material <= 0 {
                    mask[y * w + x].body = 0;
                }
            }
        }
        self.rect = if r[2] == 0 { [0; 4] } else { r.map(|v| v as i32) };
        if first {
            self.rest();
        }
        let [x0, y0, x1, y1] = r;
        if x1 == 0 {
            return;
        }
        // Czy w kolumnie jest cos wyzej, potem od dolu: czy jest cos nizej.
        let wide = x1 - x0;
        self.above.clear();
        self.above.resize(wide * (y1 - y0), false);
        for y in y0 + 1..y1 {
            for x in 0..wide {
                self.above[(y - y0) * wide + x] = self.above[(y - 1 - y0) * wide + x] || self.now[(y - 1) * w + x0 + x];
            }
        }
        let gap = (NARROW / size.cell) as usize;
        let mut below = vec![false; wide];
        for y in (y0..y1).rev() {
            let row = &self.now[y * w + x0..y * w + x1];
            let mut x = 0;
            let mut left = None;
            while x < wide {
                if row[x] {
                    below[x] = true;
                    left = Some(x);
                    if mask[y * w + x0 + x].material <= 0 {
                        mask[y * w + x0 + x].body = 1;
                    }
                    x += 1;
                    continue;
                }
                let end = (x..wide).find(|i| row[*i]);
                let (last, between) = (end.unwrap_or(wide), left.is_some() && end.is_some());
                for i in x..last {
                    let roof = self.above[(y - y0) * wide + i];
                    let s = &mut mask[y * w + x0 + i];
                    if s.material == OPEN && (roof && below[i] || between && (roof || last - x <= gap)) {
                        s.body = 1;
                    }
                }
                x = last;
            }
        }
    }
    /// Oczka, z ktorych kadlub wyszedl do morza, przesuniete razem z oknem o `shift`. `sea`: poziom lustra w kolumnie.
    pub fn left(&mut self, mask: &[Solid], size: Size, shift: [i32; 2], sea: impl Fn(i32) -> f32, out: &mut Vec<i32>) {
        out.clear();
        let (w, h) = (size.w as i32, size.h as i32);
        let [x0, y0, x1, y1] = self.rect;
        if self.pace != [0; 2] && x1 > 0 {
            let on = |x: i32, y: i32| x >= 0 && y >= 0 && x < w && y < h && self.now[(y * w + x) as usize];
            const FAR: i32 = 6;
            for x in (x0 - FAR).max(0)..(x1 + FAR).min(w) {
                let top = sea(x);
                for y in (y0 - FAR).max(0).max(top.ceil() as i32)..(y1 + FAR).min(h) {
                    let (ox, oy) = (x + shift[0], y + shift[1]);
                    let i = (y * w + x) as usize;
                    if ox < 0 || oy < 0 || ox >= w || oy >= h || !self.was[(oy * w + ox) as usize] || mask[i].material != OPEN || mask[i].body != 0 {
                        continue;
                    }
                    // Tylko to, co zostawil ruch: kadlub jest tuz obok. Wyrwy w burcie zalewa zwykla woda.
                    if (1..=3).any(|k| on(x - k, y) || on(x + k, y) || on(x, y - k) || on(x, y + k)) {
                        out.push(x | y << 16);
                    }
                }
            }
            // Zeby niepelna runda dokladania rozeszla sie rowno.
            let mut dice = 0x2545_F491u32 ^ out.len() as u32;
            for i in (1..out.len()).rev() {
                dice ^= dice << 13;
                dice ^= dice >> 17;
                dice ^= dice << 5;
                out.swap(i, dice as usize % (i + 1));
            }
        }
        self.rest();
    }
}
