use bevy::camera::Hdr;
use bevy::camera::ScalingMode;
use bevy::camera::visibility::RenderLayers;
use bevy::prelude::*;
pub fn spawn_camera(
    order: isize,
    layers: RenderLayers,
) -> (
    Camera2d,
    Camera,
    Hdr,
    RenderLayers,
    Transform,
    Projection,
    Msaa,
) {
    (
        Camera2d,
        Camera {
            order: order,
            clear_color: if order == 1 {
                ClearColorConfig::Custom(Color::BLACK.into())
            } else {
                ClearColorConfig::None
            },
            ..default()
        },
        Hdr,
        layers,
        Transform::default(),
        // 480px 高さの仮想画面をウィンドウに応じて一様拡大する (ドット絵風スケーリング)
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::FixedVertical {
                viewport_height: 480.0,
            },
            ..OrthographicProjection::default_2d()
        }),
        Msaa::Off,
    )
}
