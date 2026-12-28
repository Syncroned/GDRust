use crate::kernels::static_collision::collide_rectangular_objects_for_mode;
use crate::world::{CollisionList, HazardObject};
use crate::{GameMode, InputState, PhysicsKernel, PlayerState};

/// Normal-size, normal-gravity UFO movement in empty floor/ceiling bounds.
#[derive(Debug, Clone, PartialEq)]
pub struct UfoKernel {
    pub speed_units_per_second: f64,
    pub floor_center_y: f64,
    pub ceiling_center_y: f64,
    previous_jump_held: bool,
    pub solids: CollisionList,
    pub hazards: CollisionList<HazardObject>,
}

impl Default for UfoKernel {
    fn default() -> Self {
        Self::normal_speed()
    }
}

impl UfoKernel {
    pub fn normal_speed() -> Self {
        Self {
            speed_units_per_second: 311.5801048278809,
            floor_center_y: 105.0,
            ceiling_center_y: 375.0,
            previous_jump_held: false,
            solids: CollisionList::default(),
            hazards: CollisionList::default(),
        }
    }
}

impl PhysicsKernel for UfoKernel {
    fn step(&mut self, state: &mut PlayerState, input: InputState, dt_seconds: f64) {
        let dt_frames = dt_seconds * 60.0;
        state.tick += 1;
        state.mode = GameMode::Ufo;
        state.velocity_x = self.speed_units_per_second;

        let fresh_press = input.jump_held && !self.previous_jump_held;
        if state.upside_down {
            if fresh_press {
                state.velocity_y = -7.0;
            }
            if !state.pad_gravity_suppressed {
                state.velocity_y += if state.velocity_y >= 1.9 {
                    0.086
                } else {
                    0.129
                };
                state.velocity_y = state.velocity_y.clamp(-15.0, 6.4);
            }
        } else {
            if fresh_press {
                state.velocity_y = 7.0;
            }
            if !state.pad_gravity_suppressed {
                state.velocity_y -= if state.velocity_y >= 1.9 {
                    0.129
                } else {
                    0.086
                };
                state.velocity_y = state.velocity_y.clamp(-6.4, 15.0);
            }
        }
        self.previous_jump_held = input.jump_held;

        let dx = (self.speed_units_per_second * dt_seconds) as f32;
        state.x = ((state.x as f32) + dx) as f64;
        let motion_velocity = if state.pad_boosted {
            state.velocity_y.clamp(-8.0, 8.0)
        } else {
            state.velocity_y
        };
        let dy = (motion_velocity * dt_frames) as f32 * 0.9_f32;
        state.y = ((state.y as f32) + dy) as f64;

        collide_rectangular_objects_for_mode(
            state,
            &self.solids,
            &self.hazards,
            crate::GameMode::Ufo,
        );

        state.on_ground = false;
        if state.velocity_y <= 0.0 && state.y <= self.floor_center_y {
            state.y = self.floor_center_y;
            if state.upside_down {
                state.velocity_y = 0.0;
            } else {
                state.on_ground = true;
            }
        } else if state.velocity_y >= 0.0 && state.y >= self.ceiling_center_y {
            state.y = self.ceiling_center_y;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Deserialize;

    #[derive(Deserialize)]
    struct OracleTrace {
        samples: Vec<OracleSample>,
    }

    #[derive(Deserialize)]
    struct OracleSample {
        tick: u64,
        x: f64,
        y: f64,
        vy: f64,
        #[serde(rename = "onGround")]
        on_ground: bool,
    }

    fn assert_matches(oracle_text: &str, hold: bool) {
        let oracle: OracleTrace = serde_json::from_str(oracle_text).unwrap();
        let mut kernel = UfoKernel::normal_speed();
        let mut state = PlayerState {
            y: 105.0,
            ..PlayerState::default()
        };
        for sample in oracle.samples.iter().skip(1) {
            kernel.step(
                &mut state,
                InputState {
                    jump_held: hold,
                    player2_jump_held: false,
                },
                1.0 / 240.0,
            );
            for (field, actual, expected) in [
                ("x", state.x, sample.x),
                ("y", state.y, sample.y),
                ("vy", state.velocity_y, sample.vy),
            ] {
                assert!(
                    (actual - expected).abs() < 0.000_001,
                    "tick {} {}: actual {:?}, oracle {:?}",
                    sample.tick,
                    field,
                    actual,
                    expected
                );
            }
            assert_eq!(state.on_ground, sample.on_ground, "tick {}", sample.tick);
        }
    }

    #[test]
    fn matches_ufo_free_empty_oracle() {
        assert_matches(
            include_str!("../../../../fixtures/traces/ufo_free_empty.json"),
            false,
        );
    }

    #[test]
    fn matches_ufo_hold_empty_oracle() {
        assert_matches(
            include_str!("../../../../fixtures/traces/ufo_hold_empty.json"),
            true,
        );
    }
    #[test]
    fn matches_upside_down_input_pattern_oracle() {
        let oracle: OracleTrace = serde_json::from_str(include_str!(
            "../../../../fixtures/traces/ufo_upside_pattern.json"
        ))
        .unwrap();
        let mut kernel = UfoKernel::normal_speed();
        let mut state = PlayerState {
            y: 105.0,
            upside_down: true,
            ..PlayerState::default()
        };
        for sample in oracle.samples.iter().skip(1) {
            kernel.step(
                &mut state,
                InputState {
                    jump_held: (31..=90).contains(&sample.tick),
                    player2_jump_held: false,
                },
                1.0 / 240.0,
            );
            for (field, actual, expected) in [
                ("x", state.x, sample.x),
                ("y", state.y, sample.y),
                ("vy", state.velocity_y, sample.vy),
            ] {
                assert!(
                    (actual - expected).abs() < 0.000_001,
                    "tick {} {}: actual {:?}, oracle {:?}",
                    sample.tick,
                    field,
                    actual,
                    expected
                );
            }
            assert_eq!(state.on_ground, sample.on_ground, "tick {}", sample.tick);
        }
    }
}
