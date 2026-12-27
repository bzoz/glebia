// Siatka: wspolne pole predkosci wody i gazu, sily, sciany i prawa strona rownania cisnienia.
@group(0) @binding(1) var<storage, read_write> acc: array<i32>;
@group(0) @binding(2) var<storage, read_write> alpha: array<f32>;       // ile wody w oczku, 1 = pelne
@group(0) @binding(3) var solid_tex: texture_2d<i32>;
@group(0) @binding(4) var<storage, read_write> uv: array<vec2f>;        // lewa i gorna sciana oczka
@group(0) @binding(5) var<storage, read_write> guv: array<vec2f>;       // predkosc gazu przeniesiona z poprzedniego kroku
@group(0) @binding(6) var<storage, read_write> coef: array<vec4f>;      // lewa, gorna, 1/przekatna, scisliwosc
@group(0) @binding(7) var<storage, read_write> q: array<f32>;
@group(0) @binding(8) var<storage, read_write> qg: array<f32>;          // cisnienie przeniesione z gazem
@group(0) @binding(9) var<storage, read_write> rr: array<f32>;
@group(0) @binding(10) var<storage, read_write> near: array<u32>;
@group(0) @binding(11) var<storage, read> near_in: array<u32>;
@group(0) @binding(12) var<uniform> jump: vec4i;
@group(0) @binding(13) var flow_out: texture_storage_2d<rgba16float, write>;
@group(0) @binding(14) var gas_tex: texture_2d<f32>;
@group(0) @binding(15) var samp: sampler;
@group(0) @binding(16) var flow_tex: texture_2d<f32>;
@group(0) @binding(17) var<storage, read_write> push: array<atomic<i32>>; // sily na ciala: 16 x (fx, fy, moment)

const NONE = 0xffffffffu;
const ATM = 101325.0;

fn mat(c: vec2i) -> i32 { return textureLoad(solid_tex, c, 0).z; }
fn hard(c: vec2i) -> bool {
    if (c.x < 0 || c.x >= env.w || c.y >= env.h) { return true; }
    if (c.y < 0) { return false; }
    return mat(c) > 0;
}

// --- najblizsze oczko przeciwnego rodzaju ---
@compute @workgroup_size(8, 8)
fn seed(@builtin(global_invocation_id) id: vec3u) {
    let c = vec2i(id.xy);
    if (!inside(c)) { return; }
    let me = mat(c) > 0;
    var o = NONE;
    for (var k = 0; k < 4; k++) {
        let n = c + select(vec2i(0, k * 2 - 5), vec2i(k * 2 - 1, 0), k < 2);
        if (inside(n) && (mat(n) > 0) != me) { o = u32(n.x) | (u32(n.y) << 16u); }
    }
    near[at(c)] = o;
}
@compute @workgroup_size(8, 8)
fn flood(@builtin(global_invocation_id) id: vec3u) {
    let c = vec2i(id.xy);
    if (!inside(c)) { return; }
    let me = mat(c) > 0;
    var best = NONE;
    var far = 1e9;
    for (var y = -1; y <= 1; y++) { for (var x = -1; x <= 1; x++) {
        let n = c + vec2i(x, y) * jump.x;
        if (!inside(n)) { continue; }
        var s = near_in[at(n)];
        if ((mat(n) > 0) != me) { s = u32(n.x) | (u32(n.y) << 16u); }
        if (s == NONE) { continue; }
        let d = vec2f(vec2i(i32(s & 0xffffu), i32(s >> 16u)) - c);
        if (dot(d, d) < far) { far = dot(d, d); best = s; }
    } }
    near[at(c)] = best;
}

// --- ile wody w oczku ---
@compute @workgroup_size(8, 8)
fn dense(@builtin(global_invocation_id) id: vec3u) {
    let c = vec2i(id.xy);
    if (!inside(c)) { return; }
    if (mat(c) > 0) { alpha[at(c)] = 0.0; return; }
    var room = 0.0;
    for (var y = -1; y <= 1; y++) { for (var x = -1; x <= 1; x++) {
        let w = select(0.125, 0.75, x == 0) * select(0.125, 0.75, y == 0);
        if (!hard(c + vec2i(x, y))) { room += w; }
    } }
    alpha[at(c)] = f32(acc[at(c) * 5u + 4u]) / (4096.0 * env.per * max(room, 0.5));
}

