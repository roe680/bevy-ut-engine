import bevy_sprite_render::mesh2d::vertex_output::VertexOutput;

struct GpuEdge {
    a: vec2<f32>,
    b: vec2<f32>,
}

@group(2) @binding(0) var<storage, read> edges: array<GpuEdge>;
@group(2) @binding(1) var texture: texture_2d<f32>;
@group(2) @binding(2) var texture_sampler: sampler;
@group(2) @binding(3) var<uniform> edge_count: u32;
// 輪郭全体の AABB (min_x, min_y, max_x, max_y)。早期棄却用。
@group(2) @binding(4) var<uniform> bounds: vec4<f32>;

// 閉じた辺列に対する +X レイの交差数 (half-open) で内外判定する。
// i_overlay の FillRule::EvenOdd と同じ規則。
fn is_inside(p: vec2<f32>) -> bool {
    if p.x < bounds.x || p.x > bounds.z || p.y < bounds.y || p.y > bounds.w {
        return false;
    }

    var inside = false;
    for (var i = 0u; i < edge_count; i = i + 1u) {
        let e = edges[i];
        let crosses_y = (e.a.y > p.y) != (e.b.y > p.y);
        if crosses_y {
            let t = (p.y - e.a.y) / (e.b.y - e.a.y);
            let x = e.a.x + t * (e.b.x - e.a.x);
            if x > p.x {
                inside = !inside;
            }
        }
    }
    return inside;
}

@fragment
fn fragment(mesh: VertexOutput) -> @location(0) vec4<f32> {
    let texture_color = textureSample(texture, texture_sampler, mesh.uv);
    if texture_color.a == 0.0 {
        discard;
        return texture_color;
    }

    if !is_inside(mesh.world_position.xy) {
        discard;
    }
    return texture_color;
}
