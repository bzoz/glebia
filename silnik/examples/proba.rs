//! Nagrywa sceny probne bez okna: `cargo run --release --example proba -- 3 --sekundy 8 --klatki 1,2,4`.
//! Sceny: 0 morze, 1 dziura, 2 szasowanie, 3 wyrzut, 4 silnik nad woda, 5 zgniecenie i wybuch, 6 marsz (okno jedzie z okretem).
//! Mniejszy swiat: `--siatka 480x270 --na-oczko 2`. Oplyw kadluba bokiem: `--oplyw 0.2`.

#[path = "../tests/wspolne/mod.rs"]
mod wspolne;
use silnik::*;
use std::io::Write;
use wspolne::*;

struct Scene {
    boat: Option<Boat>,
    rocket: Option<Rocket>,
    rock: Option<f32>,
    level: f32,
    lit: f32,
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let opt = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    let which: u32 = args.first().and_then(|a| a.parse().ok()).unwrap_or(0);
    let length: f32 = opt("--sekundy").and_then(|s| s.parse().ok()).unwrap_or(8.0);
    let stills: Vec<f32> = opt("--klatki").map(|s| s.split(',').filter_map(|x| x.parse().ok()).collect()).unwrap_or_default();
    let film = !args.iter().any(|a| a == "--bez-filmu");
    let night: f32 = opt("--noc").and_then(|s| s.parse().ok()).unwrap_or(1.0);
    let rect: Option<Vec<f32>> = opt("--wycinek").map(|s| s.split(',').filter_map(|x| x.parse().ok()).collect());
    let size = match opt("--siatka").and_then(|s| s.split_once('x').map(|(a, b)| (a.parse().unwrap(), b.parse().unwrap()))) {
        Some((w, h)) => Size { w, h, cell: 240.0 / w as f32 },
        None => Size::default(),
    };
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../filmy");
    std::fs::create_dir_all(dir).unwrap();

    let (d, q) = gpu();
    let started = std::time::Instant::now();
    let per_cell = opt("--na-oczko").and_then(|s| s.parse().ok()).unwrap_or(4);
    let mut world = World::with(&d, &q, Setup { size, per_cell });
    println!("budowa swiata: {:.1} s", started.elapsed().as_secs_f32());

    if let Some(share) = opt("--oplyw").and_then(|s| s.parse().ok()) {
        world.set_flow_around(0, share);
    }
    let mut s = Scene { boat: None, rocket: None, rock: None, level: 45.0, lit: 0.0 };
    let mut waves = 0.9;
    match which {
        1 => s.boat = Some(Boat::new([110.0, 82.0])),
        2 => s.boat = Some(Boat::new([130.0, 80.0])),
        3 => {
            s.boat = Some(Boat { lid: Some(2), ..Boat::new([117.0, 84.0]) });
            s.rocket = Some(Rocket { at: [120.0, 83.3], v: [0.0; 2], tilt: 0.0 });
        }
        4 => {
            s.level = 95.0;
            s.rocket = Some(Rocket { at: [118.0, 82.0], v: [0.0; 2], tilt: 0.04 });
        }
        5 => {
            s.level = 22.0;
            s.boat = Some(Boat::new([130.0, 85.0]));
            waves = 0.5;
        }
        6 => s.boat = Some(Boat { v: [0.0; 2], ..Boat::new([125.0, 74.0]) }),
        _ => {}
    }
    if let Some(w) = opt("--fale").and_then(|s| s.parse().ok()) {
        waves = w;
    }
    let wind = opt("--wiatr").and_then(|s| s.parse().ok()).unwrap_or(4.0);
    world.set_sea(Sea { level: s.level, waves, swell: 1.0, wind, night });
    let mut solids = raster(size, s.boat.as_ref(), s.rocket.as_ref(), s.rock);
    world.set_solids(&solids);
    let mut fill = sea(size, &solids, s.level);
    if which == 0 && !args.iter().any(|a| a == "--spokoj") {
        // Kropla spada do morza.
        for (i, f) in fill.iter_mut().enumerate() {
            let p = [((i as u32 % size.w) as f32 + 0.5) * size.cell, ((i as u32 / size.w) as f32 + 0.5) * size.cell];
            if (p[0] - 80.0).hypot(p[1] - 22.0) < 5.0 {
                *f = 255;
            }
        }
    }
    world.reset(if which == 6 { None } else { Some(&fill) });
    if which == 6 {
        world.reset(Some(&fill));
    }
    let lamps = |b: &Boat| -> Vec<Light> {
        [-42.0, -38.0, -31.0, -25.0, -19.0, -14.0, 14.0, 19.0, 26.0, 32.0, 37.0, 42.0]
            .iter()
            .map(|x| {
                let (sn, cs) = b.tilt.sin_cos();
                let l = [*x, -5.3f32];
                Light { at: [b.at[0] + l[0] * cs - l[1] * sn, b.at[1] + l[0] * sn + l[1] * cs], r: 0.35, color: [1.0, 0.86, 0.60] }
            })
            .collect()
    };
    if let Some(b) = &s.boat {
        world.set_lights(&lamps(b));
        // Przedzial dziobowy i zbiornik balastowy.
        world.set_probes(&[
            [b.at[0] + 29.3, b.at[1] - 6.0, b.at[0] + 44.2, b.at[1] + 6.0],
            [b.at[0] - 34.7, b.at[1] - 0.7, b.at[0] - 16.3, b.at[1] + 6.0],
            [0.0, 0.0, 240.0, 135.0],
        ]);
    } else {
        world.set_probes(&[[0.0, 0.0, 240.0, 135.0]]);
    }

