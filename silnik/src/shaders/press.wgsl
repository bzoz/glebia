// Cisnienie: gradienty sprzezone, a przed kazdym krokiem jeden przebieg wielosiatki.
struct Lev { w: i32, h: i32, off: u32, cw: i32, ch: i32, coff: u32, n: u32, groups: u32 };
@group(0) @binding(0) var<uniform> lev: Lev;
@group(0) @binding(1) var<storage, read_write> coef: array<vec4f>;
@group(0) @binding(2) var<storage, read_write> rr: array<f32>;   // reszta na wszystkich pietrach
@group(0) @binding(3) var<storage, read_write> z: array<f32>;
@group(0) @binding(4) var<storage, read_write> q: array<f32>;
@group(0) @binding(5) var<storage, read_write> dir: array<f32>;
@group(0) @binding(6) var<storage, read_write> ad: array<f32>;
@group(0) @binding(7) var<storage, read_write> part: array<f32>;
@group(0) @binding(8) var<storage, read_write> sc: array<f32, 8>; // 0 rz, 1 poprzednie rz, 2 dAd, 3 alfa, 4 beta, 5 najwieksza reszta

fn idx(x: i32, y: i32) -> u32 { return lev.off + u32(y * lev.w + x); }

@compute @workgroup_size(8, 8)
fn coarsen(@builtin(global_invocation_id) id: vec3u) {
    let c = vec2i(id.xy);
    if (c.x >= lev.cw || c.y >= lev.ch) { return; }
    var l = 0.0; var t = 0.0; var r = 0.0; var b = 0.0; var chi = 0.0;
    for (var k = 0; k < 2; k++) {
        let x = c.x * 2; let y = c.y * 2;
        if (y + k < lev.h) { l += coef[idx(x, y + k)].x; if (x + 2 < lev.w) { r += coef[idx(x + 2, y + k)].x; } }
        if (x + k < lev.w) { t += coef[idx(x + k, y)].y; if (y + 2 < lev.h) { b += coef[idx(x + k, y + 2)].y; } }
        for (var j = 0; j < 2; j++) { if (x + j < lev.w && y + k < lev.h) { chi += coef[idx(x + j, y + k)].w; } }
    }
    let diag = 0.5 * (l + t + r + b) + chi;
    coef[lev.coff + u32(c.y * lev.cw + c.x)] = vec4f(0.5 * l, 0.5 * t, select(0.0, 1.0 / max(diag, 1e-12), diag > 1e-9), chi);
}

