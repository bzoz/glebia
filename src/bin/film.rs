//! Nagrywa film albo zrzut bez okna.
//! film plik.mp4|plik.png sekundy [--size 1920x1080] [--dpi 2] [--klatki 30] ["czas:polecenie argumenty" ...]
//! Polecenia: "1:klik Nazwa przycisku", "1:punkt 200 300" (klikniecie w piksel), "1:mysz 200 300", "1:pusc", "1:kolko 2",
//! "1:klawisz Space". Wszystko inne trafia do App::command.

use glebia::app::App;
use glebia::paint::Press;
use glebia::ui::{Input, Key};
use std::io::Write;
use std::process::{Command, Stdio};

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let (out, secs) = (a[0].clone(), a[1].parse::<f32>().expect("sekundy"));
    let size = a.iter().position(|x| x == "--size").map_or("1920x1080".to_string(), |i| a[i + 1].clone());
    let (w, h) = size.split_once('x').map(|(w, h)| (w.parse::<u32>().unwrap(), h.parse::<u32>().unwrap())).unwrap();
    // Na sekunde nagrania; 30 wystarcza do przegladania i jest dwa razy szybsze.
    let fps: u32 = a.iter().position(|x| x == "--klatki").map_or(60, |i| a[i + 1].parse().expect("klatki"));
    let still = out.ends_with(".png");
    let mut script: Vec<(f32, String)> = a[2..].iter().filter_map(|c| { let (t, c) = c.split_once(':')?; Some((t.parse().ok()?, c.to_string())) }).collect();
    script.sort_by(|a, b| a.0.total_cmp(&b.0));

    let inst = wgpu::Instance::new(&wgpu::InstanceDescriptor { backends: glebia::paint::backends(), ..Default::default() });
    let ad = pollster::block_on(inst.request_adapter(&wgpu::RequestAdapterOptions { power_preference: wgpu::PowerPreference::HighPerformance, ..Default::default() })).expect("karta");
    let format = wgpu::TextureFormat::Rgba8UnormSrgb;
    let mut press = pollster::block_on(Press::new(&ad, format));
    let tex = press.device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = tex.create_view(&Default::default());
    let row = (w * 4).div_ceil(256) * 256;
    let buf = press.device.create_buffer(&wgpu::BufferDescriptor { label: None, size: (row * h) as u64, usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ, mapped_at_creation: false });
    let mut make = Command::new("ffmpeg");
    make.args(["-v", "error", "-y", "-f", "rawvideo", "-pix_fmt", "rgba", "-s", &format!("{w}x{h}"), "-r", &fps.to_string(), "-i", "-"]);
    if still { make.args(["-frames:v", "1"]); } else { make.args(["-c:v", "h264_nvenc", "-preset", "p5", "-cq", "21", "-pix_fmt", "yuv420p"]); }
    let mut enc = make.arg(&out).stdin(Stdio::piped()).spawn().expect("ffmpeg");

    let mut app = App::new();
    app.dpi = a.iter().position(|x| x == "--dpi").map_or(1.0, |i| a[i + 1].parse().expect("gestosc"));
    let mut input = Input { mouse: [w as f32 / 2.0, h as f32 - 3.0], ..Default::default() };
    let frames = (secs * fps as f32).max(1.0) as u32;
    let start = std::time::Instant::now();
    let mut lift = false;
    // Dzwiek nagrania do osobnego pliku.
    let wav = a.iter().position(|x| x == "--wav").map(|i| a[i + 1].clone());
    let mut heard: Vec<f32> = vec![];
    for f in 0..frames {
        input.settle();
        if std::mem::take(&mut lift) { (input.left, input.released) = (false, true) }
        while script.first().is_some_and(|c| c.0 <= f as f32 / fps as f32) {
            let c = script.remove(0).1;
            let (name, rest) = c.split_once(' ').unwrap_or((&c, ""));
            let at = || { let q: Vec<f32> = rest.split(' ').map(|x| x.parse().expect("liczba")).collect(); [q[0], q[1]] };
            match name {
                "klik" => {
                    let r = app.marks.iter().find(|m| m.1 == rest).unwrap_or_else(|| panic!("nie ma przycisku {rest}: {:?}", app.marks.iter().map(|m| &m.1).collect::<Vec<_>>())).0;
                    (input.mouse, input.left, input.pressed, lift) = ([r[0] + r[2] / 2.0, r[1] + r[3] / 2.0], true, true, true);
                }
                "punkt" => (input.mouse, input.left, input.pressed, lift) = (at(), true, true, true),
                "chwyc" => (input.mouse, input.left, input.pressed) = (at(), true, true),
                "mysz" => input.mouse = at(),
                "pusc" => lift = true,
                "kolko" => input.wheel = rest.parse().unwrap(),
                "klawisz" => input.keys.push(match rest {
                    "Space" => Key::Space, "Escape" => Key::Escape, "Delete" => Key::Delete, "Enter" => Key::Enter, "Z" => Key::Z, "Y" => Key::Y, "D" => Key::D,
                    "Left" => Key::Left, "Right" => Key::Right, "Up" => Key::Up, "Down" => Key::Down, x => panic!("klawisz {x}"),
                }),
                _ => app.command(name, rest),
            }
        }
        app.draw(&mut press, &input, w, h, 1.0 / fps as f32, &view);
        if wav.is_some() { let n = heard.len(); heard.resize(n + (glebia::sound::RATE / fps as f32) as usize, 0.0); app.sound.fill(&mut heard[n..]) }
        if still && f + 1 < frames { press.device.poll(wgpu::Maintain::Wait); continue }
        let mut e = press.device.create_command_encoder(&Default::default());
        e.copy_texture_to_buffer(tex.as_image_copy(), wgpu::TexelCopyBufferInfo { buffer: &buf, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None } }, tex.size());
        press.queue.submit([e.finish()]);
        buf.slice(..).map_async(wgpu::MapMode::Read, |r| r.unwrap());
        press.device.poll(wgpu::Maintain::Wait);
        {
            let all = buf.slice(..).get_mapped_range();
            let pipe = enc.stdin.as_mut().unwrap();
            for y in 0..h { pipe.write_all(&all[(y * row) as usize..][..(w * 4) as usize]).unwrap() }
        }
        buf.unmap();
    }
    drop(enc.stdin.take());
    assert!(enc.wait().unwrap().success());
    if let Some(p) = wav {
        let (n, rate) = (heard.len() as u32 * 2, glebia::sound::RATE as u32);
        let mut b: Vec<u8> = vec![];
        for q in [&b"RIFF"[..], &(36 + n).to_le_bytes(), b"WAVEfmt ", &16u32.to_le_bytes(), &1u16.to_le_bytes(), &1u16.to_le_bytes(), &rate.to_le_bytes(), &(rate * 2).to_le_bytes(), &2u16.to_le_bytes(), &16u16.to_le_bytes(), b"data", &n.to_le_bytes()] { b.extend(q) }
        for q in &heard { b.extend(((q * 32767.0) as i16).to_le_bytes()) }
        std::fs::write(p, b).unwrap();
    }
    println!("{frames} klatek w {:.1} s", start.elapsed().as_secs_f32());
}
