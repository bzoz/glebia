//! Czy swiat trzyma sie fizyki: szczelnosc, ilosc wody, spokoj, brak NaN.
mod wspolne;
use silnik::*;
use wspolne::*;

const DT: f32 = 1.0 / 60.0;

fn small() -> Size {
    Size { w: 640, h: 360, cell: 0.25 }
}

fn make(size: Size, level: f32, waves: f32) -> World {
    make_with(Setup { size, ..Setup::HIGH }, level, waves)
}
fn make_with(setup: Setup, level: f32, waves: f32) -> World {
    let (d, q) = gpu();
    let mut w = World::with(&d, &q, setup);
    w.set_sea(Sea { level, waves, swell: 1.0, wind: 4.0, night: 1.0 });
    w
}

/// Wysokosc lustra nad kazda kolumna oczek [m od gory].
fn surface(w: &World) -> Vec<f32> {
    let (a, s) = (w.read("alpha"), w.size());
    let (wide, high) = (s.w as usize, s.h as usize);
    (0..wide)
        .map(|x| {
            let y = (1..high).find(|y| a[y * wide + x] > 0.5).unwrap();
            let (up, down) = (a[(y - 1) * wide + x], a[y * wide + x]);
            (y as f32 - 0.5 + (0.5 - up) / (down - up)) * s.cell
        })
        .collect()
}

fn sane(parts: &[[f32; 4]]) {
    assert!(parts.iter().flatten().all(|x| x.is_finite()), "NaN w czastkach");
}

fn calm(setup: Setup, seconds: u32) {
    let s = setup.size;
    let mut w = make_with(setup, 30.0, 0.0);
    w.reset(None);
    let start = w.dump();
    for i in 0..60 * seconds {
        w.step(DT);
        if i % 120 == 0 {
            w.sync();
        }
    }
    let end = w.dump();
    sane(&end);
    assert_eq!(start.len(), end.len(), "ubylo albo przybylo wody");
    let top = surface(&w);
    let mean = top.iter().sum::<f32>() / top.len() as f32;
    let worst = top.iter().map(|d| (d - mean).abs()).fold(0.0, f32::max);
    let rms = (end.iter().map(|p| p[2] * p[2] + p[3] * p[3]).sum::<f32>() / end.len() as f32).sqrt();
    let alpha = w.read("alpha");
    let (wide, high) = (s.w as usize, s.h as usize);
    let inner: Vec<f32> = (high / 2..high - 10).flat_map(|y| alpha[y * wide + 10..(y + 1) * wide - 10].to_vec()).collect();
    let full = inner.iter().sum::<f32>() / inner.len() as f32;
    let noise = (inner.iter().map(|a| (a - full).powi(2)).sum::<f32>() / inner.len() as f32).sqrt();
    println!("{} x {}, {} na oczko, {seconds} s: lustro {mean:.2} +-{worst:.3} m, predkosc rms {rms:.4} m/s, gestosc {full:.3} +-{noise:.3}", s.w, s.h, setup.per_cell);
    assert!((mean - 30.0).abs() < 0.3, "poziom uciekl na {mean} m");
    assert!(worst < 0.35 + 0.5 * (s.cell - 0.25), "lustro sie wykrzywilo o {worst} m");
    assert!(rms < 0.08, "woda sama sie rozbujala: {rms} m/s");
}
#[test]
fn spokojne_morze_zostaje_spokojne() {
    calm(Setup { size: small(), per_cell: 4 }, 30);
}
#[test]
fn spokojne_morze_na_malej_siatce() {
    calm(Setup::LOW, 30);
    calm(Setup { per_cell: 2, ..Setup::LOW }, 30);
}

