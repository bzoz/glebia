// Wspolne dla obrazu: okno, barwy. Dolaczane za common.wgsl.
struct Look {
    field: vec4f,      // pole na ekranie [px]
    org: vec2f,        // piksel sceny w lewym gornym rogu pola
    scale: f32,        // pikseli ekranu na piksel sceny
    white: f32,
    top: f32, dt: f32, motes: f32, front: f32,
    pan: vec2f,        // przebyta droga okna w pikselach sceny
    back: f32, glow: f32,
    flash: vec4f,      // miejsce [oczka], promien, sekundy temu
    nlight: u32, nburst: u32, head: u32, half: u32,
};
@group(0) @binding(20) var<uniform> look: Look;

fn scene() -> vec2f { return vec2f(f32(env.w), f32(env.h)) * 2.0; }
fn lin(c: vec3f) -> vec3f { return pow(c, vec3f(2.2)); }
fn lum(c: vec3f) -> f32 { return dot(c, vec3f(0.25, 0.6, 0.15)); }
// Ogien: goraco 0..3 na ciemna czerwien, pomarancz, zolc i biel.
fn flame(h: f32) -> vec3f {
    let a = mix(vec3f(0.0), vec3f(0.55, 0.035, 0.004), smoothstep(0.12, 0.45, h));
    let b = mix(a, vec3f(2.0, 0.42, 0.03), smoothstep(0.4, 0.95, h));
    let c = mix(b, vec3f(4.2, 1.75, 0.28), smoothstep(0.9, 1.6, h));
    return mix(c, vec3f(8.0, 5.6, 3.2), smoothstep(1.5, 2.6, h));
}
