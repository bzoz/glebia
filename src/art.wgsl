// Okret i rakieta w swoich pikselach: kazdy ksztalt to jeden prostokat, a barwa powstaje w pikselu.
// Uklad lokalny: u ku rufie, v w dol, piksele. Trzy cele naraz: tlo wnetrza, przod i to, co swieci.
struct Frame {
    screen: vec2f, k: f32, time: f32,
    hull: vec4f,        // polowa walca, promien mocny, lekki, garb
    ends: vec4f,        // dziob, rufa, poczatek i koniec garbu
    crush: vec4f,       // zgnieciony przedzial: rufa, dziob, czy jest; ile wody w balascie
    ambient: vec4f,     // swiatlo z zewnatrz; grubosc sciany
    tube: vec4f,        // polowa szerokosci rury, jej dno, liczba, kiosk do lodu
    tubes: array<vec4f, 6>,
    sail: array<vec4f, 7>,
    fin: array<vec4f, 6>,
};
@group(0) @binding(0) var<uniform> fr: Frame;

struct In {
    @location(0) ab: vec4f,     // prostokat w pikselach lokalnych
    @location(1) geo: vec4f,    // rodzaj, dwa parametry, warstwa (0 przod, 1 tyl)
    @location(2) mat: vec4f,    // material, parametr, swiecenie, przesuniecie wzoru
    @location(3) pose: vec4f,   // piksel poczatku ukladu, cosinus i sinus przechylu
    @location(4) col: vec4f,
    @location(5) alt: vec4f,
    @location(6) lit: vec4f,    // swiatlo rozproszone w tym miejscu; a: ile
};
struct V {
    @builtin(position) at: vec4f,
    @location(0) p: vec2f,
    @location(1) @interpolate(flat) ab: vec4f,
    @location(2) @interpolate(flat) geo: vec4f,
    @location(3) @interpolate(flat) mat: vec4f,
    @location(4) @interpolate(flat) col: vec3f,
    @location(5) @interpolate(flat) alt: vec3f,
    @location(6) @interpolate(flat) lit: vec3f,
};
struct Out { @location(0) back: vec4f, @location(1) front: vec4f, @location(2) glow: vec4f };

fn lin(c: vec3f) -> vec3f { return select(pow((c + 0.055) / 1.055, vec3f(2.4)), c / 12.92, c < vec3f(0.04045)); }
fn rgb(v: u32) -> vec3f { return lin(vec3f(f32((v >> 16u) & 255u), f32((v >> 8u) & 255u), f32(v & 255u)) / 255.0); }

@vertex
fn vs(@builtin(vertex_index) i: u32, q: In) -> V {
    var lo = q.ab.xy;
    var hi = q.ab.zw;
    let kind = u32(q.geo.x);
    if (kind == 2u) { lo.x = min(lo.x, q.geo.y); hi.x = max(hi.x, q.geo.z); }
    if (kind == 3u) { lo.y = min(lo.y, q.geo.y); hi.y = max(hi.y, q.geo.z); }
    let p = mix(lo - 1.0, hi + 1.0, vec2f(f32(i & 1u), f32(i >> 1u)));
    let s = q.pose.xy + vec2f(p.x * q.pose.z + p.y * q.pose.w, -p.x * q.pose.w + p.y * q.pose.z);
    let n = s / fr.screen * 2.0 - 1.0;
    var o: V;
    o.at = vec4f(n.x, -n.y, 0.0, 1.0);
    o.p = p; o.ab = q.ab; o.geo = q.geo; o.mat = q.mat;
    o.col = lin(q.col.rgb); o.alt = lin(q.alt.rgb); o.lit = lin(q.lit.rgb) * q.lit.a;
    return o;
}

fn hash(p: vec2f) -> f32 {
    var q = fract(vec3f(p.xyx) * 0.1031);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}
fn noise(p: vec2f) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2f(1.0, 0.0)), u.x), mix(hash(i + vec2f(0.0, 1.0)), hash(i + 1.0), u.x), u.y);
}
fn bayer(p: vec2f) -> f32 {
    let q = vec2i(floor(p));
    let a = q & vec2i(1);
    let b = (q >> vec2u(1u)) & vec2i(1);
    return (f32((a.x ^ a.y) * 8 + a.y * 4 + (b.x ^ b.y) * 2 + b.y) + 0.5) / 16.0;
}
// Ton w dziewieciu stopniach z rastrem na granicy i drobnym ziarnem.
fn tone(v: f32, p: vec2f) -> f32 { return max(floor(v * 9.0 + 0.5 + (bayer(p) - 0.5) * 0.7) / 9.0, 0.06) * (0.95 + 0.10 * hash(p + 7.0)); }
fn bar(t: f32) -> f32 { return clamp(1.18 - 0.75 * pow(abs(t + 0.25), 1.8), 0.3, 1.3); }
fn every(x: f32, n: f32) -> f32 { return x - floor(x / n) * n; }

