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
        let uses = scan(&text);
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

/// Ktorych zasobow uzywa kazda funkcja, takze przez funkcje, ktore wola. Czyta sam tekst WGSL, wiec w przegladarce
/// nie trzeba wozic kompilatora. Warunek: funkcja nie uzywa zasobu i zmiennej lokalnej o tej samej nazwie (pilnuje test).
pub fn scan(text: &str) -> HashMap<String, Vec<(u32, String)>> {
    let clean: String = text.lines().map(|l| l.split("//").next().unwrap_or("")).collect::<Vec<_>>().join("\n");
    let mut words: Vec<&str> = vec![];
    let mut rest = clean.as_str();
    while let Some(c) = rest.chars().next() {
        let n = if c.is_ascii_alphanumeric() || c == '_' {
            rest.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).unwrap_or(rest.len())
        } else {
            c.len_utf8()
        };
        if !c.is_whitespace() {
            words.push(&rest[..n]);
        }
        rest = &rest[n..];
    }
    let mut vars: Vec<(u32, &str)> = vec![];
    let mut funs: Vec<(&str, Vec<&str>)> = vec![];
    let mut i = 0;
    while i < words.len() {
        if words[i] == "@" && words.get(i + 1) == Some(&"binding") {
            let number = words[i + 3].parse().expect("numer wiazania");
            let colon = i + words[i..].iter().position(|w| *w == ":").expect("typ zasobu");
            vars.push((number, words[colon - 1]));
            i = colon;
        } else if words[i] == "fn" {
            let name = words[i + 1];
            let open = i + words[i..].iter().position(|w| *w == "{").expect("tresc funkcji");
            let mut deep = 0;
            let mut end = open;
            loop {
                deep += (words[end] == "{") as i32 - (words[end] == "}") as i32;
                if deep == 0 {
                    break;
                }
                end += 1;
            }
            // Nazwy lokalne przeslaniaja zasoby: parametry i wszystko po let, var, const.
            let own: Vec<&str> = (i..end)
                .filter(|&k| if k < open { words[k + 1] == ":" } else { ["let", "var", "const"].contains(&words[k - 1]) })
                .map(|k| words[k])
                .collect();
            let body = (open..end).filter(|&k| words[k - 1] != "." && !own.contains(&words[k])).map(|k| words[k]).collect();
            funs.push((name, body));
            i = end;
        }
        i += 1;
    }
    let find = |name: &str| funs.iter().position(|f| f.0 == name);
    let all = funs.iter().enumerate().map(|(k, f)| {
        let mut seen = vec![k];
        let mut at = 0;
        while at < seen.len() {
            for w in &funs[seen[at]].1 {
                if let Some(n) = find(w) {
                    if !seen.contains(&n) {
                        seen.push(n);
                    }
                }
            }
            at += 1;
        }
        let used = vars.iter().filter(|v| seen.iter().any(|&n| funs[n].1.contains(&v.1))).map(|v| (v.0, v.1.to_string())).collect();
        (f.0.to_string(), used)
    });
    all.collect()
}

#[cfg(test)]
mod tests {
    use naga::proc::Layouter;

    const COMMON: &str = include_str!("shaders/common.wgsl");
    const LOOK: &str = include_str!("shaders/look.wgsl");

    fn all() -> Vec<(&'static str, String)> {
        vec![
            ("water", [COMMON, include_str!("shaders/water.wgsl")].concat()),
            ("grid", [COMMON, include_str!("shaders/grid.wgsl")].concat()),
            ("press", include_str!("shaders/press.wgsl").into()),
            ("gas", [COMMON, include_str!("shaders/gas.wgsl")].concat()),
            ("probe", [COMMON, include_str!("shaders/probe.wgsl")].concat()),
            ("motes", [COMMON, LOOK, include_str!("shaders/motes.wgsl")].concat()),
            ("light", [COMMON, LOOK, include_str!("shaders/light.wgsl")].concat()),
            ("view", [COMMON, LOOK, include_str!("shaders/view.wgsl")].concat()),
        ]
    }

