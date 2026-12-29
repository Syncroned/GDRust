use crate::kernels::static_collision::{
    collide_rectangular_objects_for_mode, destroy_breakable_side_contacts,
};
use crate::world::{CollisionList, HazardObject};
use crate::{GameMode, InputState, PhysicsKernel, PlayerState, PlatformerMotion};

/// Normal-size robot movement in empty floor bounds.
#[derive(Debug, Clone, PartialEq)]
pub struct RobotKernel {
    pub speed_units_per_second: f64,
    pub platformer_motion: PlatformerMotion,
    pub jump_velocity: f64,
    pub gravity_per_frame: f64,
    pub floor_center_y: f64,
    pub press_consumed: bool,
    pub black_ring_clamp_grace: bool,
    pub solids: CollisionList,
    pub hazards: CollisionList<HazardObject>,
    boost_ticks: u32,
    jump_active: bool,
}

impl Default for RobotKernel {
    fn default() -> Self {
        Self::normal_speed()
    }
}

impl RobotKernel {
    pub fn normal_speed() -> Self {
        Self {
            speed_units_per_second: 311.5801048278809,
            platformer_motion: PlatformerMotion::default(),
            jump_velocity: 5.59,
            gravity_per_frame: 0.776,
            floor_center_y: 105.0,
            press_consumed: false,
            black_ring_clamp_grace: false,
            solids: CollisionList::default(),
            hazards: CollisionList::default(),
            boost_ticks: 0,
            jump_active: false,
        }
    }

    pub fn set_platformer(&mut self, platformer: bool) {
        self.platformer_motion.set_enabled(platformer);
    }

    pub fn release_platformer_directions(&mut self) {
        self.platformer_motion.release_directions();
    }
}

impl PhysicsKernel for RobotKernel {
    fn step(&mut self, state: &mut PlayerState, input: InputState, dt_seconds: f64) {
        let dt_frames = dt_seconds * 60.0;
        let gravity_scale = state.gravity_multiplier;
        state.tick += 1;
        state.mode = GameMode::Robot;
        if !self.platformer_motion.enabled {
            state.velocity_x = self.speed_units_per_second;
        }

        if input.jump_held && !self.press_consumed && state.on_ground {
            let jump_velocity = self.jump_velocity * if state.scale == 1.0 { 1.0 } else { 0.8 };
            state.velocity_y = if state.upside_down {
                -jump_velocity
            } else {
                jump_velocity
            };
            state.on_ground = false;
            self.press_consumed = true;
            self.boost_ticks = 0;
            self.jump_active = true;
        } else if !state.on_ground || state.dual_active {
            if self.jump_active && input.jump_held && self.boost_ticks < if state.scale == 1.0 { 67 } else { 66 } {
                let jump_velocity = self.jump_velocity * if state.scale == 1.0 { 1.0 } else { 0.8 };
                state.velocity_y = if state.upside_down {
                    -jump_velocity
                } else {
                    jump_velocity
                };
                self.boost_ticks += 1;
            } else {
                if state.upside_down {
                    state.velocity_y += self.gravity_per_frame * gravity_scale * dt_frames;
                } else {
                    state.velocity_y -= self.gravity_per_frame * gravity_scale * dt_frames;
                }
            }
        }
        if !input.jump_held {
            self.press_consumed = false;
            self.boost_ticks = 67;
        }
        if self.black_ring_clamp_grace {
            self.black_ring_clamp_grace = false;
        } else if state.upside_down {
            state.velocity_y = state.velocity_y.min(15.0);
        } else {
            state.velocity_y = state.velocity_y.max(-15.0);
        }

        if self.platformer_motion.enabled {
            self.platformer_motion
                .step(state, input, dt_seconds, self.speed_units_per_second);
        } else {
            let dx = (self.speed_units_per_second * dt_seconds) as f32;
            state.x = ((state.x as f32) + dx) as f64;
        }
        if !state.on_ground {
            let dy = (state.velocity_y * dt_frames) as f32 * 0.9_f32;
            state.y = ((state.y as f32) + dy) as f64;
        }

        destroy_breakable_side_contacts(state, &mut self.solids, crate::GameMode::Robot);
        collide_rectangular_objects_for_mode(
            state,
            &self.solids,
            &self.hazards,
            crate::GameMode::Robot,
        );

        let floor_center_y = self.floor_center_y - 15.0 * (1.0 - state.scale);
        if state.velocity_y <= 0.0 && state.y <= floor_center_y {
            state.y = floor_center_y;
            if !state.dual_active {
                state.velocity_y = 0.0;
            }
            state.on_ground = !state.upside_down;
            self.jump_active = false;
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
    struct OracleSweep {
        cases: Vec<OracleCase>,
    }

    #[derive(Deserialize)]
    struct OracleCase {
        name: String,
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
        let mut kernel = RobotKernel::normal_speed();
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
    fn matches_robot_free_empty_oracle() {
        assert_matches(
            include_str!("../../../../fixtures/traces/robot_free_empty.json"),
            false,
        );
    }

    #[test]
    fn matches_robot_hold_empty_oracle() {
        assert_matches(
            include_str!("../../../../fixtures/traces/robot_hold_empty.json"),
            true,
        );
    }
    #[test]
    fn matches_speed_sweep_oracle() {
        let oracle: OracleSweep = serde_json::from_str(include_str!(
            "../../../../fixtures/traces/robot_speed_sweep.json"
        ))
        .unwrap();
        for case in &oracle.cases {
            let speed = match case.name.as_str() {
                "slow" => crate::PlayerSpeed::Slow,
                "normal" => crate::PlayerSpeed::Normal,
                "fast" => crate::PlayerSpeed::Fast,
                "faster" => crate::PlayerSpeed::Faster,
                "fastest" => crate::PlayerSpeed::Fastest,
                other => panic!("unknown oracle speed {other}"),
            };
            let mut kernel = RobotKernel::normal_speed();
            kernel.speed_units_per_second = speed.units_per_second();
            kernel.jump_velocity = speed.robot_jump_velocity();
            kernel.gravity_per_frame = speed.robot_gravity();
            let mut state = PlayerState {
                y: 105.0,
                ..PlayerState::default()
            };
            for sample in case.samples.iter().skip(1) {
                kernel.step(
                    &mut state,
                    InputState {
                        jump_held: sample.tick < 10 || sample.tick >= 70,
                        player2_jump_held: false,
                        move_left_held: false,
                        move_right_held: false,
                    },
                    1.0 / 240.0,
                );
                for (field, actual, expected, tolerance) in [
                    ("x", state.x, sample.x, 0.000_001),
                    ("y", state.y, sample.y, 0.000_02),
                    ("vy", state.velocity_y, sample.vy, 0.000_001),
                ] {
                    assert!(
                        (actual - expected).abs() < tolerance,
                        "{} tick {} {}: actual {:?}, oracle {:?}",
                        case.name,
                        sample.tick,
                        field,
                        actual,
                        expected
                    );
                }
            }
        }
    }

    #[test]
    fn matches_upside_down_input_pattern_oracle() {
        let oracle: OracleTrace = serde_json::from_str(include_str!(
            "../../../../fixtures/traces/robot_upside_pattern.json"
        ))
        .unwrap();
        let mut kernel = RobotKernel::normal_speed();
        let mut state = PlayerState {
            y: 105.0,
            upside_down: true,
            ..PlayerState::default()
        };
        for sample in oracle.samples.iter().skip(1) {
            kernel.step(
                &mut state,
                InputState {
                    jump_held: (260..=329).contains(&sample.tick),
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
