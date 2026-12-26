//! Swiat z czastek w probie: ile kosztuje klatka po stronie procesora i karty.
use glebia::{model::{trial::*, *}, scene::Scene, shape::Shape};
use std::time::Instant;

#[test]
fn klatka_swiata_jest_szybka() {
    let inst = wgpu::Instance::new(&wgpu::InstanceDescriptor { backends: glebia::paint::backends(), ..Default::default() });
    // GLEBIA_KARTA=amd mierzy na innej karcie, bo przegladarka czesto bierze uklad zintegrowany.
    let want = std::env::var("GLEBIA_KARTA").unwrap_or_default().to_lowercase();
    let named = || inst.enumerate_adapters(glebia::paint::backends()).into_iter().find(|a| a.get_info().name.to_lowercase().contains(&want));
    let ad = if want.is_empty() { pollster::block_on(inst.request_adapter(&wgpu::RequestAdapterOptions { power_preference: wgpu::PowerPreference::HighPerformance, ..Default::default() })) } else { named() }.expect("karta");
    println!("{:?}", ad.get_info());
    let (d, q) = pollster::block_on(ad.request_device(&wgpu::DeviceDescriptor { required_limits: wgpu::Limits::default(), required_features: ad.features() & wgpu::Features::TIMESTAMP_QUERY, ..Default::default() }, None)).expect("urzadzenie");
    let p = Project::under();
    for setup in [silnik::Setup::HIGH, silnik::Setup::MEDIUM, silnik::Setup::LOW, silnik::Setup { per_cell: 2, ..silnik::Setup::LOW }] {
        let size = setup.size;
        let mut t = Trial::new(&p, Sea::default());
        t.submerge(30.0);
        let shape = Shape::of(&p, &t.sheet);
        let s = Instant::now();
        let mut scene = Scene::new(&d, &q, setup);
        println!("{}x{} po {}: budowa {:.0} ms", size.w, size.h, setup.per_cell, s.elapsed().as_secs_f32() * 1e3);
        let tex = d.create_texture(&wgpu::TextureDescriptor { label: None, size: wgpu::Extent3d { width: 1600, height: 900, depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2, format: wgpu::TextureFormat::Rgba8UnormSrgb, usage: wgpu::TextureUsages::RENDER_ATTACHMENT, view_formats: &[] });
        let view = tex.create_view(&Default::default());
        let (mut cpu, mut all) = (vec![], vec![]);
        for _ in 0..90 {
            let s = Instant::now();
            t.step(1.0 / 60.0);
            scene.step(&t, &shape, None, 1.0 / 60.0, 1.0 / 60.0);
            scene.draw(&t, &view, tex.format(), [200.0, 50.0, 1200.0, 850.0], 800.0, (14.0, 90.0));
            cpu.push(s.elapsed().as_secs_f32() * 1e3);
            d.poll(wgpu::Maintain::Wait);
            all.push(s.elapsed().as_secs_f32() * 1e3);
        }
        for v in [&mut cpu, &mut all] { v.sort_by(f32::total_cmp) }
        println!("  procesor {:.2} ms, z karta {:.2} ms (mediana), najdluzej {:.1}", cpu[45], all[45], all[89]);
        println!("  {:?}", scene.stats());
    }
}
