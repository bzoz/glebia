//! Swiat: czastki wody i gaz na wspolnej siatce cisnienia. Kolejnosc przebiegow w `substep`.

use crate::api::*;
use crate::hull::Hull;
use crate::kit::{Kit, Module, Pass};
use crate::sight::Sight;
use bytemuck::{Pod, Zeroable};
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::Arc;

const G: f32 = 9.81;
/// Gestosc gazu wzgledem wody w rachunku bezwladnosci. Prawdziwe 1/800 zle warunkuje uklad, a roznicy nie widac.
const RATIO: f32 = 0.02;
/// Rozklad czastek w swiezym oczku; przy mniejszej liczbie bierzemy poczatek listy.
const PLACES: [[f32; 2]; 4] = [[0.25, 0.25], [0.75, 0.75], [0.75, 0.25], [0.25, 0.75]];
const SOURCES: usize = 64;
const PROBES: usize = 64;
const SPAWNS: usize = 80;
/// Krokow gradientow sprzezonych na podkrok. Testy kadluba i morza wychodza tak samo dla 3, 4 i 6.
const ITERS: usize = 4;
const MARKS: u32 = 96;
/// Najwiecej oczek, ktore kadlub zostawia za soba w jednej klatce.
const SPOTS: usize = 8192;
/// Tyle czastek naraz moze byc w drodze wokol kadluba i tyle najwyzej lustro oddaje w klatce.
const AROUND: u32 = 8192;
const GIVE: u32 = 2048;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default)]
struct Src {
    at: [f32; 2],
    half: [f32; 2],
    v: [f32; 2],
    rate: f32,
    kind: f32,
    gas: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(crate) struct Env {
    w: i32,
    h: i32,
    parts: u32,
    frame: u32,
    dt: f32,
    time: f32,
    cell: f32,
    g: f32,
    level: f32,
    kq: f32,
    ratio: f32,
    wind: f32,
    night: f32,
    qscale: f32,
    nsrc: u32,
    nspawn: u32,
    scroll: [f32; 2],
    carry: f32,
    pull: f32,
    ride_dt: f32,
    spill: f32,
    unit: f32,
    per: f32,
    flow: [f32; 4],
    hull: [f32; 4],
    spots: f32,
    pace: f32,
    rest: [f32; 2],
    waves: [[f32; 4]; 6],
    src: [Src; SOURCES],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default)]
struct Lev {
    w: i32,
    h: i32,
    off: u32,
    cw: i32,
    ch: i32,
    coff: u32,
    n: u32,
    groups: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Default)]
struct Spawn {
    at: [f32; 2],
    half: [f32; 2],
    v: [f32; 2],
    first: u32,
    count: u32,
}

const METER: usize = PROBES * 8;
const BACK: usize = METER + 48 + 72 + MARKS as usize * 2;

/// Bufor odczytu: 0 wolny, 1 w drodze, 2 gotowy.
struct Slot {
    buf: wgpu::Buffer,
    state: Arc<AtomicU8>,
    marks: Vec<(&'static str, u32)>,
    probes: usize,
}

pub(crate) struct Clock {
    set: Option<wgpu::QuerySet>,
    period: f32,
    used: u32,
    names: Vec<(&'static str, u32)>,
}
impl Clock {
    pub(crate) fn span<'a>(&'a mut self, name: &'static str) -> Option<(&'a wgpu::QuerySet, u32)> {
        let set = self.set.as_ref()?;
        if self.used + 2 > MARKS {
            return None;
        }
        let at = self.used;
        self.used += 2;
        self.names.push((name, at));
        Some((set, at))
    }
}

pub(crate) fn begin<'a>(e: &'a mut wgpu::CommandEncoder, clock: &mut Clock, name: &'static str) -> wgpu::ComputePass<'a> {
    let marks = clock.span(name);
    let timestamp_writes = marks.map(|(query_set, i)| wgpu::ComputePassTimestampWrites {
        query_set,
        beginning_of_pass_write_index: Some(i),
        end_of_pass_write_index: Some(i + 1),
    });
    e.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some(name), timestamp_writes })
}

struct Level {
    coarsen: Pass,
    pre: Pass,
    restrict: Pass,
    black: Pass,
    red: Pass,
}
struct Press {
    levels: Vec<Level>,
    bottom: Pass,
    begin: Pass,
    dot: Pass,
    beta: Pass,
    aim: Pass,
    apply: Pass,
    length: Pass,
    go: Pass,
}

pub struct World {
    pub(crate) kit: Kit,
    pub(crate) queue: wgpu::Queue,
    size: Size,
    cap: u32,
    pub(crate) env: Env,
    solids: wgpu::Texture,
    mask: Vec<Solid>,
    pub(crate) sea: Sea,
    shifted: [i32; 2],
    /// Ile oczek przesunelo sie okno od poczatku: fala stoi wzgledem wody, nie okna.
    way: f64,
    moved: bool,
    /// Cialo z maski ma predkosc, wiec czastki jada razem z nim.
    going: bool,
    /// Ile czastek ma miec morze, gdy okno jedzie.
    due: f64,
    hull: Hull,
    /// Oczka za rufa i ulamek czastki, ktory im sie jeszcze nalezy.
    spots: Vec<i32>,
    short: f32,
    /// Ile czastek jest w drodze wokol kadluba (spoznione jak pomiary).
    around: i32,
    roomy: bool,
    frame_dt: f32,
    sources: Vec<Source>,
    owed: Vec<f32>,
    blasts: Vec<(Blast, u32)>,
    probes: Vec<[f32; 4]>,
    readings: Vec<Reading>,
    bodies: [BodyForce; 16],
    stats: Stats,
    slots: Vec<Slot>,
    pub(crate) clock: Clock,
    near: Vec<Pass>,
    settle: Pass,
    weigh: Pass,
    refill: Pass,
    pour: Pass,
    scatter: Pass,
    dense: Pass,
    build: Pass,
    balance: Pass,
    residual: Pass,
    press: Press,
    project: Pass,
    show: Pass,
    drift: Pass,
    travel: Pass,
    splat: Pass,
    lean: Pass,
    slide: [Pass; 2],
    expose: Pass,
    matter: Pass,
    carry: [Pass; 2],
    react: [Pass; 2],
    measure: Pass,
    pub(crate) turn: usize,
    pub(crate) sight: Sight,
}