fn al(c: vec2i) -> f32 {
    if (c.y < 0) { return select(0.0, 1.0, env.level < 0.0); }
    if (!inside(c)) { return 0.0; }
    return alpha[at(c)];
}
// Udzial wody w bezwladnosci: rzadkie krople w powietrzu licza sie slabiej.
fn wet(a: f32) -> f32 { return clamp((a - 0.06) / 0.60, 0.0, 1.0); }
fn body_v(c: vec2i) -> vec2f {
    if (!inside(c)) { return vec2f(0.0); }
    return vec2f(textureLoad(solid_tex, c, 0).xy) * 0.01 / env.cell;
}

// Predkosc sciany, jaka widzi wolne oczko po drugiej stronie. Kadlub plynacy przez morze ustepuje wodzie bokiem.
fn wall_v(solid: vec2i, open: vec2i) -> vec2f {
    let v = body_v(solid);
    if (env.flow.x < 0.0 || !inside(solid) || !inside(open)) { return v; }
    let s = textureLoad(solid_tex, solid, 0);
    let o = textureLoad(solid_tex, open, 0);
    return v * select(1.0, env.flow.x, s.z != 4 && s.w == i32(env.flow.y) && o.z == 0 && o.w == 0);
}

// --- predkosc przed cisnieniem ---
@compute @workgroup_size(8, 8)
fn build(@builtin(global_invocation_id) id: vec3u) {
    let c = vec2i(id.xy);
    if (!inside(c)) { return; }
    let i = at(c);
    var out_ = vec2f(0.0);
    var beta = vec2f(0.0);
    let hc = mat(c) > 0;
    for (var axis = 0; axis < 2; axis++) {
        let b = c - select(vec2i(0, 1), vec2i(1, 0), axis == 0);
        let hb = hard(b);
        if (b.x < 0) { continue; }
        if (hc || hb) {
            var v = 0.0;
            if (hc && hb) { v = 0.5 * (body_v(c)[axis] + body_v(b)[axis]); }
            else if (hc) { v = wall_v(c, b)[axis]; } else { v = wall_v(b, c)[axis]; }
            out_[axis] = v;
            continue;
        }
        var fa = 0.5 * (wet(alpha[i]) + wet(al(b)));
        if (b.y < 0) { fa = wet(alpha[i]); }
        let rho = mix(env.ratio, 1.0, fa);
        let bt = 1.0 / rho;
        let w = f32(acc[i * 5u + u32(axis) * 2u]) / 4096.0;
        var v = guv[i][axis];
        if (w > 0.01) {
            let vw = f32(acc[i * 5u + u32(axis) * 2u + 1u]) / 16384.0 / w;
            let k = clamp(w * 4.0 / env.per, 0.0, 1.0);
            v = (vw * k + v * (1.0 - k) * env.ratio) / (k + (1.0 - k) * env.ratio);
        }
        let p = vec2f(c) + select(vec2f(0.5, 0.0), vec2f(0.0, 0.5), axis == 0);
        if (axis == 1) {
            v += env.g * fa * bt * env.dt;
        }
        // Goracy gaz idzie w gore, dym opada wolno, wiatr nad morzem.
        if (fa < 0.5) {
            let gas = textureSampleLevel(gas_tex, samp, p / vec2f(f32(env.w), f32(env.h)), 0.0);
            let share = 1.0 - fa * 2.0;
            if (axis == 1) { v -= (32.0 * min(gas.w, 2.5) + 5.0 * min(gas.x, 1.5) - 3.0 * min(gas.y, 1.5)) / env.unit * share * env.dt; }
            else if (p.y < env.level && textureLoad(solid_tex, c, 0).z == 0) {
                // Wiatr niesie tylko dym i pare: puste powietrze jest tu za ciezkie i rozkolysaloby morze.
                let up = smoothstep(4.0, 60.0, (env.level - p.y) * env.unit);
                v += (env.wind / env.cell * up - v) * 0.5 * min(gas.x + gas.y + gas.z, 1.0) * share * env.dt;
            }
        }
        // Falowanie: przy brzegach okna mocno, w srodku tylko podtrzymuje.
        if (env.level > 0.0 && fa > 0.5 && textureLoad(solid_tex, c, 0).z == 0) {
            let d = p.y - env.level;
            let far = d * env.unit;
            if (far > -12.0 && far < 160.0) {
                let edge = min(p.x, f32(env.w) - p.x) * env.unit;
                // Tuz przy brzegu okna woda jest uspokajana, zeby fale nie odbijaly sie od sciany.
                let rate = 0.30 + 1.2 * smoothstep(60.0, 15.0, edge);
                let want = wave(p.x, d) * smoothstep(0.0, 50.0, edge);
                v += (select(want.z, want.y, axis == 0) - v) * (1.0 - exp(-rate * env.dt)) * smoothstep(160.0, 80.0, far);
            }
        }
        for (var k = 0u; k < env.nsrc; k++) {
            let s = env.src[k];
            if (s.kind > 0.5 && all(abs(p - s.at) <= s.half + 0.5) && any(s.v != vec2f(0.0))) {
                v = mix(v, s.v[axis] * (0.8 + 0.4 * vnoise(p * env.unit * 0.35 + f32(env.frame) * 0.7)), 0.6);
            }
        }
        out_[axis] = v;
        beta[axis] = bt;
    }
    uv[i] = out_;
    coef[i] = vec4f(beta, 0.0, 0.0);
}

