// Woda: czastki. Cztery na oczko; ich liczba sie nie zmienia, wiec woda nie ginie.
@group(0) @binding(1) var<storage, read_write> parts: array<vec4f>;     // miejsce, predkosc; x < -900: wolne miejsce
@group(0) @binding(2) var<storage, read_write> twist: array<vec4f>;     // pochodne predkosci (APIC)
@group(0) @binding(3) var<storage, read_write> acc: array<atomic<i32>>; // na oczko: waga u, ped u, waga v, ped v, gestosc
@group(0) @binding(4) var solid_tex: texture_2d<i32>;
@group(0) @binding(5) var<storage, read_write> near: array<u32>;        // najblizsze oczko przeciwnego rodzaju
@group(0) @binding(6) var<storage, read_write> uv: array<vec2f>;
@group(0) @binding(7) var<storage, read_write> dots: array<atomic<u32>>; // czastki na pikselach 2w x 2h
@group(0) @binding(8) var<storage, read_write> spare: array<atomic<i32>>; // [0] ile wolnych, dalej ich numery
@group(0) @binding(9) var<storage, read> spawns: array<Spawn>;
@group(0) @binding(10) var<storage, read_write> tally: array<atomic<i32>>; // [0..63] ile jeszcze zassac, [64] utracone, [65] dodane

@group(0) @binding(11) var<storage, read_write> ride: array<vec2f>;  // o ile czastka juz pojechala razem z pobliskim cialem

struct Spawn { at: vec2f, half: vec2f, v: vec2f, first: u32, count: u32 };

const WF = 4096.0;
const MF = 16384.0;
const NONE = 0xffffffffu;
const FAST = 480.0;

fn hard(c: vec2i) -> bool {
    if (c.x < 0 || c.x >= env.w || c.y >= env.h) { return true; }
    if (c.y < 0) { return false; }
    return textureLoad(solid_tex, c, 0).z > 0;
}
fn hard_at(p: vec2f) -> bool { return hard(vec2i(floor(p))); }

// Idzie z a do b i zatrzymuje sie przed sciana; po scianie sie slizga.
fn walk(a: vec2f, b: vec2f) -> vec2f {
    let d = b - a;
    let n = i32(ceil(max(abs(d.x), abs(d.y)) * 2.5));
    if (n <= 0) { return a; }
    let s = d / f32(min(n, 40));
    var p = a;
    for (var i = 0; i < min(n, 40); i++) {
        let q = p + s;
        if (!hard_at(q)) { p = q; continue; }
        if (!hard_at(vec2f(q.x, p.y))) { p.x = q.x; continue; }
        if (!hard_at(vec2f(p.x, q.y))) { p.y = q.y; continue; }
        break;
    }
    return p;
}
// Wypycha z ciala do najblizszego wolnego oczka.
fn free_spot(p: vec2f, s: ptr<function, u32>) -> vec2f {
    let c = vec2i(floor(p));
    if (!hard(c)) { return p; }
    let q = clamp(c, vec2i(0), vec2i(env.w, env.h) - 1);
    if (!hard(q)) { return clamp(p, vec2f(q) + 0.05, vec2f(q) + 0.95); }
    let n = near[at(q)];
    if (n == NONE) { return p; }
    let o = vec2f(f32(n & 0xffffu), f32(n >> 16u));
    return clamp(p, o + 0.05 + 0.25 * roll(s), o + 0.95 - 0.25 * roll(s));
}

// Predkosc ciala, przy ktorym jest czastka; z odleglosci zanika.
fn escort(p: vec2f) -> vec2f {
    let c = vec2i(floor(p));
    if (!inside(c)) { return vec2f(0.0); }
    let me = textureLoad(solid_tex, c, 0);
    if (me.z > 0) { return vec2f(me.xy) * 0.01 / env.cell; }
    let n = near[at(c)];
    if (n == NONE) { return vec2f(0.0); }
    let o = vec2i(i32(n & 0xffffu), i32(n >> 16u));
    let v = vec2f(textureLoad(solid_tex, o, 0).xy) * 0.01 / env.cell;
    return v * smoothstep(14.0, 5.0, length(vec2f(o - c)));
}