// Pierwsze wygladzenie od zera: czerwone, a z nich od razu czarne.
@compute @workgroup_size(8, 8)
fn pre(@builtin(global_invocation_id) id: vec3u) {
    let c = vec2i(id.xy);
    if (c.x >= lev.w || c.y >= lev.h) { return; }
    let i = idx(c.x, c.y);
    let k = coef[i];
    var s = rr[i];
    if (((c.x + c.y) & 1) == 1 && k.z != 0.0) {
        if (c.x > 0) { s += k.x * rr[i - 1u] * coef[i - 1u].z; }
        if (c.y > 0) { let n = i - u32(lev.w); s += k.y * rr[n] * coef[n].z; }
        if (c.x + 1 < lev.w) { let n = coef[i + 1u]; s += n.x * rr[i + 1u] * n.z; }
        if (c.y + 1 < lev.h) { let j = i + u32(lev.w); let n = coef[j]; s += n.y * rr[j] * n.z; }
    }
    z[i] = s * k.z;
}
fn around(c: vec2i, i: u32, k: vec4f) -> f32 {
    var s = 0.0;
    if (c.x > 0) { s += k.x * z[i - 1u]; }
    if (c.y > 0) { s += k.y * z[i - u32(lev.w)]; }
    if (c.x + 1 < lev.w) { s += coef[i + 1u].x * z[i + 1u]; }
    if (c.y + 1 < lev.h) { s += coef[i + u32(lev.w)].y * z[i + u32(lev.w)]; }
    return s;
}
@compute @workgroup_size(8, 8)
fn restrict_(@builtin(global_invocation_id) id: vec3u) {
    let c = vec2i(id.xy);
    if (c.x >= lev.cw || c.y >= lev.ch) { return; }
    var sum = 0.0;
    // Po wygladzeniu czarne maja reszte zero, zostaja czerwone.
    for (var k = 0; k < 2; k++) {
        let f = c * 2 + vec2i(k, k);
        if (f.x >= lev.w || f.y >= lev.h) { continue; }
        let i = idx(f.x, f.y);
        let m = coef[i];
        if (m.z == 0.0) { continue; }
        sum += rr[i] - z[i] / m.z + around(f, i, m);
    }
    rr[lev.coff + u32(c.y * lev.cw + c.x)] = sum;
}
fn up(x: i32, y: i32) -> f32 { return z[lev.coff + u32((y >> 1u) * lev.cw + (x >> 1u))]; }
@compute @workgroup_size(8, 8)
fn post_black(@builtin(global_invocation_id) id: vec3u) {
    let y = i32(id.y);
    let x = i32(id.x) * 2 + (1 - (y & 1));
    if (x >= lev.w || y >= lev.h) { return; }
    let i = idx(x, y);
    let k = coef[i];
    if (k.z == 0.0) { return; }
    var s = rr[i];
    if (x > 0) { s += k.x * (z[i - 1u] + up(x - 1, y)); }
    if (y > 0) { s += k.y * (z[i - u32(lev.w)] + up(x, y - 1)); }
    if (x + 1 < lev.w) { s += coef[i + 1u].x * (z[i + 1u] + up(x + 1, y)); }
    if (y + 1 < lev.h) { s += coef[i + u32(lev.w)].y * (z[i + u32(lev.w)] + up(x, y + 1)); }
    z[i] = s * k.z;
}
@compute @workgroup_size(8, 8)
fn post_red(@builtin(global_invocation_id) id: vec3u) {
    let y = i32(id.y);
    let x = i32(id.x) * 2 + (y & 1);
    if (x >= lev.w || y >= lev.h) { return; }
    let i = idx(x, y);
    let k = coef[i];
    if (k.z == 0.0) { return; }
    z[i] = (rr[i] + around(vec2i(x, y), i, k)) * k.z;
}

// Najgrubsze pietro w jednej grupie: do 256 oczek, symetryczne przemiatanie do skutku.
var<workgroup> tiny: array<f32, 256>;
@compute @workgroup_size(256)
fn bottom(@builtin(local_invocation_index) n: u32) {
    let c = vec2i(i32(n) % lev.w, i32(n) / lev.w);
    let here = i32(n) < lev.w * lev.h;
    let i = lev.off + n;
    var k = vec4f(0.0); var r = 0.0; var b = 0.0; var f = 0.0;
    if (here) {
        k = coef[i]; f = rr[i];
        if (c.x + 1 < lev.w) { r = coef[i + 1u].x; }
        if (c.y + 1 < lev.h) { b = coef[i + u32(lev.w)].y; }
        if (c.x == 0) { k.x = 0.0; }
        if (c.y == 0) { k.y = 0.0; }
    }
    tiny[n] = 0.0;
    let red = ((c.x + c.y) & 1) == 0;
    for (var s = 0; s < 32; s++) {
        workgroupBarrier();
        // 0..15 czerwone, czarne; 16..31 odwrotnie, zeby przeksztalcenie bylo symetryczne.
        if (here && red == (((s & 1) == 0) == (s < 16))) {
            var v = f;
            if (k.x > 0.0) { v += k.x * tiny[n - 1u]; }
            if (k.y > 0.0) { v += k.y * tiny[n - u32(lev.w)]; }
            if (r > 0.0) { v += r * tiny[n + 1u]; }
            if (b > 0.0) { v += b * tiny[n + u32(lev.w)]; }
            tiny[n] = v * k.z;
        }
    }
    workgroupBarrier();
    if (here) { z[i] = tiny[n]; }
}