const COMMON: &str = include_str!("shaders/common.wgsl");
pub(crate) const HDR: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

impl World {
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue, size: Size) -> World {
        World::with(device, queue, Setup { size, ..Setup::HIGH })
    }

    pub fn with(device: &wgpu::Device, queue: &wgpu::Queue, setup: Setup) -> World {
        let size = setup.size;
        let per_cell = setup.per_cell.clamp(2, 4) as f32;
        assert!(size.w % 2 == 0 && size.h % 2 == 0 && size.w >= 64 && size.h >= 64, "rozmiar parzysty, od 64 oczek");
        let (w, h) = (size.w, size.h);
        let n = (w * h) as u64;
        let cap = (n as f32 * per_cell * 1.02) as u32;
        let mut kit = Kit { device: device.clone(), names: Default::default() };
        let uniform = wgpu::BufferUsages::UNIFORM;
        kit.buffer("env", std::mem::size_of::<Env>() as u64, uniform);
        kit.storage("parts", cap as u64 * 16);
        kit.storage("twist", cap as u64 * 16);
        kit.storage("ride", cap as u64 * 8);
        kit.storage("acc", n * 20);
        kit.storage("dots", n * 16);
        kit.storage("spare", cap as u64 * 4 + 4);
        kit.storage("spawns", (SPAWNS * std::mem::size_of::<Spawn>()) as u64);
        kit.storage("tally", 72 * 4);
        kit.storage("bank", (SPOTS as u64 + 4) * 4);
        for name in ["near", "near_b", "alpha", "q", "qg", "dir", "ad"] {
            kit.storage(name, n * 4);
        }
        kit.storage("uv", n * 8);
        kit.storage("guv", n * 8);
        kit.storage("push", 48 * 4);
        kit.storage("meter", METER as u64 * 4);
        kit.storage("rects", PROBES as u64 * 16);
        kit.buffer("many", 16, uniform);
        kit.storage("sc", 32);
        let solids = kit.texture("solid_tex", w, h, wgpu::TextureFormat::Rgba16Sint, false);
        kit.texture("flow", w, h, HDR, true);
        kit.texture("matter_tex", w, h, HDR, true);
        for name in ["gas_a", "gas_b", "gas_mid", "foam_a", "foam_b"] {
            kit.texture(name, w * 2, h * 2, HDR, true);
        }
        let samp = device.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        kit.names.insert("samp".into(), crate::kit::Res::Smp(samp));

        // --- pietra wielosiatki ---
        let mut levs: Vec<Lev> = vec![];
        let (mut lw, mut lh, mut off) = (w as i32, h as i32, 0u32);
        loop {
            let last = lw * lh <= 256;
            let (cw, ch) = ((lw + 1) / 2, (lh + 1) / 2);
            let count = (lw * lh) as u32;
            let blocks = (lw as u32).div_ceil(8) * (lh as u32).div_ceil(8);
            levs.push(Lev { w: lw, h: lh, off, cw, ch, coff: off + count, n: count, groups: blocks });
            off += count;
            if last {
                break;
            }
            (lw, lh) = (cw, ch);
        }
        kit.storage("coef", off as u64 * 16);
        kit.storage("rr", off as u64 * 4);
        kit.storage("z", off as u64 * 4);
        kit.storage("part", (n / 64 + w as u64 + h as u64) * 4);
        for (i, l) in levs.iter().enumerate() {
            let b = kit.buffer(&format!("lev{i}"), 32, uniform);
            queue.write_buffer(&b, 0, bytemuck::bytes_of(l));
        }

        let cells = [w.div_ceil(8), h.div_ceil(8), 1];
        let fine = [w.div_ceil(4), h.div_ceil(4), 1];
        let each = [cap.div_ceil(64), 1, 1];
        let water = kit.module("water", &[COMMON, include_str!("shaders/water.wgsl")]);
        let grid = kit.module("grid", &[COMMON, include_str!("shaders/grid.wgsl")]);
        let press = kit.module("press", &[include_str!("shaders/press.wgsl")]);
        let gas = kit.module("gas", &[COMMON, include_str!("shaders/gas.wgsl")]);
        let probe = kit.module("probe", &[COMMON, include_str!("shaders/probe.wgsl")]);

        // --- najblizsze sciany: zasieg 31 oczek ---
        let mut near = vec![kit.pass(&grid, "seed", cells, &[])];
        for (i, j) in [16i32, 8, 4, 2, 1, 1].iter().enumerate() {
            let name = format!("jump{i}");
            let b = kit.buffer(&name, 16, uniform);
            queue.write_buffer(&b, 0, bytemuck::cast_slice(&[*j, 0, 0, 0]));
            let (from, to) = if i % 2 == 0 { ("near", "near_b") } else { ("near_b", "near") };
            near.push(kit.pass(&grid, "flood", cells, &[("near_in", from), ("near", to), ("jump", &name)]));
        }
        let press = Self::press(&kit, &press, &levs);
        let gases = [("gas_a", "gas_b", "foam_a", "foam_b"), ("gas_b", "gas_a", "foam_b", "foam_a")];
        let g = |name: &str, k: usize| {
            let (a, b, fa, fb) = gases[k];
            let out = if name == "carry" { "gas_mid" } else { b };
            kit.pass(&gas, name, fine, &[("gas_in", a), ("gas_out", out), ("foam_in", fa), ("foam_out", fb), ("flow_tex", "flow")])
        };
        let carry = [g("carry", 0), g("carry", 1)];
        let react = [g("react", 0), g("react", 1)];
        let flow = [("flow_tex", "flow"), ("flow_out", "flow"), ("gas_tex", "gas_a"), ("foam_in", "foam_a"), ("matter_out", "matter_tex")];
        let clock = {
            let on = device.features().contains(wgpu::Features::TIMESTAMP_QUERY);
            let set = on.then(|| device.create_query_set(&wgpu::QuerySetDescriptor { label: None, ty: wgpu::QueryType::Timestamp, count: MARKS }));
            kit.buffer("marks", MARKS as u64 * 8, wgpu::BufferUsages::QUERY_RESOLVE);
            Clock { set, period: queue.get_timestamp_period(), used: 0, names: vec![] }
        };
        let slots = (0..5)
            .map(|_| Slot {
                buf: device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("odczyt"),
                    size: BACK as u64 * 4,
                    usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                    mapped_at_creation: false,
                }),
                state: Arc::new(AtomicU8::new(0)),
                marks: vec![],
                probes: 0,
            })
            .collect();
        let sight = Sight::new(&mut kit, queue, size);
        let mut world = World {
            size,
            cap,
            env: Env::zeroed(),
            solids,
            mask: vec![Solid::default(); n as usize],
            sea: Sea::default(),
            shifted: [0, 0],
            way: 0.0,
            moved: true,
            going: false,
            due: 0.0,
            hull: Hull::default(),
            spots: vec![],
            short: 0.0,
            around: 0,
            roomy: false,
            frame_dt: 1.0 / 60.0,
            sources: vec![],
            owed: vec![],
            blasts: vec![],
            probes: vec![],
            readings: vec![],
            bodies: Default::default(),
            stats: Stats::default(),
            slots,
            clock,
            near,
            settle: kit.pass(&water, "settle", each, &[]),
            weigh: kit.pass(&water, "weigh", [1, 1, 1], &[]),
            refill: kit.pass(&water, "refill", each, &[]),
            pour: kit.pass(&water, "pour", each, &[]),
            scatter: kit.pass(&water, "scatter", each, &[]),
            travel: kit.pass(&water, "travel", each, &[]),
            splat: kit.pass(&water, "splat", each, &[]),
            expose: kit.pass(&water, "expose", cells, &[]),
            dense: kit.pass(&grid, "dense", cells, &[]),
            build: kit.pass(&grid, "build", cells, &flow),
            balance: kit.pass(&grid, "balance", cells, &[]),
            residual: kit.pass(&grid, "residual", cells, &[]),
            project: kit.pass(&grid, "project", cells, &[]),
            show: kit.pass(&grid, "show", cells, &flow),
            drift: kit.pass(&grid, "drift", cells, &flow),
            lean: kit.pass(&grid, "lean", cells, &[]),
            slide: [kit.pass(&grid, "slide", cells, &[]), kit.pass(&grid, "slid", cells, &[])],
            matter: kit.pass(&gas, "matter", cells, &flow),
            measure: kit.pass(&probe, "measure", cells, &flow),
            carry,
            react,
            press,
            turn: 0,
            sight,
            kit,
            queue: queue.clone(),
        };
        world.env = Env { w: w as i32, h: h as i32, cell: size.cell, g: G / size.cell, ratio: RATIO, pull: 0.10, unit: size.cell / 0.25, per: per_cell, flow: [-1.0, 0.0, 0.0, 0.0], ..Zeroable::zeroed() };
        world.set_sea(Sea::default());
        world.reset(None);
        world
    }

    fn press(kit: &Kit, m: &Module, levs: &[Lev]) -> Press {
        let top = levs[0];
        let line = [top.n.div_ceil(64), 1, 1];
        let grid = |l: &Lev| [(l.w as u32).div_ceil(8), (l.h as u32).div_ceil(8), 1];
        let p = |name: &str, g: [u32; 3], i: usize| kit.pass(m, name, g, &[("lev", &format!("lev{i}"))]);
        let levels = levs[..levs.len() - 1]
            .iter()
            .enumerate()
            .map(|(i, l)| {
                let coarse = [(l.cw as u32).div_ceil(8), (l.ch as u32).div_ceil(8), 1];
                let half = [(l.w as u32).div_ceil(16), (l.h as u32).div_ceil(8), 1];
                Level { coarsen: p("coarsen", coarse, i), pre: p("pre", grid(l), i), restrict: p("restrict_", coarse, i), black: p("post_black", half, i), red: p("post_red", half, i) }
            })
            .collect();
        // dot_rz i apply pisza do tych samych czesci sumy, wiec musza miec tyle samo grup: inaczej zostaja stare.
        Press {
            levels,
            bottom: p("bottom", [1, 1, 1], levs.len() - 1),
            begin: p("begin", [1, 1, 1], 0),
            dot: p("dot_rz", [top.groups, 1, 1], 0),
            beta: p("beta", [1, 1, 1], 0),
            aim: p("aim", line, 0),
            apply: p("apply", grid(&top), 0),
            length: p("length_", [1, 1, 1], 0),
            go: p("go", line, 0),
        }
    }

    pub fn size(&self) -> Size {
        self.size
    }

    fn wave_at(&self, x: f32, d: f32) -> [f32; 3] {
        let mut o = [0.0; 3];
        for w in self.env.waves {
            let a = w[1] * x - w[2] * self.env.time + w[3];
            let e = w[0] * (-w[1] * d.max(0.0)).exp();
            o[0] -= w[0] * a.cos();
            o[1] += e * w[2] * a.cos();
            o[2] -= e * w[2] * a.sin();
        }
        o
    }

    /// Zaczyna od nowa. `fill`: 0 gaz .. 255 woda na oczko; None = morze do poziomu, wnetrza suche.
    pub fn reset(&mut self, fill: Option<&[u8]>) {
        let (w, h) = (self.size.w as usize, self.size.h as usize);
        if let Some(f) = fill {
            assert_eq!(f.len(), w * h);
        }
        let per = self.env.per as usize;
        let mut parts: Vec<[f32; 4]> = Vec::with_capacity(self.cap as usize);
        let mut twist: Vec<[f32; 4]> = Vec::with_capacity(self.cap as usize);
        let mut dice = 0x9E37_79B9u32;
        let mut roll = || {
            dice ^= dice << 13;
            dice ^= dice >> 17;
            dice ^= dice << 5;
            (dice >> 8) as f32 / 16_777_216.0
        };
        let waves: Vec<f32> = (0..w * 2).map(|x| self.wave_at(x as f32 * 0.5 + 0.25, 0.0)[0]).collect();
        // Kafelki 8 x 8, zeby sasiednie czastki lezaly blisko siebie w pamieci.
        for ty in (0..h).step_by(8) {
            for tx in (0..w).step_by(8) {
                for y in ty..(ty + 8).min(h) {
                    for x in tx..(tx + 8).min(w) {
                        let m = self.mask[y * w + x].material;
                        if m > 0 {
                            continue;
                        }
                        for (k, at) in PLACES.iter().take(per).enumerate() {
                            let p = [x as f32 + at[0], y as f32 + at[1]];
                            let up = waves[x * 2 + (at[0] > 0.5) as usize];
                            let wet = match fill {
                                Some(f) => f[y * w + x] as usize * per > k * 255 + 127,
                                None => m == 0 && p[1] > self.env.level + up,
                            };
                            if !wet {
                                continue;
                            }
                            let v = if m == 0 && self.env.level > 0.0 { self.wave_at(p[0], p[1] - self.env.level) } else { [0.0; 3] };
                            parts.push([p[0] + (roll() - 0.5) * 0.3, p[1] + (roll() - 0.5) * 0.3, v[1], v[2]]);
                            twist.push([0.0; 4]);
                        }
                    }
                }
            }
        }
        let full = parts.len() as u32;
        parts.resize(self.cap as usize, [-1000.0, 0.0, 0.0, 0.0]);
        twist.resize(self.cap as usize, [0.0; 4]);
        let free = self.cap - full;
        let mut spare: Vec<i32> = vec![free as i32];
        spare.extend((full..self.cap).rev().map(|i| i as i32));
        // Cisnienie startowe: spoczynkowe w wodzie.
        let q: Vec<f32> = (0..w * h)
            .map(|i| {
                let y = (i / w) as f32 + 0.5;
                let m = self.mask[i].material;
                let wet = fill.map_or(m == 0, |f| f[i] > 127);
                if m > 0 || !wet { 0.0 } else { (y - self.env.level).max(0.0) * self.env.g / 60.0 }
            })
            .collect();
        let put = |name: &str, data: &[u8]| self.queue.write_buffer(self.kit.buf(name), 0, data);
        put("parts", bytemuck::cast_slice(&parts));
        put("twist", bytemuck::cast_slice(&twist));
        put("spare", bytemuck::cast_slice(&spare));
        put("q", bytemuck::cast_slice(&q));
        put("qg", bytemuck::cast_slice(&q));
        let mut e = self.kit.device.create_command_encoder(&Default::default());
        for name in ["guv", "uv", "dots", "tally", "ride", "bank", "alpha"] {
            e.clear_buffer(self.kit.buf(name), 0, None);
        }
        for name in ["gas_a", "gas_b", "gas_mid", "foam_a", "foam_b", "flow"] {
            e.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: self.kit.view(name),
                    resolve_target: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Store },
                })],
                ..Default::default()
            });
        }
        self.sight.clear(&self.kit, &mut e);
        self.queue.submit([e.finish()]);
        self.env.parts = full;
        self.env.kq = 1000.0 * self.size.cell * self.size.cell * 60.0;
        self.moved = true;
        self.shifted = [0, 0];
        self.stats.particles = full;
        self.around = 0;
        self.short = 0.0;
        self.roomy = false;
        self.hull.rest();
        self.due = full as f64;
        self.stats.water = full as f32 * self.per();
    }

    /// Ile m2 wody niesie czastka.
    fn per(&self) -> f32 {
        self.size.cell * self.size.cell / self.env.per
    }

    pub fn set_sea(&mut self, sea: Sea) {
        self.sea = sea;
        let c = self.size.cell;
        // Wysokosc znaczna to cztery odchylenia: suma a^2/2 = (H/4)^2.
        let shape = [(60.0, 0.75), (41.0, 1.0), (27.0, 0.8), (17.0, 0.55), (11.0, 0.32), (7.0, 0.18f32)];
        let norm = (shape.iter().map(|s| s.1 * s.1 / 2.0).sum::<f32>()).sqrt();
        for (i, (long, a)) in shape.iter().enumerate() {
            let long = long * (sea.waves / 1.2).clamp(0.45, 1.6).sqrt();
            let k = std::f32::consts::TAU / long;
            self.env.waves[i] = [a / norm * sea.waves * sea.swell / 4.0 / c, k * c, (G * k).sqrt(), 0.0];
        }
        self.phase();
        self.env.level = sea.level / c;
        self.env.wind = sea.wind;
        self.env.night = sea.night;
    }

    fn phase(&mut self) {
        for (i, w) in self.env.waves.iter_mut().enumerate() { w[3] = i as f32 * 2.4 + (w[1] as f64 * self.way).rem_euclid(std::f64::consts::TAU) as f32 }
    }

    pub fn set_solids(&mut self, solids: &[Solid]) {
        assert_eq!(solids.len(), self.mask.len(), "maska ma miec w*h oczek");
        self.mask.copy_from_slice(solids);
        if self.hull.flow.is_some() {
            self.hull.mark(&mut self.mask, self.size);
        }
        self.queue.write_texture(
            self.solids.as_image_copy(),
            bytemuck::cast_slice(&self.mask),
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(self.size.w * 8), rows_per_image: None },
            self.solids.size(),
        );
        self.moved = true;
        self.going |= solids.iter().any(|s| s.material > 0 && (s.vx != 0 || s.vy != 0));
    }
    /// Woda oplywa to cialo takze bokiem, w trzecim wymiarze, ktorego na przekroju nie widac. Cisnienie czuje tylko `share`
    /// (0..0,5) predkosci jego scian, a reszta wody, na ktora cialo nachodzi, zjawia sie po drugiej stronie; z wynurzonego
    /// pokladu woda splywa. `share` >= 1 wylacza. Dziala dla maski z `set_solids`.
    pub fn set_flow_around(&mut self, body: i16, share: f32) {
        let want = (share < 1.0).then_some((body, share.clamp(0.0, 0.5)));
        if want == self.hull.flow {
            return;
        }
        self.hull = Hull::default();
        self.hull.flow = want;
        let mask = self.mask.clone();
        let going = self.going;
        self.set_solids(&mask);
        self.going = going;
    }
    /// Kto rysuje w niej sam, niech zawola `solids_changed`.
    pub fn solids_texture(&self) -> &wgpu::Texture {
        &self.solids
    }
    pub fn solids_changed(&mut self) {
        self.going = true;
        self.moved = true;
    }
    pub fn shift(&mut self, cells: [i32; 2]) {
        self.shifted[0] += cells[0];
        self.shifted[1] += cells[1];
    }
    /// Rejs bez pradu: przesuwa tylko tlo (gory, chmury, smugi, plankton) o tyle metrow, woda stoi wzgledem okna.
    pub fn sail(&mut self, by: [f32; 2]) {
        self.sight.slid(by.map(|m| m * 8.0));
    }
    pub fn add(&mut self, s: Source) {
        if self.sources.len() < SOURCES - 8 {
            self.sources.push(s);
        }
    }
    pub fn blast(&mut self, b: Blast) {
        let half = [b.r * 0.6; 2];
        self.sight.bursts.push(Burst { at: b.at, half, what: Mote::Ember, count: b.debris, v: [0.0, -4.0], spread: 26.0 });
        self.sight.bursts.push(Burst { at: b.at, half, what: Mote::Spark, count: b.sparks, v: [0.0, -5.0], spread: 45.0 });
        self.sight.flash(b.at, b.r * (1.0 + b.bar.max(0.0).sqrt() * 0.5));
        self.blasts.push((b, 5));
    }
    pub fn burst(&mut self, b: Burst) {
        self.sight.bursts.push(b);
    }
    pub fn set_lights(&mut self, lights: &[Light]) {
        self.sight.lights(&self.kit, &self.queue, lights, self.size.cell);
    }
    pub fn set_probes(&mut self, rects: &[[f32; 4]]) {
        self.probes = rects.iter().take(PROBES).copied().collect();
        self.readings.resize(self.probes.len(), Reading::default());
        let list: Vec<[f32; 4]> = self.probes.iter().map(|r| r.map(|x| x / self.size.cell)).collect();
        if !list.is_empty() {
            self.queue.write_buffer(self.kit.buf("rects"), 0, bytemuck::cast_slice(&list));
        }
        self.queue.write_buffer(self.kit.buf("many"), 0, bytemuck::cast_slice(&[self.probes.len() as u32, 0, 0, 0]));
    }
    pub fn readings(&self) -> &[Reading] {
        &self.readings
    }
    pub fn body(&self, id: usize) -> BodyForce {
        self.bodies[id.min(15)]
    }
    pub fn stats(&self) -> Stats {
        self.stats.clone()
    }
    pub fn textures(&self) -> Textures<'_> {
        let v = |n: &str| self.kit.view(n);
        let gas = if self.turn == 0 { "gas_a" } else { "gas_b" };
        Textures { matter: v("matter_tex"), flow: v("flow"), gas: v(gas), motes: v("motes"), light: v("light"), light_dir: v("light_dir") }
    }
    pub fn set_art(&mut self, art: Art) {
        self.sight.art(art);
    }

    pub fn step(&mut self, dt: f32) {
        self.collect();
        if dt <= 0.0 {
            return;
        }
        let dt = dt.min(0.1);
        self.frame_dt = dt;
        // Wieksze oczko znosi dluzszy krok: przy 0,5 m wystarcza jeden na 1/30 s.
        let tick = (self.env.unit / 60.0).clamp(1.0 / 60.0, 1.0 / 30.0);
        let n = ((dt / tick - 0.05).ceil() as u32).clamp(1, 4);
        // Bez tego fala wymuszana w ruchu ma inna predkosc niz prawdziwa i rozbujalaby morze.
        self.way += self.shifted[0] as f64;
        self.phase();
        self.sidestep();
        for k in 0..n {
            self.substep(dt / n as f32, k == 0, k + 1 == n);
        }
        self.sources.clear();
        self.sight.slid(self.shifted.map(|x| x as f32 * 2.0 * self.env.unit));
        self.shifted = [0, 0];
        if !self.moved {
            self.going = false;
        }
        self.moved = false;
    }

    /// Co kadlub zostawil za soba od poprzedniego kroku.
    fn sidestep(&mut self) {
        let Some((body, share)) = self.hull.flow else {
            self.env.flow = [-1.0, 0.0, 0.0, 0.0];
            return;
        };
        let mut spots = std::mem::take(&mut self.spots);
        spots.clear();
        if self.moved {
            let mut hull = std::mem::take(&mut self.hull);
            hull.left(&self.mask, self.size, self.shifted, |x| self.env.level + self.wave_at(x as f32 + 0.5, 0.0)[0], &mut spots);
            self.hull = hull;
        }
        spots.truncate(SPOTS);
        self.short += spots.len() as f32 * self.env.per * (1.0 - share);
        let fill = if spots.is_empty() { 0.0 } else { self.short.floor() };
        self.short -= fill;
        // Zapas na jeden rzad oczek w poprzek ruchu.
        let ([x0, y0, x1, y1], [vx, vy]) = (self.hull.rect.map(|v| v as f32), self.hull.pace.map(|v| v as f32));
        let row = if vx + vy > 0.0 { ((x1 - x0) * vy + (y1 - y0) * vx) / vx.hypot(vy) * self.env.per * 1.5 } else { 0.0 };
        self.env.flow = [share, body as f32, fill, row];
        self.env.hull = [x0, x1, y0, 50.0 / self.size.cell];
        self.env.spots = spots.len() as f32;
        self.env.pace = self.frame_dt;
        if !spots.is_empty() {
            self.queue.write_buffer(self.kit.buf("bank"), 16, bytemuck::cast_slice(&spots));
        }
        self.spots = spots;
        if !self.roomy {
            self.roomy = true;
            self.env.parts = (self.env.parts + AROUND).min(self.cap);
        }
    }

    fn substep(&mut self, dt: f32, first: bool, last: bool) {
        let c = self.size.cell;
        let kq = 1000.0 * c * c / dt;
        let env = &mut self.env;
        env.qscale = env.kq / kq;
        env.kq = kq;
        env.dt = dt;
        env.time += dt;
        env.frame = env.frame.wrapping_add(1);
        env.carry = if first && self.moved { self.frame_dt } else { 0.0 };
        env.ride_dt = if last { self.frame_dt } else { 0.0 };
        env.scroll = if first { self.shifted.map(|x| x as f32) } else { [0.0; 2] };

        // --- zrodla ---
        let mut list: Vec<Src> = vec![];
        let mut spawns: Vec<Spawn> = vec![];
        let mut tally = [0i32; 72];
        let mut poured = 0u32;
        self.owed.resize(self.sources.len().max(self.owed.len()), 0.0);
        for (i, s) in self.sources.iter().enumerate() {
            let half = s.half.map(|h| (h / c).max(0.5));
            let v = s.v.map(|v| v / c);
            let at = s.at.map(|a| a / c);
            if s.matter == Matter::Water {
                self.owed[i] += s.rate * dt / (c * c / env.per);
                let whole = self.owed[i].trunc();
                self.owed[i] -= whole;
                if whole > 0.0 && spawns.len() < SPAWNS {
                    spawns.push(Spawn { at, half, v, first: poured, count: whole as u32 });
                    poured += whole as u32;
                } else if whole < 0.0 {
                    tally[list.len()] = -whole as i32;
                    list.push(Src { at, half, v: [0.0; 2], rate: -1.0, kind: 0.0, gas: [0.0; 4] });
                }
                continue;
            }
            let heat = ((s.temp - 20.0) / 900.0).clamp(0.0, 3.0);
            let gas = match s.matter {
                Matter::Steam => [1.1, 0.0, 0.0, heat],
                Matter::Smoke => [0.0, 1.0, 0.0, heat],
                Matter::Fire => [0.15, 0.25, 0.0, heat.max(1.2)],
                _ => [0.0, 0.0, 0.0, heat],
            };
            let area = 4.0 * half[0] * half[1] * c * c;
            let gas = if s.rate > 0.0 { gas } else { [0.0; 4] };
            list.push(Src { at, half, v, rate: s.rate / area, kind: 40.0, gas });
        }
        for (b, left) in self.blasts.iter_mut() {
            if *left > 0 {
                *left -= 1;
                let half = [(b.r / c * 0.8).max(1.0); 2];
                let hot = if b.bar > 0.0 { [0.3, 0.5, 0.0, 2.8] } else { [0.0; 4] };
                let rate = 90.0 * b.bar.signum();
                list.push(Src { at: b.at.map(|a| a / c), half, v: [0.0; 2], rate, kind: b.bar.abs().max(0.6), gas: hot });
            }
        }
        self.blasts.retain(|b| b.1 > 0);
        list.truncate(SOURCES);
        env.nsrc = list.len() as u32;
        env.src[..list.len()].copy_from_slice(&list);
        env.nspawn = spawns.len() as u32;
        // Okno jedzie: przez brzegi wplywa i wyplywa woda, wiec poziom pilnujemy tym, ile jej dolewamy.
        self.due += poured as f64 - tally.iter().sum::<i32>() as f64;
        if first && env.level > 0.0 {
            self.due += self.shifted[1] as f64 * self.size.w as f64 * env.per as f64;
        }
        env.spill = ((self.stats.particles as f64 + self.around as f64 - self.due) / (self.size.w as f64 * env.per as f64) * 6.0).clamp(-40.0, 40.0) as f32;
        let extra = if self.shifted != [0, 0] || env.level < 0.0 { self.size.w * 16 + self.size.h * 16 + (self.shifted[0].unsigned_abs() * self.size.h + self.shifted[1].unsigned_abs() * self.size.w) * 4 } else { 0 };
        env.parts = (env.parts + poured + extra).min(self.cap);
        self.queue.write_buffer(self.kit.buf("env"), 0, bytemuck::bytes_of(env));
        self.queue.write_buffer(self.kit.buf("tally"), 0, bytemuck::cast_slice(&tally));
        if !spawns.is_empty() {
            self.queue.write_buffer(self.kit.buf("spawns"), 0, bytemuck::cast_slice(&spawns));
        }
        let each = [env.parts.div_ceil(64), 1, 1];
        let scrolled = env.scroll != [0.0; 2];
        let exposed = scrolled || env.level < 0.0;

        let mut e = self.kit.device.create_command_encoder(&Default::default());
        let clock = &mut self.clock;
        e.clear_buffer(self.kit.buf("acc"), 0, None);
        {
            let mut p = begin(&mut e, clock, "czastki");
            if first && self.moved {
                self.near.iter().for_each(|n| n.run(&mut p));
            }
            if scrolled {
                self.slide.iter().for_each(|n| n.run(&mut p));
            }
            // Przy lustrze woda splywa z pokladu i wyrownuje poziom takze wtedy, gdy kadlub stoi.
            let sides = first && env.flow[0] >= 0.0 && (self.moved || self.around != 0 || env.hull[2] < env.level + 16.0 / env.unit);
            if sides || first && self.going || scrolled || env.carry > 0.0 || env.level < 0.0 || env.src[..list.len()].iter().any(|s| s.kind == 0.0) {
                self.settle.run_n(&mut p, each);
            }
            if sides {
                self.weigh.run(&mut p);
                self.refill.run_n(&mut p, [(env.flow[2] as u32 + GIVE).div_ceil(64), 1, 1]);
            }
            if poured > 0 {
                self.pour.run_n(&mut p, [poured.div_ceil(64), 1, 1]);
            }
            if exposed {
                self.expose.run(&mut p);
            }
            self.scatter.run_n(&mut p, each);
        }
        {
            let mut p = begin(&mut e, clock, "siatka");
            for s in [&self.dense, &self.build, &self.balance, &self.residual] {
                s.run(&mut p);
            }
        }
        {
            let mut p = begin(&mut e, clock, "cisnienie");
            let s = &self.press;
            s.levels.iter().for_each(|l| l.coarsen.run(&mut p));
            s.begin.run(&mut p);
            for _ in 0..ITERS {
                for l in &s.levels {
                    l.pre.run(&mut p);
                    l.restrict.run(&mut p);
                }
                s.bottom.run(&mut p);
                for l in s.levels.iter().rev() {
                    l.black.run(&mut p);
                    l.red.run(&mut p);
                }
                for x in [&s.dot, &s.beta, &s.aim, &s.apply, &s.length, &s.go] {
                    x.run(&mut p);
                }
            }
        }
        {
            let mut p = begin(&mut e, clock, "gaz");
            self.project.run(&mut p);
            self.show.run(&mut p);
            self.drift.run(&mut p);
            self.matter.run(&mut p);
            self.carry[self.turn].run(&mut p);
            self.react[self.turn].run(&mut p);
        }
        if last {
            e.clear_buffer(self.kit.buf("dots"), 0, None);
            e.clear_buffer(self.kit.buf("push"), 0, None);
            e.clear_buffer(self.kit.buf("meter"), 0, None);
        }
        {
            let mut p = begin(&mut e, clock, "ruch");
            self.travel.run_n(&mut p, each);
            if last {
                self.splat.run_n(&mut p, each);
                self.lean.run(&mut p);
                if !self.probes.is_empty() {
                    self.measure.run(&mut p);
                }
            }
        }
        self.turn ^= 1;
        self.queue.submit([e.finish()]);
    }

    pub(crate) fn send_back(&mut self) {
        let Some(slot) = self.slots.iter_mut().find(|s| s.state.load(Ordering::Acquire) == 0) else {
            self.clock.used = 0;
            self.clock.names.clear();
            return;
        };
        let mut e = self.kit.device.create_command_encoder(&Default::default());
        let mut at = 0u64;
        for (name, words) in [("meter", METER), ("push", 48), ("tally", 70), ("bank", 1), ("spare", 1)] {
            e.copy_buffer_to_buffer(self.kit.buf(name), 0, &slot.buf, at * 4, words as u64 * 4);
            at += words as u64;
        }
        if let (Some(set), true) = (&self.clock.set, self.clock.used > 0) {
            e.resolve_query_set(set, 0..self.clock.used, self.kit.buf("marks"), 0);
            e.copy_buffer_to_buffer(self.kit.buf("marks"), 0, &slot.buf, at * 4, self.clock.used as u64 * 8);
        }
        self.queue.submit([e.finish()]);
        slot.marks = std::mem::take(&mut self.clock.names);
        slot.probes = self.probes.len();
        self.clock.used = 0;
        slot.state.store(1, Ordering::Release);
        let state = slot.state.clone();
        slot.buf.slice(..).map_async(wgpu::MapMode::Read, move |r| state.store(if r.is_ok() { 2 } else { 0 }, Ordering::Release));
    }

    /// Odbiera spoznione pomiary i wysyla nastepne.
    fn collect(&mut self) {
        self.send_back();
        self.kit.device.poll(wgpu::Maintain::Poll);
        self.receive();
    }
    fn receive(&mut self) {
        let per = self.per();
        let c = self.size.cell;
        for s in self.slots.iter_mut().filter(|s| s.state.load(Ordering::Acquire) == 2) {
            {
                let data = s.buf.slice(..).get_mapped_range();
                let v: &[i32] = bytemuck::cast_slice(&data);
                for (k, r) in self.readings.iter_mut().enumerate().take(s.probes) {
                    let m = &v[k * 8..k * 8 + 8];
                    let (n, open) = ((m[0] as f32).max(1.0), (m[1] as f32).max(1.0));
                    *r = Reading {
                        water: m[0] as f32 * per,
                        open: m[1] as f32 * c * c,
                        bar: m[2] as f32 / 64.0 / open,
                        v: [m[3] as f32 / 8.0 / n, m[4] as f32 / 8.0 / n],
                        smoke: m[5] as f32 / 64.0 / open,
                        temp: 20.0 + 900.0 * m[6] as f32 / 64.0 / open,
                    };
                }
                for (k, b) in self.bodies.iter_mut().enumerate() {
                    let m = &v[METER + k * 3..METER + k * 3 + 3];
                    *b = BodyForce { force: [m[0] as f32 * 16.0, m[1] as f32 * 16.0], moment: m[2] as f32 * 4096.0 };
                }
                self.stats.particles = (self.cap as i32 - v[METER + 48 + 71]).max(0) as u32;
                self.around = v[METER + 48 + 70];
                self.stats.water = (self.stats.particles as i32 + self.around) as f32 * per;
                let t: &[u64] = bytemuck::cast_slice(&data[(METER + 48 + 72) * 4..]);
                let mut gpu: Vec<(&'static str, f32)> = vec![];
                for (name, i) in &s.marks {
                    let ms = t[*i as usize + 1].wrapping_sub(t[*i as usize]) as f32 * self.clock.period * 1e-6;
                    match gpu.iter_mut().find(|g| g.0 == *name) {
                        Some(g) => g.1 += ms,
                        None => gpu.push((name, ms)),
                    }
                }
                self.stats.total_ms = gpu.iter().map(|g| g.1).sum();
                self.stats.gpu = gpu;
            }
            s.buf.unmap();
            s.state.store(0, Ordering::Release);
        }
    }
    /// Czeka, az wszystkie pomiary wroca. Tylko do testow i nagran; w przegladarce czekac nie wolno.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn sync(&mut self) {
        self.send_back();
        self.kit.device.poll(wgpu::Maintain::Wait);
        self.receive();
    }
    /// Miejsca i predkosci wszystkich czastek wody [m, m/s]; wolne miejsca pominiete. Wolne, tylko do testow.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn dump(&self) -> Vec<[f32; 4]> {
        let n = self.cap as u64 * 16;
        let d = &self.kit.device;
        let b = d.create_buffer(&wgpu::BufferDescriptor { label: None, size: n, usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ, mapped_at_creation: false });
        let mut e = d.create_command_encoder(&Default::default());
        e.copy_buffer_to_buffer(self.kit.buf("parts"), 0, &b, 0, n);
        self.queue.submit([e.finish()]);
        b.slice(..).map_async(wgpu::MapMode::Read, |_| {});
        d.poll(wgpu::Maintain::Wait);
        let data = b.slice(..).get_mapped_range();
        let c = self.size.cell;
        bytemuck::cast_slice::<u8, [f32; 4]>(&data).iter().filter(|p| !(p[0] < -900.0)).map(|p| p.map(|x| x * c)).collect()
    }
    /// Surowy bufor siatki po nazwie ("alpha", "q"), do testow i strojenia.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn read(&self, name: &str) -> Vec<f32> {
        let src = self.kit.buf(name);
        let d = &self.kit.device;
        let b = d.create_buffer(&wgpu::BufferDescriptor { label: None, size: src.size(), usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ, mapped_at_creation: false });
        let mut e = d.create_command_encoder(&Default::default());
        e.copy_buffer_to_buffer(src, 0, &b, 0, src.size());
        self.queue.submit([e.finish()]);
        b.slice(..).map_async(wgpu::MapMode::Read, |_| {});
        d.poll(wgpu::Maintain::Wait);
        let data = b.slice(..).get_mapped_range();
        bytemuck::cast_slice(&data).to_vec()
    }

    pub fn draw(&mut self, target: &wgpu::TextureView, format: wgpu::TextureFormat, view: &View) {
        let mut e = self.kit.device.create_command_encoder(&Default::default());
        self.sight.draw(&mut self.kit, &self.queue, &mut self.clock, &mut e, target, format, view, self.turn, self.env.time, self.size);
        self.queue.submit([e.finish()]);
    }
}