/// Gleboko pod lustrem woda jest pelna: bez pustek, z cisnieniem slupa wody, takze gdy okno schodzi razem z okretem.
#[test]
fn gleboka_woda_nie_pieni_sie() {
    for (setup, level) in [(Setup::LOW, -20.0), (Setup::LOW, -80.0), (Setup::MEDIUM, -80.0), (Setup::LOW, -250.0)] {
        let s = setup.size;
        let mut w = make_with(setup, level, 1.0);
        w.set_flow_around(0, 0.2);
        let boat = |v: f32| raster(s, Some(&Boat { v: [0.0, v], ..Boat::new([120.0, 80.0]) }), None, None);
        w.set_solids(&boat(0.0));
        w.reset(None);
        let mut deep = level;
        // Cisnienie nad okretem i to, ktore daje slup wody [bar].
        let (wide, high) = (s.w as usize, s.h as usize);
        let bars = |w: &World, deep: f32| {
            let q = w.read("q")[high / 5 * wide + wide / 2];
            (q * 1000.0 * s.cell * s.cell / DT * 1e-5, ((high / 5) as f32 * s.cell + 0.5 * s.cell - deep) * 0.0981)
        };
        for i in 0..60 * 10 {
            if i == 299 { println!("stoi: {:.2?} bar", bars(&w, deep)) }
            // Od polowy okno zjezdza o oczko co 10 krokow.
            if i > 300 && i % 10 == 0 {
                deep -= s.cell;
                w.set_sea(Sea { level: deep, waves: 1.0, swell: 1.0, wind: 4.0, night: 1.0 });
                w.shift([0, 1]);
            }
            w.step(DT);
            if i % 60 == 0 {
                w.sync();
            }
        }
        sane(&w.dump());
        let a = w.read("alpha");
        // Z dala od okretu i brzegow.
        let open: Vec<usize> = (4..high - 4).filter(|y| *y < high * 2 / 5 || *y > high * 4 / 5).flat_map(|y| (4..wide - 4).map(move |x| y * wide + x)).collect();
        let mean = open.iter().map(|i| a[*i]).sum::<f32>() / open.len() as f32;
        let holes = open.iter().filter(|i| a[**i] < 0.5).count() as f32 / open.len() as f32;
        let (bar, want) = bars(&w, deep);
        println!("{} x {}, lustro {level}: gestosc {mean:.3}, pustki {:.3}%, {bar:.2} bar zamiast {want:.2}", s.w, s.h, holes * 100.0);
        assert!((0.93..1.1).contains(&mean), "gestosc {mean}");
        assert!(holes < 0.001, "pustki {holes}");
        assert!((bar - want).abs() < 1.0, "cisnienie {bar}, a slup wody daje {want}");
    }
}

