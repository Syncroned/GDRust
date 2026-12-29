use crate::{GameMode, PlayerState};

/// Visual-only player sprite rotation reconstructed from the 2.2 viewer/decompilation.
///
/// `dt_seconds` is converted to 60 Hz frame units. This rotation does not participate in
/// collision; physics uses separate hitboxes.
pub fn advance_visual_rotation(state: &mut PlayerState, dt_seconds: f64) {
    let dt_frames = (dt_seconds * 60.0) as f32;
    if dt_frames <= 0.0 {
        return;
    }
    let gravity = if state.upside_down { -1.0 } else { 1.0 };
    let visual_velocity_y = state.velocity_y as f32 * gravity;
    let speed = state.velocity_x as f32;
    let angle = (visual_velocity_y * 0.9).atan2(speed / 60.0).to_degrees();
    match state.mode {
        GameMode::Ship | GameMode::Swing => {
            let target = -angle.clamp(-70.0, 70.0);
            state.rotation += (target - state.rotation) * (dt_frames * 0.25).min(1.0);
        }
        GameMode::Ufo => {
            let target = -angle.clamp(-60.0, 60.0) * 0.35;
            state.rotation += (target - state.rotation) * (dt_frames * 0.2).min(1.0);
        }
        GameMode::Wave => {
            let direction = if visual_velocity_y >= 0.0 { 1.0 } else { -1.0 };
            state.rotation = -direction * if state.mini { 63.4 } else { 45.0 };
        }
        GameMode::Ball => {
            let dx = speed / 60.0 * dt_frames;
            state.rotation += dx / if state.mini { 9.0 } else { 15.0 } * 180.0 / std::f32::consts::PI;
        }
        GameMode::Robot | GameMode::Spider => {
            state.rotation += (0.0 - state.rotation) * (dt_frames * 0.5).min(1.0);
        }
        GameMode::Cube => {
            if !state.on_ground {
                // x64 player memory exposes normal-size jump rotation speed as
                // 180 / 0.43333 = 415.3846 degrees/second and mini as 540.
                let degrees_per_second = if state.mini { 540.0 } else { 180.0 / 0.43333 };
                state.rotation += degrees_per_second / 60.0 * dt_frames * gravity;
            } else {
                let target = (state.rotation / 90.0).round() * 90.0;
                state.rotation += (target - state.rotation) * (dt_frames * 0.4725).min(1.0);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn airborne_cube_rotates_at_oracle_speed() {
        let mut state = PlayerState::default();
        advance_visual_rotation(&mut state, 1.0 / 240.0);
        assert!((state.rotation - (180.0 / 0.43333 / 240.0)).abs() < 0.0001);
    }

    #[test]
    fn airborne_mini_cube_rotates_at_oracle_speed() {
        let mut state = PlayerState {
            mini: true,
            ..PlayerState::default()
        };
        advance_visual_rotation(&mut state, 1.0 / 240.0);
        assert!((state.rotation - 2.25).abs() < 0.0001);
    }

    #[test]
    fn wave_rotation_is_fixed_and_scale_dependent() {
        let mut state = PlayerState {
            mode: GameMode::Wave,
            velocity_y: 1.0,
            ..PlayerState::default()
        };
        advance_visual_rotation(&mut state, 1.0 / 240.0);
        assert_eq!(state.rotation, -45.0);
        state.mini = true;
        state.velocity_y = -1.0;
        advance_visual_rotation(&mut state, 1.0 / 240.0);
        assert_eq!(state.rotation, 63.4);
    }

    #[test]
    fn ball_rotation_uses_horizontal_distance_and_radius() {
        let mut state = PlayerState {
            mode: GameMode::Ball,
            velocity_x: 311.5801048278809,
            ..PlayerState::default()
        };
        advance_visual_rotation(&mut state, 1.0 / 240.0);
        let expected = (state.velocity_x as f32 / 60.0 * 0.25 / 15.0) * 180.0 / std::f32::consts::PI;
        assert!((state.rotation - expected).abs() < 0.0001);
    }
}
