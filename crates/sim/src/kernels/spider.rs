use crate::kernels::static_collision::{
    collide_rectangular_objects_for_mode, destroy_breakable_side_contacts,
};
use crate::world::{CollisionList, HazardObject, OrientedCollisionObject, SolidBox, boxes_overlap};
use crate::{GameMode, InputState, PhysicsKernel, PlayerState, PlatformerMotion};

/// Normal-size spider movement in empty floor/ceiling bounds.
#[derive(Debug, Clone, PartialEq)]
pub struct SpiderKernel {
    pub speed_units_per_second: f64,
    pub platformer_motion: PlatformerMotion,
    pub floor_center_y: f64,
    pub ceiling_center_y: f64,
    pub(crate) press_consumed: bool,
    pub black_ring_clamp_grace: bool,
    previous_jump_held: bool,
    pub solids: CollisionList,
    pub hazards: CollisionList<HazardObject>,
    pub spider_pads: CollisionList<OrientedCollisionObject>,
    pub spider_orbs: CollisionList<OrientedCollisionObject>,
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
            platformer_motion: PlatformerMotion::default(),
            floor_center_y: 103.5,
            ceiling_center_y: 346.5,
            press_consumed: false,
            black_ring_clamp_grace: false,
            previous_jump_held: false,
            solids: CollisionList::default(),
            hazards: CollisionList::default(),
            spider_pads: CollisionList::default(),
            spider_orbs: CollisionList::default(),
        }
    }

    pub fn set_platformer(&mut self, platformer: bool) {
        self.platformer_motion.set_enabled(platformer);
    }

    pub fn release_platformer_directions(&mut self) {
        self.platformer_motion.release_directions();
    }
}

impl PhysicsKernel for SpiderKernel {
    fn step(&mut self, state: &mut PlayerState, input: InputState, dt_seconds: f64) {
        let dt_frames = dt_seconds * 60.0;
        state.tick += 1;
        state.mode = GameMode::Spider;
        if !self.platformer_motion.enabled {
            state.velocity_x = self.speed_units_per_second;
        }

        let buffered_press = input.jump_held && !self.press_consumed;
        let fresh_press = input.jump_held && !self.previous_jump_held;
        let teleport_floor_y = self.floor_center_y - 13.5 * (1.0 - state.scale);
        let teleport_ceiling_y = self.ceiling_center_y + 13.5 * (1.0 - state.scale);
        let teleport_up_velocity = if state.scale == 1.0 { 1.0 } else { 1.129 };
        let teleport_down_velocity = if state.scale == 1.0 { -1.0 } else { -1.129 };
        let mut spider_pad_activated = false;
        if buffered_press && state.on_ground {
            state.upside_down = !state.upside_down;
            if state.upside_down {
                state.y = teleport_ceiling_y;
                state.velocity_y = teleport_up_velocity;
            } else {
                state.y = teleport_floor_y;
                state.velocity_y = teleport_down_velocity;
            }
            if fresh_press && state.scale == 1.0 {
                // Fresh pushButton teleports happen before central movement and therefore
                // still receive same-tick gravity in the new orientation.
                state.velocity_y = crate::world::encoded_y_velocity(
                    state.velocity_y
                        + if state.upside_down { 0.1293 * state.gravity_multiplier } else { -0.1293 * state.gravity_multiplier },
                );
            }
            self.press_consumed = true;
        } else {
            state.velocity_y = crate::world::encoded_y_velocity(
                state.velocity_y
                    + if state.upside_down { 0.1293 * state.gravity_multiplier } else { -0.1293 * state.gravity_multiplier },
            );
        }
        if !input.jump_held {
            self.press_consumed = false;
        }
        self.previous_jump_held = input.jump_held;
        if self.black_ring_clamp_grace {
            self.black_ring_clamp_grace = false;
        } else {
            state.velocity_y = state.velocity_y.clamp(-15.0, 15.0);
        }

        if self.platformer_motion.enabled {
            self.platformer_motion
                .step(state, input, dt_seconds, self.speed_units_per_second);
        } else {
            let dx = (self.speed_units_per_second * dt_seconds) as f32;
            state.x = ((state.x as f32) + dx) as f64;
        }
        let dy = (state.velocity_y * ((dt_frames * 0.9) as f32) as f64) as f32;
        state.y = ((state.y as f32) + dy) as f64;

        // Fresh ground evaluation per tick — see the ball kernel note; the reset
        // must precede the collision pass, not erase its result afterward.
        state.on_ground = false;
        destroy_breakable_side_contacts(state, &mut self.solids, crate::GameMode::Spider);
        collide_rectangular_objects_for_mode(
            state,
            &self.solids,
            &self.hazards,
            crate::GameMode::Spider,
        );

        if !state.dead {
            let outer = SolidBox::from_internal_center(
                state.x,
                state.y,
                27.0 * state.scale,
                27.0 * state.scale,
            );
            let touched_orb = if buffered_press {
                self.spider_orbs
                    .overlapping(outer)
                    .into_iter()
                    .find(|orb| boxes_overlap(orb.collision, outer))
            } else {
                None
            };
            let touched_pad = self
                .spider_pads
                .overlapping(outer)
                .into_iter()
                .find(|pad| boxes_overlap(pad.collision, outer));
            if let Some(trigger) = touched_orb.or(touched_pad) {
                state.upside_down = !trigger.facing_down;
                if state.upside_down {
                    state.y = teleport_ceiling_y;
                    state.velocity_y = teleport_up_velocity;
                } else {
                    state.y = teleport_floor_y;
                    state.velocity_y = teleport_down_velocity;
                }
                state.on_ground = false;
                spider_pad_activated = true;
                if touched_orb.is_some() {
                    self.press_consumed = true;
                }
            }
        }

        if spider_pad_activated {
            state.on_ground = false;
        } else {
            let floor_center_y = self.floor_center_y - 13.5 * (1.0 - state.scale);
            let ceiling_center_y = self.ceiling_center_y + 13.5 * (1.0 - state.scale);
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
    fn matches_spider_pad_teleport_oracle() {
        let oracle: OracleTrace = serde_json::from_str(include_str!(
            "../../../../fixtures/traces/spider_pad_teleport.json"
        ))
        .unwrap();
        let mut kernel = SpiderKernel::normal_speed();
        kernel
            .spider_pads
            .push(crate::world::OrientedCollisionObject {
                collision: crate::world::SolidBox::from_level_center(100.0, 15.0, 30.0, 30.0),
                facing_down: false,
            });
        let mut state = PlayerState {
            y: 105.0,
            ..PlayerState::default()
        };
        for sample in oracle.samples.iter().skip(1) {
            kernel.step(&mut state, InputState::default(), 1.0 / 240.0);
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