// --- obrys z shape.rs ---
fn pinch(x: f32) -> f32 {
    if (fr.crush.z < 0.5 || x <= fr.crush.x || x >= fr.crush.y) { return 1.0; }
    let t = (x - fr.crush.x) / (fr.crush.y - fr.crush.x);
    return 1.0 - pow(sin(3.14159 * t), 0.45) * (0.30 + 0.34 * noise(vec2f(x * 0.95, 3.0)) + 0.10 * noise(vec2f(x * 3.1, 9.0)));
}
fn body(x: f32) -> f32 {
    let h = fr.hull;
    if (x > h.x) {
        let t = (x - h.x) / fr.ends.x;
        if (t >= 1.0) { return 0.0; }
        return h.z * pow(1.0 - pow(t, 2.2), 0.52);
    }
    if (x < -h.x) {
        let t = (-h.x - x) / fr.ends.y;
        if (t >= 1.0) { return 0.0; }
        return h.z * (1.0 - 0.94 * pow(t, 1.55)) * select(1.0, sqrt((1.0 - t) / 0.03), t > 0.97);
    }
    return h.z;
}
fn crest(x: f32, b: f32) -> f32 {
    let hump = fr.hull.w;
    if (hump <= 0.05 || b <= 0.0) { return b; }
    let k = (1.0 - smoothstep(0.0, 2.0 + 2.5 * hump, x - fr.ends.w)) * (1.0 - smoothstep(0.0, 4.0 + 7.0 * hump, fr.ends.z - x));
    return b + hump * k;
}
fn inside(p: vec2f) -> bool {
    let b = body(p.x);
    let q = pinch(p.x);
    return p.y < crest(p.x, b) * q && p.y > -b * q;
}
// Odleglosc w metrach od sciany kadluba mocnego, dodatnia w srodku.
fn strong(p: vec2f) -> f32 {
    let r = fr.hull.y;
    let over = abs(p.x) - fr.hull.x;
    if (over <= 0.0) { return r * pinch(p.x) - abs(p.y); }
    let e = vec2f(over / (r * 0.5), p.y / r);
    let l = length(e);
    return (1.0 - l) * l / max(length(e / vec2f(r * 0.5, r)), 1e-4);
}
fn mouth(p: vec2f) -> bool {
    for (var i = 0; i < i32(fr.tube.z); i++) {
        if (abs(p.x - fr.tubes[i / 4][i % 4]) < fr.tube.x && p.y > fr.tube.y) { return true; }
    }
    return false;
}
fn in_poly(kind: u32, p: vec2f) -> bool {
    var odd = false;
    let n = select(6, 7, kind == 7u);
    let q = select(p, vec2f(p.x, -p.y), kind == 9u);
    for (var i = 0; i < n; i++) {
        let j = (i + n - 1) % n;
        var a = fr.fin[i].xy;
        var b = fr.fin[j].xy;
        if (kind == 7u) { a = fr.sail[i].xy; b = fr.sail[j].xy; }
        if ((a.y > q.y) != (b.y > q.y) && q.x < (b.x - a.x) * (q.y - a.y) / (b.y - a.y) + a.x) { odd = !odd; }
    }
    return odd;
}
fn metres(p: vec2f) -> vec2f { return -p / fr.k; }

fn front(c: vec3f, em: vec3f) -> Out { return Out(vec4f(0.0), vec4f(c, 1.0), vec4f(em, 1.0)); }
fn rear(c: vec3f, a: f32, em: vec3f) -> Out { return Out(vec4f(c * a, a), vec4f(0.0), vec4f(em, a)); }

