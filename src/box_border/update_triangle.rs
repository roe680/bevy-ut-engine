//! 旧システム (三角形分割クリップ) 用。現在はビルド対象外 (mod.rs でコメントアウト)。
//! 復活させる場合は mod.rs の宣言を戻し、box_plugin / box_draw / main.rs の配線も参照すること。
use crate::{
    box_border::{make_synthsis::BoxSynthesis, shader::attack_clip_sharder::AttackClipShader},
};
use bevy::render::extract_resource::ExtractResource;
use bevy::render::RenderApp;
use bevy::{prelude::*, render::storage::ShaderBuffer};
use i_triangle::float::triangulatable::Triangulatable;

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

/// CPU 側に保持する三角形キャッシュ。
/// 描画側 (`box_drawer`) はこの Resource を参照して描画する。
/// RenderApp の ExtractResourcePlugin によりレンダーワールドにコピーされる。
#[derive(Resource, Debug, Clone, Default, ExtractResource)]
#[extract_app(RenderApp)]
pub struct BoxTriangle(pub Vec<[[f32; 2]; 3]>);

/// 全 AttackClipSharder で共有する三角形バッファの Handle。
/// update_triangle から set_data() で GPU に書き込む。
#[derive(Resource)]
pub struct TrianglesBufferHandle(pub Handle<ShaderBuffer>);

/// The material that clips the completed attack render target.
#[derive(Component)]    
pub struct AttackClipOutput;

/// 三角形データを生成し、
/// - `BoxTriangle` (CPU キャッシュ) を更新
/// - `TrianglesBufferHandle` 経由で GPU の三角形バッファを更新
/// - 各 `AttackClipSharder` のインデックスバッファを更新
pub fn update_triangle(
    shapes: Res<BoxSynthesis>,
    mut box_triangle: ResMut<BoxTriangle>,  
    mut materials: ResMut<Assets<AttackClipShader>>,
    mut buffers: ResMut<Assets<ShaderBuffer>>,
    tri_handle: Res<TrianglesBufferHandle>,
    output: Query<&MeshMaterial2d<AttackClipShader>, With<AttackClipOutput>>,
) {
    let clear_output = |materials: &mut Assets<AttackClipShader>,
                        buffers: &mut Assets<ShaderBuffer>| {
        for material_handle in output.iter() {
            if let Some(mut material) = materials.get_mut(&material_handle.0) {
                set_shader_buffer(buffers, material.get_indices_handle(), &[] as &[u32]);
                material.set_len(0);
            }
        }
    };

    // 形状がなければ全クリア
    if shapes.is_empty() {
        box_triangle.0.clear();
        set_shader_buffer::<[[f32; 2]; 3]>(&mut buffers, &tri_handle.0, &[]);
        clear_output(&mut materials, &mut buffers);
        return;
    }

    // 三角形化
    let triangulation = shapes.triangulate().to_triangulation::<usize>();
    if triangulation.indices.is_empty() {
        box_triangle.0.clear();
        set_shader_buffer::<[[f32; 2]; 3]>(&mut buffers, &tri_handle.0, &[]);
        clear_output(&mut materials, &mut buffers);
        return;
    }

    // 三角形配列化（CPU）
    let triangle_count = triangulation.indices.len() / 3;
    let mut triangles: Vec<[[f32; 2]; 3]> = Vec::with_capacity(triangle_count);

    for i in 0..triangle_count {
        let a = triangulation.points[triangulation.indices[i * 3]];
        let b = triangulation.points[triangulation.indices[i * 3 + 1]];
        let c = triangulation.points[triangulation.indices[i * 3 + 2]];
        triangles.push([[a[0], a[1]], [b[0], b[1]], [c[0], c[1]]]);
    }

    // CPU キャッシュ更新（描画側が参照）
    box_triangle.0 = triangles;

    // GPU 三角形バッファ更新
    set_shader_buffer(&mut buffers, &tri_handle.0, &box_triangle.0);

    // The output quad covers the whole render target, so every generated
    // triangle is a candidate for the final image clip.
    let indices: Vec<u32> = (0..box_triangle.0.len() as u32).collect();
    for material_handle in output.iter() {
        if let Some(mut material) = materials.get_mut(&material_handle.0) {
            material.set_len(indices.len() as u32);
            set_shader_buffer(&mut buffers, material.get_indices_handle(), &indices);
        }
    }
}
