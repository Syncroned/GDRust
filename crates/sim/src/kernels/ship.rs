use crate::kernels::static_collision::destroy_breakable_side_contacts;
use crate::world::{
    CollisionList, HazardObject, boxes_overlap, player_inner_box, player_mode_outer_box_scaled,
};
use crate::{GameMode, InputState, PhysicsKernel, PlatformerMotion, PlayerState};

/// Normal-size, normal-gravity ship movement in empty floor/ceiling bounds.
#[derive(Debug, Clone, PartialEq)]
pub struct ShipKernel {
    pub speed_units_per_second: f64,
    pub platformer_motion: PlatformerMotion,
    pub floor_center_y: f64,
    pub ceiling_center_y: f64,
    pub solids: CollisionList,
    pub hazards: CollisionList<HazardObject>,
    /// Red-orb boost velocities are not clamped by ordinary ship thrust control.
    pub red_ring_boosted: bool,
    /// A consumed platformer dash press leaves the original input-held branch active
    /// without applying thrust, pinning vertical acceleration at zero until release.
    pub dash_input_consumed: bool,
    solid_contact_latched: bool,
    previous_jump_held: bool,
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
            platformer_motion: PlatformerMotion::default(),
            floor_center_y: 105.0,
            ceiling_center_y: 375.0,
            solids: CollisionList::default(),
            hazards: CollisionList::default(),
            red_ring_boosted: false,
            dash_input_consumed: false,
            solid_contact_latched: false,
            previous_jump_held: false,
        }
    }

    pub fn set_platformer(&mut self, platformer: bool) {
        self.platformer_motion.set_enabled(platformer);
    }

    pub fn release_platformer_directions(&mut self) {
        self.platformer_motion.release_directions();
    }
}

impl PhysicsKernel for ShipKernel {
    fn step(&mut self, state: &mut PlayerState, input: InputState, dt_seconds: f64) {
        let dt_frames = dt_seconds * 60.0;
        state.tick += 1;
        state.mode = GameMode::Ship;
        if !self.platformer_motion.enabled {
            state.velocity_x = self.speed_units_per_second;
        }

        let fresh_press = input.jump_held && !self.previous_jump_held;
        let grounded_press_reset = fresh_press && state.on_ground;
        if grounded_press_reset {
            state.velocity_y = 0.0;
        }
        let (thrust_low, thrust_high, mut base_gravity_high, mut base_gravity_low) = if state.scale == 1.0 {
            (0.108, 0.086, 0.103, 0.069)
        } else {
            (0.127, 0.101, 0.122, 0.081)
        };
        if self.platformer_motion.enabled && state.scale == 1.0 {
            base_gravity_high = 0.083;
            base_gravity_low = 0.055;
        }
        let gravity_high = base_gravity_high * state.gravity_multiplier;
        let gravity_low = base_gravity_low * state.gravity_multiplier;
        let thrust_threshold = if state.scale == 1.0 { 1.9 } else { 2.0 };
        let thrust_terminal = if state.scale == 1.0 { 8.0 } else { 9.412 };
        let gravity_terminal = if state.scale == 1.0 { 6.4 } else { 7.529 };
        let boost_velocity = if state.upside_down {
            -state.velocity_y
        } else {
            state.velocity_y
        };
        let red_boosting = self.red_ring_boosted && boost_velocity > thrust_terminal;
        if self.red_ring_boosted && !red_boosting {
            self.red_ring_boosted = false;
        }
        let dash_input_consumed_hold =
            self.platformer_motion.enabled && self.dash_input_consumed && input.jump_held;
        if dash_input_consumed_hold {
        } else if red_boosting && !grounded_press_reset && !state.pad_gravity_suppressed {
            let gravity = if input.jump_held {
                gravity_low
            } else {
                gravity_high
            };
            if state.upside_down {
                state.velocity_y += gravity;
            } else {
                state.velocity_y -= gravity;
            }
        } else if !grounded_press_reset {
            if state.upside_down {
                if input.jump_held {
                    state.velocity_y -= if state.velocity_y >= thrust_threshold {
                        thrust_low
                    } else {
                        thrust_high
                    };
                    state.velocity_y = state.velocity_y.max(-thrust_terminal);
                } else if !state.pad_gravity_suppressed {
                    let before = state.velocity_y;
                    let gravity_threshold = if state.dual_active { 1.9 } else { 1.95 };
                    state.velocity_y += if state.velocity_y < gravity_threshold {
                        gravity_high
                    } else {
                        gravity_low
                    };
                    if before <= gravity_terminal {
                        state.velocity_y = state.velocity_y.min(gravity_terminal);
                    } else {
                        state.velocity_y = before - thrust_high;
                    }
                }
            } else if input.jump_held {
                state.velocity_y += if state.velocity_y < thrust_threshold {
                    thrust_low
                } else {
                    thrust_high
                };
                state.velocity_y = state.velocity_y.min(thrust_terminal);
            } else if !state.pad_gravity_suppressed {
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
                if before >= -gravity_terminal {
                    state.velocity_y = state.velocity_y.max(-gravity_terminal);
                } else {
                    state.velocity_y = before + thrust_high;
                }
            }
        }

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

        state.on_ground = false;
        let floor_center_y = self.floor_center_y - 15.0 + 6.0 * state.scale;  // ship rest = surface + 6*scale
        let ceiling_center_y = self.ceiling_center_y + 15.0 - 6.0 * state.scale;  // ship ceiling pin = surface - 6*scale
        if state.velocity_y <= 0.0 && state.y <= floor_center_y {
            state.y = floor_center_y;
            state.on_ground = true;
        } else if state.velocity_y >= 0.0 && state.y >= ceiling_center_y {
            state.y = ceiling_center_y;
        }
        self.collide_static_solids(state);
        if self.solid_contact_latched {
            state.on_ground = true;
        }
        self.previous_jump_held = input.jump_held;
    }
}