fn face(c: vec2i) -> vec2f { if (!inside(c)) { return vec2f(0.0); } return uv[at(c)]; }
fn cf(c: vec2i) -> vec2f { if (!inside(c)) { return vec2f(0.0); } return coef[at(c)].xy; }

// Cisnienie wody tuz nad gorna krawedzia okna, gdy lustro jest wyzej.
fn over() -> f32 { return max(-0.5 - env.level, 0.0) * env.g * env.dt; }

// --- prawa strona ---
struct Fix { d: f32, chi: f32, at: f32 };   // przyrost objetosci d - chi * (q - at)
@compute @workgroup_size(8, 8)
fn balance(@builtin(global_invocation_id) id: vec3u) {
    let c = vec2i(id.xy);
    if (!inside(c)) { return; }
    let i = at(c);
    if (mat(c) > 0) {
        coef[i] = vec4f(0.0); rr[i] = 0.0; q[i] = 0.0;
        return;
    }
    let r = face(c + vec2i(1, 0)); let b = face(c + vec2i(0, 1));
    let div = r.x - uv[i].x + b.y - uv[i].y;
    let cr = cf(c + vec2i(1, 0)).x; let cb = cf(c + vec2i(0, 1)).y;
    let own = coef[i].xy;
    let a = alpha[i];
    let f = wet(a);
    let hydro = max(f32(c.y) + 0.5 - env.level, 0.0) * env.g * env.dt;
    let bar = 1.0e5 / env.kq;
    var chi = 2.0e-5;
    var rhs = -div + chi * hydro;
    // Gaz: cisnienie rosnie, gdy sie go sciska.
    let had = qg[i] * env.qscale;
    if (f < 0.999) {
        let k = (1.0 - f) * env.kq / (1.4 * max(had * env.kq + ATM, 0.05 * ATM) * env.dt);
        chi += k;
        rhs += k * had;
    }
    // Zrodla i ujscia gazu.
    var fed = false;
    for (var k = 0u; k < env.nsrc; k++) {
        let s = env.src[k];
        if (s.kind > 0.5 && all(abs(vec2f(c) + 0.5 - s.at) <= s.half)) {
            let lim = s.kind * bar;
            rhs += s.rate; chi += abs(s.rate) / lim;
            if (s.rate < 0.0) { chi += abs(s.rate) / bar; }
            fed = true;
        }
    }
    // Zageszczona woda rozchodzi sie, a pustki po bledach zaokraglen sie zamykaja.
    if (!fed) {
        if (a > 1.08) {
            let d = min(a - 1.08, 0.6) * env.pull / env.dt;
            rhs += d + d / bar * hydro; chi += d / bar;
        } else if (a < 0.925) {
            var ring = 1.0;
            for (var y = -1; y <= 1; y++) { for (var x = -1; x <= 1; x++) {
                let n = c + vec2i(x, y);
                if ((x != 0 || y != 0) && !hard(n)) { ring = min(ring, al(n)); }
            } }
            if (ring > 0.55) {
                let d = (0.925 - a) * env.pull / env.dt;
                rhs += -d + d / bar * hydro; chi += d / bar;
            }
        }
    }
    // Otwarte brzegi: gora i boki nad morzem.
    if (c.y == 0) {
        // Nad oknem jest dalej morze: sasiad z gory ma jego cisnienie, a nie zero.
        if (env.level < 0.0) { rhs += own.y * over(); }
        else if (f < 0.5) { chi += 2.0 / env.ratio; }
    } else if ((c.x == 0 || c.x == env.w - 1) && f < 0.5 && f32(c.y) < env.level + 8.0 / env.unit) { chi += 2.0 / env.ratio; }
    let diag = own.x + own.y + cr + cb + chi;
    coef[i] = vec4f(own, 1.0 / diag, chi);
    // Zaczynamy od poprzedniego cisnienia; w gazie od przeniesionego.
    let guess = mix(had, q[i] * env.qscale, step(0.5, f));
    q[i] = guess;
    rr[i] = rhs;
}
fn qat(c: vec2i) -> f32 { if (!inside(c)) { return 0.0; } return q[at(c)]; }
@compute @workgroup_size(8, 8)
fn residual(@builtin(global_invocation_id) id: vec3u) {
    let c = vec2i(id.xy);
    if (!inside(c)) { return; }
    let i = at(c);
    let k = coef[i];
    if (k.z == 0.0) { rr[i] = 0.0; return; }
    let cr = cf(c + vec2i(1, 0)).x; let cb = cf(c + vec2i(0, 1)).y;
    let s = k.x * qat(c - vec2i(1, 0)) + k.y * qat(c - vec2i(0, 1)) + cr * qat(c + vec2i(1, 0)) + cb * qat(c + vec2i(0, 1));
    rr[i] += s - q[i] / k.z;
}

