use crate::{CameraState, GameMode, PlayerState};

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

        let player_y = state.y as f32;
        let vertical_offset = player_y - camera.y;
        if vertical_offset > 226.0 {
            camera.y = player_y - 226.0;
        } else if matches!(
            state.mode,
            GameMode::Ship | GameMode::Ufo | GameMode::Wave | GameMode::Spider | GameMode::Swing
        ) && vertical_offset < 94.0
        {
            camera.y = player_y - 94.0;
        } else if matches!(state.mode, GameMode::Cube | GameMode::Ball | GameMode::Robot)
            && state.on_ground
            && !state.upside_down
        {
            camera.y = self.ground_y;
        }
        camera.zoom = 1.0;
    }
}
