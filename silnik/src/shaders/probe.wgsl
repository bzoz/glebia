// Pomiary dla gry: woda w prostokatach, liczba czastek.
@group(0) @binding(1) var<storage, read_write> meter: array<atomic<i32>>;  // na prostokat 8 liczb; za nimi woda calego swiata
@group(0) @binding(2) var<storage, read> rects: array<vec4f, 64>;
@group(0) @binding(3) var<uniform> many: vec4u;
@group(0) @binding(4) var<storage, read> dots: array<u32>;
@group(0) @binding(5) var solid_tex: texture_2d<i32>;
@group(0) @binding(6) var flow_tex: texture_2d<f32>;
@group(0) @binding(7) var gas_tex: texture_2d<f32>;

@compute @workgroup_size(8, 8)
fn measure(@builtin(global_invocation_id) id: vec3u) {
    let c = vec2i(id.xy);
    if (!inside(c)) { return; }
    let p = vec2f(c) + 0.5;
    let w2 = u32(env.w) * 2u;
    let i = u32(c.y) * 2u * w2 + u32(c.x) * 2u;
    let n = i32(dots[i] + dots[i + 1u] + dots[i + w2] + dots[i + w2 + 1u]);
    let open = textureLoad(solid_tex, c, 0).z <= 0;
    for (var k = 0u; k < many.x; k++) {
        let r = rects[k];
        if (p.x < r.x || p.y < r.y || p.x >= r.z || p.y >= r.w) { continue; }
        let b = k * 8u;
        atomicAdd(&meter[b], n);
        if (!open) { continue; }
        let f = textureLoad(flow_tex, c, 0);
        let g = textureLoad(gas_tex, c * 2, 0);
        atomicAdd(&meter[b + 1u], 1);
        atomicAdd(&meter[b + 2u], i32(round(f.z * 64.0)));
        atomicAdd(&meter[b + 3u], i32(round(f.x * 8.0)) * n);
        atomicAdd(&meter[b + 4u], i32(round(f.y * 8.0)) * n);
        atomicAdd(&meter[b + 5u], i32(round((g.x + g.y) * 64.0)));
        atomicAdd(&meter[b + 6u], i32(round(g.w * 64.0)));
    }
}
