use crate::{CameraState, PlayerState};

/// First canonical-camera approximation for normal horizontally scrolling cube gameplay.
///
/// Geometry Dash views a 320-unit-tall playfield. At zoom 1 and the reference 569.6-unit-wide
/// viewport, the horizontal camera-left position is `player_x + 75 - width / 2`; the flat-ground
/// oracle trace confirms the resulting -209.8 unit offset exactly after each 240 Hz step. Vertical
/// deadzones, free mode, easing, camera triggers, rotation and zoom are intentionally separate
/// unimplemented systems.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FollowCamera {
    pub viewport_width: f32,
    pub player_lead: f32,
    pub ground_y: f32,
}

impl Default for FollowCamera {
    fn default() -> Self {
        Self {
            viewport_width: 569.6,
            player_lead: 75.0,
            ground_y: 0.0,
        }
    }
}

impl FollowCamera {
    pub fn update(&self, state: &PlayerState, camera: &mut CameraState) {
        camera.x = (state.x as f32 + self.player_lead) - self.viewport_width * 0.5;
        camera.y = self.ground_y;
        camera.zoom = 1.0;
    }
}
