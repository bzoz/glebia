// Swiatlo 2D: kaskady radiancji na prawdziwej materii. Swieca ogien, iskry, lampy i niebo.
struct Lamp { at: vec2f, r: f32, pad: f32, color: vec4f };
@group(0) @binding(1) var samp: sampler;
@group(0) @binding(2) var matter_tex: texture_2d<f32>;
@group(0) @binding(3) var gas_tex: texture_2d<f32>;
@group(0) @binding(4) var foam_tex: texture_2d<f32>;
@group(0) @binding(5) var motes_tex: texture_2d<f32>;
@group(0) @binding(6) var glow_art: texture_2d<f32>;
@group(0) @binding(7) var medium: texture_2d<f32>;
@group(0) @binding(8) var out: texture_storage_2d<rgba16float, write>;
@group(0) @binding(9) var out_dir: texture_storage_2d<rgba16float, write>;
@group(0) @binding(10) var<storage, read_write> rays: array<vec4f>;
@group(0) @binding(11) var<storage, read> lamps: array<Lamp, 64>;
@group(0) @binding(12) var<uniform> floor_: vec4u;    // sondy w, h, dlugosc pietra, numer pietra
@group(0) @binding(13) var solid_tex: texture_2d<i32>;

fn world() -> vec2f { return vec2f(f32(env.w), f32(env.h)); }

@compute @workgroup_size(8, 8)
fn fog(@builtin(global_invocation_id) id: vec3u) {
    let c = vec2i(id.xy);
    if (!inside(c)) { return; }
    let p = vec2f(c) + 0.5;
    let uv = p / world();
    let m = textureLoad(matter_tex, c, 0);
    let g = textureSampleLevel(gas_tex, samp, uv, 0.0);
    let hard = textureLoad(solid_tex, c, 0).z > 0;
    let wet = smoothstep(0.25, 0.75, m.x);
    var a = select(wet * 0.0075, 0.22, hard);
    var e = flame(g.w) * 0.10 * (1.0 - 0.6 * wet);
    a += g.x * 0.020 + g.y * 0.075 + textureSampleLevel(foam_tex, samp, uv, 0.0).x * wet * 0.035;
    let mo = textureSampleLevel(motes_tex, samp, uv, 0.0);
    e += mo.rgb * (1.0 - min(mo.a, 1.0)) * 0.10;
    if (look.glow > 0.5) { e += textureSampleLevel(glow_art, samp, uv, 0.0).rgb * 0.16; }
    for (var k = 0u; k < look.nlight; k++) {
        let l = lamps[k];
        e += l.color.rgb * smoothstep(l.r + 0.7, l.r - 0.7, length(p - l.at)) * 0.9;
    }
    if (look.flash.w >= 0.0 && look.flash.w < 0.5) {
        e += vec3f(1.0, 0.82, 0.58) * 2.2 * smoothstep(look.flash.z, 0.0, length(p - look.flash.xy)) * exp(-look.flash.w * 11.0);
    }
    e = max(e, vec3f(0.0, 0.40, 0.11) * e.r) * env.unit;
    if (!hard) { a *= env.unit; }
    textureStore(out, c, vec4f(e, a));
}
@compute @workgroup_size(8, 8)
fn mip(@builtin(global_invocation_id) id: vec3u) {
    let s = vec2f(textureDimensions(out));
    if (any(vec2f(id.xy) >= s)) { return; }
    textureStore(out, id.xy, textureSampleLevel(medium, samp, (vec2f(id.xy) + 0.5) / s, 0.0));
}

