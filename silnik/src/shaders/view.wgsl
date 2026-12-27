// Skladanie obrazu w pikselach sceny (dwa na oczko): niebo, glebia, woda, gaz, ciala, swiatlo, poswiata.
@group(0) @binding(1) var samp: sampler;
@group(0) @binding(2) var matter_tex: texture_2d<f32>;
@group(0) @binding(3) var gas_tex: texture_2d<f32>;
@group(0) @binding(4) var foam_tex: texture_2d<f32>;
@group(0) @binding(5) var motes_tex: texture_2d<f32>;
@group(0) @binding(6) var light_tex: texture_2d<f32>;
@group(0) @binding(7) var dir_tex: texture_2d<f32>;
@group(0) @binding(8) var<storage, read> dots: array<u32>;
@group(0) @binding(9) var solid_tex: texture_2d<i32>;
@group(0) @binding(10) var back_art: texture_2d<f32>;
@group(0) @binding(11) var front_art: texture_2d<f32>;
@group(0) @binding(12) var glow_art: texture_2d<f32>;
@group(0) @binding(13) var flow_tex: texture_2d<f32>;
@group(0) @binding(14) var tex_a: texture_2d<f32>;
@group(0) @binding(15) var tex_b: texture_2d<f32>;

struct Lamp { at: vec2f, r: f32, pad: f32, color: vec4f };
@group(0) @binding(16) var<storage, read> lamps: array<Lamp, 64>;

struct FV { @builtin(position) at: vec4f, @location(0) uv: vec2f };
@vertex
fn full_vs(@builtin(vertex_index) v: u32) -> FV {
    let c = vec2f(f32((v << 1u) & 2u), f32(v & 2u));
    var o: FV;
    o.at = vec4f(c.x * 2.0 - 1.0, 1.0 - c.y * 2.0, 0.0, 1.0);
    o.uv = c;
    return o;
}

fn bayer(p: vec2i) -> f32 {
    let a = p & vec2i(1);
    let b = (p >> vec2u(1u)) & vec2i(1);
    let m = (a.x ^ a.y) * 8 + a.y * 4 + (b.x ^ b.y) * 2 + b.y;
    return (f32(m) + 0.5) / 16.0;
}
// Prawie ostre progi: raster tylko na waskiej granicy miedzy tonami.
fn bands(v: f32, n: f32, p: vec2i) -> f32 { return floor(v * n + 0.5 + (bayer(p) - 0.5) * 0.35) / n; }

