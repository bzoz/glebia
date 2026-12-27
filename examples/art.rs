//! Zrzuty wygladu okretu do filmy/art: same tekstury i to samo w swiecie z czastek, w dwoch rozdzielczosciach, oraz czasy.
//! art [nazwa ...] zapisuje tylko wymienione. Zapis robi ffmpeg, tak jak w src/bin/film.rs.

use glebia::art::{Artist, Missile, Mood, Pose};
use glebia::draw::Eye;
use glebia::model::{boat::Sheet, Project};
use glebia::shape::{Shape, WALL};
use silnik::{Light, Sea, Size, Solid, View, World};
use std::io::Write;
use std::time::Instant;

struct Card { device: wgpu::Device, queue: wgpu::Queue }

fn save(path: &str, w: u32, h: u32, rgba: &[u8], scale: u32) {
    let mut c = std::process::Command::new("ffmpeg")
        .args(["-v", "error", "-y", "-f", "rawvideo", "-pix_fmt", "rgba", "-s", &format!("{w}x{h}"), "-i", "-", "-frames:v", "1", "-vf", &format!("scale=iw*{scale}:ih*{scale}:flags=neighbor"), path])
        .stdin(std::process::Stdio::piped()).spawn().expect("ffmpeg");
    c.stdin.take().unwrap().write_all(rgba).unwrap();
    assert!(c.wait().unwrap().success());
}
fn crop(all: &[u8], w: u32, h: u32, r: [f32; 4]) -> (u32, u32, Vec<u8>) {
    let c = |v: f32, m: u32| v.clamp(0.0, m as f32) as u32;
    let (x0, y0, x1, y1) = (c(r[0], w), c(r[1], h), c(r[2], w), c(r[3], h));
    let out = (y0..y1).flat_map(|y| all[((y * w + x0) * 4) as usize..((y * w + x1) * 4) as usize].iter().copied()).collect();
    (x1 - x0, y1 - y0, out)
}

impl Card {
    fn read(&self, t: &wgpu::Texture, bytes: u32) -> Vec<u8> {
        let (w, h) = (t.width(), t.height());
        let row = (w * bytes).div_ceil(256) * 256;
        let buf = self.device.create_buffer(&wgpu::BufferDescriptor { label: None, size: (row * h) as u64, usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ, mapped_at_creation: false });
        let mut e = self.device.create_command_encoder(&Default::default());
        e.copy_texture_to_buffer(t.as_image_copy(), wgpu::TexelCopyBufferInfo { buffer: &buf, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None } }, t.size());
        self.queue.submit([e.finish()]);
        buf.slice(..).map_async(wgpu::MapMode::Read, |r| r.unwrap());
        self.device.poll(wgpu::Maintain::Wait);
        let all = buf.slice(..).get_mapped_range();
        (0..h).flat_map(|y| all[(y * row) as usize..][..(w * bytes) as usize].iter().copied()).collect()
    }
}
fn half(b: &[u8]) -> f32 {
    let v = u16::from_le_bytes([b[0], b[1]]);
    let (s, e, m) = (v >> 15, (v >> 10 & 31) as i32, (v & 1023) as f32);
    let f = if e == 0 { m * 2f32.powi(-24) } else { (1.0 + m / 1024.0) * 2f32.powi(e - 15) };
    if s == 1 { -f } else { f }
}
fn open(v: u8) -> f32 { let v = v as f32 / 255.0; if v < 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) } }
fn close(v: f32) -> u8 { let v = v.clamp(0.0, 1.0); ((if v < 0.0031308 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 }) * 255.0 + 0.5) as u8 }

/// Przod na tle, plus to, co swieci, przy rownym swietle.
fn flat(c: &Card, t: &[wgpu::Texture; 3]) -> Vec<u8> {
    let (b, f, g) = (c.read(&t[0], 4), c.read(&t[1], 4), c.read(&t[2], 8));
    let deep = [0.012, 0.085, 0.125];
    (0..b.len() / 4).flat_map(|i| {
        let mut o = [0u8, 0, 0, 255];
        for k in 0..3 {
            let (ba, fa) = (b[i * 4 + 3] as f32 / 255.0, f[i * 4 + 3] as f32 / 255.0);
            let mut v = deep[k] * (1.0 - ba) + open(b[i * 4 + k]) * 0.45;
            v = v * (1.0 - fa) + open(f[i * 4 + k]) * 0.6;
            v += half(&g[i * 8 + k * 2..]);
            o[k] = close(if v > 0.5 { 0.5 + 0.5 * (1.0 - (-(v - 0.5) / 0.5).exp()) } else { v });
        }
        o
    }).collect()
}

