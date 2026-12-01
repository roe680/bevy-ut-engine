use bevy::{
    asset::Asset,
    image::Image,
    prelude::*,
    reflect::TypePath,
    render::{render_resource::AsBindGroup, storage::ShaderBuffer},
    shader::ShaderRef,
    sprite_render::Material2d,
};

const ATTACK_CLIP_RAYCAST_SHADER: &str = "shader/attack_clip_raycast.wesl";

/// 三角形分割の代わりに、輪郭の辺列 (GpuEdge) に対するレイキャストで
/// 内外判定する攻撃画像クリップ用マテリアル。
#[derive(Asset, TypePath, Clone, Debug, AsBindGroup)]
pub struct AttackClipRaycastShader {
    #[storage(0, read_only)]
    pub edges: Handle<ShaderBuffer>,
    #[texture(1)]
    #[sampler(2)]
    pub texture: Handle<Image>,
    #[uniform(3)]
    pub edge_count: u32,
    /// 輪郭全体の AABB (min_x, min_y, max_x, max_y)
    #[uniform(4)]
    pub bounds: Vec4,
}

impl Material2d for AttackClipRaycastShader {
    fn fragment_shader() -> ShaderRef {
        ATTACK_CLIP_RAYCAST_SHADER.into()
    }
}

impl AttackClipRaycastShader {
    pub fn new(texture: Handle<Image>, edges: Handle<ShaderBuffer>) -> Self {
        Self {
            edges,
            texture,
            edge_count: 0,
            bounds: Vec4::new(1.0, 1.0, -1.0, -1.0),
        }
    }
}
