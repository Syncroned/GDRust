use crate::world::{CollisionList, HazardObject, SolidBox, boxes_overlap};
use crate::{GameMode, InputState, PhysicsKernel, PlayerState, PlatformerMotion};

/// Normal-size, normal-gravity wave movement in an empty level.
///
/// Wave vertical velocity is the horizontal frame speed with its sign chosen directly by input.
/// Unlike cube gravity integration, the oracle shows no additional 0.9 vertical scale: normal
/// wave diagonals are exact 45-degree motion before floating-point rounding.
#[derive(Debug, Clone, PartialEq)]
pub struct WaveKernel {
    pub speed_units_per_second: f64,
    pub platformer_motion: PlatformerMotion,
    pub wave_frame_velocity: f64,
    pub floor_center_y: f64,
    pub ceiling_center_y: f64,
    pub solids: CollisionList,
    pub hazards: CollisionList<HazardObject>,
    /// Consumed platformer dash input is ignored for wave direction until release.
    pub dash_input_consumed: bool,
    ground_latched: bool,
}

impl Default for WaveKernel {
    fn default() -> Self {
        Self::normal_speed()
    }
}

impl WaveKernel {
    pub fn normal_speed() -> Self {
        Self {
            speed_units_per_second: 311.5801048278809,
            platformer_motion: PlatformerMotion::default(),
            wave_frame_velocity: 5.193,
            floor_center_y: 100.0,
            ceiling_center_y: 380.0,
            solids: CollisionList::default(),
            hazards: CollisionList::default(),
            dash_input_consumed: false,
            ground_latched: false,
        }
    }

    pub fn set_platformer(&mut self, platformer: bool) {
        self.platformer_motion.set_enabled(platformer);
    }

    pub fn release_platformer_directions(&mut self) {
        self.platformer_motion.release_directions();
    }
}

impl PhysicsKernel for WaveKernel {
    fn step(&mut self, state: &mut PlayerState, input: InputState, dt_seconds: f64) {
        let dt_frames = dt_seconds * 60.0;
        state.tick += 1;
        state.mode = GameMode::Wave;
        if !self.platformer_motion.enabled {
            state.velocity_x = self.speed_units_per_second;
        }

        let frame_speed = self.wave_frame_velocity;
        let wave_input_held = input.jump_held && !self.dash_input_consumed;
        state.velocity_y = if wave_input_held ^ state.upside_down {
            frame_speed
        } else {
            -frame_speed
        };

        let x_before_movement = state.x;
        if self.platformer_motion.enabled {
            self.platformer_motion
                .step(state, input, dt_seconds, self.speed_units_per_second);
        } else {
            let dx = (self.speed_units_per_second * dt_seconds) as f32;
            state.x = ((state.x as f32) + dx) as f64;
        }
        let vertical_direction = if state.velocity_y >= 0.0 { 1.0 } else { -1.0 };
        let dy = if self.platformer_motion.enabled {
            ((state.x - x_before_movement) * vertical_direction) as f32
        } else {
            let motion_frame_speed =
                self.speed_units_per_second / 60.0 * if state.scale == 1.0 { 1.0 } else { 2.0 };
            (motion_frame_speed * vertical_direction * dt_frames) as f32
        };
        state.y = ((state.y as f32) + dy) as f64;

        let point =
            SolidBox::from_internal_center(state.x, state.y, 3.0 * state.scale, 3.0 * state.scale);
        if !state.dead
            && (self
                .solids
                .overlapping(point)
                .iter()
                .any(|object| boxes_overlap(point, *object))
                || self
                    .hazards
                    .overlapping(point)
                    .iter()
                    .any(|object| object.intersects_player_outer(point)))
        {
            state.dead = true;
        }

        if !self.ground_latched {
            state.on_ground = false;
        }
        let floor_center_y = self.floor_center_y - 10.0 * (1.0 - state.scale);
        let ceiling_center_y = self.ceiling_center_y + 10.0 * (1.0 - state.scale);
        if state.velocity_y < 0.0 && state.y < floor_center_y {
            state.y = floor_center_y;
            if state.upside_down {
                state.velocity_y = 0.0;
                state.on_ground = false;
            } else {
                if self.platformer_motion.enabled && self.dash_input_consumed && input.jump_held {
                    state.velocity_y = 0.0;
                }
                state.on_ground = !state.pad_boosted;
                self.ground_latched |= state.on_ground;
            }
        } else if state.velocity_y > 0.0 && state.y > ceiling_center_y {
            state.y = ceiling_center_y;
            state.velocity_y = 0.0;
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
        let mut kernel = WaveKernel::normal_speed();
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
    fn matches_wave_free_empty_oracle() {
        assert_matches(
            include_str!("../../../../fixtures/traces/wave_free_empty.json"),
            false,
        );
    }

    #[test]
    fn matches_wave_hold_empty_oracle() {
        assert_matches(
            include_str!("../../../../fixtures/traces/wave_hold_empty.json"),
            true,
        );
    }

    #[test]
    fn matches_wave_speed_sweep_oracle() {
        let oracle: OracleSweep = serde_json::from_str(include_str!(
            "../../../../fixtures/traces/wave_speed_sweep.json"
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
            let mut kernel = WaveKernel::normal_speed();
            kernel.speed_units_per_second = speed.units_per_second();
            kernel.wave_frame_velocity = speed.wave_velocity();
            let mut state = PlayerState {
                y: 105.0,
                ..PlayerState::default()
            };
            for sample in case.samples.iter().skip(1) {
                kernel.step(
                    &mut state,
                    InputState {
                        jump_held: true,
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
