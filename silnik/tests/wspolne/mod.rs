//! Karta graficzna bez okna i prosty okret do prob.
#![allow(dead_code)]
use silnik::*;

pub fn gpu() -> (wgpu::Device, wgpu::Queue) {
    let backends = match std::env::var("SILNIK_BACKEND").as_deref() {
        Ok("dx12") => wgpu::Backends::DX12,
        _ => wgpu::Backends::VULKAN,
    };
    let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor { backends, ..Default::default() });
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::HighPerformance,
        ..Default::default()
    }))
    .expect("brak karty graficznej");
    let want = wgpu::Features::TIMESTAMP_QUERY & adapter.features();
    pollster::block_on(adapter.request_device(
        &wgpu::DeviceDescriptor { required_features: want, required_limits: wgpu::Limits::default(), ..Default::default() },
        None,
    ))
    .expect("brak urzadzenia")
}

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

pub struct Shot {
    tex: wgpu::Texture,
    buf: wgpu::Buffer,
    pub w: u32,
    pub h: u32,
}
pub const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;
impl Shot {
    /// Szerokosc podzielna przez 64.
    pub fn new(d: &wgpu::Device, w: u32, h: u32) -> Self {
        let tex = d.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let usage = wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ;
        let buf = d.create_buffer(&wgpu::BufferDescriptor { label: None, size: (w * h * 4) as u64, usage, mapped_at_creation: false });
        Shot { tex, buf, w, h }
    }
    pub fn view(&self) -> wgpu::TextureView {
        self.tex.create_view(&Default::default())
    }
    pub fn read(&self, d: &wgpu::Device, q: &wgpu::Queue) -> Vec<u8> {
        let mut e = d.create_command_encoder(&Default::default());
        let layout = wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(self.w * 4), rows_per_image: None };
        e.copy_texture_to_buffer(self.tex.as_image_copy(), wgpu::TexelCopyBufferInfo { buffer: &self.buf, layout }, self.tex.size());
        q.submit([e.finish()]);
        self.buf.slice(..).map_async(wgpu::MapMode::Read, |_| {});
        d.poll(wgpu::Maintain::Wait);
        let out = self.buf.slice(..).get_mapped_range().to_vec();
        self.buf.unmap();
        out
    }
}
pub fn save_png(path: &str, w: u32, h: u32, data: &[u8]) {
    let mut e = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(path).unwrap()), w, h);
    e.set_color(png::ColorType::Rgba);
    e.set_depth(png::BitDepth::Eight);
    e.write_header().unwrap().write_image_data(data).unwrap();
}
