use bevy::{
    app::{App, Plugin, PreUpdate, Update},
    ecs::schedule::IntoScheduleConfigs,
    prelude::*,
    render::storage::ShaderBuffer,
    sprite_render::Material2dPlugin,
};

use crate::box_border::{
    animations::shape::animation_shape,
    box_draw::box_draw,
    color_scheme::box_color_scheme::BoxColorScheme,
    make_synthsis::{BoxSynthesis, make_synthsis},
    shader::{
        attack_clip_raycast_shader::AttackClipRaycastShader,
        box_fill_raycast_shader::BoxFillRaycastShader,
    },
    update_edges::{EdgesBufferHandle, GpuEdge, update_edges},
};

fn init_edges_buffer(mut buffers: ResMut<Assets<ShaderBuffer>>, mut cmds: Commands) {
    let handle = buffers.add(Vec::<GpuEdge>::new());
    cmds.insert_resource(EdgesBufferHandle(handle));
}

pub struct BoxPlugin;

impl Plugin for BoxPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<BoxSynthesis>()
            // 共有バッファの初期化
            .add_systems(PreStartup, init_edges_buffer)
            // データ更新系は PreUpdate で先に実行
            .add_systems(PreUpdate, make_synthsis)
            .add_systems(PreUpdate, update_edges.after(make_synthsis))
            .add_plugins(Material2dPlugin::<AttackClipRaycastShader>::default())
            .add_plugins(Material2dPlugin::<BoxFillRaycastShader>::default())
            // 描画は Update
            .add_systems(Update, animation_shape)
            .add_systems(Update, box_draw)
            // Box color scheme
            .init_resource::<BoxColorScheme>();

        // --- 旧システム (三角形分割クリップ) の配線メモ ---
        // use crate::box_border::{
        //     shader::attack_clip_sharder::AttackClipShader,
        //     update_triangle::{BoxTriangle, TrianglesBufferHandle, update_triangle},
        // };
        // fn init_triangles_buffer(mut buffers: ResMut<Assets<ShaderBuffer>>, mut cmds: Commands) {
        //     let handle = buffers.add(Vec::<[[f32; 2]; 3]>::new());
        //     cmds.insert_resource(TrianglesBufferHandle(handle));
        // }
        // app.init_resource::<BoxTriangle>()
        //     .add_systems(PreStartup, init_triangles_buffer)
        //     .add_plugins(Material2dPlugin::<AttackClipShader>::default())
        //     .add_systems(PreUpdate, update_triangle.after(make_synthsis));
    }
}