// Tlo rysujemy w pikselach pelnej siatki (8 na metr), zeby na mniejszej nic nie uroslo.
fn canvas() -> vec2f { return scene() * env.unit; }
fn shore() -> f32 { return env.level * 2.0 * env.unit; }
fn heaven(p: vec2i, light: vec3f) -> vec3f {
    let f = vec2f(p) * env.unit;
    let sea = max(shore(), 40.0);
    let y = clamp(f.y / sea, 0.0, 1.0);
    let k = bands(y, 22.0, p);
    var dark = mix(vec3f(0.030, 0.050, 0.105), vec3f(0.065, 0.165, 0.235), smoothstep(0.0, 0.5, k));
    dark = mix(dark, vec3f(0.225, 0.385, 0.395), smoothstep(0.4, 0.82, k));
    dark = mix(dark, vec3f(0.66, 0.50, 0.38), smoothstep(0.72, 1.0, k) * 0.75);
    var day = mix(vec3f(0.20, 0.42, 0.62), vec3f(0.48, 0.68, 0.76), smoothstep(0.0, 0.7, k));
    day = mix(day, vec3f(0.86, 0.84, 0.74), smoothstep(0.65, 1.0, k) * 0.8);
    var col = lin(mix(day, dark, env.night));
    let star = hash(f + 0.5);
    if (star > 0.9985 && y < 0.6) { col += vec3f(0.30, 0.38, 0.42) * env.night * (1.0 - y / 0.6) * hash(f.yx) * (0.7 + 0.3 * sin(env.time * 2.0 + star * 9e4)); }
    // Ksiezyc albo slonce.
    let m = f - vec2f(canvas().x * 0.77, 120.0 + look.pan.y * -0.02);
    let md = length(m);
    if (md < 31.0) {
        let crater = vnoise(m * 0.13 + 40.0) * 0.7 + vnoise(m * 0.33 + 9.0) * 0.3;
        let moon = lin(mix(vec3f(0.62, 0.74, 0.72), vec3f(0.90, 0.95, 0.86), bands(clamp(crater * 1.3 + m.x * 0.010, 0.0, 1.0), 4.0, p)));
        col = mix(vec3f(1.9, 1.75, 1.35), moon, step(0.5, env.night));
    } else { col += lin(mix(vec3f(0.80, 0.70, 0.50), vec3f(0.30, 0.42, 0.44), env.night)) * 0.35 * exp(-(md - 31.0) / 55.0); }
    // Chmury podswietlone od horyzontu.
    let drift = floor(env.time * 1.2 + look.pan.x * 0.05);
    let cp = vec2f((f.x + drift) * 0.0042, f.y * 0.017);
    let c0 = fbm(cp + vec2f(3.0, 0.0));
    let cover = c0 - 0.50 - 0.22 * exp(-max(md - 20.0, 0.0) / 60.0) + 0.10 * smoothstep(0.1, 0.6, y) - 0.25 * smoothstep(0.78, 0.95, y);
    if (cover > 0.0 && md > 36.0) {
        let lower = fbm(cp + vec2f(3.0, 0.11));
        let tone = bands(clamp((c0 - lower) * 4.5 + 0.35, 0.0, 1.0), 3.0, p);
        let nd = mix(vec3f(0.055, 0.085, 0.150), vec3f(0.16, 0.26, 0.31), y);
        let nb = mix(vec3f(0.14, 0.24, 0.32), vec3f(0.62, 0.52, 0.44), smoothstep(0.35, 0.85, y));
        let dd = mix(vec3f(0.42, 0.55, 0.66), vec3f(0.62, 0.68, 0.70), y);
        let db = vec3f(0.93, 0.92, 0.86);
        col = mix(col, lin(mix(mix(dd, nd, env.night), mix(db, nb, env.night), tone)), step(0.03, cover) * 0.5 + step(0.075, cover) * 0.4);
        col += light * lin(vec3f(0.42)) * tone * 0.16;
    }
    // Dalekie morze: trzy pasma grzbietow, im blizej, tym ciemniej.
    for (var n = 0; n < 3; n++) {
        let l = f32(n);
        let x = f.x + floor(look.pan.x * (0.10 + 0.15 * l) + env.time * (3.0 + 3.0 * l));
        let up = 13.0 - 6.0 * l + (vnoise(vec2f(x * (0.030 - 0.006 * l), env.time * 0.25 + l * 7.0)) - 0.5) * (5.0 + 5.0 * l);
        let d = f.y - (shore() - up);
        if (d > 0.0) {
            let glint = step(0.80, vnoise(vec2f(x * 0.11, f.y * 0.9 - env.time * 0.7 + l * 5.0))) * exp(-abs(f.x - canvas().x * 0.77) / 130.0);
            let a = mix(vec3f(0.42, 0.62, 0.68), vec3f(0.26, 0.38, 0.40), env.night) * (1.0 - 0.24 * l);
            col = lin(a) * select(1.0, 1.35, d < 1.5) + glint * lin(vec3f(0.75, 0.80, 0.70)) * 0.7 + light * 0.05;
        }
    }
    return col + light * vec3f(0.014, 0.016, 0.018);
}

