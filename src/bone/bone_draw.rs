use bevy::prelude::*;
use bevy::{ecs::system::Query, transform::components::Transform};
use bevy_vector_shapes::prelude::ShapePainter;
use bevy_vector_shapes::shapes::LinePainter;

use crate::color_scheme::attack_color_scheme::AttackColorScheme;
use crate::utilities::attack::attack_type::AttackType;
use crate::{
    bone::bone::{Bone, BoneLength},
    utilities::time::LifeTimer,
    utilities::render_layers::INBOX_ATTACK_LAYER,
};

pub fn bone_draw(
    attack_color_scheme: Res<AttackColorScheme>,
    bones: Query<(&AttackType, &Transform, &BoneLength, Option<&LifeTimer>), With<Bone>>,
    mut painter: ShapePainter,
) {
    for (attack_type, transform, bone, life_timer) in bones.iter() {
        // SpawnDelay adds LifeTimer when the bone becomes active.
        if life_timer.is_none() {
            continue;
        }
        let center = transform.translation.truncate();
        let angle = transform.rotation.to_euler(EulerRot::XYZ).2;
        let dir = Vec2::new(angle.cos(), angle.sin());
        let half = bone.length() * 0.5;
        let a = center - dir * half;
        let b = center + dir * half;

        painter.reset();
        painter.render_layers = Some(INBOX_ATTACK_LAYER);
        painter.set_color(attack_color_scheme.return_match_color(attack_type));
        painter.thickness = 2.0;
        painter.line(a.extend(0.0), b.extend(0.0));
    }
}