fn ballast(p: vec2f) -> Out {
    let m = metres(p);
    if (!inside(m)) { discard; }
    if (strong(m) > 0.0) {
        // Rozerwany przedzial: ciemne wnetrze, przez ktore widac wode.
        if (pinch(m.x) >= 1.0) { discard; }
        return rear(rgb(0x1A242Bu) * tone(0.6 + 0.7 * noise(p * 0.13), p), 0.55, vec3f(0.0));
    }
    let level = mix(-fr.hull.z, fr.hull.z + fr.hull.w, fr.crush.w) - m.y;
    let wet = level > 0.0;
    var t = 0.78 + 0.26 * noise(p * vec2f(0.10, 0.26));
    if (every(floor(p.x), max(5.0, floor(fr.k * 1.55))) < 1.0) { t -= 0.38; }
    if (every(floor(p.y), max(5.0, floor(fr.k * 1.9))) < 1.0) { t -= 0.14; }
    var c = rgb(0x22343Fu) * tone(t, p);
    if (wet && level < 1.2 / fr.k && fr.crush.w < 0.97) { return rear(rgb(0x9FD8E4u), 0.8, vec3f(0.0)); }
    if (wet) { return rear(c, 0.36 + 0.5 * clamp(1.0 - t, 0.0, 1.0), vec3f(0.0)); }
    return rear(c, 0.96, c * fr.ambient.rgb * 0.5);
}

fn shell(p: vec2f) -> Out {
    let m = metres(p);
    let px = 1.0 / fr.k;
    let q = pinch(m.x);
    if (q < 1.0 && noise(vec2f(m.x * 1.1, sign(m.y) * 5.0 + 11.0)) > 0.60) { discard; }
    if (mouth(m)) { discard; }
    let d = strong(m);
    if (inside(m)) {
        let n = select(1.0, 2.0, fr.k > 6.0) * px;
        let up = !inside(m + vec2f(0.0, n));
        let down = !inside(m - vec2f(0.0, n));
        if (up || down || !inside(m + vec2f(n, 0.0)) || !inside(m - vec2f(n, 0.0))) {
            let first = !inside(m + vec2f(0.0, px)) || !inside(m - vec2f(0.0, px)) || !inside(m + vec2f(px, 0.0)) || !inside(m - vec2f(px, 0.0));
            var c = rgb(0x6F828Fu);
            if (up && first) { c = rgb(0xC2D0D8u); }
            if (down) { c = rgb(0x8A4B42u); }
            c *= tone(select(0.95, 0.55, q < 1.0), p);
            return front(c, c * fr.ambient.rgb * 1.5);
        }
    }
    let wall = fr.ambient.w;
    // `discard` nie konczy funkcji wedlug WGSL, wiec musi stac przed ostatnim `return`.
    if (d <= 0.0 || d >= wall) { discard; }
    // Przekroj stali: jasna krawedz, ciemniejszy srodek i cien od wewnatrz.
    var c = rgb(0x9AACB7u);
    if (d < px * 1.05) { c = rgb(0xD3DEE4u); }
    else if (d > wall - px) { c = rgb(0x5F7280u); }
    else if (every(floor(p.x), max(6.0, floor(fr.k * 2.0))) < 1.0) { c *= 0.72; }
    c *= tone(select(1.0, 0.5, q < 1.0), p);
    return front(c, c * fr.ambient.rgb * 1.7);
}

fn plate(kind: u32, p: vec2f) -> Out {
    let m = metres(p);
    // Nasada chowa sie w kadlubie, ktorego balast jest przezroczysty.
    if (!in_poly(kind, m) || inside(m)) { discard; }
    let px = 1.0 / fr.k;
    let up = !in_poly(kind, m + vec2f(0.0, px));
    let rim = up || !in_poly(kind, m - vec2f(0.0, px)) || !in_poly(kind, m + vec2f(px, 0.0)) || !in_poly(kind, m - vec2f(px, 0.0));
    var t = (0.86 + 0.28 * noise(p * 0.2)) * select(1.12, 0.85, kind == 9u);
    if (every(floor(p.x), 9.0) < 1.0 || every(floor(p.y), 7.0) < 1.0) { t *= 0.78; }
    var c = rgb(0x40515Du);
    if (rim) { c = rgb(0x6B7F8Cu); t = 1.0; }
    if (up) { c = rgb(0xA3B6C0u); }
    if (kind == 7u && fr.tube.w > 0.5 && m.y > fr.sail[3].y - 0.7) { c = rgb(0x8FA2ADu); }
    c *= tone(t, p);
    return front(c, c * fr.ambient.rgb * select(1.25, 0.8, kind == 9u));
}