// Glebia: swiatlo z gory, lawice, drobiny i dno. Blizsze przesuwa sie szybciej.
fn deep(p: vec2i, light: vec3f) -> vec3f {
    let f = vec2f(p) * env.unit;
    let under = max(f.y - shore(), 0.0) * 0.125;    // metry pod lustrem
    let k = bands(clamp(under / 90.0, 0.0, 1.0), 30.0, p);
    let day = 1.0 + 0.9 * (1.0 - env.night);
    var col = mix(vec3f(0.095, 0.400, 0.470), vec3f(0.050, 0.225, 0.330), smoothstep(0.0, 0.30, k));
    col = mix(col, vec3f(0.026, 0.092, 0.170), smoothstep(0.22, 0.95, k));
    col *= mix(1.0, 0.30, smoothstep(90.0, 420.0, under));
    let slant = f.x + look.pan.x * 0.3 + (f.y + look.pan.y) * 0.42;
    let ray = vnoise(vec2f(slant * 0.0055, env.time * 0.06)) * 0.65 + vnoise(vec2f(slant * 0.019, 7.0 - env.time * 0.09)) * 0.35;
    col += vec3f(0.10, 0.22, 0.21) * bands(smoothstep(0.45, 0.85, ray), 5.0, p) * exp(-under / 26.0);
    // Lawice.
    let fx = vec2f(f.x + floor(look.pan.x * 0.45 + env.time * 9.0), f.y + floor(look.pan.y * 0.45));
    let row = floor(fx.y / 17.0);
    let fx2 = vec2f(fx.x + 30.0 * hash(vec2f(row, 2.0)), fx.y);
    let cell = floor(fx2 / vec2f(30.0, 17.0));
    if (under > 7.0 && vnoise(cell * vec2f(0.11, 0.16) + 40.0) > 0.80 && hash(cell) > 0.5) {
        let at2 = fx2 - (cell + 0.5) * vec2f(30.0, 17.0) - (vec2f(hash(cell + 5.0), hash(cell + 8.0)) - 0.5) * vec2f(14.0, 9.0);
        let tail = at2.x > 5.0 && at2.x < 9.0 && abs(at2.y) < (at2.x - 4.0) * 0.7;
        if (length(at2 * vec2f(0.38, 1.0)) < 2.5 || tail) { col = mix(col, vec3f(0.42, 0.62, 0.66) * exp(-under / 80.0), 0.5); }
    }
    // Dno daleko w dole: dwa grzbiety.
    for (var n = 0; n < 2; n++) {
        let l = f32(n);
        let x = f.x + floor(look.pan.x * (0.10 + 0.16 * l));
        let top = canvas().y - 120.0 + 70.0 * l - vnoise(vec2f(x * 0.0045, 3.0 + 9.0 * l)) * 130.0 - vnoise(vec2f(x * 0.026, 11.0 + l)) * 20.0;
        if (f.y > top) { col = mix(vec3f(0.032, 0.108, 0.175), vec3f(0.018, 0.064, 0.112), l) * (1.0 + 0.5 * bands(clamp(1.0 - (f.y - top) / 60.0, 0.0, 1.0), 4.0, p)) * mix(1.0, 0.4, smoothstep(90.0, 420.0, under)); }
    }
    // Drobiny.
    for (var n = 0; n < 3; n++) {
        let l = f32(n);
        let size = 46.0 + 34.0 * l;
        let q = f + look.pan * (0.5 + 0.35 * l) - vec2f(0.0, env.time * (3.0 + 2.0 * l));
        let c = floor(q / size);
        let a2 = q - (c + 0.15 + 0.7 * vec2f(hash(c + l * 7.0), hash(c + 3.0 + l * 7.0))) * size;
        if (under > 2.0 && hash(c + 19.0) > 0.45 && max(abs(a2.x), abs(a2.y)) < 0.8 + 0.5 * l) { col += vec3f(0.16, 0.24, 0.25) * (0.35 + 0.65 * hash(c + 2.0)) * exp(-under / 70.0); }
    }
    return lin(col) * day + light * vec3f(0.020, 0.040, 0.045);
}

