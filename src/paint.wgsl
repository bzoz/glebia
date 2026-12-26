// Schemat z klockow i interfejs. Dolaczany za shape.wgsl.
@group(0) @binding(1) var atlas: texture_2d<f32>;
@group(0) @binding(2) var samp: sampler;

@fragment
fn fs(i: V) -> @location(0) vec4f {
    let k = u32(i.geo.x);
    let a = i.box_.xy;
    let b = i.box_.zw;
    let stroke = i.geo.z;
    var cover = 1.0;
    var c = vec4f(lin(i.col.rgb), i.col.a);
    if (k == 2u) {
        cover = textureSampleLevel(atlas, samp, mix(i.alt.xy, i.alt.zw, (i.p - a) / (b - a)), 0.0).r;
        if (any(i.p < a) || any(i.p > b)) { cover = 0.0; }
        // Jasny tekst na ciemnym w liniowym mieszaniu chudnie: lekka korekta.
        cover = pow(cover, 0.85);
    } else if (k == 5u) {
        let e = clamp(1.0 - length(i.p - a) / i.geo.y, 0.0, 1.0);
        let g = e * e;
        // Swiatlo sie dodaje: a = 0.
        return vec4f(lin(i.col.rgb) * i.col.a * g * fr.white * (1.0 + fr.p0 * g), 0.0);
    } else {
        var d = dist_to(i, 0.0);
        if (stroke > 0.0) { d = abs(d + stroke * 0.5) - stroke * 0.5; }
        cover = clamp(0.5 - d, 0.0, 1.0);
    }
    let al = c.a * cover;
    if (al <= 0.001) { discard; }
    return vec4f(c.rgb * al * fr.white, al);
}
