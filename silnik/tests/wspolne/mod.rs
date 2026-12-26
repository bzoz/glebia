//! Karta graficzna bez okna i zrzuty obrazu.
#![allow(dead_code)]
mod lodz;
#[allow(unused_imports)]
pub use lodz::*;

pub fn gpu() -> (wgpu::Device, wgpu::Queue) {
    gpu_with(wgpu::Features::TIMESTAMP_QUERY)
}
/// Zawsze z podstawowymi limitami WebGPU; cechy tylko te, o ktore prosimy i ktore karta ma.
pub fn gpu_with(features: wgpu::Features) -> (wgpu::Device, wgpu::Queue) {
    // Testy ida rownolegle, a sterownik potrafi odmowic, gdy kilka urzadzen powstaje naraz.
    static TURN: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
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
    let want = features & adapter.features();
    pollster::block_on(adapter.request_device(
        &wgpu::DeviceDescriptor { required_features: want, required_limits: wgpu::Limits::default(), ..Default::default() },
        None,
    ))
    .expect("brak urzadzenia")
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
