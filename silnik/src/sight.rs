//! Obraz: ozdobne czastki, swiatlo (kaskady radiancji), skladanie sceny, poswiata i przeniesienie na ekran.

use crate::api::*;
use crate::kit::{Kit, Module, Pass, Res};
use crate::world::{begin, Clock, HDR};
use bytemuck::{Pod, Zeroable};

const FLOORS: u32 = 5;
const BLOOM: usize = 6;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Look {
    field: [f32; 4],
    org: [f32; 2],
    scale: f32,
    white: f32,
    top: f32,
    dt: f32,
    motes: f32,
    front: f32,
    pan: [f32; 2],
    back: f32,
    glow: f32,
    flash: [f32; 4],
    nlight: u32,
    nburst: u32,
    head: u32,
    half: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Spray {
    at: [f32; 2],
    half: [f32; 2],
    v: [f32; 2],
    spread: f32,
    kind: f32,
    first: u32,
    count: u32,
    pad: [u32; 2],
}

struct Film {
    pipe: wgpu::RenderPipeline,
    bind: Vec<wgpu::BindGroup>,
}

pub(crate) struct Sight {
    birth: Pass,
    emit: [Pass; 2],
    live: Pass,
    dust: Film,
    fog: [Pass; 2],
    mips: Vec<Pass>,
    beams: Vec<Pass>,
    gather: Pass,
    module: Module,
    compose: Film,
    bright: Film,
    down: Vec<Film>,
    up: Vec<Film>,
    last: Option<(wgpu::TextureFormat, Film)>,
    art_on: [bool; 3],
    art_new: Option<Art>,
    nlight: u32,
    head: u32,
    /// Polowa miejsc na ozdoby; na mniejszej siatce jest ich mniej.
    half: u32,
    pan: [f32; 2],
    seen: f32,
    flash: ([f32; 2], f32, f32),
    pub(crate) bursts: Vec<Burst>,
}

const COMMON: &str = include_str!("shaders/common.wgsl");
const LOOK: &str = include_str!("shaders/look.wgsl");
const GASES: [(&str, &str); 2] = [("gas_a", "foam_a"), ("gas_b", "foam_b")];

impl Sight {
    pub(crate) fn new(kit: &mut Kit, queue: &wgpu::Queue, size: Size) -> Sight {
        let (w, h) = (size.w, size.h);
        let half = (w * h / 16).next_power_of_two().clamp(4096, 32_768);
        let uniform = wgpu::BufferUsages::UNIFORM;
        kit.buffer("look", std::mem::size_of::<Look>() as u64, uniform);
        kit.storage("motes_buf", half as u64 * 64);
        kit.storage("bursts", 64 * std::mem::size_of::<Spray>() as u64);
        kit.storage("head", 16);
        kit.storage("lamps", 64 * 32);
        kit.texture("motes", w * 2, h * 2, HDR, false);
        kit.texture("scene", w * 2, h * 2, HDR, false);
        let probes = [w.div_ceil(2), h.div_ceil(2)];
        kit.texture("light", probes[0], probes[1], HDR, true);
        kit.texture("light_dir", probes[0], probes[1], HDR, true);
        for name in ["none_back", "none_front", "none_glow"] {
            kit.texture(name, 1, 1, HDR, false);
        }
        for (a, b) in [("back_art", "none_back"), ("front_art", "none_front"), ("glow_art", "none_glow")] {
            let v = kit.view(b).clone();
            kit.names.insert(a.into(), Res::Tex(v));
        }
        let slot = (0..FLOORS).map(|n| (probes[0] + (1 << n) - 1 >> n) * (probes[1] + (1 << n) - 1 >> n) * (4 << (2 * n))).max().unwrap();
        kit.storage("rays", slot as u64 * FLOORS as u64 * 16);
        // Osrodek z czterema pietrami zmniejszen.
        let fog = kit.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("medium"),
            size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
            mip_level_count: 4,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: HDR,
            usage: wgpu::TextureUsages::STORAGE_BINDING | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        kit.names.insert("medium".into(), Res::Tex(fog.create_view(&Default::default())));
        for m in 0..4 {
            let v = fog.create_view(&wgpu::TextureViewDescriptor { base_mip_level: m, mip_level_count: Some(1), ..Default::default() });
            kit.names.insert(format!("medium{m}"), Res::Tex(v));
        }
        let soft = kit.device.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        kit.names.insert("soft".into(), Res::Smp(soft));

        let dust = kit.module("motes", &[COMMON, LOOK, include_str!("shaders/motes.wgsl")]);
        let light = kit.module("light", &[COMMON, LOOK, include_str!("shaders/light.wgsl")]);
        let module = kit.module("view", &[COMMON, LOOK, include_str!("shaders/view.wgsl")]);
        let over = Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING);

        let gasy = |k: usize| [("gas_tex", GASES[k].0), ("foam_tex", GASES[k].1), ("flow_tex", "flow"), ("motes", "motes_buf")];
        let emit = [0, 1].map(|k| kit.pass(&dust, "emit", [w.div_ceil(16), h.div_ceil(16), 1], &gasy(k)));
        let pipe = kit.paint(&dust, ("mote_vs", "mote_fs"), HDR, over);
        let bind = kit.paint_bind(&dust, ("mote_vs", "mote_fs"), &pipe, &[("motes_in", "motes_buf")]);
        let cells = [w.div_ceil(8), h.div_ceil(8), 1];
        let fog = [0, 1].map(|k| kit.pass(&light, "fog", cells, &[("gas_tex", GASES[k].0), ("foam_tex", GASES[k].1), ("motes_tex", "motes"), ("out", "medium0")]));
        let mips = (1..4u32)
            .map(|m| kit.pass(&light, "mip", [(w >> m).div_ceil(8), (h >> m).div_ceil(8), 1], &[("medium", &format!("medium{}", m - 1)), ("out", &format!("medium{m}")), ("samp", "soft")]))
            .collect();
        let mut beams = vec![];
        for n in (0..FLOORS).rev() {
            let name = format!("floor{n}");
            let b = kit.buffer(&name, 16, uniform);
            queue.write_buffer(&b, 0, bytemuck::cast_slice(&[probes[0], probes[1], slot, n]));
            beams.push(kit.pass(&light, "beam", [slot.div_ceil(64), 1, 1], &[("floor_", &name), ("samp", "soft")]));
        }
        let gather = kit.pass(&light, "gather", [probes[0].div_ceil(8), probes[1].div_ceil(8), 1], &[("floor_", "floor0"), ("out", "light"), ("out_dir", "light_dir")]);

        // --- poswiata ---
        for k in 0..BLOOM {
            let s = [(w * 2) >> (k + 1), (h * 2) >> (k + 1)].map(|x| x.max(1));
            kit.texture(&format!("bloom{k}"), s[0], s[1], HDR, false);
        }
        let film = |fs: &str, a: &str, blend| {
            let pipe = kit.paint(&module, ("full_vs", fs), HDR, blend);
            let bind = vec![kit.paint_bind(&module, ("full_vs", fs), &pipe, &[("tex_a", a)])];
            Film { pipe, bind }
        };
        let add = Some(wgpu::BlendState {
            color: wgpu::BlendComponent { src_factor: wgpu::BlendFactor::One, dst_factor: wgpu::BlendFactor::One, operation: wgpu::BlendOperation::Add },
            alpha: wgpu::BlendComponent::REPLACE,
        });
        let bright = film("bright_fs", "scene", None);
        let down = (1..BLOOM).map(|k| film("down_fs", &format!("bloom{}", k - 1), None)).collect();
        let up = (1..BLOOM).rev().map(|k| film("up_fs", &format!("bloom{k}"), add)).collect();
        let pipe2 = kit.paint(&module, ("full_vs", "compose_fs"), HDR, None);
        let mut s = Sight {
            birth: kit.pass(&dust, "birth", [1, 1, 1], &[("motes", "motes_buf")]),
            emit,
            live: kit.pass(&dust, "live", [half / 32, 1, 1], &[("motes", "motes_buf"), ("flow_tex", "flow")]),
            dust: Film { pipe, bind: vec![bind] },
            fog,
            mips,
            beams,
            gather,
            compose: Film { pipe: pipe2, bind: vec![] },
            module,
            bright,
            down,
            up,
            last: None,
            art_on: [false; 3],
            art_new: None,
            nlight: 0,
            head: 0,
            half,
            pan: [0.0; 2],
            seen: 0.0,
            flash: ([0.0; 2], 0.0, -1.0),
            bursts: vec![],
        };
        s.rebind(kit);
        s
    }

    fn rebind(&mut self, kit: &Kit) {
        self.compose.bind = GASES
            .iter()
            .map(|g| {
                let swap = [("gas_tex", g.0), ("foam_tex", g.1), ("motes_tex", "motes"), ("light_tex", "light"), ("dir_tex", "light_dir"), ("flow_tex", "flow")];
                kit.paint_bind(&self.module, ("full_vs", "compose_fs"), &self.compose.pipe, &swap)
            })
            .collect();
    }

    pub(crate) fn clear(&mut self, kit: &Kit, e: &mut wgpu::CommandEncoder) {
        e.clear_buffer(kit.buf("motes_buf"), 0, None);
        self.flash.2 = -1.0;
        self.pan = [0.0; 2];
    }
    pub(crate) fn flash(&mut self, at: [f32; 2], r: f32) {
        self.flash = (at, r, 0.0);
    }
    pub(crate) fn art(&mut self, art: Art) {
        self.art_new = Some(art);
    }
    pub(crate) fn lights(&mut self, kit: &Kit, queue: &wgpu::Queue, lights: &[Light], cell: f32) {
        let list: Vec<[f32; 8]> = lights
            .iter()
            .take(64)
            .map(|l| [l.at[0] / cell, l.at[1] / cell, l.r / cell, 0.0, l.color[0], l.color[1], l.color[2], 0.0])
            .collect();
        self.nlight = list.len() as u32;
        if !list.is_empty() {
            queue.write_buffer(kit.buf("lamps"), 0, bytemuck::cast_slice(&list));
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn draw(
        &mut self,
        kit: &mut Kit,
        queue: &wgpu::Queue,
        clock: &mut Clock,
        e: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        format: wgpu::TextureFormat,
        view: &View,
        turn: usize,
        time: f32,
        size: Size,
    ) {
        if let Some(art) = self.art_new.take() {
            self.art_on = [art.back.is_some(), art.front.is_some(), art.glow.is_some()];
            for (name, none, v) in [("back_art", "none_back", art.back), ("front_art", "none_front", art.front), ("glow_art", "none_glow", art.glow)] {
                let v = v.unwrap_or_else(|| kit.view(none).clone());
                kit.names.insert(name.into(), Res::Tex(v));
            }
            self.rebind(kit);
            let cells = self.fog[0].groups;
            for k in 0..2 {
                let light = kit.module("light", &[COMMON, LOOK, include_str!("shaders/light.wgsl")]);
                self.fog[k] = kit.again(&light, "fog", &self.fog[k], cells, &[("gas_tex", GASES[k].0), ("foam_tex", GASES[k].1), ("motes_tex", "motes"), ("out", "medium0")]);
            }
        }
        if self.last.as_ref().is_none_or(|l| l.0 != format) {
            let pipe = kit.paint(&self.module, ("full_vs", "final_fs"), format, None);
            let bind = vec![kit.paint_bind(&self.module, ("full_vs", "final_fs"), &pipe, &[("tex_a", "scene"), ("tex_b", "bloom0")])];
            self.last = Some((format, Film { pipe, bind }));
        }
        let dt = (time - self.seen).clamp(0.0, 0.1);
        self.seen = time;
        if self.flash.2 >= 0.0 {
            self.flash.2 += dt;
        }
        let px = 2.0 / size.cell;
        let scale = view.field[2] / ((view.rect[2] - view.rect[0]) * px);
        let mut sprays: Vec<Spray> = vec![];
        let mut count = 0u32;
        for b in self.bursts.drain(..) {
            if sprays.len() == 64 || b.count == 0 || dt == 0.0 {
                continue;
            }
            let kind = match b.what {
                Mote::Spark => 1.0,
                Mote::Debris => 2.0,
                Mote::Bubble => 3.0,
                Mote::Drop => 4.0,
                Mote::Ember => 5.0,
            };
            let n = b.count.min(self.half - count);
            let c = |v: [f32; 2]| v.map(|x| x / size.cell);
            sprays.push(Spray { at: c(b.at), half: c(b.half), v: c(b.v), spread: b.spread / size.cell, kind, first: count, count: n, pad: [0; 2] });
            count += n;
        }
        if !sprays.is_empty() {
            queue.write_buffer(kit.buf("bursts"), 0, bytemuck::cast_slice(&sprays));
        }
        let look = Look {
            field: view.field,
            org: [view.rect[0] * px, view.rect[1] * px],
            scale,
            white: view.white,
            top: view.top,
            dt,
            motes: 1.0,
            front: self.art_on[1] as u32 as f32,
            pan: self.pan,
            back: self.art_on[0] as u32 as f32,
            glow: self.art_on[2] as u32 as f32,
            flash: [self.flash.0[0] / size.cell, self.flash.0[1] / size.cell, self.flash.1 / size.cell, self.flash.2],
            nlight: self.nlight,
            nburst: sprays.len() as u32,
            head: self.head,
            half: self.half,
        };
        self.head = (self.head + count) % self.half;
        queue.write_buffer(kit.buf("look"), 0, bytemuck::bytes_of(&look));

        if dt > 0.0 {
            let mut p = begin(e, clock, "ozdoby");
            if count > 0 {
                self.birth.run_n(&mut p, [count.div_ceil(64), 1, 1]);
            }
            self.emit[turn].run(&mut p);
            self.live.run(&mut p);
        }
        paint(e, clock, "ozdoby", kit.view("motes"), Some(wgpu::Color::TRANSPARENT), &self.dust, 0, self.half * 12);
        {
            let mut p = begin(e, clock, "swiatlo");
            self.fog[turn].run(&mut p);
            self.mips.iter().for_each(|x| x.run(&mut p));
            self.beams.iter().for_each(|x| x.run(&mut p));
            self.gather.run(&mut p);
        }
        paint(e, clock, "obraz", kit.view("scene"), Some(wgpu::Color::BLACK), &self.compose, turn, 3);
        paint(e, clock, "obraz", kit.view("bloom0"), Some(wgpu::Color::BLACK), &self.bright, 0, 3);
        for (k, f) in self.down.iter().enumerate() {
            paint(e, clock, "obraz", kit.view(&format!("bloom{}", k + 1)), Some(wgpu::Color::BLACK), f, 0, 3);
        }
        for (k, f) in self.up.iter().enumerate() {
            paint(e, clock, "obraz", kit.view(&format!("bloom{}", BLOOM - 2 - k)), None, f, 0, 3);
        }
        paint(e, clock, "obraz", target, None, &self.last.as_ref().unwrap().1, 0, 3);
    }

    pub(crate) fn slid(&mut self, by: [f32; 2]) {
        self.pan[0] += by[0];
        self.pan[1] += by[1];
    }
}

#[allow(clippy::too_many_arguments)]
fn paint(e: &mut wgpu::CommandEncoder, clock: &mut Clock, name: &'static str, view: &wgpu::TextureView, clear: Option<wgpu::Color>, film: &Film, bind: usize, verts: u32) {
    let timestamp_writes = clock.span(name).map(|(query_set, i)| wgpu::RenderPassTimestampWrites {
        query_set,
        beginning_of_pass_write_index: Some(i),
        end_of_pass_write_index: Some(i + 1),
    });
    let load = clear.map_or(wgpu::LoadOp::Load, wgpu::LoadOp::Clear);
    let mut r = e.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some(name),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment { view, resolve_target: None, ops: wgpu::Operations { load, store: wgpu::StoreOp::Store } })],
        timestamp_writes,
        ..Default::default()
    });
    r.set_pipeline(&film.pipe);
    r.set_bind_group(0, &film.bind[bind], &[]);
    r.draw(0..verts, 0..1);
}