/// Dokladnie to, co daje kazda przegladarka z WebGPU: podstawowe limity, zadnych cech, zadnego czekania.
#[test]
fn dziala_na_podstawowym_webgpu() {
    for setup in [Setup::HIGH, Setup::LOW] {
        let (d, q) = gpu_with(wgpu::Features::empty());
        assert_eq!(d.features(), wgpu::Features::empty());
        assert_eq!(d.limits(), wgpu::Limits::default());
        d.push_error_scope(wgpu::ErrorFilter::Validation);
        d.push_error_scope(wgpu::ErrorFilter::OutOfMemory);
        let mut w = World::with(&d, &q, setup);
        w.set_flow_around(0, 0.2);
        w.set_probes(&[[0.0, 0.0, 240.0, 135.0]]);
        let boat = Boat::new([120.0, 80.0]);
        let shot = Shot::new(&d, 640, 360);
        for i in 0..6 {
            w.set_solids(&raster(setup.size, Some(&Boat { v: [2.0, 0.0], ..boat }), None, None));
            if i == 0 {
                w.reset(None);
            }
            w.shift([1, 0]);
            w.add(Source { at: [120.0, 60.0], half: [1.0, 1.0], matter: Matter::Air, rate: 10.0, v: [0.0; 2], temp: 15.0 });
            w.add(Source { at: [20.0, 60.0], half: [1.0, 1.0], matter: Matter::Water, rate: 10.0, v: [0.0; 2], temp: 15.0 });
            w.blast(Blast { at: [40.0, 60.0], r: 1.0, bar: 10.0, debris: 20, sparks: 20 });
            w.step(1.0 / 30.0);
            w.draw(&shot.view(), FORMAT, &View::whole(&w, [0.0, 0.0, 640.0, 360.0]));
        }
        // Obraz nie jest pusty.
        let image = shot.read(&d, &q);
        assert!(image.chunks(4).filter(|p| p[2] > 30).count() > 50_000);
        assert!(pollster::block_on(d.pop_error_scope()).is_none());
        assert_eq!(pollster::block_on(d.pop_error_scope()).map(|e| e.to_string()), None);
        // Bez sync(): pomiary same dochodza z poprzednich klatek; zajeta karta potrzebuje ich wiecej.
        for _ in 0..200 {
            if w.readings()[0].water > 0.0 {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
            w.step(1.0 / 30.0);
        }
        assert!(w.readings()[0].water > 10_000.0, "brak pomiarow: {:?}", w.readings()[0]);
        assert_eq!(w.stats().total_ms, 0.0);
    }
}

/// Zamkniete pudlo o scianach na 2 oczka, w srodku powietrze.
fn crate_at(s: Size, x: f32, y: f32, v: [f32; 2]) -> Vec<Solid> {
    let mut m = vec![Solid::default(); (s.w * s.h) as usize];
    let (x0, y0) = ((x / s.cell).round() as i32, (y / s.cell).round() as i32);
    let (w, h) = (56, 32);
    for j in 0..h {
        for i in 0..w {
            let (cx, cy) = (x0 + i, y0 + j);
            if cx < 0 || cy < 0 || cx >= s.w as i32 || cy >= s.h as i32 {
                continue;
            }
            let wall = i < 2 || j < 2 || i >= w - 2 || j >= h - 2;
            m[(cy * s.w as i32 + cx) as usize] = Solid::new(if wall { STEEL } else { INTERIOR }, 0, v);
        }
    }
    m
}
fn inside(parts: &[[f32; 4]], c: f32, x: f32, y: f32) -> usize {
    let (x, y) = ((x / c).round() * c, (y / c).round() * c);
    parts.iter().filter(|p| p[0] > x + 2.0 * c && p[0] < x + 54.0 * c && p[1] > y + 2.0 * c && p[1] < y + 30.0 * c).count()
}

#[test]
fn kadlub_na_dwa_oczka_nie_przecieka() {
    leaks(Setup { size: small(), per_cell: 4 }, &[0.0, 5.0, 20.0, 60.0]);
}
#[test]
fn kadlub_nie_przecieka_na_malej_siatce() {
    leaks(Setup::LOW, &[5.0, 30.0, 60.0]);
    leaks(Setup { per_cell: 2, ..Setup::LOW }, &[60.0]);
}
fn leaks(setup: Setup, speeds: &[f32]) {
    let s = setup.size;
    let far = [s.w as f32 * s.cell - 60.0 * s.cell, s.h as f32 * s.cell - 40.0 * s.cell];
    for &speed in speeds {
        for along in [[1.0f32, 0.0], [0.0, 1.0]] {
            let mut w = make_with(setup, 20.0, 0.5);
            let (mut x, mut y) = (40.0f32, 40.0f32);
            w.set_solids(&crate_at(s, x, y, [0.0; 2]));
            w.reset(None);
            let start = w.dump().len();
            for i in 0..240 {
                // Tam i z powrotem, z przyspieszeniem do pelnej predkosci.
                let a = (i as f32 * DT * 2.0 * std::f32::consts::PI / (if along[0] > 0.0 { 4.0 } else { 1.6 })).sin();
                let v = [along[0] * speed * a.max(-1.0), along[1] * speed * a * 0.99];
                x = (x + v[0] * DT).clamp(4.0, far[0]);
                y = (y + v[1] * DT).clamp(24.0, far[1]);
                if speed > 0.0 {
                    w.set_solids(&crate_at(s, x, y, v));
                }
                w.step(DT);
                if i % 60 == 0 {
                    w.sync();
                }
            }
            w.sync();
            let end = w.dump();
            sane(&end);
            // Czastki jada z cialem o klatke naprzod: porownujemy z miejscem, w ktorym bedzie maska.
            let got = inside(&end, s.cell, x, y);
            println!("oczko {} m, {speed} m/s {along:?}: w srodku {got} czastek, razem {} z {start}", s.cell, end.len());
            assert_eq!(end.len(), start, "woda zniknela pod cialem");
            assert!(got <= 2, "przecieklo {got} czastek przy {speed} m/s");
        }
    }
}

#[test]
fn dziura_zalewa_i_wyrownuje_cisnienie() {
    let s = small();
    let mut w = make(s, 20.0, 0.3);
    let mut m = crate_at(s, 60.0, 50.0, [0.0; 2]);
    w.set_solids(&m);
    w.reset(None);
    w.set_probes(&[[60.5, 50.5, 73.5, 57.5], [0.0, 0.0, 160.0, 90.0]]);
    for _ in 0..60 {
        w.step(DT);
    }
    w.sync();
    assert_eq!(w.readings()[0].water, 0.0);
    // Dziura 1 m w dnie: woda spreza powietrze do cisnienia morza (ok. 3,7 bar), wiec zostaje ok. 1/3,5 objetosci.
    for j in 30..32 {
        for i in 24..28 {
            m[((200 + j) * s.w + 240 + i) as usize] = Solid::default();
        }
    }
    w.set_solids(&m);
    for i in 0..60 * 12 {
        w.step(DT);
        if i % 60 == 0 {
            w.sync();
            print!("{:.0} ", w.readings()[0].water);
        }
    }
    w.sync();
    let r = w.readings()[0];
    println!("\nw srodku {:.1} z {:.1} m2, {:.2} bar", r.water, r.open, r.bar);
    let part = r.water / r.open;
    assert!((0.45..0.9).contains(&part), "zalane {part}");
    assert!((2.4..4.4).contains(&r.bar), "cisnienie {}", r.bar);
}

#[test]
fn szasowanie_wypycha_wode() {
    let s = small();
    let mut w = make(s, 20.0, 0.3);
    let mut m = crate_at(s, 60.0, 50.0, [0.0; 2]);
    // Zbiornik otwarty od dolu, pelen wody.
    for j in 0..32u32 {
        for i in 0..56u32 {
            let k = ((200 + j) * s.w + 240 + i) as usize;
            if m[k].material == INTERIOR || (j >= 30 && (20..36).contains(&i)) {
                m[k] = Solid::default();
            }
        }
    }
    w.set_solids(&m);
    w.reset(None);
    w.set_probes(&[[60.5, 50.5, 73.5, 57.5]]);
    w.step(DT);
    w.sync();
    let before = w.readings()[0].water;
    for i in 0..60 * 8 {
        if i < 60 * 6 {
            w.add(Source { at: [67.0, 51.0], half: [4.0, 0.4], matter: Matter::Air, rate: 18.0, v: [0.0; 2], temp: 15.0 });
        }
        w.step(DT);
        if i % 60 == 0 {
            w.sync();
        }
    }
    w.sync();
    let after = w.readings()[0].water;
    println!("zbiornik {before:.1} -> {after:.1} m2");
    assert!(after < before * 0.25, "zbiornik nie oproznil sie: {after}");
}

#[test]
fn zrodla_wody_licza_sie_dokladnie() {
    let s = small();
    let mut w = make(s, 45.0, 0.3);
    w.reset(None);
    let start = w.dump().len() as f32;
    for i in 0..120 {
        w.add(Source { at: [80.0, 30.0], half: [1.0, 1.0], matter: Matter::Water, rate: 20.0, v: [8.0, 0.0], temp: 15.0 });
        w.step(DT);
        if i % 60 == 0 {
            w.sync();
        }
    }
    let end = w.dump();
    sane(&end);
    let added = (end.len() as f32 - start) * 0.0625 / 4.0;
    println!("dolane {added:.2} m2 z 40");
    assert!((added - 40.0).abs() < 0.1);
}

#[test]
fn wybuch_nie_psuje_liczb() {
    let s = small();
    let mut w = make(s, 30.0, 0.8);
    w.reset(None);
    let start = w.dump().len();
    for i in 0..60 * 8 {
        if i % 100 == 20 {
            w.blast(Blast { at: [40.0 + i as f32 * 0.2, 34.0 + (i % 7) as f32 * 5.0], r: 2.0, bar: 100.0, debris: 200, sparks: 200 });
        }
        w.step(DT);
        if i % 60 == 0 {
            w.sync();
        }
    }
    let end = w.dump();
    sane(&end);
    assert_eq!(start, end.len());
    assert!(w.read("q").iter().all(|x| x.is_finite()));
}