// Wnetrze okretu, gdy gra nie poda wlasnego tla.
fn room(p: vec2i) -> vec3f {
    let f = vec2f(p) * env.unit + look.pan;
    let plate = floor(f / vec2f(56.0, 40.0));
    let e = f - plate * vec2f(56.0, 40.0);
    var v = 0.42 + 0.20 * vnoise(f * 0.05) + 0.10 * hash(floor(f / 2.0)) + 0.06 * hash(plate);
    if (e.x < 1.0 || e.y < 1.0) { v *= 0.62; }
    let rust = smoothstep(0.62, 0.80, fbm(f * vec2f(0.05, 0.022) + 3.0));
    return lin(mix(vec3f(0.31, 0.33, 0.30), vec3f(0.36, 0.23, 0.16), rust * 0.7) * bands(clamp(v, 0.0, 1.0), 6.0, p) * 1.25);
}
fn metal(p: vec2i, kind: i32) -> vec3f {
    let f = vec2f(p) * env.unit + look.pan;
    let grain = 0.55 + 0.25 * vnoise(f * 0.21) + 0.16 * hash(f);
    let rust = smoothstep(0.52, 0.72, fbm(f * 0.045 + 9.0));
    var c = mix(vec3f(0.44, 0.47, 0.49), vec3f(0.47, 0.25, 0.14), rust);
    if (kind == 2) { c = mix(vec3f(0.30, 0.33, 0.33), vec3f(0.36, 0.22, 0.14), rust * 0.7); }
    if (kind == 3) { c = vec3f(0.74, 0.75, 0.72); }
    if (kind == 4) { c = mix(vec3f(0.16, 0.20, 0.23), vec3f(0.26, 0.27, 0.27), vnoise(f * vec2f(0.06, 0.12))); }
    return lin(c * bands(clamp(grain, 0.0, 1.0), 5.0, p) * 1.25);
}

// Znak lodu z `Solid::ice`.
fn iced(c: vec2i) -> bool { let s = textureLoad(solid_tex, c, 0); return s.z == 0 && s.y == 32767; }
fn amount(uv: vec2f) -> f32 { return textureSampleLevel(matter_tex, samp, uv, 0.0).x; }