fn sky(d: vec2f) -> vec3f {
    if (d.y > 0.06) { return vec3f(0.0); }
    let up = clamp(-d.y, 0.0, 1.0);
    let moon = pow(max(dot(d, normalize(vec2f(0.50, -0.82))), 0.0), 40.0);
    let dark = mix(vec3f(0.24, 0.24, 0.24), vec3f(0.07, 0.13, 0.19), smoothstep(0.0, 0.7, up)) + vec3f(0.75, 1.0, 1.15) * moon * 1.5;
    let day = mix(vec3f(0.55, 0.60, 0.62), vec3f(0.30, 0.44, 0.58), smoothstep(0.0, 0.7, up)) + vec3f(1.5, 1.35, 1.1) * moon * 3.0;
    var s = mix(day, dark, env.night);
    // Lustro wyzej niz okno: swiatlo juz oslablo.
    if (env.level < 0.0) { s *= exp(env.level * env.unit * 0.011) * vec3f(0.35, 0.85, 1.0); }
    return s;
}
fn size_at(n: u32) -> vec2u { return (floor_.xy + (1u << n) - 1u) >> vec2u(n); }

@compute @workgroup_size(64)
fn beam(@builtin(global_invocation_id) id: vec3u, @builtin(num_workgroups) nw: vec3u) {
    let n = floor_.w;
    let k = id.x + id.y * nw.x * 64u;
    let size = size_at(n);
    let dirs = 4u << (2u * n);
    if (k >= size.x * size.y * dirs) { return; }
    let d = k % dirs;
    let probe = vec2u(k / dirs % size.x, k / dirs / size.x);
    let start = (vec2f(probe) + 0.5) * f32(2u << n);
    let ang = (f32(d) + 0.5) / f32(dirs) * 6.2831853;
    let dir = vec2f(cos(ang), sin(ang));
    let t1 = 3.0 * f32(1u << (2u * n));
    let t0 = select(0.0, t1 * 0.25, n > 0u);
    let level = max(f32(n) - 1.0, 0.0);
    let h = exp2(level) * select(1.0, 1.5, n > 2u);
    var rad = vec3f(0.0);
    var tr = vec3f(1.0);
    for (var t = t0 + 0.5 * h; t < t1; t += h) {
        let p = start + dir * t;
        if (p.y < 0.0) { break; }
        if (p.y > world().y) { tr = vec3f(0.0); break; }
        let m = textureSampleLevel(medium, samp, p / world(), level);
        rad += tr * m.rgb * h;
        tr *= exp(-m.a * h);
        if (tr.x < 0.01) { tr = vec3f(0.0); break; }
    }
    if (tr.x > 0.0) {
        if (n == 4u) {
            rad += tr * sky(dir);
        } else {
            let up = n + 1u;
            let us = size_at(up);
            let q = start / f32(2u << up) - 0.5;
            let b = floor(q);
            let f = q - b;
            var far = vec3f(0.0);
            for (var c = 0; c < 4; c++) {
                let o = vec2i(c & 1, c >> 1);
                let w = select(1.0 - f.x, f.x, o.x == 1) * select(1.0 - f.y, f.y, o.y == 1);
                let u = vec2u(clamp(vec2i(b) + o, vec2i(0), vec2i(us) - 1));
                let i = up * floor_.z + (u.y * us.x + u.x) * dirs * 4u + d * 4u;
                far += w * 0.25 * (rays[i] + rays[i + 1u] + rays[i + 2u] + rays[i + 3u]).rgb;
            }
            rad += tr * far;
        }
    }
    rays[n * floor_.z + k] = vec4f(rad, tr.x);
}

@compute @workgroup_size(8, 8)
fn gather(@builtin(global_invocation_id) id: vec3u) {
    if (id.x >= floor_.x || id.y >= floor_.y) { return; }
    var sum = vec3f(0.0);
    var dir = vec2f(0.0);
    for (var d = 0u; d < 4u; d++) {
        let r = rays[(id.y * floor_.x + id.x) * 4u + d].rgb;
        let ang = (f32(d) + 0.5) * 1.5707963;
        sum += r * 0.25;
        dir += vec2f(cos(ang), sin(ang)) * lum(r) * 0.25;
    }
    textureStore(out, id.xy, vec4f(sum, 1.0));
    textureStore(out_dir, id.xy, vec4f(dir / (lum(sum) + 0.001), 0.0, 0.0));
}