/// Maska jak w src/scene.rs, tylko prostsza.
fn mask(q: &Shape, sheet: &Sheet, eye: &Eye, size: Size, open: bool, crushed: Option<u32>) -> Vec<Solid> {
    let wall = WALL.max(2.0 * size.cell as f64);
    let deck = q.ro + q.hump;
    let [tw, tl] = sheet.tube;
    let hurt = crushed.map(|i| i as usize);
    let kind = |x: f64, z: f64| {
        for at in &sheet.tubes {
            let d = (x - at).abs();
            if d < tw / 2.0 + wall && z < deck && z > deck - tl - wall {
                if d >= tw / 2.0 || z < deck - tl { return silnik::STEEL }
                if open { return if z < deck - 1.0 && d < sheet.rocket.diameter / 2.0 { silnik::ROCKET } else { silnik::OPEN } }
                return if z > deck - wall { silnik::STEEL } else { silnik::INTERIOR };
            }
        }
        if q.inside(x, z) {
            let s = q.strong(x);
            if z.abs() < s {
                let room = sheet.rooms.iter().position(|r| x <= r.bow && x > r.stern);
                if hurt.is_some() && room == hurt { return silnik::OPEN }
                if (s - z.abs()).min(q.half + q.r * 0.5 - x.abs()) < wall { return silnik::STEEL }
                if sheet.rooms.iter().any(|r| (x - r.bow).abs() < wall / 2.0 || (x - r.stern).abs() < wall / 2.0) { return silnik::STEEL }
                return silnik::INTERIOR;
            }
            return silnik::FRAME;
        }
        if q.in_sail(x, z) || q.in_fin(x, z) { silnik::STEEL } else { silnik::OPEN }
    };
    (0..size.w * size.h).map(|i| {
        let p = [((i % size.w) as f32 + 0.5) * size.cell, ((i / size.w) as f32 + 0.5) * size.cell];
        let [x, z] = eye.from(p);
        Solid::new(kind(x, z), 0, [0.0; 2])
    }).collect()
}

/// Projekt gracza: inna kolejnosc, duzy garb, dwadziescia cztery mokre rury w dwoch rzedach i rakieta z trzech czlonow.
fn other() -> Project {
    use glebia::model::*;
    let mut p = Project::sixteen();
    p.boat.hull = Hull { diameter: 11.0, length: 104.0, gap: 0.6, ..p.boat.hull };
    p.boat.sections.swap(0, 1);
    p.boat.sail = 40.0;
    p.boat.propeller = Propeller::Skewed;
    p.boat.sail_ice = true;
    if let Some((_, n, tube)) = p.tubes_mut() { *n = 12; tube.wet = true }
    let s = |length| Stage { fuel: Fuel::Solid3, length, burn: 60.0 };
    p.rocket = Rocket { diameter: 1.6, stages: vec![s(5.0), s(2.8), s(1.4)], payload: 900.0, fuel_at_sea: false };
    let _ = p.balance();
    p
}

