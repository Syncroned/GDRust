use crate::{InputState, PlayerState};

/// Shared Geometry Dash 2.2 platformer horizontal controller.
///
/// The flat-ground acceleration, reversal, terminal-overshoot friction, release-friction ramp and
/// ice-surface coefficients are oracle-validated against the x64 machine-translated executable.
/// Sliding and slope-specific amplification remain separate unresolved systems.
#[derive(Debug, Clone, PartialEq)]
pub struct PlatformerMotion {
    pub enabled: bool,
    pub x_velocity_per_frame: f64,
    direction: i8,
    friction_elapsed_frames: f64,
    previous_move_left_held: bool,
    previous_move_right_held: bool,
    input_locked: bool,
    on_ice: bool,
    sliding: bool,
    pending_force_acceleration: f64,
    slope_engaged: bool,
    slope_ascending: bool,
}

impl Default for PlatformerMotion {
    fn default() -> Self {
        Self {
            enabled: false,
            x_velocity_per_frame: 0.0,
            direction: 0,
            friction_elapsed_frames: 0.0,
            previous_move_left_held: false,
            previous_move_right_held: false,
            input_locked: false,
            on_ice: false,
            sliding: false,
            pending_force_acceleration: 0.0,
            slope_engaged: false,
            slope_ascending: false,
        }
    }
}

impl PlatformerMotion {
    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
        if !enabled {
            self.x_velocity_per_frame = 0.0;
            self.direction = 0;
        }
    }

    pub fn release_directions(&mut self) {
        self.direction = 0;
        self.friction_elapsed_frames = 0.0;
        self.input_locked = true;
    }

    pub fn apply_force(&mut self, acceleration_per_frame: f64) {
        self.pending_force_acceleration += acceleration_per_frame;
        if acceleration_per_frame != 0.0 {
            self.sliding = true;
        }
    }

    pub fn stop_slide(&mut self) {
        self.sliding = false;
    }

    pub fn zero_velocity(&mut self) {
        self.x_velocity_per_frame = 0.0;
    }

    pub fn reset_friction_timing(&mut self) {
        self.friction_elapsed_frames = 0.0;
    }

    pub fn start_slide(&mut self) {
        self.sliding = true;
    }

    pub fn set_on_ice(&mut self, on_ice: bool) {
        self.on_ice = on_ice;
    }

    pub fn on_ice(&self) -> bool {
        self.on_ice
    }

    fn update_input(&mut self, input: InputState) {
        if self.input_locked {
            if !input.move_left_held && !input.move_right_held {
                self.input_locked = false;
            }
            self.previous_move_left_held = input.move_left_held;
            self.previous_move_right_held = input.move_right_held;
            return;
        }
        let fresh_right = input.move_right_held && !self.previous_move_right_held;
        let fresh_left = input.move_left_held && !self.previous_move_left_held;
        if fresh_left {
            self.direction = -1;
        }
        if fresh_right {
            // Generated input streams deliver button 2 before button 3; applying right after
            // left preserves the executable's latest-direction priority for simultaneous input.
            self.direction = 1;
        }
        if self.direction > 0 && !input.move_right_held {
            self.direction = if input.move_left_held { -1 } else { 0 };
        } else if self.direction < 0 && !input.move_left_held {
            self.direction = if input.move_right_held { 1 } else { 0 };
        }
        self.previous_move_left_held = input.move_left_held;
        self.previous_move_right_held = input.move_right_held;
    }

    pub fn set_slope_engaged(&mut self, engaged: bool) {
        self.slope_engaged = engaged;
    }

    pub fn set_slope_ascending(&mut self, ascending: bool) {
        self.slope_ascending = ascending;
    }

    pub fn step(
        &mut self,
        state: &mut PlayerState,
        input: InputState,
        dt_seconds: f64,
        speed_units_per_second: f64,
    ) {
        let dt_frames = dt_seconds * 60.0;
        self.update_input(input);
        if state.dashing {
            self.friction_elapsed_frames += dt_frames;
            // Platformer dash force is displacement force rather than ordinary input
            // velocity. Central movement applies it at the same 0.9 multiplier as
            // vertical movement, while the exposed horizontal velocity stays pinned to
            // the force vector so post-release friction resumes from it exactly.
            self.x_velocity_per_frame = state.dash_force_x_per_frame;
            state.velocity_x = self.x_velocity_per_frame * 60.0;
            state.x += self.x_velocity_per_frame * dt_frames * 0.9;
            return;
        }
        let force_acceleration = self.pending_force_acceleration;
        self.pending_force_acceleration = 0.0;
        self.x_velocity_per_frame += force_acceleration * dt_frames;
        if self.direction == 0 {
            // Empirical x64 2.2 flat-ground friction ramp: effective per-frame coefficient
            // starts at 0.18 and grows by 0.162 per 60 Hz frame up to 0.9. Ice instead uses
            // the constant low coefficient produced by the original ice/sliding multiplier path.
            let coefficient = if self.sliding {
                // Force-block sliding uses the original's fixed 0.045 per 240 Hz physics step.
                // `dt_frames` is 0.25 at the canonical fixed rate.
                0.18
            } else if self.on_ice {
                0.027
            } else {
                (0.18 + 0.162 * self.friction_elapsed_frames).min(0.9)
            };
            self.friction_elapsed_frames += dt_frames;
            if self.sliding {
                self.x_velocity_per_frame *= 1.0 - coefficient * dt_frames;
                if self.x_velocity_per_frame.abs() < 0.5 {
                    self.sliding = false;
                }
            } else {
                self.x_velocity_per_frame *= 1.0 - coefficient * dt_frames;
            }
            if self.x_velocity_per_frame.abs() < 0.01 {
                self.x_velocity_per_frame = 0.0;
                self.sliding = false;
            }
        } else {
            self.friction_elapsed_frames = 0.0;
            let direction = f64::from(self.direction);
            let opposing = self.x_velocity_per_frame != 0.0
                && self.x_velocity_per_frame.signum() != direction;
            let surface_scale = if self.on_ice { 0.2 } else { 1.0 };
            // An immediate first-tick left input in a freshly started x64 probe receives only
            // one fifth of ordinary acceleration. This disappears after the player has been
            // stepped even while idle and is preserved here as an original startup quirk.
            let startup_scale = if state.tick == 1
                && self.direction < 0
                && self.x_velocity_per_frame == 0.0
            {
                0.2
            } else {
                1.0
            };
            let acceleration =
                (if opposing { 0.675 } else { 0.45 }) * surface_scale * startup_scale;
            let terminal = speed_units_per_second / 60.0;
            let signed_terminal = direction * terminal;
            let before_terminal = if direction > 0.0 {
                self.x_velocity_per_frame < signed_terminal
            } else {
                self.x_velocity_per_frame > signed_terminal
            };
            if before_terminal {
                self.x_velocity_per_frame += direction * acceleration * dt_frames;
            }
            let overshot_terminal = if direction > 0.0 {
                self.x_velocity_per_frame > signed_terminal
            } else {
                self.x_velocity_per_frame < signed_terminal
            };
            if overshot_terminal && !self.slope_engaged && !self.sliding {
                // The original does not hard-clamp at terminal speed. It applies a small
                // held-input friction coefficient after overshoot, producing the observed
                // bounded oscillation around the speed-table value. Platformer slope drag
                // replaces this terminal correction while slope collision remains engaged.
                self.x_velocity_per_frame *= 1.0 - 0.045 * dt_frames;
            }
            if self.sliding {
                // Force sliding remains active while a direction is held. Input acceleration
                // still appears only before terminal speed, while this friction is continuous;
                // together they produce the original's alternating convergence near terminal.
                self.x_velocity_per_frame *= 1.0 - 0.045 * dt_frames;
                if self.x_velocity_per_frame.abs() < 0.5 {
                    self.sliding = false;
                }
            }
        }
        if self.slope_engaged && self.slope_ascending && self.x_velocity_per_frame != 0.0 {
            // Constant-magnitude horizontal drag pinned from oracle ascent probes:
            // exactly 0.647 units/60Hz-frame opposing motion, independent of velocity,
            // slope ratio and input state. With input held this nets the observed
            // 0.197/frame magnitude loss against the 0.45/frame input acceleration.
            // Descending traversal does not exhibit this drag in the oracle.
            let drag = 0.647 * dt_frames;
            if self.x_velocity_per_frame.abs() <= drag {
                self.x_velocity_per_frame = 0.0;
            } else {
                self.x_velocity_per_frame -= self.x_velocity_per_frame.signum() * drag;
            }
        }
        if self.slope_engaged && !self.slope_ascending {
            self.x_velocity_per_frame *= 0.998_312_5;
        }
        state.velocity_x = self.x_velocity_per_frame * 60.0;
        state.x += self.x_velocity_per_frame * dt_frames;
    }
}


