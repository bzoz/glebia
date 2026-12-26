// Ozdobne czastki: iskry, odlamki, babelki i krople. Niczego nie licza, tylko cieszą oko.
struct Mote { p: vec2f, v: vec2f, kind: f32, life: f32, seed: f32, full: f32 };
struct Burst { at: vec2f, half: vec2f, v: vec2f, spread: f32, kind: f32, first: u32, count: u32, p0: u32, p1: u32 };
@group(0) @binding(1) var<storage, read_write> motes: array<Mote>;
@group(0) @binding(2) var<storage, read> bursts: array<Burst, 64>;
@group(0) @binding(3) var<storage, read_write> head: array<atomic<u32>>;
@group(0) @binding(4) var matter_tex: texture_2d<f32>;
@group(0) @binding(5) var flow_tex: texture_2d<f32>;
@group(0) @binding(6) var gas_tex: texture_2d<f32>;
@group(0) @binding(7) var foam_tex: texture_2d<f32>;
@group(0) @binding(8) var solid_tex: texture_2d<i32>;
@group(0) @binding(9) var samp: sampler;
@group(0) @binding(10) var<storage, read> motes_in: array<Mote>;

// Pierwsza polowa czastek (look.half) jest dla gry, druga dla zjawisk z siatki.
fn world() -> vec2f { return vec2f(f32(env.w), f32(env.h)); }
fn hard(p: vec2f) -> bool {
    let c = vec2i(floor(p));
    return inside(c) && textureLoad(solid_tex, c, 0).z > 0;
}
fn life_of(kind: f32, r: f32) -> f32 {
    if (kind == 1.0) { return 0.5 + 1.6 * r * r; }
    if (kind == 2.0 || kind == 5.0) { return 5.0 + 8.0 * r; }
    if (kind == 3.0) { return 3.0 + 9.0 * r; }
    return 1.0 + 2.0 * r;
}

@compute @workgroup_size(64)
fn birth(@builtin(global_invocation_id) id: vec3u) {
    var k = 0u;
    loop {
        if (k >= look.nburst) { return; }
        if (id.x >= bursts[k].first && id.x < bursts[k].first + bursts[k].count) { break; }
        k++;
    }
    let b = bursts[k];
    var s = id.x * 7919u + env.frame * 31337u;
    let ang = roll(&s) * 6.2831853;
    let far = sqrt(roll(&s));
    let to = vec2f(cos(ang), sin(ang));
    var m: Mote;
    m.p = b.at + to * far * b.half;
    m.v = b.v + to * b.spread * (0.15 + 0.85 * roll(&s));
    m.kind = b.kind;
    m.seed = roll(&s);
    m.life = life_of(b.kind, roll(&s));
    m.full = m.life;
    motes[(look.head + id.x) % look.half] = m;
}

@compute @workgroup_size(8, 8)
fn emit(@builtin(global_invocation_id) id: vec3u) {
    var s = id.x * 1973u + id.y * 9277u + env.frame * 26699u;
    let c = vec2i(id.xy) * 2 + vec2i(i32(roll(&s) * 2.0), i32(roll(&s) * 2.0));
    if (!inside(c)) { return; }
    let p = vec2f(c) + vec2f(roll(&s), roll(&s));
    if (hard(p)) { return; }
    let uv = p / world();
    let m = textureLoad(matter_tex, c, 0);
    let foam = textureSampleLevel(foam_tex, samp, uv, 0.0).x;
    let gas = textureSampleLevel(gas_tex, samp, uv, 0.0);
    let v = textureSampleLevel(flow_tex, samp, uv, 0.0).xy / env.cell;
    // Wieksze oczko zastepuje kilka mniejszych, wiec rodzi czesciej.
    let dt = look.dt * env.unit * env.unit;
    let slow = 1.0 / env.unit;
    var kind = 0.0;
    var vel = v;
    let r = roll(&s);
    if (m.x > 0.6) {
        if (r < smoothstep(0.12, 0.9, foam) * 2.2 * dt) { kind = 3.0; }
    } else if (gas.w > 1.3) {
        if (r < 0.7 * dt) { kind = 1.0; vel = v * (0.6 + 0.8 * roll(&s)) + (vec2f(roll(&s), roll(&s)) - 0.5) * 60.0 * slow; }
    } else if (m.x > 0.04 && length(v) > 22.0 * slow) {
        if (r < 5.0 * dt) { kind = 4.0; vel = v * (0.8 + 0.6 * roll(&s)) + (vec2f(roll(&s), roll(&s)) - 0.5) * 16.0 * slow; }
    }
    if (kind == 0.0) { return; }
    var q: Mote;
    q.p = p; q.v = vel; q.kind = kind; q.seed = roll(&s);
    q.life = life_of(kind, roll(&s)); q.full = q.life;
    motes[look.half + atomicAdd(&head[0], 1u) % look.half] = q;
}

