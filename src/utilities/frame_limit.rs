use bevy::prelude::*;
use std::time::{Duration, Instant};

#[derive(Resource)]
pub struct FrameLimit {
    target: Duration,
    last: Instant,
}

pub struct FrameLimitPlugin {
    pub target_fps: f64,
}

impl FrameLimitPlugin {
    pub fn new(target_fps: f64) -> Self {
        Self { target_fps }
    }
}

impl Plugin for FrameLimitPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(FrameLimit {
            target: Duration::from_secs_f64(1.0 / self.target_fps),
            last: Instant::now(),
        })
        .add_systems(First, limit_frames);
    }
}

fn limit_frames(mut limit: ResMut<FrameLimit>) {
    let elapsed = limit.last.elapsed();
    if elapsed < limit.target {
        std::thread::sleep(limit.target - elapsed);
    }
    limit.last = Instant::now();
}
