use crate::box_border::{
    color_scheme::box_color_scheme::BoxColorScheme,
    make_synthsis::BoxSynthesis,
    shader::{
        attack_clip_raycast_shader::AttackClipRaycastShader,
        box_fill_raycast_shader::BoxFillRaycastShader,
    },
};
use bevy::{prelude::*, render::storage::ShaderBuffer};

pub(crate) fn set_shader_buffer<T: bytemuck::NoUninit + bytemuck::Zeroable>(
    buffers: &mut Assets<ShaderBuffer>,
    handle: &Handle<ShaderBuffer>,
    data: &[T],
) {
    if let Some(mut buffer) = buffers.get_mut(handle) {
        buffer.clear();
        // 空データはゼロサイズ binding となり wgpu のバリデーションエラーになるため、
        // ダミー要素を 1 つだけ書いておく (シェーダは len=0 で参照しない)。
        if data.is_empty() {
            buffer.extend_from_slice(&[T::zeroed()]);
        } else {
            buffer.extend_from_slice(data);
        }
    }
}

/// レイキャスト用の 1 辺。WGSL 側の `struct GpuEdge { a: vec2<f32>, b: vec2<f32> }`
/// とバイト単位で一致させること。
#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct GpuEdge {
    pub a: [f32; 2],
    pub b: [f32; 2],
}

/// 全レイキャストマテリアルで共有する辺バッファの Handle。
#[derive(Resource)]
pub struct EdgesBufferHandle(pub Handle<ShaderBuffer>);

/// クリップ用レイキャスト quad の目印。
#[derive(Component)]
pub struct AttackClipOutput;

/// 塗り用レイキャスト quad の目印。
#[derive(Component)]
pub struct BoxFillOutput;

/// `BoxSynthesis` の輪郭を閉じた辺列へ平坦化し、
/// - 共有辺バッファ (storage) を更新
/// - クリップ / 塗り マテリアルの edge_count・AABB・塗り色を更新
pub fn update_edges(
    shapes: Res<BoxSynthesis>,
    edge_handle: Res<EdgesBufferHandle>,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
    mut clip_materials: ResMut<Assets<AttackClipRaycastShader>>,
    mut fill_materials: ResMut<Assets<BoxFillRaycastShader>>,
    color_scheme: Res<BoxColorScheme>,
    clip_output: Query<&MeshMaterial2d<AttackClipRaycastShader>, With<AttackClipOutput>>,
    fill_output: Query<&MeshMaterial2d<BoxFillRaycastShader>, With<BoxFillOutput>>,
) {
    let mut edges: Vec<GpuEdge> = Vec::new();
    let mut min = Vec2::splat(f32::INFINITY);
    let mut max = Vec2::splat(f32::NEG_INFINITY);

    for path in shapes.iter() {
        for contour in path {
            if contour.len() < 3 {
                continue;
            }
            for i in 0..contour.len() {
                let a = Vec2::from(contour[i]);
                let b = Vec2::from(contour[(i + 1) % contour.len()]);
                min = min.min(a).min(b);
                max = max.max(a).max(b);
                edges.push(GpuEdge {
                    a: a.to_array(),
                    b: b.to_array(),
                });
            }
        }
    }

    let (edge_count, bounds) = if edges.is_empty() {
        // 空の storage binding は作れないためダミー辺を 1 つ送り、
        // bounds を反転 (min > max) させて全ピクセルを棄却する。
        edges.push(GpuEdge {
            a: [0.0; 2],
            b: [0.0; 2],
        });
        (0u32, Vec4::new(1.0, 1.0, -1.0, -1.0))
    } else {
        (edges.len() as u32, Vec4::new(min.x, min.y, max.x, max.y))
    };

    set_shader_buffer(&mut buffers, &edge_handle.0, &edges);

    for material_handle in clip_output.iter() {
        if let Some(mut material) = clip_materials.get_mut(&material_handle.0) {
            material.edge_count = edge_count;
            material.bounds = bounds;
        }
    }

    let fill_color = color_scheme.fill_color.to_linear().to_vec4();
    for material_handle in fill_output.iter() {
        if let Some(mut material) = fill_materials.get_mut(&material_handle.0) {
            material.edge_count = edge_count;
            material.bounds = bounds;
            material.fill_color = fill_color;
        }
    }
}
