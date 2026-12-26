//! Prosty okret i rakieta do prob: ksztalt zamieniany na maske oczek.
#![allow(dead_code)]
use silnik::*;

/// Okret 104 x 13 m: gruby kadlub, grodzie, zbiornik balastowy pod spodem otwarty od dolu, wyrzutnie w srodku.
#[derive(Clone, Copy)]
pub struct Boat {
    /// Srodek kadluba [m] i pochylenie [rad].
    pub at: [f32; 2],
    pub tilt: f32,
    pub v: [f32; 2],
    /// Dziura w dnie dziobowego przedzialu i odpowietrznik na gorze.
    pub hole: bool,
    pub vent: bool,
    /// Otwarta pokrywa wyrzutni (numer) i zniszczony przedzial rufowy.
    pub lid: Option<usize>,
    pub crushed: bool,
}
pub const TUBES: [f32; 4] = [-9.0, -3.0, 3.0, 9.0];
pub const TUBE: f32 = 1.5;
impl Boat {
    pub fn new(at: [f32; 2]) -> Self {
        Boat { at, tilt: 0.0, v: [0.0; 2], hole: false, vent: false, lid: None, crushed: false }
    }
    pub fn local(&self, p: [f32; 2]) -> [f32; 2] {
        let (s, c) = self.tilt.sin_cos();
        let d = [p[0] - self.at[0], p[1] - self.at[1]];
        [d[0] * c + d[1] * s, -d[0] * s + d[1] * c]
    }
    /// Odleglosc od obrysu kadluba, ujemna w srodku.
    pub fn hull(p: [f32; 2]) -> f32 {
        let x = p[0].abs() - 45.5;
        let r = 6.5;
        if x <= 0.0 { p[1].abs() - r } else { x.hypot(p[1]) - r }
    }
    pub fn material(&self, p: [f32; 2]) -> i16 {
        let d = Self::hull(p);
        let (x, y) = (p[0], p[1]);
        // Wyrzutnie wystaja garbem ponad kadlub.
        let hump = x.abs() < 13.0 && y < 0.0 && y > -8.5;
        for (i, t) in TUBES.iter().enumerate() {
            let e = (x - t).abs();
            if e < TUBE + 0.55 && y > -8.5 && y < 5.0 {
                if e >= TUBE {
                    return STEEL;
                }
                if y > 4.45 {
                    return STEEL;
                }
                if y < -7.95 {
                    return if self.lid == Some(i) { OPEN } else { STEEL };
                }
                return if self.lid == Some(i) { OPEN } else { INTERIOR };
            }
        }
        if hump && d > -0.6 {
            return if y < -7.95 || x.abs() > 12.4 { STEEL } else { FRAME };
        }
        // Kiosk.
        if (18.0..26.0).contains(&x) && (-12.5..-6.0).contains(&y) {
            return if x < 18.6 || x > 25.4 || y < -11.9 { STEEL } else if d < -0.6 { INTERIOR } else { FRAME };
        }
        if d > 0.0 {
            // Ster rufowy.
            if (-52.0..-46.0).contains(&x) && y.abs() < 9.0 && x + 52.0 > (y.abs() - 6.0) * 1.2 {
                return STEEL;
            }
            return OPEN;
        }
        if self.crushed && (-44.0..-16.0).contains(&x) {
            return OPEN;
        }
        if d > -0.6 {
            if self.hole && (34.0..36.5).contains(&x) && y > 0.0 {
                return OPEN;
            }
            if self.vent && (41.0..42.0).contains(&x) && y < 0.0 {
                return OPEN;
            }
            // Zbiornik balastowy: od dolu otwory.
            if y > 5.0 && ((-32.0..-30.5).contains(&x) || (-24.0..-22.5).contains(&x)) {
                return OPEN;
            }
            return STEEL;
        }
        for b in [-44.0, -35.0, -16.0, 16.0, 29.0, 44.5] {
            if (x - b).abs() < 0.3 {
                return STEEL;
            }
        }
        // Przedzial balastowy x -35..-16: caly na wode, poklad nad nim.
        if (-35.0..-16.0).contains(&x) {
            if (y + 1.0).abs() < 0.3 {
                return STEEL;
            }
            if y > -1.0 {
                return OPEN;
            }
        }
        // Poklad na dziobie, z zejsciem.
        if (29.3..44.0).contains(&x) && (y - 0.8).abs() < 0.26 && !(39.5..41.5).contains(&x) {
            return FRAME;
        }
        if (-13.0..13.0).contains(&x) && y > 4.8 && y < 5.3 {
            return FRAME;
        }
        INTERIOR
    }
}

/// Rakieta 2 x 9 m z zaostrzonym nosem, srodek w `at`.
#[derive(Clone, Copy)]
pub struct Rocket {
    pub at: [f32; 2],
    pub v: [f32; 2],
    pub tilt: f32,
}
impl Rocket {
    pub fn has(&self, p: [f32; 2]) -> bool {
        let (s, c) = self.tilt.sin_cos();
        let d = [p[0] - self.at[0], p[1] - self.at[1]];
        let (x, y) = (d[0] * c + d[1] * s, -d[0] * s + d[1] * c);
        if y > 4.5 || y < -4.5 {
            return false;
        }
        let half = if y < -2.0 { 1.1 * ((y + 4.5) / 2.5).max(0.0).sqrt() } else { 1.1 };
        x.abs() < half
    }
}

pub fn raster(size: Size, boat: Option<&Boat>, rocket: Option<&Rocket>, rock: Option<f32>) -> Vec<Solid> {
    let c = size.cell;
    let mut out = vec![Solid::default(); (size.w * size.h) as usize];
    for (i, s) in out.iter_mut().enumerate() {
        let p = [((i as u32 % size.w) as f32 + 0.5) * c, ((i as u32 / size.w) as f32 + 0.5) * c];
        if let Some(r) = rocket {
            if (p[0] - r.at[0]).abs() < 6.0 && (p[1] - r.at[1]).abs() < 6.0 && r.has(p) {
                *s = Solid::new(ROCKET, 1, r.v);
                continue;
            }
        }
        if let Some(b) = boat {
            let q = b.local(p);
            if q[0].abs() < 56.0 && q[1].abs() < 14.0 {
                let m = b.material(q);
                if m != OPEN {
                    *s = Solid::new(m, 0, b.v);
                    continue;
                }
            }
        }
        if let Some(y) = rock {
            let k = (p[0] * 0.09).sin() * 2.0 + (p[0] * 0.23 + 1.0).sin() * 0.8;
            if p[1] > y + k {
                *s = Solid::new(ROCK, 15, [0.0; 2]);
            }
        }
    }
    out
}

/// Woda wszedzie, gdzie OPEN lezy pod lustrem.
pub fn sea(size: Size, solids: &[Solid], level: f32) -> Vec<u8> {
    solids
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let y = ((i as u32 / size.w) as f32 + 0.5) * size.cell;
            if s.material == OPEN && y > level { 255 } else { 0 }
        })
        .collect()
}