    /// Skaner widzi to samo co prawdziwy kompilator, a kazdy etap miesci sie w podstawowych limitach WebGPU.
    #[test]
    fn wiazania_i_limity_webgpu() {
        for (label, text) in all() {
            let tree = naga::front::wgsl::parse_str(&text).unwrap_or_else(|e| panic!("{label}: {}", e.emit_to_string(&text)));
            // Puste mozliwosci: zadnych rozszerzen ponad zwykly WGSL.
            let info = naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::empty())
                .validate(&tree)
                .unwrap_or_else(|e| panic!("{label}: {}", e.emit_to_string(&text)));
            let mine = super::scan(&text);
            // Naga przepuszcza zwykle przypisanie do zmiennej atomowej, przegladarki nie.
            for (_, g) in tree.global_variables.iter() {
                let naga::TypeInner::Array { base, .. } = tree.types[g.ty].inner else { continue };
                if matches!(tree.types[base].inner, naga::TypeInner::Atomic(_)) {
                    let start = format!("{}[", g.name.as_ref().unwrap());
                    assert!(!text.lines().any(|l| l.trim_start().starts_with(&start) && l.contains("] =")), "{label}: {start} bez atomicStore");
                }
            }
            let mut sizes = Layouter::default();
            sizes.update(tree.to_ctx()).unwrap();
            for (i, e) in tree.entry_points.iter().enumerate() {
                let f = info.get_entry_point(i);
                let (mut buffers, mut stores, mut samples, mut uniforms) = (0, 0, 0, 0);
                let mut want = vec![];
                for (h, g) in tree.global_variables.iter().filter(|(h, g)| g.binding.is_some() && !f[*h].is_empty()) {
                    let name = g.name.clone().unwrap();
                    want.push((g.binding.as_ref().unwrap().binding, name.clone()));
                    let _ = h;
                    match (&g.space, &tree.types[g.ty].inner) {
                        (naga::AddressSpace::Storage { .. }, _) => buffers += 1,
                        (naga::AddressSpace::Uniform, _) => {
                            uniforms += 1;
                            assert!(sizes[g.ty].size <= 65536, "{label}/{name}: za duzy uniform");
                        }
                        (_, naga::TypeInner::Image { class: naga::ImageClass::Storage { format, access }, .. }) => {
                            stores += 1;
                            assert_eq!(*format, naga::StorageFormat::Rgba16Float, "{label}/{name}");
                            assert_eq!(*access, naga::StorageAccess::STORE, "{label}/{name}");
                        }
                        (_, naga::TypeInner::Image { .. }) => samples += 1,
                        _ => {}
                    }
                }
                let mut got = mine[&e.name].clone();
                (want.sort(), got.sort());
                assert_eq!(want, got, "{label}/{}: skaner widzi inne zasoby", e.name);
                assert!(buffers <= 8 && stores <= 4 && samples <= 16 && uniforms <= 12, "{label}/{}: {buffers} buforow, {stores} do zapisu, {samples} tekstur", e.name);
                assert!(e.workgroup_size.iter().product::<u32>() <= 256, "{label}/{}: za duza grupa", e.name);
            }
        }
    }

    /// Tint (Chrome) odrzuca funkcje z wynikiem, ktorej ostatnia instrukcja nie jest `return`; naga to przepuszcza.
    #[test]
    fn funkcje_koncza_sie_na_return() {
        for (label, text) in all() {
            let clean: String = text.lines().map(|l| l.split("//").next().unwrap_or("").to_string() + "\n").collect();
            for part in clean.split("\nfn ").skip(1).chain(clean.split(") fn ").skip(1)) {
                let open = part.find('{').unwrap();
                if !part[..open].contains("->") {
                    continue;
                }
                // Ostatnia instrukcja na najwyzszym poziomie ciala.
                let (mut depth, mut from, mut last) = (0, open + 1, "");
                for (i, c) in part.char_indices().skip_while(|x| x.0 < open) {
                    depth += (c == '{') as i32 - (c == '}') as i32;
                    if depth == 0 {
                        break;
                    }
                    if depth == 1 && (c == ';' || c == '}') {
                        last = part[from..=i].trim();
                        from = i + 1;
                    }
                }
                assert!(last.starts_with("return"), "{label}: fn {} konczy sie na: {last}", &part[..open]);
            }
        }
    }
}
