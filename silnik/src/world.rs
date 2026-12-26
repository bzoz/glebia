//! Szkielet: sygnatury juz obowiazuja, tresc powstaje.
use crate::api::*;

pub struct World {
    size: Size,
    solids: wgpu::Texture,
    blank: wgpu::TextureView,
    queue: wgpu::Queue,
    readings: Vec<Reading>,
}

impl World {
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue, size: Size) -> World {
        let tex = |format| {
            device.create_texture(&wgpu::TextureDescriptor {
                label: None,
                size: wgpu::Extent3d { width: size.w, height: size.h, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            })
        };
        let blank = tex(wgpu::TextureFormat::Rgba16Float).create_view(&Default::default());
        World { size, solids: tex(wgpu::TextureFormat::Rgba16Sint), blank, queue: queue.clone(), readings: vec![] }
    }
    pub fn size(&self) -> Size {
        self.size
    }
    pub fn reset(&mut self, _fill: Option<&[u8]>) {}
    pub fn set_sea(&mut self, _sea: Sea) {}
    pub fn set_solids(&mut self, solids: &[Solid]) {
        assert_eq!(solids.len(), (self.size.w * self.size.h) as usize);
        self.queue.write_texture(
            self.solids.as_image_copy(),
            bytemuck::cast_slice(solids),
            wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(self.size.w * 8), rows_per_image: None },
            self.solids.size(),
        );
    }
    pub fn solids_texture(&self) -> &wgpu::Texture {
        &self.solids
    }
    pub fn shift(&mut self, _cells: [i32; 2]) {}
    pub fn add(&mut self, _s: Source) {}
    pub fn blast(&mut self, _b: Blast) {}
    pub fn burst(&mut self, _b: Burst) {}
    pub fn set_lights(&mut self, _lights: &[Light]) {}
    pub fn set_probes(&mut self, rects: &[[f32; 4]]) {
        self.readings = vec![Reading::default(); rects.len()];
    }
    pub fn step(&mut self, _dt: f32) {}
    pub fn readings(&self) -> &[Reading] {
        &self.readings
    }
    pub fn body(&self, _id: usize) -> BodyForce {
        BodyForce::default()
    }
    pub fn stats(&self) -> Stats {
        Stats::default()
    }
    pub fn textures(&self) -> Textures<'_> {
        let b = &self.blank;
        Textures { matter: b, flow: b, gas: b, motes: b, light: b, light_dir: b }
    }
    pub fn set_art(&mut self, _art: Art) {}
    pub fn draw(&mut self, _target: &wgpu::TextureView, _format: wgpu::TextureFormat, _view: &View) {}
}
