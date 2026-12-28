use crate::world::{CollisionList, HazardObject, SolidBox, boxes_overlap};
use crate::{GameMode, InputState, PhysicsKernel, PlayerState};

/// Normal-size, normal-gravity wave movement in an empty level.
///
/// Wave vertical velocity is the horizontal frame speed with its sign chosen directly by input.
/// Unlike cube gravity integration, the oracle shows no additional 0.9 vertical scale: normal
/// wave diagonals are exact 45-degree motion before floating-point rounding.
#[derive(Debug, Clone, PartialEq)]
pub struct WaveKernel {
    pub speed_units_per_second: f64,
    pub floor_center_y: f64,
    pub ceiling_center_y: f64,
    pub solids: CollisionList,
    pub hazards: CollisionList<HazardObject>,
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
            floor_center_y: 100.0,
            ceiling_center_y: 380.0,
            solids: CollisionList::default(),
            hazards: CollisionList::default(),
        }
    }
}

impl PhysicsKernel for WaveKernel {
    fn step(&mut self, state: &mut PlayerState, input: InputState, dt_seconds: f64) {
        let dt_frames = dt_seconds * 60.0;
        state.tick += 1;
        state.mode = GameMode::Wave;
        state.velocity_x = self.speed_units_per_second;

        let frame_speed = 5.193;
        state.velocity_y = if input.jump_held ^ state.upside_down {
            frame_speed
        } else {
            -frame_speed
        };

        let dx = (self.speed_units_per_second * dt_seconds) as f32;
        state.x = ((state.x as f32) + dx) as f64;
        let dy = (state.velocity_y * dt_frames) as f32;
        state.y = ((state.y as f32) + dy) as f64;

        let point = SolidBox::from_internal_center(state.x, state.y, 3.0, 3.0);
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

        state.on_ground = false;
        if state.velocity_y < 0.0 && state.y <= self.floor_center_y {
            state.y = self.floor_center_y;
            state.on_ground = true;
        } else if state.velocity_y > 0.0 && state.y >= self.ceiling_center_y {
            state.y = self.ceiling_center_y;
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
}
