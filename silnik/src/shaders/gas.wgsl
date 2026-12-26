// Para, dym, sadza i zar w powietrzu oraz napowietrzenie wody, na siatce dwa razy gestszej.
@group(0) @binding(1) var samp: sampler;
@group(0) @binding(2) var flow_tex: texture_2d<f32>;
@group(0) @binding(3) var gas_in: texture_2d<f32>;
@group(0) @binding(4) var foam_in: texture_2d<f32>;
@group(0) @binding(5) var gas_mid: texture_2d<f32>;
@group(0) @binding(6) var gas_out: texture_storage_2d<rgba16float, write>;
@group(0) @binding(7) var foam_out: texture_storage_2d<rgba16float, write>;
@group(0) @binding(8) var matter_tex: texture_2d<f32>;
@group(0) @binding(9) var matter_out: texture_storage_2d<rgba16float, write>;
@group(0) @binding(10) var<storage, read> alpha: array<f32>;
@group(0) @binding(11) var solid_tex: texture_2d<i32>;

fn size() -> vec2f { return vec2f(f32(env.w), f32(env.h)); }
fn speed(p: vec2f) -> vec2f { return textureSampleLevel(flow_tex, samp, p / size(), 0.0).xy / env.cell; }

// r woda, g napowietrzenie, b material ciala, a wnetrze
@compute @workgroup_size(8, 8)
fn matter(@builtin(global_invocation_id) id: vec3u) {
    let c = vec2i(id.xy);
    if (!inside(c)) { return; }
    let s = textureLoad(solid_tex, c, 0);
    let air = textureSampleLevel(foam_in, samp, (vec2f(c) + 0.5) / size(), 0.0).x;
    var a = alpha[at(c)];
    if (s.z > 0) {
        // Pod cialem trzymamy wode z sasiedztwa, zeby na zblizeniu nie bylo jasnej obwodki.
        a = 0.0;
        for (var k = 0; k < 4; k++) {
            let n = c + select(vec2i(0, k * 2 - 5), vec2i(k * 2 - 1, 0), k < 2);
            if (inside(n)) { a = max(a, alpha[at(n)]); }
        }
    }
    textureStore(matter_out, c, vec4f(a, air, f32(max(s.z, 0)), f32(s.z < 0)));
}

@compute @workgroup_size(8, 8)
fn carry(@builtin(global_invocation_id) id: vec3u) {
    let p = (vec2f(id.xy) + 0.5) * 0.5;
    if (any(p >= size())) { return; }
    let v = speed(p);
    let m = speed(p - v * env.dt * 0.5);
    textureStore(gas_out, id.xy, textureSampleLevel(gas_in, samp, (p - m * env.dt + env.scroll) / size(), 0.0));
    // Pecherzyki ida w gore; przy samym lustrze zostaja jako piana.
    let mt = textureSampleLevel(matter_tex, samp, p / size(), 0.0);
    let above = textureSampleLevel(matter_tex, samp, (p - vec2f(0.0, 1.5)) / size(), 0.0).x;
    let rise = vec2f(0.0, -0.9 / env.cell) * smoothstep(0.4, 0.8, above);
    var f = textureSampleLevel(foam_in, samp, (p - (m + rise) * env.dt + env.scroll) / size(), 0.0);
    let wet = mt.x;
    let edge = smoothstep(0.10, 0.35, wet) * smoothstep(0.92, 0.6, wet);
    let fl = textureSampleLevel(flow_tex, samp, p / size(), 0.0);
    let calm = wave(p.x, max(p.y - env.level, 0.0)).yz * env.cell;
    let rush = length(fl.xy - select(vec2f(0.0), calm, env.level > 0.0 && mt.w < 0.5));
    let n = vnoise(p * env.unit * 0.9 + vec2f(f32(env.frame) * 0.31, f32(env.frame) * -0.17));
    f.x += edge * smoothstep(1.6, 9.0, rush) * (0.2 + 1.5 * n * n) * 7.0 * env.dt;
    let deep = smoothstep(0.6, 0.95, above);
    f.x *= exp(-mix(0.32, 0.55, deep) * env.dt);
    if (wet < 0.08) { f.x *= 0.85; }
    if (textureLoad(solid_tex, vec2i(p), 0).z > 0) { f = vec4f(0.0); }
    if (any((p + env.scroll) < vec2f(0.0)) || any((p + env.scroll) >= size())) { f = vec4f(0.0); }
    textureStore(foam_out, id.xy, clamp(f, vec4f(0.0), vec4f(1.6)));
}