@fragment
fn compose_fs(i: FV) -> @location(0) vec4f {
    let p = vec2i(i.at.xy);
    let size = scene();
    let uv = i.at.xy / size;
    let px = 1.0 / size;
    let cell = p / 2;
    let sol = textureLoad(solid_tex, cell, 0).z;
    let light = min(textureSampleLevel(light_tex, samp, uv, 0.0).rgb * 4.6, vec3f(7.0));
    let dir = textureSampleLevel(dir_tex, samp, uv, 0.0).xy;
    let air = min(max(light - 1.0, vec3f(0.0)), vec3f(6.0));
    let moon = vec2f(0.45, -0.75);
    let in_ship = sol < 0;

    // --- co jest z tylu ---
    let swell = wave(i.at.x * 0.5, 0.0).x;
    let under_level = i.at.y * 0.5 > env.level + swell;
    let m = textureSampleLevel(matter_tex, samp, uv, 0.0);
    let grains = f32(dots[u32(p.y) * u32(size.x) + u32(p.x)]);
    let a = m.x;
    let full = a > 0.5;
    let drop = !full && grains > 0.0;
    var col: vec3f;
    if (in_ship) { col = room(p) * (0.20 + light); }
    else if (f32(p.y) < env.level * 2.0 - 22.0 / env.unit && !full) { col = heaven(p, air); }
    else if (full || i.at.y * 0.5 > env.level + max(swell, 0.0) + 5.0 / env.unit) { col = deep(p, air); }
    else { col = heaven(p, air); }
    if (look.back > 0.5) {
        let b = textureSampleLevel(back_art, samp, uv, 0.0);
        col = col * (1.0 - b.a) + b.rgb * (0.10 + light * 0.95);
    }

    // --- woda ---
    let g1 = vec2f(amount(uv + vec2f(2.0, 0.0) * px) - amount(uv - vec2f(2.0, 0.0) * px), amount(uv + vec2f(0.0, 2.0) * px) - amount(uv - vec2f(0.0, 2.0) * px));
    let foam = textureSampleLevel(foam_tex, samp, uv, 0.0).x;
    if (sol <= 0) {
        let lit = vec3f(0.36, 0.45, 0.50) * 0.8 + light * 0.75;
        if (full) {
            if (in_ship) {
                let f = vec2f(p) * env.unit + look.pan;
                let v = vnoise(f * 0.09 + vec2f(env.time * 0.5, 0.0)) * 0.5 + vnoise(f * 0.23 - vec2f(0.0, env.time * 0.7)) * 0.5;
                let body = lin(mix(vec3f(0.055, 0.215, 0.375), vec3f(0.115, 0.400, 0.580), bands(v, 4.0, p)));
                col = mix(col, body * (0.35 + light), 0.80);
            }
            // Lustro: jasna krawedz i cien pod nia, tylko od strony powietrza.
            let shore = smoothstep(0.92, 0.55, a);
            let facing = max(dot(normalize(g1 + vec2f(0.0, 1e-4)), vec2f(0.0, 1.0)), 0.0);
            col += lin(vec3f(0.55, 0.80, 0.82)) * lit * bands(shore, 3.0, p) * (0.16 + 0.55 * facing);
        } else if (!in_ship && under_level && look.back < 0.5) {
            // Srodek pecherza: jasniejszy od wody, z polyskiem u gory.
            col = mix(col, lin(vec3f(0.30, 0.56, 0.62)) * lit, 0.30 + 0.20 * bands(clamp(-g1.y * 1.5, 0.0, 1.0), 3.0, p));
        }
        if (!full && a > 0.12) {
            // Rozrzedzona woda i mgielka przy powierzchni.
            let e = bands(smoothstep(0.12, 0.5, a), 4.0, p);
            col = mix(col, lin(vec3f(0.36, 0.60, 0.66)) * lit * 1.1, e * 0.45);
        }
        if (drop) { col = mix(col, lin(vec3f(0.62, 0.82, 0.86)) * lit * 1.25, 0.72); }
        // Napowietrzenie: mleczny turkus, na lustrze biala piana.
        if (foam > 0.02 && (full || drop)) {
            let grain = vnoise(vec2f(p) * env.unit * 0.30 + look.pan * 0.3) * 0.5 + vnoise(vec2f(p) * env.unit * 0.75) * 0.25 + 0.55;
            let f = bands(clamp(foam * grain, 0.0, 1.0), 6.0, p);
            let near_top = smoothstep(0.98, 0.60, amount(uv - vec2f(0.0, 5.0 / env.unit) * px));
            let tint = mix(lin(vec3f(0.24, 0.58, 0.64)), lin(vec3f(0.86, 0.94, 0.95)), max(near_top, smoothstep(0.45, 1.0, f)));
            let n = clamp(g1 * 2.0, vec2f(-1.0), vec2f(1.0));
            col = mix(col, tint * lit * (1.0 + 0.3 * dot(n, moon)), f * mix(0.60, 0.88, near_top));
        }
    }

    // --- ciala ---
    let front = textureSampleLevel(front_art, samp, uv, 0.0);
    var covered = false;
    if (look.front > 0.5) {
        col = col * (1.0 - front.a) + front.rgb * (0.12 + light);
        covered = front.a > 0.5;
    } else if (sol > 0) {
        var n = vec2f(0.0);
        for (var k = 0; k < 4; k++) {
            let d = select(vec2i(0, k * 2 - 5), vec2i(k * 2 - 1, 0), k < 2);
            if (textureLoad(solid_tex, clamp((p + d) / 2, vec2i(0), vec2i(env.w, env.h) - 1), 0).z <= 0) { n += vec2f(d); }
        }
        let rim = max(dot(n, dir), 0.0);
        col = metal(p, sol) * max(0.16 + light * (0.85 + 1.6 * rim) + vec3f(0.36, 0.45, 0.50) * dot(n, moon) * 0.5, vec3f(0.05));
        covered = true;
    }
    if (sol == 0 && !covered && iced(cell)) {
        // Lod: snieg na wierzchu, nizej niebieski z peknieciami.
        let f = vec2f(p) * env.unit + look.pan;
        let snow = !iced(max(cell - vec2i(0, 1), vec2i(0)));
        let vein = step(0.80, vnoise(vec2f(f.x * 0.16 + f.y * 0.10, f.y * 0.05)));
        let v = bands(clamp(vnoise(f * vec2f(0.05, 0.16)) * 0.7 + 0.25, 0.0, 1.0), 5.0, p);
        var c = mix(vec3f(0.34, 0.60, 0.72), vec3f(0.66, 0.85, 0.91), v);
        c = mix(c, vec3f(0.85, 0.95, 0.98), vein * 0.6);
        if (snow) { c = vec3f(0.93, 0.97, 0.99); }
        col = lin(c) * (0.55 + light * 0.8);
        covered = true;
    }
    for (var k = 0u; k < look.nlight; k++) {
        let l = lamps[k];
        let d = abs(i.at.xy - l.at * 2.0);
        if (d.x < l.r * 4.0 && d.y < max(l.r * 1.4, 1.0)) { col = l.color.rgb * 2.2; }
    }
    if (look.glow > 0.5) { col += textureSampleLevel(glow_art, samp, uv, 0.0).rgb; }

    // --- gaz ---
    let gas = textureSampleLevel(gas_tex, samp, uv, 0.0);
    let s2 = vec4f(1.7, 3.0, 1.8, 0.0);
    let thick = dot(gas, s2);
    if (thick > 0.03 && !covered) {
        let n4 = 4.0 / env.unit;
        let n14 = 14.0 / env.unit;
        let h1 = vec2f(
            dot(textureSampleLevel(gas_tex, samp, uv - vec2f(n4, 0.0) * px, 0.0) - textureSampleLevel(gas_tex, samp, uv + vec2f(n4, 0.0) * px, 0.0), s2),
            dot(textureSampleLevel(gas_tex, samp, uv - vec2f(0.0, n4) * px, 0.0) - textureSampleLevel(gas_tex, samp, uv + vec2f(0.0, n4) * px, 0.0), s2));
        let h2 = vec2f(
            dot(textureSampleLevel(gas_tex, samp, uv - vec2f(n14, 0.0) * px, 0.0) - textureSampleLevel(gas_tex, samp, uv + vec2f(n14, 0.0) * px, 0.0), s2),
            dot(textureSampleLevel(gas_tex, samp, uv - vec2f(0.0, n14) * px, 0.0) - textureSampleLevel(gas_tex, samp, uv + vec2f(0.0, n14) * px, 0.0), s2));
        let g = h1 * 0.5 + h2 * 0.6;
        let n = g / (length(g) + 1.1);
        let share = vec3f(gas.x * 1.7, gas.y * 3.0, gas.z * 1.8) / thick;
        let albedo = lin(vec3f(0.86, 0.90, 0.91)) * share.x + lin(vec3f(0.30, 0.285, 0.295)) * share.y + lin(vec3f(0.50, 0.42, 0.34)) * share.z;
        var l = light * (0.62 + 1.10 * dot(n, dir)) + vec3f(0.36, 0.45, 0.50) * (0.70 + 0.80 * dot(n, moon)) * mix(2.4, 1.0, env.night);
        let bright = max(lum(max(l, vec3f(0.02))), 0.02);
        let tone = exp2(bands(log2(bright), 2.6, p));
        l = max(l, vec3f(0.02)) * tone / bright;
        let al = bands(1.0 - exp(-thick * 1.5), 7.0, p) * select(1.0, 0.35, full);
        let heat = bands(gas.w * (1.0 + 0.35 * dot(n, vec2f(0.0, 1.0))), 7.0, p);
        col = mix(col, albedo * l * (1.0 - 0.7 * smoothstep(0.25, 0.8, heat)), al);
    }
    if (!covered) {
        let heat = bands(gas.w, 7.0, p);
        col += flame(heat) * 0.8 * select(1.0, 0.25, full);
    }
    let mo = textureLoad(motes_tex, p, 0);
    if (!covered) { col = col * (1.0 - min(mo.a, 1.0)) + mo.rgb * select(vec3f(1.0), 0.35 + light * 0.8, mo.a > 0.01); }
    return vec4f(max(col, vec3f(0.0)), 1.0);
}

