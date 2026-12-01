use bevy::{
    asset::Asset,
    prelude::*,
    reflect::TypePath,
    render::{render_resource::AsBindGroup, storage::ShaderBuffer},
    shader::ShaderRef,
    sprite_render::{AlphaMode2d, Material2d},
};

const BOX_FILL_RAYCAST_SHADER: &str = "shader/box_fill_raycast.wesl";

/// BOX の塗りを、三角形分割の代わりに輪郭の辺列 (GpuEdge) への
/// レイキャストで描画するマテリアル。
#[derive(Asset, TypePath, Clone, Debug, AsBindGroup)]
pub struct BoxFillRaycastShader {
    #[storage(0, read_only)]
    pub edges: Handle<ShaderBuffer>,
    #[uniform(1)]
    pub fill_color: Vec4,
    #[uniform(2)]
    pub edge_count: u32,
    /// 輪郭全体の AABB (min_x, min_y, max_x, max_y)
    #[uniform(3)]
    pub bounds: Vec4,
}

impl Material2d for BoxFillRaycastShader {
    fn fragment_shader() -> ShaderRef {
        BOX_FILL_RAYCAST_SHADER.into()
    }

    fn alpha_mode(&self) -> AlphaMode2d {
        AlphaMode2d::Blend
    }
}

impl BoxFillRaycastShader {
    pub fn new(edges: Handle<ShaderBuffer>, fill_color: Vec4) -> Self {
        Self {
            edges,
            fill_color,
            edge_count: 0,
            bounds: Vec4::new(1.0, 1.0, -1.0, -1.0),
        }
    }
}