#[cfg(test)]
mod tests {
    use crate::{GameMode, GameplayKernel, InputState, PhysicsKernel, PlayerState};

    #[test]
    fn flat_ground_acceleration_is_mode_independent() {
        for mode in [
            GameMode::Cube,
            GameMode::Ship,
            GameMode::Ball,
            GameMode::Ufo,
            GameMode::Wave,
            GameMode::Robot,
            GameMode::Spider,
            GameMode::Swing,
        ] {
            let mut kernel = GameplayKernel::normal_speed();
            kernel.set_platformer(true);
            let mut state = PlayerState {
                y: 105.0,
                ..PlayerState::default()
            };
            kernel.set_start_mode(&mut state, mode);
            for _ in 0..20 {
                kernel.step(
                    &mut state,
                    InputState {
                        move_right_held: true,
                        ..InputState::default()
                    },
                    1.0 / 240.0,
                );
            }
            // Oracle probe `platmodesprobe`: every mode reaches x=5.90625 and internal
            // velocity 2.25 units/frame after 20 right-held 240 Hz ticks.
            assert!(
                (state.x - 5.90625).abs() < 0.000_01,
                "{mode:?} x {}",
                state.x
            );
            assert!(
                (state.velocity_x - 135.0).abs() < 0.000_01,
                "{mode:?} velocity_x {}",
                state.velocity_x
            );
        }
    }

    #[test]
    fn matches_translated_executable_left_boundary_death() {
        #[derive(serde::Deserialize)]
        struct Trace {
            samples: Vec<Sample>,
        }
        #[derive(serde::Deserialize)]
        struct Sample {
            x: f64,
            dead: bool,
        }
        let oracle: Trace = serde_json::from_str(include_str!(
            "../../../../fixtures/traces/platformer_cube_left_boundary.json"
        ))
        .unwrap();
        let mut kernel = GameplayKernel::normal_speed();
        kernel.set_platformer(true);
        let mut state = PlayerState {
            y: 105.0,
            ..PlayerState::default()
        };
        for sample in oracle.samples.iter().skip(1) {
            kernel.step(
                &mut state,
                InputState {
                    move_left_held: true,
                    ..InputState::default()
                },
                1.0 / 240.0,
            );
            assert!(
                (state.x - sample.x).abs() < 0.000_05,
                "{} vs {}",
                state.x,
                sample.x
            );
            assert_eq!(state.dead, sample.dead);
        }
    }
}