@fragment
fn bright_fs(i: FV) -> @location(0) vec4f {
    let c = textureSampleLevel(tex_a, samp, i.uv, 0.0).rgb;
    return vec4f(min(max(c - 0.85, vec3f(0.0)), vec3f(5.0)), 1.0);
}
@fragment
fn down_fs(i: FV) -> @location(0) vec4f {
    let h = 0.5 / vec2f(textureDimensions(tex_a));
    let c = textureSampleLevel(tex_a, samp, i.uv + h * vec2f(-1.0, -1.0), 0.0) + textureSampleLevel(tex_a, samp, i.uv + h * vec2f(1.0, -1.0), 0.0)
        + textureSampleLevel(tex_a, samp, i.uv + h * vec2f(-1.0, 1.0), 0.0) + textureSampleLevel(tex_a, samp, i.uv + h * vec2f(1.0, 1.0), 0.0);
    return c * 0.25;
}
@fragment
fn up_fs(i: FV) -> @location(0) vec4f {
    let h = 1.0 / vec2f(textureDimensions(tex_a));
    var c = textureSampleLevel(tex_a, samp, i.uv, 0.0) * 4.0;
    for (var k = 0; k < 4; k++) {
        let s = vec2f(f32(k & 1) * 2.0 - 1.0, f32(k >> 1) * 2.0 - 1.0);
        c += textureSampleLevel(tex_a, samp, i.uv + h * s, 0.0) + textureSampleLevel(tex_a, samp, i.uv + h * vec2f(s.x + s.y, s.x - s.y) * 0.5, 0.0) * 2.0;
    }
    return vec4f(c.rgb / 16.0 * 0.85, 1.0);
}