    let shot = Shot::new(&d, 1920, 1080);
    let view = shot.view();
    let path = format!("{dir}/scena{which}.mp4");
    let mut pipe = film.then(|| {
        std::process::Command::new("ffmpeg")
            .args(["-y", "-loglevel", "error", "-f", "rawvideo", "-pix_fmt", "rgba", "-s", "1920x1080", "-r", "30", "-i", "-", "-c:v", "libx264", "-preset", "veryfast", "-crf", "18", "-pix_fmt", "yuv420p", &path])
            .stdin(std::process::Stdio::piped())
            .spawn()
            .expect("ffmpeg")
    });
    let dt = 1.0 / 60.0;
    let frames = (length * 60.0) as u32;
    let start = world.stats().water;
    let mut times: Vec<Stats> = vec![];
    let mut most = 0.0f32;
    for f in 0..frames {
        let t = f as f32 * dt;
        let mut moved = false;
        match which {
            1 => {
                let b = s.boat.as_mut().unwrap();
                if t > 0.5 && !b.hole {
                    b.hole = true;
                    moved = true;
                }
                if t > 5.0 && !b.vent {
                    b.vent = true;
                    moved = true;
                }
            }
            2 => {
                let b = s.boat.unwrap();
                if t > 0.5 && t < 14.0 {
                    world.add(Source { at: [b.at[0] - 25.5, b.at[1] + 0.2], half: [8.0, 0.4], matter: Matter::Air, rate: 14.0, v: [0.0, 0.0], temp: 15.0 });
                }
            }
            3 => {
                let r = s.rocket.as_mut().unwrap();
                if t > 0.6 {
                    let out = r.at[1] < 72.0;
                    let push = if !out { 90.0 } else if s.lit > 0.0 { 24.0 } else if r.at[1] < s.level { -9.8 } else { -2.0 };
                    r.v[1] = (r.v[1] - push * dt).max(-34.0);
                    r.at[1] += r.v[1] * dt;
                    moved = true;
                    if !out {
                        world.add(Source { at: [r.at[0], r.at[1] + 5.1], half: [1.4, 0.5], matter: Matter::Steam, rate: 3.0 * -r.v[1] * 1.6 + 12.0, v: [0.0, 0.0], temp: 500.0 });
                    }
                    if r.at[1] < s.level - 9.0 {
                        s.lit += dt;
                    }
                    if s.lit > 0.0 {
                        exhaust(&mut world, r);
                    }
                }
            }
            4 => {
                let r = s.rocket.as_mut().unwrap();
                r.v[1] = if t < 4.0 { -1.0 } else { (r.v[1] - 7.0 * dt).max(-40.0) };
                r.at[1] += r.v[1] * dt;
                moved = true;
                exhaust(&mut world, r);
            }
            5 => {
                let b = s.boat.as_mut().unwrap();
                if t > 0.7 && !b.crushed {
                    b.crushed = true;
                    moved = true;
                    for k in 0..7 {
                        world.burst(Burst { at: [b.at[0] - 42.0 + 4.0 * k as f32, b.at[1]], half: [2.0, 6.5], what: Mote::Debris, count: 160, v: [0.0, 0.0], spread: 9.0 });
                    }
                }
                if f == 240 {
                    world.blast(Blast { at: [60.0, 60.0], r: 1.6, bar: 60.0, debris: 300, sparks: 700 });
                }
            }
            6 => {
                let speed = (t * 3.0).min(12.0);
                let b = s.boat.as_mut().unwrap();
                // Okret stoi wzgledem okna z dokladnoscia do oczka, okno jedzie w prawo.
                let x = b.at[0] + speed * dt;
                let c = size.cell;
                let k = ((x - 125.0) / c).round();
                b.at[0] = x - k * c;
                b.v = [speed, 0.0];
                if k != 0.0 {
                    world.shift([k as i32, 0]);
                }
                moved = true;
            }
            _ => {}
        }
        if moved {
            solids = raster(size, s.boat.as_ref(), s.rocket.as_ref().filter(|r| r.at[1] > -8.0), s.rock);
            world.set_solids(&solids);
        }
        world.step(dt);
        let still = stills.iter().position(|x| (x * 60.0).round() as u32 == f);
        if f % 2 == 1 || still.is_some() {
            let mut look = View::whole(&world, [0.0, 0.0, 1920.0, 1080.0]);
            if let Some(r) = &rect {
                look.rect = [r[0], r[1], r[2], r[3]];
            }
            world.draw(&view, FORMAT, &look);
            if film || still.is_some() {
                let data = shot.read(&d, &q);
                if let (Some(p), 1) = (&mut pipe, f % 2) {
                    p.stdin.as_mut().unwrap().write_all(&data).unwrap();
                }
                if still.is_some() {
                    save_png(&format!("{dir}/scena{which}-{t:04.1}.png"), 1920, 1080, &data);
                }
            }
        }
        if f % 10 == 5 {
            world.sync();
            let st = world.stats();
            most = most.max(st.total_ms);
            if f % 60 == 5 {
                let r = world.readings();
                print!("t={t:4.1} woda {:.1} m2 ({:+.3}%)", st.water, (st.water / start - 1.0) * 100.0);
                for r in r {
                    print!("  [{:.1}/{:.0} m2, {:.2} bar]", r.water, r.open, r.bar);
                }
                println!();
            }
            times.push(st);
        }
    }
    if let Some(mut p) = pipe {
        drop(p.stdin.take());
        p.wait().unwrap();
        println!("{path}");
    }
    // --- czasy: mediana kazdego etapu ---
    let mut names: Vec<&str> = vec![];
    times.iter().flat_map(|t| t.gpu.iter()).for_each(|g| if !names.contains(&g.0) { names.push(g.0) });
    let median = |mut v: Vec<f32>| {
        v.sort_by(f32::total_cmp);
        v.get(v.len() / 2).copied().unwrap_or(0.0)
    };
    for n in &names {
        println!("{n:10} {:.2} ms", median(times.iter().filter_map(|t| t.gpu.iter().find(|g| g.0 == *n).map(|g| g.1)).collect()));
    }
    println!("razem      {:.2} ms (najwiecej {most:.2})", median(times.iter().map(|t| t.total_ms).collect()));
}

fn exhaust(world: &mut World, r: &Rocket) {
    let (s, c) = r.tilt.sin_cos();
    let at = [r.at[0] - s * 5.0, r.at[1] + c * 5.0];
    let v = 75.0;
    world.add(Source { at, half: [0.7, 0.5], matter: Matter::Fire, rate: 60.0, v: [-s * v + r.v[0], c * v + r.v[1] * 0.3], temp: 2700.0 });
    world.burst(Burst { at, half: [0.5, 0.3], what: Mote::Spark, count: 6, v: [-s * 45.0, c * 45.0], spread: 9.0 });
}
