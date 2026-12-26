//! Cienka warstwa nad wgpu: zasoby maja nazwy takie jak zmienne w WGSL, a przebieg sam znajduje te, ktorych uzywa.

use std::collections::HashMap;

#[derive(Clone)]
pub enum Res {
    Buf(wgpu::Buffer),
    Tex(wgpu::TextureView),
    Smp(wgpu::Sampler),
}

pub struct Module {
    shader: wgpu::ShaderModule,
    /// Dla kazdego punktu wejscia: numer wiazania i nazwa zmiennej.
    uses: HashMap<String, Vec<(u32, String)>>,
}

pub struct Kit {
    pub device: wgpu::Device,
    pub names: HashMap<String, Res>,
}

pub struct Pass {
    pub pipe: wgpu::ComputePipeline,
    pub bind: wgpu::BindGroup,
    pub groups: [u32; 3],
}
impl Pass {
    pub fn run(&self, p: &mut wgpu::ComputePass) {
        self.run_n(p, self.groups);
    }
    pub fn run_n(&self, p: &mut wgpu::ComputePass, g: [u32; 3]) {
        p.set_pipeline(&self.pipe);
        p.set_bind_group(0, &self.bind, &[]);
        p.dispatch_workgroups(g[0], g[1], g[2]);
    }
}

impl Kit {
    pub fn module(&self, label: &str, parts: &[&str]) -> Module {
        let text = parts.concat();
        let tree = naga::front::wgsl::parse_str(&text).unwrap_or_else(|e| panic!("{label}: {}", e.emit_to_string(&text)));
        let info = naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::all())
            .validate(&tree)
            .unwrap_or_else(|e| panic!("{label}: {}", e.emit_to_string(&text)));
        let uses = tree
            .entry_points
            .iter()
            .enumerate()
            .map(|(i, e)| {
                let f = info.get_entry_point(i);
                let list = tree
                    .global_variables
                    .iter()
                    .filter(|(h, g)| g.binding.is_some() && !f[*h].is_empty())
                    .map(|(_, g)| (g.binding.as_ref().unwrap().binding, g.name.clone().unwrap()))
                    .collect();
                (e.name.clone(), list)
            })
            .collect();
        let source = wgpu::ShaderSource::Wgsl(text.into());
        Module { shader: self.device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some(label), source }), uses }
    }

    /// `swap`: nazwa w shaderze -> nazwa zasobu, gdy sa rozne.
    fn bind(&self, layout: &wgpu::BindGroupLayout, uses: &[&[(u32, String)]], swap: &[(&str, &str)]) -> wgpu::BindGroup {
        let mut entries: Vec<wgpu::BindGroupEntry> = vec![];
        for (binding, name) in uses.iter().flat_map(|u| u.iter()) {
            if entries.iter().any(|e| e.binding == *binding) {
                continue;
            }
            let key = swap.iter().find(|s| s.0 == name).map_or(name.as_str(), |s| s.1);
            let resource = match self.names.get(key).unwrap_or_else(|| panic!("brak zasobu {key}")) {
                Res::Buf(b) => b.as_entire_binding(),
                Res::Tex(t) => wgpu::BindingResource::TextureView(t),
                Res::Smp(s) => wgpu::BindingResource::Sampler(s),
            };
            entries.push(wgpu::BindGroupEntry { binding: *binding, resource });
        }
        self.device.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout, entries: &entries })
    }

    pub fn pass(&self, m: &Module, name: &str, groups: [u32; 3], swap: &[(&str, &str)]) -> Pass {
        let pipe = self.device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some(name),
            layout: None,
            module: &m.shader,
            entry_point: Some(name),
            compilation_options: Default::default(),
            cache: None,
        });
        let bind = self.bind(&pipe.get_bind_group_layout(0), &[&m.uses[name]], swap);
        Pass { pipe, bind, groups }
    }

    pub fn again(&self, m: &Module, name: &str, like: &Pass, groups: [u32; 3], swap: &[(&str, &str)]) -> Pass {
        let bind = self.bind(&like.pipe.get_bind_group_layout(0), &[&m.uses[name]], swap);
        Pass { pipe: like.pipe.clone(), bind, groups }
    }

    pub fn paint(&self, m: &Module, (vs, fs): (&str, &str), format: wgpu::TextureFormat, blend: Option<wgpu::BlendState>) -> wgpu::RenderPipeline {
        self.device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(fs),
            layout: None,
            vertex: wgpu::VertexState { module: &m.shader, entry_point: Some(vs), compilation_options: Default::default(), buffers: &[] },
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &m.shader,
                entry_point: Some(fs),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState { format, blend, write_mask: wgpu::ColorWrites::ALL })],
            }),
            multiview: None,
            cache: None,
        })
    }
    pub fn paint_bind(&self, m: &Module, (vs, fs): (&str, &str), pipe: &wgpu::RenderPipeline, swap: &[(&str, &str)]) -> wgpu::BindGroup {
        self.bind(&pipe.get_bind_group_layout(0), &[&m.uses[vs], &m.uses[fs]], swap)
    }

    pub fn buffer(&mut self, name: &str, bytes: u64, usage: wgpu::BufferUsages) -> wgpu::Buffer {
        let usage = usage | wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC;
        let b = self.device.create_buffer(&wgpu::BufferDescriptor { label: Some(name), size: bytes.max(16), usage, mapped_at_creation: false });
        self.names.insert(name.into(), Res::Buf(b.clone()));
        b
    }
    pub fn storage(&mut self, name: &str, bytes: u64) -> wgpu::Buffer {
        self.buffer(name, bytes, wgpu::BufferUsages::STORAGE)
    }
    pub fn texture(&mut self, name: &str, w: u32, h: u32, format: wgpu::TextureFormat, storage: bool) -> wgpu::Texture {
        let mut usage = wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST | wgpu::TextureUsages::COPY_SRC;
        if storage {
            usage |= wgpu::TextureUsages::STORAGE_BINDING;
        }
        let t = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some(name),
            size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage,
            view_formats: &[],
        });
        self.names.insert(name.into(), Res::Tex(t.create_view(&Default::default())));
        t
    }
    pub fn view(&self, name: &str) -> &wgpu::TextureView {
        match &self.names[name] {
            Res::Tex(t) => t,
            _ => panic!("{name} to nie tekstura"),
        }
    }
    pub fn buf(&self, name: &str) -> &wgpu::Buffer {
        match &self.names[name] {
            Res::Buf(b) => b,
            _ => panic!("{name} to nie bufor"),
        }
    }
}
