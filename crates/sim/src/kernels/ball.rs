use crate::kernels::static_collision::{
    collide_rectangular_objects_for_mode, destroy_breakable_side_contacts,
};
use crate::world::{CollisionList, HazardObject};
use crate::{GameMode, InputState, PhysicsKernel, PlayerState, PlatformerMotion};

/// Normal-size ball movement in empty floor/ceiling bounds.
#[derive(Debug, Clone, PartialEq)]
pub struct BallKernel {
    pub speed_units_per_second: f64,
    pub platformer_motion: PlatformerMotion,
    pub flip_velocity: f64,
    pub floor_center_y: f64,
    pub ceiling_center_y: f64,
    pub press_consumed: bool,
    pub black_ring_clamp_grace: bool,
    previous_jump_held: bool,
    pub solids: CollisionList,
    pub hazards: CollisionList<HazardObject>,
}

impl Default for BallKernel {
    fn default() -> Self {
        Self::normal_speed()
    }
}

impl BallKernel {
    pub fn normal_speed() -> Self {
        Self {
            speed_units_per_second: 311.5801048278809,
            platformer_motion: PlatformerMotion::default(),
            flip_velocity: 3.3540001332759855,
            floor_center_y: 105.0,
            ceiling_center_y: 315.0,
            press_consumed: false,
            black_ring_clamp_grace: false,
            previous_jump_held: false,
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

impl PhysicsKernel for BallKernel {
    fn step(&mut self, state: &mut PlayerState, input: InputState, dt_seconds: f64) {
        let dt_frames = dt_seconds * 60.0;
        state.tick += 1;
        state.mode = GameMode::Ball;
        if !self.platformer_motion.enabled {
            state.velocity_x = self.speed_units_per_second;
        }

        let buffered_press = input.jump_held && !self.press_consumed;
        let fresh_press = input.jump_held && !self.previous_jump_held;
        if buffered_press && state.on_ground {
            state.upside_down = !state.upside_down;
            let flip_velocity = if state.scale == 1.0 {
                self.flip_velocity
            } else {
                2.813
            };
            state.velocity_y = if state.upside_down {
                flip_velocity
            } else {
                -flip_velocity
            };
            if fresh_press && state.scale == 1.0 {
                // A fresh pushButton flip happens before central movement, so the same
                // tick still integrates gravity in the newly flipped direction. A delayed
                // buffered flip is already inside that movement pass and skips it once.
                state.velocity_y = crate::world::encoded_y_velocity(
                    state.velocity_y
                        + if state.upside_down { 0.1293 * state.gravity_multiplier } else { -0.1293 * state.gravity_multiplier },
                );
            }
            state.on_ground = false;
            self.press_consumed = true;
        } else {
            state.velocity_y = crate::world::encoded_y_velocity(
                state.velocity_y
                    + if state.upside_down { 0.1293 * state.gravity_multiplier } else { -0.1293 * state.gravity_multiplier },
            );
        }
        if self.black_ring_clamp_grace {
            self.black_ring_clamp_grace = false;
        } else {
            state.velocity_y = state.velocity_y.clamp(-15.0, 15.0);
        }
        if !input.jump_held {
            self.press_consumed = false;
        }
        self.previous_jump_held = input.jump_held;

        if self.platformer_motion.enabled {
            self.platformer_motion
                .step(state, input, dt_seconds, self.speed_units_per_second);
        } else {
            let dx = (self.speed_units_per_second * dt_seconds) as f32;
            state.x = ((state.x as f32) + dx) as f64;
        }
        let dy = (state.velocity_y * ((dt_frames * 0.9) as f32) as f64) as f32;
        state.y = ((state.y as f32) + dy) as f64;

        // Ground contact must be freshly evaluated each tick: clear before the solid
        // collision pass so its landing snap is authoritative, then let the empty
        // floor/ceiling bounds add their own contact. Previously the reset came after
        // the collision and erased solid-platform landings, so the ball could never
        // flip off platform tops — every ball corridor in the official levels stalled.
        state.on_ground = false;
        destroy_breakable_side_contacts(state, &mut self.solids, crate::GameMode::Ball);
        collide_rectangular_objects_for_mode(
            state,
            &self.solids,
            &self.hazards,
            crate::GameMode::Ball,
        );

        let floor_center_y = self.floor_center_y - 15.0 * (1.0 - state.scale);
        let ceiling_center_y = self.ceiling_center_y + 15.0 * (1.0 - state.scale);
        if state.velocity_y <= 0.0 && state.y <= floor_center_y {
            state.y = floor_center_y;
            if state.upside_down {
                state.velocity_y = 0.0;
            }
            state.on_ground = !state.upside_down;
        } else if state.velocity_y >= 0.0 && state.y >= ceiling_center_y {
            state.y = ceiling_center_y;
            if !state.upside_down {
                state.velocity_y = 0.0;
            }
            state.on_ground = state.upside_down;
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
        #[serde(rename = "upsideDown")]
        upside_down: bool,
    }

    fn assert_matches(oracle_text: &str, hold: bool) {
        let oracle: OracleTrace = serde_json::from_str(oracle_text).unwrap();
        let mut kernel = BallKernel::normal_speed();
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
            assert_eq!(
                state.upside_down, sample.upside_down,
                "tick {} upside_down",
                sample.tick
            );
        }
    }

    #[test]
    fn matches_ball_free_empty_oracle() {
        assert_matches(
            include_str!("../../../../fixtures/traces/ball_free_empty.json"),
            false,
        );
    }

    #[test]
    fn matches_ball_hold_empty_oracle() {
        assert_matches(
            include_str!("../../../../fixtures/traces/ball_hold_empty.json"),
            true,
        );
    }
    #[test]
    fn matches_speed_sweep_oracle() {
        let oracle: OracleSweep = serde_json::from_str(include_str!(
            "../../../../fixtures/traces/ball_speed_sweep.json"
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
            let mut kernel = BallKernel::normal_speed();
            kernel.speed_units_per_second = speed.units_per_second();
            kernel.flip_velocity = speed.ball_flip_velocity();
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
                    ("y", state.y, sample.y, 0.000_05),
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
}
