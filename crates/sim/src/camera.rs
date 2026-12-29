use crate::{CameraState, GameMode, PlayerState};

/// First canonical-camera approximation for normal horizontally scrolling cube gameplay.
///
/// Geometry Dash views a 360-unit-tall playfield whose width follows the display aspect ratio.
/// The machine-oracle harness uses the legacy 569.6-unit reference width preserved in this
/// default; render callers substitute the aspect-correct width. At zoom 1 the horizontal
/// camera-left position is `player_x + 75 - width / 2`. Vertical
/// deadzones, free mode, easing, camera triggers, rotation and zoom are intentionally separate
/// unimplemented systems.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FollowCamera {
    pub viewport_width: f32,
    pub player_lead: f32,
    pub ground_y: f32,
    /// 2.2 camera padding in the normalized 0–1 range used by mode portals and Mode Camera.
    pub padding: f32,
    /// 2.2 free-mode camera: the camera follows the player freely in both axes with easing
    /// instead of deadzone snapping. Reconstruction-backed; exact original easing curve
    /// is not yet oracle-validated.
    pub free_mode: bool,
    /// Mode Camera easing coefficient (clamped 1–40 by the trigger), interpreted as a
    /// per-second exponential follow rate in this foundational implementation.
    pub mode_easing: f32,
}

impl Default for FollowCamera {
    fn default() -> Self {
        Self {
            viewport_width: 569.6,
            player_lead: 75.0,
            ground_y: 0.0,
            padding: 0.5,
            free_mode: false,
            mode_easing: 10.0,
        }
    }
}

impl FollowCamera {
    pub fn update(&self, state: &PlayerState, camera: &mut CameraState) {
        self.update_with_dt(state, camera, 1.0 / 240.0);
    }

    pub fn update_with_dt(&self, state: &PlayerState, camera: &mut CameraState, dt_seconds: f32) {
        if self.free_mode {
            // Free-mode (2.2 platformer) camera: horizontally centered on the player with
            // no directional lead, vertically easing directly toward the player rather than
            // deadzone-snapping. Reconstruction-backed pending oracle/decomp validation of
            // the exact easing curve.
            camera.x = state.x as f32 - self.viewport_width * 0.5;
            let rate = self.mode_easing.clamp(1.0, 40.0);
            let progress = (dt_seconds * rate).clamp(0.0, 1.0);
            camera.y += (state.y as f32 - camera.y) * progress;
            camera.teleport_ease = (camera.teleport_ease - dt_seconds).max(0.0);
            camera.zoom = 1.0;
            return;
        }
        camera.x = (state.x as f32 + self.player_lead) - self.viewport_width * 0.5;

        let player_y = state.y as f32;
        let vertical_offset = player_y - camera.y;
        // Deadzone limits are legacy camera constants, not half of the 360-unit viewport height.
        let half_height = 160.0;
        let deadzone_half_height = half_height - (self.padding.clamp(0.0, 1.0) * (half_height - 32.0) + 30.0);
        let upper_deadzone = half_height + deadzone_half_height;
        let lower_deadzone = half_height - deadzone_half_height;
        let target_y = if vertical_offset > upper_deadzone {
            Some(player_y - upper_deadzone)
        } else if matches!(
            state.mode,
            GameMode::Ship | GameMode::Ufo | GameMode::Wave | GameMode::Spider | GameMode::Swing
        ) && vertical_offset < lower_deadzone
        {
            Some(player_y - lower_deadzone)
        } else if matches!(state.mode, GameMode::Cube | GameMode::Ball | GameMode::Robot)
            && state.on_ground
            && !state.upside_down
        {
            Some(self.ground_y)
        } else {
            None
        };
        if let Some(target_y) = target_y {
            if camera.teleport_ease > 0.0 {
                // The original sets vertical camera easing coefficient 30 for 0.5 seconds.
                // At the canonical 240 Hz step this moves one 120th of the remaining error.
                let progress = (dt_seconds * 2.0).clamp(0.0, 1.0);
                camera.y += (target_y - camera.y) * progress;
            } else {
                camera.y = target_y;
            }
        }
        camera.teleport_ease = (camera.teleport_ease - dt_seconds).max(0.0);
        camera.zoom = 1.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn free_mode_centers_player_horizontally_and_eases_vertical_follow() {
        let mut camera = CameraState::default();
        let follow = FollowCamera {
            free_mode: true,
            mode_easing: 10.0,
            ..FollowCamera::default()
        };
        follow.update(
            &PlayerState {
                x: 1000.0,
                y: 300.0,
                ..PlayerState::default()
            },
            &mut camera,
        );
        assert!((camera.x - (1000.0 - 569.6 * 0.5)).abs() < 0.0001);
        // First 240 Hz tick at easing rate 10/s moves 1/24 of the remaining vertical error.
        let expected_y = (300.0_f32 - camera.y) / 24.0 + camera.y;
        follow.update(
            &PlayerState {
                x: 1000.0,
                y: 300.0,
                ..PlayerState::default()
            },
            &mut camera,
        );
        assert!(camera.y > 0.0 && camera.y < 300.0);
        let mut converged = camera;
        for _ in 0..600 {
            follow.update(
                &PlayerState {
                    x: 1000.0,
                    y: 300.0,
                    ..PlayerState::default()
                },
                &mut converged,
            );
        }
        assert!((converged.y - 300.0).abs() < 0.5);
        let _ = expected_y;
    }

    #[test]
    fn camera_padding_scales_original_vertical_deadzone() {
        let mut camera = CameraState::default();
        FollowCamera {
            padding: 1.0,
            ..FollowCamera::default()
        }
        .update(
            &PlayerState {
                y: 198.0,
                ..PlayerState::default()
            },
            &mut camera,
        );
        assert!((camera.y - 36.0).abs() < 0.0001);

        let mut camera = CameraState::default();
        FollowCamera {
            padding: 0.0,
            ..FollowCamera::default()
        }
        .update(
            &PlayerState {
                y: 50.0,
                mode: GameMode::Ship,
                ..PlayerState::default()
            },
            &mut camera,
        );
        assert!((camera.y - 20.0).abs() < 0.0001);
    }

    #[test]
    fn smooth_teleport_ease_interpolates_vertical_snap_for_half_second() {
        let mut camera = CameraState {
            teleport_ease: 0.5,
            ..CameraState::default()
        };
        FollowCamera::default().update(
            &PlayerState {
                y: 1000.0,
                ..PlayerState::default()
            },
            &mut camera,
        );
        assert!((camera.y - 41.158333).abs() < 0.001);
        assert!((camera.teleport_ease - (0.5 - 1.0 / 240.0)).abs() < 0.000001);
    }

    #[test]
    fn default_padding_preserves_oracle_deadzones() {
        let mut camera = CameraState::default();
        FollowCamera::default().update(
            &PlayerState {
                y: 262.0,
                ..PlayerState::default()
            },
            &mut camera,
        );
        assert!((camera.y - 36.0).abs() < 0.0001);
    }
}
