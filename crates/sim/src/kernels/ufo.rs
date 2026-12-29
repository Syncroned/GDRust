use crate::kernels::static_collision::{
    collide_rectangular_objects_for_mode, destroy_breakable_side_contacts,
};
use crate::world::{CollisionList, HazardObject};
use crate::{GameMode, InputState, PhysicsKernel, PlatformerMotion, PlayerState};

/// Normal-size, normal-gravity UFO movement in empty floor/ceiling bounds.
#[derive(Debug, Clone, PartialEq)]
pub struct UfoKernel {
    pub speed_units_per_second: f64,
    pub platformer_motion: PlatformerMotion,
    pub floor_center_y: f64,
    pub ceiling_center_y: f64,
    previous_jump_held: bool,
    /// One-update ordinary-ring terminal clamp applied after gravity integration.
    pub ring_clamp_this_tick: bool,
    pub ring_input_consumed: bool,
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
            platformer_motion: PlatformerMotion::default(),
            floor_center_y: 105.0,
            ceiling_center_y: 375.0,
            previous_jump_held: false,
            ring_clamp_this_tick: false,
            ring_input_consumed: false,
            solids: CollisionList::default(),
            hazards: CollisionList::default(),
        }
    }

    pub fn set_platformer(&mut self, platformer: bool) {
        self.platformer_motion.set_enabled(platformer);
    }

    pub fn release_platformer_directions(&mut self) {
        self.platformer_motion.release_directions();
    }
}

impl PhysicsKernel for UfoKernel {
    fn step(&mut self, state: &mut PlayerState, input: InputState, dt_seconds: f64) {
        let dt_frames = dt_seconds * 60.0;
        state.tick += 1;
        state.mode = GameMode::Ufo;
        if !self.platformer_motion.enabled {
            state.velocity_x = self.speed_units_per_second;
        }

        let fresh_press = input.jump_held && !self.previous_jump_held && !self.ring_input_consumed;
        let (base_gravity_low, base_gravity_high) = if state.scale == 1.0 {
            (0.086, 0.129)
        } else {
            (0.101, 0.152)
        };
        let gravity_low = base_gravity_low * state.gravity_multiplier;
        let gravity_high = base_gravity_high * state.gravity_multiplier;
        if state.upside_down {
            if fresh_press {
                state.velocity_y = if state.scale == 1.0 { -7.0 } else { -6.648 };
            }
            if !state.pad_gravity_suppressed && !(fresh_press && state.scale != 1.0) {
                let before = state.velocity_y;
                state.velocity_y += if state.velocity_y >= 1.9 {
                    gravity_low
                } else {
                    gravity_high
                };
                state.velocity_y = if before <= 6.4 {
                    state.velocity_y.min(6.4)
                } else {
                    state.velocity_y
                };
            }
        } else {
            if fresh_press {
                state.velocity_y = if state.scale == 1.0 { 7.0 } else { 6.648 };
            }
            if !state.pad_gravity_suppressed && !(fresh_press && state.scale != 1.0) {
                let before = state.velocity_y;
                state.velocity_y -= if state.dual_active && state.on_ground {
                    if state.velocity_y <= -1.9 {
                        gravity_low
                    } else {
                        gravity_high
                    }
                } else if state.velocity_y >= 1.9 {
                    gravity_high
                } else {
                    gravity_low
                };
                state.velocity_y = if before >= -6.4 {
                    state.velocity_y.max(-6.4)
                } else {
                    state.velocity_y
                };
            }
        }
        if self.ring_clamp_this_tick {
            state.velocity_y = state.velocity_y.clamp(-8.0, 8.0);
            self.ring_clamp_this_tick = false;
        }
        self.ring_input_consumed = false;
        self.previous_jump_held = input.jump_held;

        if self.platformer_motion.enabled {
            self.platformer_motion
                .step(state, input, dt_seconds, self.speed_units_per_second);
        } else {
            let dx = (self.speed_units_per_second * dt_seconds) as f32;
            state.x = ((state.x as f32) + dx) as f64;
        }
        let motion_velocity = if state.pad_boosted {
            state.velocity_y.clamp(-8.0, 8.0)
        } else {
            state.velocity_y
        };
        let dy = (motion_velocity * ((dt_frames * 0.9) as f32) as f64) as f32;
        state.y = ((state.y as f32) + dy) as f64;

        destroy_breakable_side_contacts(state, &mut self.solids, crate::GameMode::Ufo);
        collide_rectangular_objects_for_mode(
            state,
            &self.solids,
            &self.hazards,
            crate::GameMode::Ufo,
        );

        state.on_ground = false;
        let floor_center_y = self.floor_center_y - 15.0 * (1.0 - state.scale);
        let ceiling_center_y = self.ceiling_center_y + 15.0 * (1.0 - state.scale);
        if state.velocity_y <= 0.0 && state.y <= floor_center_y {
            state.y = floor_center_y;
            if state.upside_down {
                state.velocity_y = 0.0;
            } else {
                state.on_ground = true;
            }
        } else if state.velocity_y >= 0.0 && state.y >= ceiling_center_y {
            state.y = ceiling_center_y;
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
                    move_left_held: false,
                    move_right_held: false,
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
                    move_left_held: false,
                    move_right_held: false,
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