@compute @workgroup_size(8, 8)
fn react(@builtin(global_invocation_id) id: vec3u) {
    let p = (vec2f(id.xy) + 0.5) * 0.5;
    if (any(p >= size())) { return; }
    let v = speed(p);
    let was = p + env.scroll - speed(p - v * env.dt * 0.5) * env.dt;
    // Poprawka MacCormacka: ostre krawedzie klebow.
    var g = textureLoad(gas_mid, id.xy, 0);
    let there = textureSampleLevel(gas_mid, samp, (p + v * env.dt) / size(), 0.0);
    let old = textureLoad(gas_in, clamp(vec2i(id.xy) + vec2i(env.scroll * 2.0), vec2i(0), vec2i(env.w, env.h) * 2 - 1), 0);
    g += 0.45 * (old - there);
    let b = vec2i(floor(was * 2.0 - 0.5));
    let mx = vec2i(env.w, env.h) * 2 - 1;
    let q0 = textureLoad(gas_in, clamp(b, vec2i(0), mx), 0);
    let q1 = textureLoad(gas_in, clamp(b + vec2i(1, 0), vec2i(0), mx), 0);
    let q2 = textureLoad(gas_in, clamp(b + vec2i(0, 1), vec2i(0), mx), 0);
    let q3 = textureLoad(gas_in, clamp(b + 1, vec2i(0), mx), 0);
    g = clamp(g, min(min(q0, q1), min(q2, q3)), max(max(q0, q1), max(q2, q3)));
    if (any(was < vec2f(0.0)) || any(was >= size())) { g = vec4f(0.0); }

    let cell = vec2i(p);
    if (textureLoad(solid_tex, cell, 0).z > 0) { textureStore(gas_out, id.xy, vec4f(0.0)); return; }
    let mt = textureSampleLevel(matter_tex, samp, p / size(), 0.0);
    let dt = env.dt * 60.0;
    let n = vnoise(p * env.unit * 0.24 + vec2f(f32(env.frame) * 0.13, -f32(env.frame) * 0.07));
    for (var k = 0u; k < env.nsrc; k++) {
        let s = env.src[k];
        if (s.kind < 0.5) { continue; }
        let d = abs(p - s.at) - s.half;
        let e = max(d.x, d.y);
        if (e < 1.0) { g = max(g, s.gas * (0.55 + 0.9 * n) * smoothstep(1.0, -0.5, e)); }
    }
    // Stygniecie: zar zamienia sie w dym, nierowno, z zylami ognia.
    let spot = 0.55 + 3.0 * smoothstep(0.42, 0.72, vnoise(p * env.unit * 0.055 + vec2f(f32(env.frame) * 0.004, f32(env.frame) * 0.02)) * 0.7 + n * 0.3);
    let cool = min(g.w * (1.0 - exp(-(0.020 + 0.026 * g.w) * spot * dt)) + 0.003 * dt, g.w);
    g.y += cool * 0.32 * smoothstep(0.1, 0.5, g.w);
    g.w -= cool;
    // Goracy gaz przy wodzie robi pare; w wodzie dym i para znikaja.
    let wet = smoothstep(0.25, 0.7, mt.x);
    g.x += smoothstep(0.05, 0.3, mt.x) * (1.0 - wet) * smoothstep(0.3, 1.2, g.w) * 0.12 * dt;
    g *= 1.0 - vec4f(0.10, 0.05, 0.05, 0.16) * wet * min(dt, 1.0);
    g.x *= 1.0 - (0.0022 + 0.006 * smoothstep(0.4, 0.0, g.x)) * dt;
    g.y *= 1.0 - (0.0012 + 0.003 * smoothstep(0.3, 0.0, g.y)) * dt;
    g.z *= 1.0 - 0.004 * dt;
    let edge = min(min(p.x, f32(env.w) - p.x), p.y) * env.unit;
    g *= 1.0 - 0.10 * smoothstep(12.0, 0.0, edge) * min(dt, 1.0);
    textureStore(gas_out, id.xy, clamp(g, vec4f(0.0), vec4f(2.0, 2.0, 1.5, 3.0)));
}
