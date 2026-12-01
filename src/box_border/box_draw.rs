use crate::{
    box_border::{
        color_scheme::box_color_scheme::BoxColorScheme, make_synthsis::BoxSynthesis,
    },
    utilities::render_layers::BOX_LINE_LAYER,
};
use bevy::prelude::*;
use bevy_vector_shapes::prelude::*;

/// `box_draw`:
/// - 塗りは `box_fill_raycast` quad が担当 (update_edges 参照)
/// - ここでは輪郭線のみを描画する
pub fn box_draw(
    mut painter: ShapePainter,
    shapes: Res<BoxSynthesis>,
    color_scheme: Res<BoxColorScheme>,
) {
    // 旧: BoxTriangle を使った三角形塗り描画 (update_triangle.rs 参照、現在はビルド対象外)
    // 塗りは box_fill_raycast quad が担当する。

    // アウトライン描画（既存仕様維持）
    painter.reset();
    painter.render_layers = Some(BOX_LINE_LAYER);
    painter.set_color(color_scheme.line_color);
    painter.thickness = 2.0;

    for shape_group in &**shapes {
        for shape in shape_group {
            if shape.is_empty() {
                continue;
            }

            for i in 0..shape.len() {
                let a: Vec2 = shape[i].into();
                let b: Vec2 = shape[(i + 1) % shape.len()].into();
                painter.line(a.extend(0.0), b.extend(0.0));
            }
        }
    }
}