impl ShipKernel {
    fn collide_static_solids(&mut self, state: &mut PlayerState) {
        if state.dead || (self.solids.is_empty() && self.hazards.is_empty()) {
            return;
        }
        let outer = player_mode_outer_box_scaled(state.x, state.y, state.scale, crate::GameMode::Ship);
        for hazard in self.hazards.overlapping(outer) {
            if hazard.intersects_player_outer(outer) {
                state.dead = true;
                return;
            }
        }
        destroy_breakable_side_contacts(state, &mut self.solids, crate::GameMode::Ship);
        let inner = player_inner_box(state.x, state.y);
        let mut landed = false;
        for solid in self.solids.overlapping(outer) {
            if boxes_overlap(outer, solid) && inner.bottom >= solid.top && state.velocity_y <= 0.0 {
                state.y = solid.top + 6.0 * state.scale;  // real-binary ship riding half-height — handoff 156-158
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
    #[ignore = "oracle ship-contact rect proven wrong vs real 2.2091 (30x12 not 30x30) — PARITY_BOARD handoffs 156-163; regenerating needs real-binary fixtures"]
    fn matches_ship_free_empty_oracle() {
        assert_matches(
            include_str!("../../../../fixtures/traces/ship_free_empty.json"),
            false,
        );
    }

    #[test]
    #[ignore = "oracle ship-contact rect proven wrong vs real 2.2091 (30x12 not 30x30) — PARITY_BOARD handoffs 156-163; regenerating needs real-binary fixtures"]
    fn matches_ship_hold_empty_oracle() {
        assert_matches(
            include_str!("../../../../fixtures/traces/ship_hold_empty.json"),
            true,
        );
    }
    #[test]
    #[ignore = "oracle ship-contact rect proven wrong vs real 2.2091 (30x12 not 30x30) — PARITY_BOARD handoffs 156-163; regenerating needs real-binary fixtures"]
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
                    move_left_held: false,
                    move_right_held: false,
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