@compute @workgroup_size(64)
fn live(@builtin(global_invocation_id) id: vec3u) {
    if (id.x >= look.half * 2u) { return; }
    var m = motes[id.x];
    if (m.kind == 0.0) { return; }
    let dt = look.dt;
    m.p -= env.scroll;
    m.life -= dt;
    if (m.life <= 0.0 || m.p.x < 0.0 || m.p.x >= world().x || m.p.y >= world().y || m.p.y * env.unit < -400.0) { m.kind = 0.0; motes[id.x] = m; return; }
    let uv = clamp(m.p, vec2f(0.5), world() - 0.5) / world();
    let wet = m.p.y > 0.0 && textureSampleLevel(matter_tex, samp, uv, 0.0).x > 0.5;
    let v = textureSampleLevel(flow_tex, samp, uv, 0.0).xy / env.cell;
    let g = env.g;
    if (m.kind == 1.0) {
        if (wet) { m.life -= dt * 6.0; m.v = mix(m.v, v, 1.0 - exp(-14.0 * dt)); }
        else { m.v.y += g * 0.7 * dt; m.v = mix(m.v, v, 1.0 - exp(-1.6 * dt)); }
    } else if (m.kind == 2.0 || m.kind == 5.0) {
        if (wet) { m.v = mix(m.v, v + vec2f(0.0, 5.0 + 9.0 * m.seed) / env.unit, 1.0 - exp(-3.5 * dt)); } else { m.v.y += g * dt; m.v *= exp(-0.12 * dt); }
    } else if (m.kind == 3.0) {
        let wob = sin(env.time * (5.0 + 4.0 * m.seed) + m.seed * 90.0) * 2.4;
        m.v = mix(m.v, v + vec2f(wob, -(2.0 + 6.0 * m.seed)) / env.unit, 1.0 - exp(-9.0 * dt));
        if (!wet) { m.life = min(m.life, 0.12); m.v = v; }
    } else {
        m.v.y += g * dt;
        m.v = mix(m.v, v, 1.0 - exp(-0.9 * dt));
        if (wet) { m.kind = 0.0; }
    }
    let q = m.p + m.v * dt;
    if (hard(q)) {
        if (!hard(vec2f(q.x, m.p.y))) { m.v.y *= -0.35; m.v.x *= 0.7; m.p.x = q.x; }
        else if (!hard(vec2f(m.p.x, q.y))) { m.v.x *= -0.35; m.p.y = q.y; }
        else { m.v = vec2f(0.0); if (hard(m.p)) { m.kind = 0.0; } }
    } else { m.p = q; }
    motes[id.x] = m;
}

struct MV { @builtin(position) at: vec4f, @location(0) @interpolate(flat) color: vec4f };
@vertex
fn mote_vs(@builtin(vertex_index) i: u32) -> MV {
    let m = motes_in[i / 6u];
    var o: MV;
    o.at = vec4f(-3.0, -3.0, 0.0, 1.0);
    if (m.kind == 0.0) { return o; }
    let k = i % 6u;
    var corner = vec2f(f32(k == 1u || k == 2u || k == 4u), f32(k == 2u || k == 4u || k == 5u));
    var big = 1.0;
    let left = m.life / max(m.full, 0.01);
    var col = vec4f(0.0);
    let base = floor(m.p * 2.0);
    if (m.kind == 1.0) { col = vec4f(flame(0.5 + 2.0 * left) * 0.9, 0.0); }
    else if (m.kind == 2.0 || m.kind == 5.0) {
        big = select(select(1.0, 2.0, m.seed > 0.45), 3.0, m.seed > 0.88);
        let hot = smoothstep(m.full - 1.4, m.full, m.life) * f32(m.kind == 5.0);
        col = vec4f(mix(vec3f(0.030, 0.028, 0.030), vec3f(0.085, 0.075, 0.070), fract(m.seed * 7.0)) + flame(hot * 1.2) * 0.5, 1.0);
    } else if (m.kind == 3.0) {
        big = select(1.0, 2.0, m.seed > 0.86);
        col = vec4f(0.42, 0.72, 0.76, 1.0) * (0.30 + 0.45 * fract(m.seed * 13.0)) * min(left * 5.0, 1.0);
    } else { col = vec4f(0.55, 0.72, 0.78, 1.0) * 0.55 * min(left * 3.0, 1.0); }
    // Szybkie iskry i krople zostawiaja kreske.
    var px = base + corner * big;
    if (m.kind == 1.0 || m.kind == 4.0) {
        let d = m.v * 2.0 / 60.0;
        if (max(abs(d.x), abs(d.y)) > 1.0 && corner.x + corner.y > 0.5) {
            let along = select(vec2f(1.0, 0.0), vec2f(0.0, 1.0), abs(d.y) > abs(d.x));
            if (dot(corner, along) > 0.5) { px += -d; }
        }
    }
    o.at = vec4f(px / (world() * 2.0) * vec2f(2.0, -2.0) + vec2f(-1.0, 1.0), 0.0, 1.0);
    o.color = col;
    return o;
}
@fragment
fn mote_fs(i: MV) -> @location(0) vec4f { return i.color; }