fn shoulder(c: vec3f, top: f32) -> vec3f {
    let knee = top * 0.5;
    return select(knee + (top - knee) * (1.0 - exp(-(c - knee) / (top - knee))), c, c <= vec3f(knee));
}
// a obraz, b poswiata
@fragment
fn final_fs(i: FV) -> @location(0) vec4f {
    let rel = i.at.xy - look.field.xy;
    if (any(rel < vec2f(0.0)) || any(rel >= look.field.zw)) { discard; }
    var w = look.org + rel / look.scale;
    if (look.flash.w >= 0.0 && look.flash.w < 1.2) {
        // Fala uderzeniowa ugina obraz jak soczewka.
        let d = w - look.flash.xy * 2.0;
        let r = length(d) + 0.01;
        let k = (r - look.flash.z - 1240.0 / env.unit * (1.0 - exp(-look.flash.w * 1.9))) / 22.0 * env.unit;
        w -= d / r * k * exp(-k * k) * 14.0 / env.unit * exp(-look.flash.w * 3.0);
    }
    let t = w - 0.5;
    let uv = (floor(t) + 0.5 + clamp((fract(t) - 0.5) * max(look.scale, 1.0) + 0.5, vec2f(0.0), vec2f(1.0))) / scene();
    var col = textureSampleLevel(tex_a, samp, uv, 0.0).rgb + textureSampleLevel(tex_b, samp, w / scene(), 0.0).rgb * 0.42;
    let out = max(max(-w, w - scene()), vec2f(0.0));
    col *= exp(-max(out.x, out.y) / 200.0 * env.unit);
    let q = rel / look.field.zw - 0.5;
    col *= 1.0 - dot(q, q) * 0.45;
    return vec4f(shoulder(col, look.top) * look.white, 1.0);
}
