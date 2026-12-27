//! Oplyw kadluba bokiem: okret 60 x 8 m wynurza sie, zanurza i plynie, a morze ma zostac morzem.
mod wspolne;
use silnik::*;
use wspolne::*;

const DT: f32 = 1.0 / 60.0;
const LEVEL: f32 = 45.0;
const HALF: [f32; 2] = [30.0, 4.0];

/// Kadlub o zaokraglonych koncach, suchy w srodku, sciana na dwa oczka.
fn hull(s: Size, at: [f32; 2], v: [f32; 2], tilt: f32, turn: f32) -> Vec<Solid> {
    let wall = (2.0 * s.cell).max(0.5);
    (0..s.w * s.h)
        .map(|i| {
            let p = [(i % s.w) as f32 + 0.5, (i / s.w) as f32 + 0.5].map(|x| x * s.cell);
            let d = [p[0] - at[0], p[1] - at[1]];
            let r = away(d, tilt);
            let v = [v[0] - turn * d[1], v[1] + turn * d[0]];
            if r > HALF[1] { Solid::default() } else { Solid::new(if r > HALF[1] - wall { STEEL } else { INTERIOR }, 0, v) }
        })
        .collect()
}

/// Odleglosc od osi kadluba o zaokraglonych koncach.
fn away(d: [f32; 2], tilt: f32) -> f32 {
    let (s, c) = tilt.sin_cos();
    ((d[0] * c + d[1] * s).abs() - (HALF[0] - HALF[1])).max(0.0).hypot(d[1] * c - d[0] * s)
}

struct Run {
    tilt: f32,
    gpu: (wgpu::Device, wgpu::Queue),
    world: World,
    at: [f32; 2],
    start: f32,
    shot: Option<Shot>,
    name: String,
}
/// Lustro w kazdej kolumnie: pierwsza od gory pelna woda [m wzgledem poziomu morza, w gore plus].
struct Look {
    top: f32,
    low: f32,
    deck: f32,
    void_: f32,
    inside: f32,
    total: f32,
}
impl Run {
    fn new(name: &str, setup: Setup, depth: f32, share: f32) -> Run {
        let (d, q) = gpu();
        let mut world = World::with(&d, &q, setup);
        world.set_sea(Sea { level: LEVEL, waves: 0.3, swell: 1.0, wind: 0.0, night: 0.5 });
        world.set_flow_around(0, share);
        let at = [120.0, LEVEL + depth];
        world.set_solids(&hull(setup.size, at, [0.0; 2], 0.0, 0.0));
        world.reset(None);
        world.step(DT);
        world.sync();
        let start = world.stats().water;
        let shot = std::env::var("KLATKI").ok().map(|_| Shot::new(&d, 960, 540));
        Run { tilt: 0.0, gpu: (d, q), world, at, start, shot, name: name.into() }
    }
    /// Klatka: `v` to predkosc okretu; okno jedzie za nim w poziomie.
    fn go(&mut self, v: [f32; 2], tilt: f32) {
        let turn = (tilt - self.tilt) / DT;
        self.tilt = tilt;
        let s = self.world.size();
        self.at = [self.at[0] + v[0] * DT, self.at[1] + v[1] * DT];
        let k = ((self.at[0] - 120.0) / s.cell).round();
        self.at[0] -= k * s.cell;
        self.world.set_solids(&hull(s, self.at, v, tilt, turn));
        if k != 0.0 {
            self.world.shift([k as i32, 0]);
        }
        self.world.step(DT);
    }
    fn look(&mut self, t: f32) -> Look {
        self.world.sync();
        let s = self.world.size();
        let (a, c, w, h) = (self.world.read("alpha"), s.cell, s.w as usize, s.h as usize);
        let sea = (LEVEL / c) as usize;
        let mask = hull(s, self.at, [0.0; 2], self.tilt, 0.0);
        let (mut top, mut low, mut deck, mut void_) = (f32::MIN, f32::MAX, 0.0, 0.0);
        for x in w / 10..w * 9 / 10 {
            let first = (1..h - 1).find(|y| a[y * w + x] > 0.5 && a[(y + 1) * w + x] > 0.5 || mask[y * w + x].material != OPEN).unwrap();
            let wet = mask[first * w + x].material == OPEN;
            if wet {
                top = top.max(LEVEL - first as f32 * c);
                low = low.min(LEVEL - first as f32 * c);
            }
            let over = (0..h).find(|y| mask[y * w + x].material != OPEN);
            for y in 0..h {
                let (i, area) = (y * w + x, c * c);
                if mask[i].material != OPEN {
                    continue;
                }
                match over {
                    Some(o) if y < o && y < sea => deck += a[i].min(1.0) * area,
                    // Puste miejsce ponizej lustra, poza kadlubem.
                    _ if y > sea + (3.0 / c) as usize => void_ += (1.0 - a[i] / 0.6).max(0.0) * area,
                    _ => {}
                }
            }
        }
        let parts = self.world.dump();
        assert!(parts.iter().flatten().all(|x| x.is_finite()));
        let inside = parts.iter().filter(|p| away([p[0] - self.at[0], p[1] - self.at[1]], self.tilt) < HALF[1] - 2.0 * c).count() as f32;
        let total = self.world.stats().water - self.start;
        println!("{} t {t:4.1} glebokosc {:5.1}: lustro {low:+.1}..{top:+.1} m, poklad {deck:.1} m2, pustki {void_:.1} m2, w srodku {inside}, bilans {total:+.1} m2, w drodze {:.1}", self.name, self.at[1] - LEVEL, total + self.start - parts.len() as f32 * c * c / 4.0);
        if let Some(shot) = &self.shot {
            let (d, q) = &self.gpu;
            self.world.draw(&shot.view(), FORMAT, &View::whole(&self.world, [0.0, 0.0, 960.0, 540.0]));
            save_png(&format!("{}/{}-{t:04.1}.png", std::env::var("KLATKI").unwrap(), self.name), 960, 540, &shot.read(d, q));
        }
        Look { top, low, deck, void_, inside, total }
    }
}