// Cialo sie przesunelo: czastka zostaje po swojej stronie sciany, a ta, ktora sciana dogonila, jedzie przed nia.
@compute @workgroup_size(64)
fn settle(@builtin(global_invocation_id) id: vec3u) {
    if (id.x >= env.parts) { return; }
    var p = parts[id.x];
    if (p.x < -900.0) { return; }
    var seed = id.x * 31u + env.frame * 1973u;
    p = vec4f(p.xy - env.scroll, p.zw);
    if (p.x < 0.0 || p.x >= f32(env.w) || p.y >= f32(env.h) || (p.y < 0.0 && env.level < 0.0) || p.y < -4000.0) {
        if (any(env.scroll != vec2f(0.0)) || p.y < 0.0) {
            parts[id.x] = vec4f(-1000.0, 0.0, 0.0, 0.0);
            atomicStore(&spare[1 + atomicAdd(&spare[0], 1)], i32(id.x));
            atomicAdd(&tally[64], 1);
            return;
        }
    }
    let c = vec2i(floor(p.xy));
    if (inside(c)) {
        let d = escort(p.xy) * env.carry - ride[id.x];
        if (any(d != vec2f(0.0))) {
            var a0 = p.xy + d;
            if (hard_at(a0)) { a0 = free_spot(a0, &seed); }
            if (!hard_at(a0)) { p = vec4f(walk(a0, p.xy), p.zw); }
        }
        if (hard_at(p.xy)) { p = vec4f(free_spot(p.xy, &seed), p.zw); }
    }
    ride[id.x] = vec2f(0.0);
    // Zasysanie.
    for (var k = 0u; k < env.nsrc; k++) {
        let s = env.src[k];
        if (s.kind == 0.0 && s.rate < 0.0 && all(abs(p.xy - s.at) <= s.half)) {
            if (atomicSub(&tally[k], 1) > 0) {
                p = vec4f(-1000.0, 0.0, 0.0, 0.0);
                atomicStore(&spare[1 + atomicAdd(&spare[0], 1)], i32(id.x));
                atomicAdd(&tally[64], 1);
                break;
            }
        }
    }
    parts[id.x] = p;
}

// Nowe czastki ze zrodel wody.
@compute @workgroup_size(64)
fn pour(@builtin(global_invocation_id) id: vec3u) {
    var k = 0u;
    loop {
        if (k >= env.nspawn) { return; }
        if (id.x >= spawns[k].first && id.x < spawns[k].first + spawns[k].count) { break; }
        k++;
    }
    let s = spawns[k];
    var seed = id.x * 7919u + env.frame * 104729u;
    var p = s.at;
    for (var i = 0; i < 6; i++) {
        p = s.at + s.half * (vec2f(roll(&seed), roll(&seed)) * 2.0 - 1.0);
        if (!hard_at(p)) { break; }
    }
    if (hard_at(p)) { return; }
    let n = atomicSub(&spare[0], 1);
    if (n <= 0) { atomicAdd(&spare[0], 1); return; }
    let slot = u32(atomicLoad(&spare[n]));
    parts[slot] = vec4f(p, s.v);
    ride[slot] = vec2f(0.0);
    twist[slot] = vec4f(0.0);
    atomicAdd(&tally[65], 1);
}

fn put(i: u32, w: f32, m: f32) {
    atomicAdd(&acc[i], i32(round(w * WF)));
    atomicAdd(&acc[i + 1u], i32(round(w * m * MF)));
}
@compute @workgroup_size(64)
fn scatter(@builtin(global_invocation_id) id: vec3u) {
    if (id.x >= env.parts) { return; }
    let p = parts[id.x];
    if (p.x < 0.0 || p.y < 0.0) { return; }
    let t = twist[id.x];
    let a = p.xy - vec2f(0.0, 0.5);
    let b = p.xy - vec2f(0.5, 0.0);
    let m = p.xy - 0.5;
    let ia = vec2i(floor(a)); let ib = vec2i(floor(b)); let im = vec2i(floor(m));
    let fa = a - vec2f(ia); let fb = b - vec2f(ib); let fm = m - vec2f(im);
    for (var k = 0; k < 4; k++) {
        let o = vec2i(k & 1, k >> 1);
        let f = vec2f(o);
        let ca = ia + o; let cb = ib + o; let cm = im + o;
        if (inside(ca)) {
            let w = abs((1.0 - f - fa).x * (1.0 - f - fa).y);
            put(at(ca) * 5u, w, p.z + dot(t.xy, f - fa));
        }
        if (inside(cb)) {
            let w = abs((1.0 - f - fb).x * (1.0 - f - fb).y);
            put(at(cb) * 5u + 2u, w, p.w + dot(t.zw, f - fb));
        }
        if (inside(cm)) {
            let w = abs((1.0 - f - fm).x * (1.0 - f - fm).y);
            atomicAdd(&acc[at(cm) * 5u + 4u], i32(round(w * WF)));
        }
    }
}