fn main() {
    let only: Vec<String> = std::env::args().skip(1).collect();
    let inst = wgpu::Instance::new(&wgpu::InstanceDescriptor { backends: wgpu::Backends::PRIMARY, ..Default::default() });
    let ad = pollster::block_on(inst.request_adapter(&wgpu::RequestAdapterOptions { power_preference: wgpu::PowerPreference::HighPerformance, ..Default::default() })).expect("karta");
    // Swiat bierze tyle, ile karta daje; sam Artist miesci sie w Limits::default().
    let (device, queue) = pollster::block_on(ad.request_device(&wgpu::DeviceDescriptor { required_limits: ad.limits(), ..Default::default() }, None)).expect("karta");
    let c = Card { device, queue };
    std::fs::create_dir_all("filmy/art").unwrap();

    let sizes = [("duzy", Size { w: 960, h: 540, cell: 0.25 }), ("maly", Size { w: 480, h: 270, cell: 0.5 })];
    let projects = [("pierwszy", Project::first()), ("spod-fali", Project::under()), ("szesnascie", Project::sixteen()), ("inny", other())];
    let states = [("zamkniete", 0.0, 0.0f32), ("otwarte", 1.0, 0.0), ("pochylony", 0.0, 8f32.to_radians()), ("zgnieciony", 0.0, 0.0), ("alarm", 0.4, 0.0)];
    for (grid, size) in sizes {
        let (w, h) = (size.w * 2, size.h * 2);
        let mut artist = Artist::new(&c.device, &c.queue, w, h);
        let mut world = World::new(&c.device, &c.queue, size);
        for (name, p) in &projects {
            let sheet = p.sheet();
            let q = Shape::of(p, &sheet);
            for (state, lid, tilt) in states {
                let file = format!("{name}-{state}-{grid}");
                if !only.is_empty() && !only.iter().any(|o| file.contains(o.as_str())) { continue }
                let k = 2.0 / size.cell;
                let mid = (q.nose() + q.tail()) as f32 / 2.0;
                let center = [(w as f32 / 2.0) + mid * k, 78.0 * k];
                let n = sheet.tubes.len();
                let away = if lid == 1.0 { n / 2 } else { n };
                let crushed = (state == "zgnieciony").then_some(0);
                let mood = Mood { time: 3.7, lids: vec![lid; n], loaded: (0..n).map(|i| i != away).collect(), power: 0.8, screw: 0.5, alarm: state == "alarm", crushed, strain: if state == "alarm" { 0.98 } else { 0.3 }, age: 1.6 };
                let pose = Pose { at: center, k, tilt };
                let mut missiles = vec![];
                if lid == 1.0 {
                    let x = center[0] - sheet.tubes[away] as f32 * k;
                    missiles.push(Missile { pose: Pose { at: [x + 5.0 * k, 26.0 * k], k, tilt: -0.10 }, burning: 1.0 });
                    missiles.push(Missile { pose: Pose { at: [x, center[1] - 20.0 * k], k, tilt: 0.0 }, burning: 0.0 });
                }
                let art = artist.draw(p, &sheet, &q, &pose, &mood, &missiles);
                let up = if grid == "duzy" { 2 } else { 4 };
                let long = (q.nose() - q.tail()) as f32 * k / 2.0 + 3.0 * k;
                let high = (q.ro + q.sail_high) as f32 * k + 6.0 * k;
                let lift = if missiles.is_empty() { high } else { 64.0 * k };
                let cut = [w as f32 / 2.0 - long, center[1] - lift, w as f32 / 2.0 + long, center[1] + high * 0.62 + if tilt != 0.0 { 5.0 * k } else { 0.0 }];
                let (cw, ch, px) = crop(&flat(&c, artist.textures()), w, h, cut);
                save(&format!("filmy/art/{file}.png"), cw, ch, &px, up);

                // To samo w swiecie: woda, swiatlo i poswiata z silnika.
                let m = size.cell / 2.0;
                let eye = Eye { at: [center[0] * m, center[1] * m], k: 1.0, tilt };
                world.set_sea(Sea { level: 48.0, waves: 1.0, swell: 1.0, wind: 4.0, night: 0.35 });
                world.set_solids(&mask(&q, &sheet, &eye, size, lid == 1.0, crushed));
                world.reset(None);
                let lights: Vec<Light> = artist.lamps().iter().take(60).map(|l| Light { at: [l.at[0] * m, l.at[1] * m], r: 0.2, color: l.color }).collect();
                world.set_lights(&lights);
                world.set_art(art);
                for _ in 0..40 { world.step(1.0 / 60.0) }
                let target = c.device.create_texture(&wgpu::TextureDescriptor {
                    label: None, size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2,
                    format: wgpu::TextureFormat::Rgba8UnormSrgb, usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC, view_formats: &[],
                });
                world.draw(&target.create_view(&Default::default()), wgpu::TextureFormat::Rgba8UnormSrgb, &View::whole(&world, [0.0, 0.0, w as f32, h as f32]));
                let all = c.read(&target, 4);
                let wide = [w as f32 / 2.0 - long, center[1] - lift.max(high + 4.0 * k), w as f32 / 2.0 + long, center[1] + high];
                let (cw, ch, px) = crop(&all, w, h, wide);
                save(&format!("filmy/art/{file}-swiat.png"), cw, ch, &px, up);
                println!("{file}: {} ksztaltow, {} lamp", artist.count(), artist.lamps().len());
            }
        }
        // Czasy: procesor to samo draw(), karta to sto rysunkow naraz minus pusty przebieg.
        let p = &projects[2].1;
        let sheet = p.sheet();
        let q = Shape::of(p, &sheet);
        let mood = Mood { time: 1.0, power: 0.8, ..Default::default() };
        let pose = Pose { at: [w as f32 / 2.0, h as f32 / 2.0], k: 2.0 / size.cell, tilt: 0.05 };
        for _ in 0..20 { artist.draw(p, &sheet, &q, &pose, &mood, &[]); }
        c.device.poll(wgpu::Maintain::Wait);
        let mut cpu = vec![];
        let t = Instant::now();
        for _ in 0..200 { let t = Instant::now(); artist.draw(p, &sheet, &q, &pose, &mood, &[]); cpu.push(t.elapsed().as_secs_f32() * 1e3) }
        c.device.poll(wgpu::Maintain::Wait);
        let all = t.elapsed().as_secs_f32() * 1e3 / 200.0;
        cpu.sort_by(f32::total_cmp);
        println!("{grid}: procesor {:.2} ms (mediana), procesor i karta razem {all:.2} ms na klatke, {}", cpu[100], ad.get_info().name);
    }
}