// --- po cisnieniu ---
@compute @workgroup_size(8, 8)
fn project(@builtin(global_invocation_id) id: vec3u) {
    let c = vec2i(id.xy);
    if (!inside(c)) { return; }
    let i = at(c);
    let k = coef[i].xy;
    let top = select(qat(c - vec2i(0, 1)), over(), c.y == 0);
    uv[i] -= k * vec2f(q[i] - qat(c - vec2i(1, 0)), q[i] - top);
}
// Predkosc w srodkach oczek do rysowania i dla ozdob.
@compute @workgroup_size(8, 8)
fn show(@builtin(global_invocation_id) id: vec3u) {
    let c = vec2i(id.xy);
    if (!inside(c)) { return; }
    let i = at(c);
    var v = 0.5 * vec2f(uv[i].x + face(c + vec2i(1, 0)).x, uv[i].y + face(c + vec2i(0, 1)).y);
    if (mat(c) > 0) { v = body_v(c); }
    let curl = 0.25 * (face(c + vec2i(1, 0)).y + face(c + vec2i(1, 1)).y - face(c - vec2i(1, 0)).y - face(c + vec2i(-1, 1)).y)
        - 0.25 * (face(c + vec2i(0, 1)).x + face(c + vec2i(1, 1)).x - face(c - vec2i(0, 1)).x - face(c + vec2i(1, -1)).x);
    textureStore(flow_out, c, vec4f(v * env.cell, q[i] * env.kq * 1e-5, curl));
}