// Predkosc z siatki; sciany oddzielajace dwa oczka ciala nie hamuja (poslizg).
struct Pick { v: vec2f, t: vec4f };
fn pick(p: vec2f) -> Pick {
    var o: Pick;
    for (var axis = 0; axis < 2; axis++) {
        let e = select(vec2f(0.5, 0.0), vec2f(0.0, 0.5), axis == 0);
        let back = select(vec2i(0, 1), vec2i(1, 0), axis == 0);
        let a = p - e;
        let i = vec2i(floor(a));
        let f = a - vec2f(i);
        var val: array<f32, 4>;
        var good: array<bool, 4>;
        var sum = 0.0; var ws = 0.0;
        for (var k = 0; k < 4; k++) {
            let c = i + vec2i(k & 1, k >> 1);
            let w = select(1.0 - f.x, f.x, (k & 1) == 1) * select(1.0 - f.y, f.y, (k >> 1) == 1);
            good[k] = !(hard(c) && hard(c - back)) && c.y >= 0;
            if (good[k] && inside(c)) { val[k] = uv[at(c)][axis]; }
            if (good[k]) { sum += w * val[k]; ws += w; }
        }
        let mean = select(0.0, sum / max(ws, 1e-4), ws > 1e-4);
        for (var k = 0; k < 4; k++) { if (!good[k]) { val[k] = mean; } }
        let gx = mix(val[1] - val[0], val[3] - val[2], f.y);
        let gy = mix(val[2] - val[0], val[3] - val[1], f.x);
        o.v[axis] = mean;
        if (axis == 0) { o.t = vec4f(gx, gy, o.t.zw); } else { o.t = vec4f(o.t.xy, gx, gy); }
    }
    return o;
}

@compute @workgroup_size(64)
fn travel(@builtin(global_invocation_id) id: vec3u) {
    if (id.x >= env.parts) { return; }
    var p = parts[id.x];
    if (p.x < -900.0) { return; }
    var seed = id.x * 131u + env.frame * 7u;
    if (p.y < 0.5) {
        // Ponad oknem swiata woda leci swobodnie i wraca.
        p.w += env.g * env.dt;
        ride[id.x] = vec2f(0.0);
        p = vec4f(p.xy + p.zw * env.dt, p.zw);
        p.x = clamp(p.x, 0.01, f32(env.w) - 0.01);
        parts[id.x] = p;
        return;
    }
    if (hard_at(p.xy)) { return; }
    let a = pick(p.xy);
    let mid = pick(clamp(p.xy + a.v * env.dt * 0.5, vec2f(0.5), vec2f(f32(env.w), f32(env.h)) - 0.5));
    var v = a.v;
    let s = length(v);
    let fast = FAST / env.unit;
    if (s > fast) { v *= fast / s; }
    var step_ = mid.v;
    let ms = length(step_);
    if (ms > fast) { step_ *= fast / ms; }
    // Liczymy w ukladzie pobliskiego ciala: maska przesunie sie dopiero w nastepnej klatce.
    let vs = escort(p.xy);
    let lift = vs * env.ride_dt;
    let q = walk(p.xy, p.xy + (step_ - vs) * env.dt) + lift;
    ride[id.x] = lift;
    parts[id.x] = vec4f(q, v);
    twist[id.x] = clamp(a.t, vec4f(-200.0), vec4f(200.0));
}

@compute @workgroup_size(64)
fn splat(@builtin(global_invocation_id) id: vec3u) {
    if (id.x >= env.parts) { return; }
    let p = parts[id.x].xy;
    if (p.x < 0.0 || p.y < 0.0) { return; }
    let c = vec2u(p * 2.0);
    if (c.x < u32(env.w) * 2u && c.y < u32(env.h) * 2u) { atomicAdd(&dots[c.y * u32(env.w) * 2u + c.x], 1u); }
}

// Okno sie przesunelo albo lustro jest ponad nim: nowe miejsca wypelnia morze z otoczenia.
@compute @workgroup_size(8, 8)
fn expose(@builtin(global_invocation_id) id: vec3u) {
    let c = vec2i(id.xy);
    if (!inside(c) || textureLoad(solid_tex, c, 0).z != 0) { return; }
    let o = c + vec2i(env.scroll);
    let fresh = !inside(o);
    let full = i32(env.per);
    var need = 0;
    if (fresh) { need = full; }
    else if (env.level < 0.0 && c.y < 2) {
        need = full;
        for (var k = 0; k < 4; k++) {
            let d = vec2u(o * 2 + vec2i(k & 1, k >> 1));
            need -= i32(atomicLoad(&dots[d.y * u32(env.w) * 2u + d.x]));
        }
    }
    var seed = at(c) * 17u + env.frame * 9277u;
    for (var k = 0; k < need; k++) {
        let p = vec2f(c) + vec2f(f32(k & 1), f32(k >> 1)) * 0.5 + 0.5 * vec2f(roll(&seed), roll(&seed));
        if (p.y < env.level + wave(p.x, 0.0).x + select(0.0, env.spill, o.y == c.y)) { continue; }
        let n = atomicSub(&spare[0], 1);
        if (n <= 0) { atomicAdd(&spare[0], 1); return; }
        let slot = u32(atomicLoad(&spare[n]));
        parts[slot] = vec4f(p, wave(p.x, p.y - env.level).yz);
        ride[slot] = vec2f(0.0);
        twist[slot] = vec4f(0.0);
        atomicAdd(&tally[65], 1);
    }
}
