use crate::world::{
    CollisionList, HazardObject, boxes_overlap, player_inner_box, player_outer_box,
};
use crate::{GameMode, InputState, PhysicsKernel, PlayerState};

/// Normal-size, normal-gravity ship movement in empty floor/ceiling bounds.
#[derive(Debug, Clone, PartialEq)]
pub struct ShipKernel {
    pub speed_units_per_second: f64,
    pub floor_center_y: f64,
    pub ceiling_center_y: f64,
    pub solids: CollisionList,
    pub hazards: CollisionList<HazardObject>,
    solid_contact_latched: bool,
}

impl Default for ShipKernel {
    fn default() -> Self {
        Self::normal_speed()
    }
}

impl ShipKernel {
    pub fn normal_speed() -> Self {
        Self {
            speed_units_per_second: 311.5801048278809,
            floor_center_y: 105.0,
            ceiling_center_y: 375.0,
            solids: CollisionList::default(),
            hazards: CollisionList::default(),
            solid_contact_latched: false,
        }
    }
}

impl PhysicsKernel for ShipKernel {
    fn step(&mut self, state: &mut PlayerState, input: InputState, dt_seconds: f64) {
        let dt_frames = dt_seconds * 60.0;
        state.tick += 1;
        state.mode = GameMode::Ship;
        state.velocity_x = self.speed_units_per_second;

        if state.upside_down {
            if input.jump_held {
                state.velocity_y -= if state.velocity_y >= 1.9 { 0.108 } else { 0.086 };
                state.velocity_y = state.velocity_y.max(-8.0);
            } else if !state.pad_gravity_suppressed {
                state.velocity_y += if state.velocity_y < 1.95 { 0.103 } else { 0.069 };
                state.velocity_y = state.velocity_y.min(6.4);
            }
        } else if input.jump_held {
            state.velocity_y += if state.velocity_y < 1.9 { 0.108 } else { 0.086 };
            state.velocity_y = state.velocity_y.min(8.0);
        } else if !state.pad_gravity_suppressed {
            state.velocity_y -= if state.velocity_y >= 1.9 {
                0.103
            } else {
                0.069
            };
            state.velocity_y = state.velocity_y.max(-6.4);
        }

        let dx = (self.speed_units_per_second * dt_seconds) as f32;
        state.x = ((state.x as f32) + dx) as f64;
        let motion_velocity = if state.pad_boosted {
            state.velocity_y.clamp(-8.0, 8.0)
        } else {
            state.velocity_y
        };
        let dy = (motion_velocity * dt_frames) as f32 * 0.9_f32;
        state.y = ((state.y as f32) + dy) as f64;

        state.on_ground = false;
        if state.velocity_y <= 0.0 && state.y <= self.floor_center_y {
            state.y = self.floor_center_y;
            state.on_ground = true;
        } else if state.velocity_y >= 0.0 && state.y >= self.ceiling_center_y {
            state.y = self.ceiling_center_y;
        }
        self.collide_static_solids(state);
        if self.solid_contact_latched {
            state.on_ground = true;
        }
    }
}

impl ShipKernel {
    fn collide_static_solids(&mut self, state: &mut PlayerState) {
        if state.dead || (self.solids.is_empty() && self.hazards.is_empty()) {
            return;
        }
        let outer = player_outer_box(state.x, state.y);
        for hazard in self.hazards.overlapping(outer) {
            if hazard.intersects_player_outer(outer) {
                state.dead = true;
                return;
            }
        }
        let inner = player_inner_box(state.x, state.y);
        let mut landed = false;
        for solid in self.solids.overlapping(outer) {
            if boxes_overlap(outer, solid) && inner.bottom >= solid.top && state.velocity_y <= 0.0 {
                state.y = solid.top + 15.0 * state.scale;
                state.velocity_y = 0.0;
                state.on_ground = true;
                self.solid_contact_latched = true;
                landed = true;
                break;
            }
        }
        if landed {
            return;
        }
        let inner = player_inner_box(state.x, state.y);
        for solid in self.solids.overlapping(inner) {
            if boxes_overlap(inner, solid) {
                state.dead = true;
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::SolidBox;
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
        let mut kernel = ShipKernel::normal_speed();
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
    fn matches_ship_free_empty_oracle() {
        assert_matches(
            include_str!("../../../../fixtures/traces/ship_free_empty.json"),
            false,
        );
    }

    #[test]
    fn matches_ship_hold_empty_oracle() {
        assert_matches(
            include_str!("../../../../fixtures/traces/ship_hold_empty.json"),
            true,
        );
    }
    #[test]
    fn matches_ship_platform_landing_oracle() {
        let oracle: OracleTrace = serde_json::from_str(include_str!(
            "../../../../fixtures/traces/ship_platform_landing.json"
        ))
        .unwrap();
        let mut kernel = ShipKernel::normal_speed();
        kernel
            .solids
            .push(SolidBox::from_level_center(200.0, 20.0, 30.0, 30.0));
        let mut state = PlayerState {
            y: 105.0,
            ..PlayerState::default()
        };
        for sample in oracle.samples.iter().skip(1) {
            if sample.tick == 1 {
                state.x = sample.x;
                state.y = sample.y;
                state.velocity_y = sample.vy;
                continue;
            }
            kernel.step(
                &mut state,
                InputState {
                    jump_held: sample.tick >= 2 && sample.tick < 55,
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
                    (actual - expected).abs() < 0.000_01,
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
    fn matches_upside_down_input_pattern_oracle() {
        let oracle: OracleTrace = serde_json::from_str(include_str!(
            "../../../../fixtures/traces/ship_upside_pattern.json"
        ))
        .unwrap();
        let mut kernel = ShipKernel::normal_speed();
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
            for (field, actual, expected, tolerance) in [
                ("x", state.x, sample.x, 0.000_001),
                ("y", state.y, sample.y, 0.000_001),
                ("vy", state.velocity_y, sample.vy, 0.000_001),
            ] {
                assert!(
                    (actual - expected).abs() < tolerance,
                    "tick {} {}: actual {:?}, oracle {:?}",
                    sample.tick,
                    field,
                    actual,
                    expected
                );
            }
        }
    }

}