fn play(name: &str, depth: f32, seconds: f32, v: impl Fn(f32, f32) -> [f32; 2]) -> Vec<Look> {
    let share = std::env::var("ULAMEK").ok().and_then(|s| s.parse().ok()).unwrap_or(0.2);
    let setup = if std::env::var("DUZA").is_ok() { Setup::HIGH } else { Setup::LOW };
    let mut r = Run::new(name, setup, depth, share);
    let mut all = vec![];
    for i in 0..(seconds / DT) as u32 {
        let t = i as f32 * DT;
        let depth = r.at[1] - LEVEL;
        r.go(v(t, depth), 0.0);
        if i % 60 == 59 {
            all.push(r.look(t + DT));
        }
    }
    all
}
const FLOAT: f32 = 2.5;

/// Wspolne dla wszystkich scen: sucho w srodku, wody tyle samo, zadnych pustek.
fn sound(all: &[Look]) {
    for l in all {
        assert_eq!(l.inside, 0.0, "woda w kadlubie");
        assert!(l.total.abs() < 15.0, "wody przybylo o {} m2", l.total);
        assert!(l.void_ < 6.0, "pustki {} m2", l.void_);
    }
}

#[test]
fn wynurza_sie_bez_gory_wody() {
    let all = play("wynurza", 30.0, 17.0, |t, d| [0.0, -(3.0f32).min(t * 1.5).min((d - FLOAT) * 1.5)]);
    sound(&all);
    // Do 9 s poklad jest pod lustrem, w 10 s przebija; 5 s pozniej ma byc pusty.
    assert!(all[..9].iter().all(|l| l.top <= 1.5), "wybrzuszenie");
    assert!(all.iter().all(|l| l.top <= 2.5 && l.low >= -2.5));
    assert!(all[14].deck < 1.0, "na pokladzie {} m2", all[14].deck);
}
#[test]
fn zanurza_sie_bez_fontann() {
    for (v, long) in [(0.5f32, 12.0), (3.0, 9.0)] {
        let all = play(&format!("zanurza{v}"), FLOAT, long, |t, _| [0.0, v.min(t * 1.5)]);
        sound(&all);
        assert!(all.iter().all(|l| l.top <= 2.0 && l.low >= -3.0));
    }
}
#[test]
fn plynie_bez_walu_i_pustki() {
    for (what, depth) in [("pod", 14.0), ("po", FLOAT)] {
        for v in [3.0f32, 8.0] {
            let all = play(&format!("{what}{v}"), depth, 7.0, |t, _| [v.min(t * 3.0), 0.0]);
            sound(&all);
            assert!(all.iter().all(|l| l.top <= 1.5 && l.low >= -1.5));
        }
    }
}
/// Woda w zalanym kadlubie jedzie z nim, takze gdy sie kiwa; rakieta (inne cialo) pcha wode jak dotad.
#[test]
fn zalany_kadlub_nie_gubi_wody() {
    for setup in [Setup::LOW, Setup { size: Size { w: 640, h: 360, cell: 0.375 }, per_cell: 4 }] {
        let mut r = Run::new("zalany", setup, 14.0, 0.2);
        let s = setup.size;
        let mask = hull(s, r.at, [0.0; 2], 0.0, 0.0);
        let fill: Vec<u8> = mask.iter().enumerate().map(|(i, m)| {
            let y = ((i as u32 / s.w) as f32 + 0.5) * s.cell;
            let wet = if m.material == INTERIOR { y > r.at[1] } else { m.material == OPEN && y > LEVEL };
            wet as u8 * 255
        }).collect();
        r.world.reset(Some(&fill));
        let within = |r: &Run| r.world.dump().iter().filter(|p| away([p[0] - r.at[0], p[1] - r.at[1]], r.tilt) < HALF[1] - 0.5 * s.cell).count();
        r.world.step(DT);
        let start = within(&r);
        for i in 0..360 {
            let t = i as f32 * DT;
            r.go([4.0 * (t * 2.0).sin(), 2.0 * (t * 1.3).sin()], 0.12 * (1.0 - (t * 1.1).cos()));
            if i % 60 == 59 {
                r.world.sync();
            }
        }
        let end = within(&r);
        println!("oczko {}: w kadlubie {start} -> {end} czastek", s.cell);
        assert!((end as f32 - start as f32).abs() < start as f32 * 0.02);
    }
}
/// Dlugi rejs przy pelnej jakosci. Podmuch powielany na brzegu okna rozkolysywal tu morze po ok. 18 s.
#[test]
fn dlugi_rejs_nie_kolysze_morza() {
    for (waves, most) in [(0.0f32, 1.0f32), (3.0, 4.0)] {
        let mut r = Run::new("rejs", Setup::HIGH, 25.0, 0.2);
        r.world.set_sea(Sea { level: LEVEL, waves, swell: 1.0, wind: 4.0, night: 0.5 });
        for i in 0..60 * 26 {
            r.go([-7.0, 0.0], 0.0);
            if i % 60 == 59 { r.world.sync() }
        }
        let l = r.look(26.0);
        assert!(l.top < most && l.low > -most, "fala {waves}: lustro {}..{}", l.low, l.top);
    }
}
