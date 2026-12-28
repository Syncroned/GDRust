use crate::kernels::static_collision::collide_rectangular_objects;
use crate::world::{CollisionList, HazardObject};
use crate::{GameMode, InputState, PhysicsKernel, PlayerState};

/// Normal-size spider movement in empty floor/ceiling bounds.
#[derive(Debug, Clone, PartialEq)]
pub struct SpiderKernel {
    pub speed_units_per_second: f64,
    pub floor_center_y: f64,
    pub ceiling_center_y: f64,
    press_consumed: bool,
    pub solids: CollisionList,
    pub hazards: CollisionList<HazardObject>,
}

impl Default for SpiderKernel {
    fn default() -> Self {
        Self::normal_speed()
    }
}

impl SpiderKernel {
    pub fn normal_speed() -> Self {
        Self {
            speed_units_per_second: 311.5801048278809,
            floor_center_y: 103.5,
            ceiling_center_y: 346.5,
            press_consumed: false,
            solids: CollisionList::default(),
            hazards: CollisionList::default(),
        }
    }
}

impl PhysicsKernel for SpiderKernel {
    fn step(&mut self, state: &mut PlayerState, input: InputState, dt_seconds: f64) {
        let dt_frames = dt_seconds * 60.0;
        state.tick += 1;
        state.mode = GameMode::Spider;
        state.velocity_x = self.speed_units_per_second;

        let buffered_press = input.jump_held && !self.press_consumed;
        if buffered_press && state.on_ground {
            state.upside_down = !state.upside_down;
            if state.upside_down {
                state.y = self.ceiling_center_y;
                state.velocity_y = 1.0;
            } else {
                state.y = self.floor_center_y;
                state.velocity_y = -1.0;
            }
            self.press_consumed = true;
        } else {
            state.velocity_y += if state.upside_down { 0.129 } else { -0.129 };
        }
        if !input.jump_held {
            self.press_consumed = false;
        }
        state.velocity_y = state.velocity_y.clamp(-15.0, 15.0);

        let dx = (self.speed_units_per_second * dt_seconds) as f32;
        state.x = ((state.x as f32) + dx) as f64;
        if !state.on_ground {
            let dy = (state.velocity_y * dt_frames) as f32 * 0.9_f32;
            state.y = ((state.y as f32) + dy) as f64;
        }

        collide_rectangular_objects(state, &self.solids, &self.hazards);

        state.on_ground = false;
        if !state.upside_down && state.velocity_y <= 0.0 && state.y <= self.floor_center_y {
            state.y = self.floor_center_y;
            state.on_ground = true;
        } else if state.upside_down && state.velocity_y >= 0.0 && state.y >= self.ceiling_center_y {
            state.y = self.ceiling_center_y;
            state.on_ground = true;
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
        #[serde(rename = "upsideDown")]
        upside_down: bool,
    }

    fn assert_matches(oracle_text: &str, hold: bool) {
        let oracle: OracleTrace = serde_json::from_str(oracle_text).unwrap();
        let mut kernel = SpiderKernel::normal_speed();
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
            assert_eq!(
                state.upside_down, sample.upside_down,
                "tick {} upside_down",
                sample.tick
            );
        }
    }

    #[test]
    fn matches_spider_free_empty_oracle() {
        assert_matches(
            include_str!("../../../../fixtures/traces/spider_free_empty.json"),
            false,
        );
    }

    #[test]
    fn matches_spider_hold_empty_oracle() {
        assert_matches(
            include_str!("../../../../fixtures/traces/spider_hold_empty.json"),
            true,
        );
    }
}