fn rocket(i: V, p: vec2f) -> Out {
    let d = i.geo.y;
    let long = i.ab.w - i.ab.y;
    let z = i.ab.w - p.y;
    let h = d * 0.5;
    let x = p.x - (i.ab.x + i.ab.z) * 0.5;
    var half = h;
    let nose = (z - long + d) / d;
    if (z < 0.35 * d) { half = h * mix(0.80, 0.45, z / (0.35 * d)); }
    if (nose > 0.0) { half = h * sqrt(max(1.0 - pow(min(nose, 1.0), 3.226), 0.0)); }
    if (z < 0.0 || z > long || abs(x) > max(half, 0.6)) { discard; }
    let u = x / h;
    var c = rgb(0xE4E6DEu);
    let top = vec3f(i.mat.y, i.mat.z, i.mat.w);
    if (z < 0.35 * d) { c = rgb(0x5E6872u) * select(1.0, 0.6, every(floor(p.x), 2.0) < 1.0); }
    else if (nose > 0.22) { c = rgb(0xE2602Cu); }
    else if (nose > 0.22 - 1.2 / d) { c = rgb(0x59636Eu); }
    else {
        for (var n = 0; n < 3; n++) {
            let s = top[n];
            if (s <= 0.0) { continue; }
            if (z >= s && z < s + 0.5 * d) { c = rgb(0xAEB6B6u); }
            if (abs(z - s) < 0.6) { c = rgb(0x59636Eu); }
        }
        if (z < 0.5 * d) { c = rgb(0x59636Eu); }
        let band = top.x - 0.55 * d;
        if (z > band - max(0.30 * d, 1.0) && z < band) { c = rgb(0x2A333Du); }
        let mark = 0.5 * d + (top.x - 0.5 * d) * 0.42;
        if (abs(z - mark) < 0.42 * d && abs(u) < 0.36) { c = rgb(0xC93B34u); }
    }
    c *= tone(clamp(1.12 - 0.62 * pow(abs(u + 0.3), 1.7), 0.3, 1.2), p) * i.geo.z;
    return front(c, c * i.lit);
}