var<workgroup> pot: array<f32, 64>;
fn tot() -> f32 { var s = 0.0; for (var i = 0; i < 64; i++) { s += pot[i]; } return s; }

@compute @workgroup_size(64)
fn dot_rz(@builtin(global_invocation_id) id: vec3u, @builtin(local_invocation_index) l: u32, @builtin(workgroup_id) g: vec3u) {
    pot[l] = 0.0;
    if (id.x < lev.n) { pot[l] = rr[id.x] * z[id.x]; }
    workgroupBarrier();
    if (l == 0u) { part[g.x] = tot(); }
}
var<workgroup> big: array<f32, 256>;
fn gathered(l: u32) { var s = 0.0; for (var i = l; i < lev.groups; i += 256u) { s += part[i]; } big[l] = s; }
fn all_() -> f32 { var s = 0.0; for (var i = 0; i < 256; i++) { s += big[i]; } return s; }
@compute @workgroup_size(256)
fn beta(@builtin(local_invocation_index) l: u32) {
    gathered(l);
    workgroupBarrier();
    if (l == 0u) {
        let rz = all_();
        // Gdy reszta spadla do bledu zaokraglen, dalej juz nie poprawiamy: iloraz dwoch zer wysadzilby caly swiat.
        sc[4] = select(0.0, clamp(rz / max(sc[1], 1e-30), 0.0, 4.0), sc[1] > 1e-16 && rz > 1e-16);
        sc[0] = rz;
        sc[1] = rz;
    }
}
@compute @workgroup_size(64)
fn aim(@builtin(global_invocation_id) id: vec3u) {
    if (id.x >= lev.n) { return; }
    var d = z[id.x];
    if (sc[4] > 0.0) { d += sc[4] * dir[id.x]; }
    dir[id.x] = d;
}
@compute @workgroup_size(8, 8)
fn apply(@builtin(global_invocation_id) id: vec3u, @builtin(local_invocation_index) l: u32, @builtin(workgroup_id) g: vec3u) {
    let c = vec2i(id.xy);
    pot[l] = 0.0;
    if (c.x < lev.w && c.y < lev.h) {
        let i = idx(c.x, c.y);
        let k = coef[i];
        var s = 0.0;
        if (k.z != 0.0) {
            s = dir[i] / k.z;
            if (c.x > 0) { s -= k.x * dir[i - 1u]; }
            if (c.y > 0) { s -= k.y * dir[i - u32(lev.w)]; }
            if (c.x + 1 < lev.w) { s -= coef[i + 1u].x * dir[i + 1u]; }
            if (c.y + 1 < lev.h) { s -= coef[i + u32(lev.w)].y * dir[i + u32(lev.w)]; }
        }
        ad[i] = s;
        pot[l] = s * dir[i];
    }
    workgroupBarrier();
    if (l == 0u) { part[g.y * u32((lev.w + 7) / 8) + g.x] = tot(); }
}
@compute @workgroup_size(256)
fn length_(@builtin(local_invocation_index) l: u32) {
    gathered(l);
    workgroupBarrier();
    if (l == 0u) {
        let d = all_();
        sc[2] = d;
        sc[3] = select(0.0, clamp(sc[0] / max(d, 1e-30), 0.0, 8.0), d > 1e-16 && sc[0] > 1e-16);
    }
}
@compute @workgroup_size(64)
fn go(@builtin(global_invocation_id) id: vec3u) {
    if (id.x < lev.n && sc[3] > 0.0) { q[id.x] += sc[3] * dir[id.x]; rr[id.x] -= sc[3] * ad[id.x]; }
}
@compute @workgroup_size(1)
fn begin() { sc[1] = 0.0; sc[4] = 0.0; }
