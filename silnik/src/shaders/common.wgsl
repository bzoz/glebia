// Wspolne dla wszystkich przebiegow. Miejsca w oczkach, predkosci w oczkach na sekunde, y w dol.
// q to cisnienie przeskalowane: q * kq = nadcisnienie w Pa.
struct Src {
    at: vec2f, half: vec2f,
    v: vec2f, rate: f32, kind: f32,   // rate: ile przybywa na sekunde w oczku; kind 0 woda, 1 gaz
    gas: vec4f,                       // para, dym, sadza, zar
};
struct Env {
    w: i32, h: i32, parts: u32, frame: u32,
    dt: f32, time: f32, cell: f32, g: f32,
    level: f32, kq: f32, ratio: f32, wind: f32,
    night: f32, qscale: f32, nsrc: u32, nspawn: u32,
    scroll: vec2f, carry: f32, pull: f32,
    ride_dt: f32, spill: f32,
    unit: f32,                        // oczko / 0,25 m: stale strojone na pelnej siatce skaluja sie przez to
    per: f32,                         // czastek wody w pelnym oczku
    flow: vec4f,                      // oplyw bokiem: ulamek predkosci scian (< 0 wylaczony), numer ciala, ile czastek za rufe, zapas
    hull: vec4f,                      // to cialo: od x, do x, od y; jak daleko od niego morze oddaje i bierze wode
    spots: f32, pace: f32, rest_a: f32, rest_b: f32, // ile oczek na liscie za rufa, czas klatki
    waves: array<vec4f, 6>,           // amplituda, liczba falowa, czestosc, faza
    src: array<Src, 64>,
};
@group(0) @binding(0) var<uniform> env: Env;

fn hash(p: vec2f) -> f32 {
    var q = fract(vec3f(p.xyx) * 0.1031);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}
fn vnoise(p: vec2f) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2f(1.0, 0.0)), u.x), mix(hash(i + vec2f(0.0, 1.0)), hash(i + vec2f(1.0, 1.0)), u.x), u.y);
}
fn fbm(p: vec2f) -> f32 {
    return vnoise(p) * 0.5 + vnoise(p * 2.1 + 17.0) * 0.27 + vnoise(p * 4.3 + 5.0) * 0.15 + vnoise(p * 8.9 + 31.0) * 0.08;
}
fn scramble(n: u32) -> u32 {
    var x = n * 747796405u + 2891336453u;
    x = ((x >> ((x >> 28u) + 4u)) ^ x) * 277803737u;
    return (x >> 22u) ^ x;
}
fn roll(s: ptr<function, u32>) -> f32 {
    *s = scramble(*s);
    return f32(*s >> 8u) / 16777216.0;
}
fn at(c: vec2i) -> u32 { return u32(c.y * env.w + c.x); }
fn inside(c: vec2i) -> bool { return c.x >= 0 && c.y >= 0 && c.x < env.w && c.y < env.h; }
// Fala morska: wychylenie w dol (x) i predkosc (yz) na glebokosci d oczek pod lustrem.
fn wave(x: f32, d: f32) -> vec3f {
    var o = vec3f(0.0);
    for (var i = 0; i < 6; i++) {
        let w = env.waves[i];
        let a = w.y * x - w.z * env.time + w.w;
        let e = w.x * exp(-w.y * max(d, 0.0));
        o += vec3f(-w.x * cos(a), e * w.z * cos(a), -e * w.z * sin(a));
    }
    return o;
}