@fragment
fn fs(i: V) -> Out {
    let p = floor(i.p) + 0.5;
    let kind = u32(i.geo.x);
    if (kind == 4u) { return rocket(i, p); }
    if (kind == 5u) { return ballast(p); }
    if (kind == 6u) { return shell(p); }
    if (kind >= 7u && kind <= 9u) { return plate(kind, p); }
    let a = i.ab.xy;
    let b = i.ab.zw;
    if (kind == 10u) {
        // Sama poswiata: dodaje sie do reszty.
        let d = length((p - (a + b) * 0.5) / ((b - a) * 0.5));
        if (d >= 1.0) { discard; }
        return Out(vec4f(0.0), vec4f(0.0), vec4f(i.col * i.mat.z * pow(1.0 - d, 2.0), 0.0));
    }
    let size = b - a;
    var q = (p - a) / size;         // miejsce w ksztalcie, 0..1
    if (kind == 2u) {
        let l = mix(a.x, i.geo.y, q.y);
        let r = mix(b.x, i.geo.z, q.y);
        q.x = (p.x - l) / max(r - l, 1.0);
        if (r - l < 1.0) { q.x = 0.5 + p.x - 0.5 - floor((l + r) * 0.5); }
    }
    if (kind == 3u) { q.y = (p.y - mix(a.y, i.geo.y, q.x)) / max(mix(b.y, i.geo.z, q.x) - mix(a.y, i.geo.y, q.x), 1.0); }
    if (any(q < vec2f(0.0)) || any(q >= vec2f(1.0))) { discard; }
    if (kind == 1u && length(q * 2.0 - 1.0) > 1.0) { discard; }
    if (kind == 0u && i.geo.y > 0.5) {
        let r = min(i.geo.y, min(size.x, size.y) * 0.5);
        let e = max(abs(p - (a + b) * 0.5) - size * 0.5 + r, vec2f(0.0));
        if (length(e) > r) { discard; }
    }

    let m = u32(i.mat.x);
    let v = i.mat.y;
    var c = i.col;
    var t = 1.0;
    var em = vec3f(0.0);
    let t2 = q * 2.0 - 1.0;
    switch m {
        case 1u: {      // skrzynia
            t = 0.92 + 0.16 * noise(p * 0.3);
            if (size.x > 2.5 && size.y > 2.5) {
                if (p.x > b.x - 1.0) { t *= 0.72; }
                if (p.y > b.y - 1.0) { t *= 0.55; }
                if (p.y < a.y + 1.0) { t = 1.45; }
            }
        }
        case 2u: { t = bar(t2.y); if (v > 0.5 && abs(q.x - 0.5) * size.x < v) { c = i.alt; } }
        case 3u: { t = bar(t2.x); if (v > 0.0 && abs(q.y - 0.22) * size.y < max(v, 0.6)) { c = i.alt; } }
        case 4u: { if (every(floor((p.x + p.y) / v), 2.0) < 1.0) { c = i.alt; } }
        case 5u: {      // ekran: wiersze plyna jak wodospad sonaru
            let run = floor(fr.time * (1.0 + 2.0 * hash(vec2f(v, 1.0))));
            let on = hash(vec2f(floor(p.x / 2.0) + v * 17.0, floor(p.y) - run)) > 0.45;
            em = i.col * i.mat.z * select(0.35, 1.25, on);
            c = rgb(0x0A1A20u);
        }
        case 6u: {      // sciana przedzialu z lamperia i wregami
            let at = metres(p);
            let bent = pinch(at.x) < 1.0;
            if (bent && strong(at) <= 0.0) { discard; }
            let h = b.y - p.y;
            let n = max(5.0, floor(fr.k));
            let rib = every(floor(p.x), n);
            t = 0.86 + 0.22 * noise(p * vec2f(0.08, 0.35));
            if (rib < 1.0) { t -= 0.22; } else if (rib < 2.0) { t += 0.10; }
            if (h < v) { c = i.alt; }
            if (abs(h - v) < 0.6) { t *= 0.55; }
            if (p.y < a.y + 2.0) { t *= 0.7; }
            if (bent) {
                // Zgnieciony: ciemno, a przez dziury widac wode.
                if (noise(p * 0.11 + 5.0) > 0.66) { discard; }
                c *= tone(t * 0.55, p);
                return rear(c, 0.80, vec3f(0.0));
            }
        }
        case 8u: { t = bar(t2.y) * select(1.0, 0.62, every(floor(p.x - a.x), max(3.0, floor(fr.k * 0.45))) < 1.0); }
        case 9u: { em = i.col * i.mat.z; c = rgb(0xC8CCC8u); }
        case 10u: {     // woda w zbiorniku, v: ile pelny
            let top = (1.0 - v) * size.y;
            let y = p.y - a.y - top;
            if (y < 0.0) { c = i.alt; t = 0.9; }
            else { t = 0.9 + 0.3 * noise(p * vec2f(0.2, 0.5) + vec2f(fr.time * 0.4, 0.0)); if (y < 1.0) { c = rgb(0x8FD8EAu); } }
        }
        case 11u: {     // kolo zebate, v: kat
            let r = length(t2);
            let w = atan2(t2.y, t2.x) + v;
            t = 1.1 - 0.35 * step(1.0, every(floor(w * 2.5465 + 80.0), 2.0));
            if (r > 0.82) { t = 0.6; }
            if (r < 0.36) { c = i.alt; }
        }
        case 13u: {     // kula sonaru
            t = 1.25 - 0.5 * length(t2);
            if (every(floor(p.x), 3.0) < 1.0 && every(floor(p.y), 3.0) < 1.0) { c = i.alt; }
            if (length(t2) > 1.0 - 2.4 / size.x) { c = rgb(0x7D929Cu); t = 1.0; }
        }
        case 14u: {     // rdzen: im wieksza moc, tym jasniej
            let d = length(t2 * vec2f(0.95, 1.15) - vec2f(0.0, 0.35));
            em = i.alt * i.mat.z * exp(-d * 1.7) * (0.94 + 0.06 * sin(fr.time * 7.0 + p.y * 0.4));
        }
        case 15u: {     // wnetrze rury; otwarta stoi pelna wody, wiec przeswituje
            t = 1.3 - 0.6 * t2.x * t2.x;
            if (every(floor(p.y), max(5.0, floor(fr.k * 1.2))) < 1.0) { t *= 0.75; }
            c *= tone(t, p);
            return rear(c, mix(1.0, 0.5, v), c * i.lit);
        }
        case 16u: {     // sciany rury albo grodzi: jasna strona dziobowa
            if (p.x < a.x + 1.0) { c = i.alt; } else if (p.x > b.x - 1.0 && size.x > 2.5) { t = 0.62; }
            if (every(floor(p.y), max(6.0, floor(fr.k * 1.6))) < 1.0) { t *= 0.86; }
        }
        case 17u: {     // regal: drobne kolorowe rzeczy na polkach
            let cell = floor(p / vec2f(2.0, 5.0));
            let k = hash(cell + v);
            c = mix(i.col, mix(rgb(0xB7543Fu), rgb(0x4E78A8u), step(0.5, hash(cell + 3.0))), step(0.45, k));
            if (every(floor(p.y - a.y), 5.0) >= 4.0) { c = i.alt; }
        }
        default: {}
    }
    c *= tone(t, p);
    em += c * i.lit;
    if (i.mat.z > 0.0 && m == 0u) { em += i.col * i.mat.z; }
    if (i.geo.w > 0.5) { return rear(c, 1.0, em); }
    return front(c, em);
}