fn bil(p: vec2f, axis: i32) -> f32 {
    let a = clamp(p - select(vec2f(0.5, 0.0), vec2f(0.0, 0.5), axis == 0), vec2f(0.0), vec2f(f32(env.w), f32(env.h)) - 1.001);
    let i = vec2i(floor(a));
    let f = a - vec2f(i);
    return mix(mix(uv[at(i)][axis], uv[at(i + vec2i(1, 0))][axis], f.x), mix(uv[at(i + vec2i(0, 1))][axis], uv[at(i + vec2i(1, 1))][axis], f.x), f.y);
}
// Gaz niesie sam siebie; zawirowania sa wzmacniane, zeby kleby sie zawijaly.
@compute @workgroup_size(8, 8)
fn drift(@builtin(global_invocation_id) id: vec3u) {
    let c = vec2i(id.xy);
    if (!inside(c)) { return; }
    let i = at(c);
    if (mat(c) > 0) { guv[i] = uv[i]; qg[i] = 0.0; return; }
    let size = vec2f(f32(env.w), f32(env.h));
    var o = vec2f(0.0);
    for (var axis = 0; axis < 2; axis++) {
        let p = vec2f(c) + select(vec2f(0.5, 0.0), vec2f(0.0, 0.5), axis == 0);
        let v = vec2f(bil(p, 0), bil(p, 1));
        let m = p - v * env.dt * 0.5;
        let back = p - vec2f(bil(m, 0), bil(m, 1)) * env.dt;
        o[axis] = bil(back, axis);
    }
    let h = 1.0 / size;
    let p = (vec2f(c) + 0.5) * h;
    let w0 = textureLoad(flow_tex, c, 0).w;
    let g = vec2f(
        abs(textureSampleLevel(flow_tex, samp, p + vec2f(1.5, 0.0) * h, 0.0).w) - abs(textureSampleLevel(flow_tex, samp, p - vec2f(1.5, 0.0) * h, 0.0).w),
        abs(textureSampleLevel(flow_tex, samp, p + vec2f(0.0, 1.5) * h, 0.0).w) - abs(textureSampleLevel(flow_tex, samp, p - vec2f(0.0, 1.5) * h, 0.0).w));
    let n = g / (length(g) + 1.0);
    o += clamp(vec2f(n.y, -n.x) * w0 * 7.0, vec2f(-90.0), vec2f(90.0)) / env.unit * env.dt;
    o *= exp(-0.25 * env.dt);
    let s = length(o);
    guv[i] = o * min(1.0, 700.0 / env.unit / max(s, 1.0));
    // Cisnienie jedzie razem z gazem.
    let v = 0.5 * vec2f(uv[i].x + face(c + vec2i(1, 0)).x, uv[i].y + face(c + vec2i(0, 1)).y);
    let b = clamp(vec2f(c) - v * env.dt, vec2f(0.0), size - 1.001);
    let bi = vec2i(floor(b));
    let bf = b - vec2f(bi);
    var sum = 0.0; var ws = 0.0;
    for (var k = 0; k < 4; k++) {
        let o2 = vec2i(k & 1, k >> 1);
        let nc = bi + o2;
        if (mat(nc) > 0) { continue; }
        let w = select(1.0 - bf.x, bf.x, o2.x == 1) * select(1.0 - bf.y, bf.y, o2.y == 1);
        sum += w * q[at(nc)]; ws += w;
    }
    qg[i] = select(q[i], sum / max(ws, 1e-5), ws > 0.01);
}

// Sila cisnienia na ciala.
@compute @workgroup_size(8, 8)
fn lean(@builtin(global_invocation_id) id: vec3u) {
    let c = vec2i(id.xy);
    if (!inside(c)) { return; }
    let me = textureLoad(solid_tex, c, 0);
    if (me.z <= 0) { return; }
    let b = u32(clamp(me.w, 0, 15)) * 3u;
    for (var k = 0; k < 4; k++) {
        let d = select(vec2i(0, k * 2 - 5), vec2i(k * 2 - 1, 0), k < 2);
        let n = c + d;
        if (!inside(n) || mat(n) > 0) { continue; }
        let f = -vec2f(d) * q[at(n)] * env.kq * env.cell;
        let r = (vec2f(c) + 0.5 + 0.5 * vec2f(d)) * env.cell;
        atomicAdd(&push[b], i32(round(f.x / 16.0)));
        atomicAdd(&push[b + 1u], i32(round(f.y / 16.0)));
        atomicAdd(&push[b + 2u], i32(round((r.x * f.y - r.y * f.x) / 4096.0)));
    }
}

// Okno swiata sie przesunelo: predkosc i cisnienie jada razem z woda.
@group(0) @binding(18) var<storage, read_write> ad: array<f32>;
@compute @workgroup_size(8, 8)
fn slide(@builtin(global_invocation_id) id: vec3u) {
    let c = vec2i(id.xy);
    if (!inside(c)) { return; }
    let o = clamp(c + vec2i(env.scroll), vec2i(0), vec2i(env.w, env.h) - 1);
    let gone = c + vec2i(env.scroll) - o;
    // Swieze powietrze z boku stoi. Kopia sasiada powielalaby kazdy podmuch przy brzegu, az rozkolysalby morze.
    uv[at(c)] = select(guv[at(o)], vec2f(0.0), gone.x != 0);
    // Pod dnem i nad gora dawnego okna cisnienie rosnie z glebokoscia.
    var p = q[at(o)];
    if (gone.y != 0 && f32(c.y) > env.level) { p += f32(gone.y) * env.g * env.dt / env.qscale; }
    ad[at(c)] = p;
}
@compute @workgroup_size(8, 8)
fn slid(@builtin(global_invocation_id) id: vec3u) {
    let c = vec2i(id.xy);
    if (!inside(c)) { return; }
    guv[at(c)] = uv[at(c)];
    q[at(c)] = ad[at(c)];
    qg[at(c)] = ad[at(c)];
}
