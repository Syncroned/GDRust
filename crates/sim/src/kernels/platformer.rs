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
    slope_contact_active: bool,
    slope_angle_radians: f64,
    slope_contact_a: bool,
    slope_contact_b: bool,
    slope_mirrored: bool,
    slope_cap_exempt: bool,
    terminal_boost: f64,
    terminal_boost_active: bool,
    slope_boosted: bool,
    /// Friction coefficient inherited from the last slope-contact regime. The
    /// original's slope engagement is sticky: the slope-contact friction keeps
    /// applying after the player leaves the slope (canonical release fixture:
    /// coefficient stays 0.1 on the flat floor after the 45-degree slide).
    slope_friction_memory: f64,
    slope_fully_released: bool,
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
            slope_contact_active: false,
            slope_angle_radians: 0.0,
            slope_contact_a: false,
            slope_contact_b: false,
            slope_mirrored: false,
            slope_cap_exempt: false,
            terminal_boost: 0.0,
            terminal_boost_active: false,
            slope_boosted: false,
            slope_friction_memory: 0.0,
            slope_fully_released: true,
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

    /// Supplies the previous collision tick's slope-contact state in the original's
    /// contact-flag form. Direction-0 floor slopes use contact flag B; horizontally
    /// mirrored orientations use flag A. The angle persists across brief contact loss,
    /// matching the executable's slope-angle field.
    pub fn set_slope_contact_geometry(
        &mut self,
        active: bool,
        angle_radians: f64,
        contact_a: bool,
        contact_b: bool,
        cap_exempt: bool,
        mirrored: bool,
    ) {
        self.slope_contact_active = active;
        if angle_radians != 0.0 {
            self.slope_angle_radians = angle_radians;
        }
        self.slope_contact_a = contact_a;
        self.slope_contact_b = contact_b;
        self.slope_cap_exempt = cap_exempt;
        self.slope_mirrored = mirrored;
    }

    /// Implements the original slope-exit handoff: a positive terminal boost accumulator
    /// is consumed and converted into the persistent low-friction slope-boost state.
    pub fn release_slope_contact(&mut self) {
        if self.terminal_boost > 0.0 {
            self.slope_boosted = true;
        }
        self.terminal_boost = 0.0;
        self.terminal_boost_active = false;
        self.slope_fully_released = true;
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
            // The original friction accumulator continues throughout dashing. Ordinary
            // post-dash sliding bypasses it, while Stop Slide exposes the accumulated ramp.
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

        // Exact horizontal controller transcribed from the 2.2091 x64 binary
        // (PlayerObject horizontal update, RVA 0x4e8310). The executable passes a
        // speed-scaled timestep into acceleration/friction while position integration
        // continues to use the unscaled fixed-step frame count.
        let base_terminal_per_frame = speed_units_per_second / 60.0;
        // The executable's horizontal update receives a fixed 0.9-scaled frame step.
        // Speed portals change the terminal cap but not input acceleration or friction cadence.
        let dt_scaled = dt_frames * 0.9;
        let pre_tick_velocity = self.x_velocity_per_frame;
        let left_held = input.move_left_held;
        let right_held = input.move_right_held;

        let force_acceleration = self.pending_force_acceleration;
        self.pending_force_acceleration = 0.0;
        self.x_velocity_per_frame += force_acceleration * dt_frames;

        // Terminal horizontal speed. On slope contact the original multiplies the cap by
        // cos(player slope rotation); this is why entering a steep slope first bleeds speed
        // even before the slope force itself is applied. Swing is excluded in the binary.
        let mut terminal = base_terminal_per_frame;
        // The x64 cosine-terminal condition is exactly byte+0x9b8 set with bytes
        // +0x694/+0x9c0 clear; canonical ascent memory reads confirm +0x694 stays clear
        // throughout the climb, so the scaled cap applies during steep ascent.
        if self.slope_engaged
            && state.mode != crate::GameMode::Swing
        {
            terminal *= self.slope_angle_radians.cos();
        }

        // Slope terminal boost accumulator. The negative vertical-memory term in the
        // original uses a state field not yet mapped; zero preserves the neutral factor.
        // Canonical ascent memory reads show the terminal-boost accumulator (player+0xB28)
        // staying exactly zero even though both contact flags rise together, so the boost
        // branch cannot key on the shared-contact state: it requires exactly one side.
        let one_sided_contact = self.slope_contact_a != self.slope_contact_b;
        let boost_candidate = one_sided_contact
            && ((self.slope_contact_a && left_held) || (self.slope_contact_b && right_held));
        let boost_candidate = boost_candidate
            && self.x_velocity_per_frame.abs() >= terminal * 0.949_999_988
            && self.slope_contact_active;
        if self.terminal_boost_active || boost_candidate {
            let boost_factor = 1.0;
            if boost_candidate {
                self.terminal_boost += dt_scaled * 0.25 * boost_factor;
            }
            terminal += self.terminal_boost;
            self.terminal_boost_active = true;
        }

        // Input acceleration is dt * 0.5 * surface-scale, amplified by 1.5 when turning
        // against the current velocity. Ice uses the original 0.2 surface scale.
        let surface_scale = if self.on_ice { 0.2 } else { 1.0 };
        let mut acceleration = dt_scaled * 0.5 * surface_scale;
        if self.direction != 0 {
            let direction = f64::from(self.direction);
            if self.x_velocity_per_frame != 0.0 && self.x_velocity_per_frame.signum() != direction {
                acceleration *= 1.5;
            }
        }

        let mut friction_coefficient = if self.direction == 0 {
            if self.on_ice {
                0.2
            } else {
                let coefficient = (self.friction_elapsed_frames as f32 + 0.2).min(1.0);
                let rate = match state.mode {
                    crate::GameMode::Cube => 0.2,
                    crate::GameMode::Ship | crate::GameMode::Ball | crate::GameMode::Ufo => 0.02,
                    crate::GameMode::Robot | crate::GameMode::Spider => 0.1,
                    crate::GameMode::Wave | crate::GameMode::Swing => 0.05,
                };
                self.friction_elapsed_frames += dt_scaled * rate;
                f64::from(coefficient)
            }
        } else {
            self.friction_elapsed_frames = 0.0;
            0.05
        };

        if self.direction != 0 {
            let direction = f64::from(self.direction);
            // Airborne leftward acceleration uses the executable's startup ramp: while
            // the player is not ground-latched its surface scale interpolates from 0.2
            // to 1.0 over the first half second. This is visible exactly after uphill
            // capped-slope exit and also explains the first-tick left-input quirk.
            if self.direction < 0 && !state.on_ground {
                let elapsed_seconds = (state.tick.saturating_sub(1)) as f64 / 240.0;
                if elapsed_seconds < 0.5 {
                    acceleration *= (elapsed_seconds * 2.0) * 0.800_000_012 + 0.200_000_003;
                }
            }
            let inside_terminal = if direction > 0.0 {
                self.x_velocity_per_frame < terminal
            } else {
                self.x_velocity_per_frame > -terminal
            };
            if inside_terminal {
                self.x_velocity_per_frame += direction * acceleration;
            }
        }

        // The executable's post-dash/force slide state bypasses the release-friction
        // ramp: idle sliding uses a constant 0.2 coefficient, while held-input sliding
        // uses 0.05. Slope contact has its own 0.1 coefficient. Both are suppressed on ice.
        if !self.on_ice {
            if self.slope_contact_active {
                let in_force_regime =
                    (self.slope_angle_radians * 57.295_780_181_884_766).abs() >= 40.0;
                self.slope_friction_memory = if in_force_regime { 0.1 } else { 0.05 };
                self.slope_fully_released = false;
            }
            if self.sliding || self.slope_boosted {
                friction_coefficient = if self.direction == 0 { 0.2 } else { 0.05 };
            } else if self.slope_contact_active {
                // Canonical corrected-harness write decomposition: the slope-contact
                // overspeed friction is exactly vx * 0.05 * dt_scaled per tick below
                // the force regime, and doubles to 0.1 while the 40+ degree opposing
                // force executes (steep t46 write2/write1 ratio is exactly 0.0225
                // per tick at dt_scaled 0.225).
                let in_force_regime =
                    (self.slope_angle_radians * 57.295_780_181_884_766).abs() >= 40.0;
                friction_coefficient = if in_force_regime { 0.1 } else { 0.05 };
            }
        }

        // Angular slope force. Flags A/B are the executable's two slope-contact sides;
        // for a direction-0 floor slope contact flag B is set. The force has a small
        // angle-scaled baseline, a stronger opposing-motion branch, and an input-assisted
        // branch. This exactly reproduces the formerly empirical 0.16171875 impulse at
        // 45 degrees with normal-speed held input (1.4375 * 0.1125).
        let mut execute_slope_force = false;
        let mut slope_force_sign = 0.0;
        if self.slope_contact_a {
            // Force direction is downhill-relative: an ascending-right slope
            // pushes toward -x, its horizontal mirror toward +x.
            slope_force_sign = if self.slope_mirrored { 1.0 } else { -1.0 };
            execute_slope_force = !left_held || (self.slope_contact_b && !right_held);
        } else if self.slope_contact_b {
            slope_force_sign = if self.slope_mirrored { -1.0 } else { 1.0 };
            execute_slope_force = !right_held;
        }
        // Canonical corrected-harness traces show no slope force at all below 40
        // degrees of effective angle: sub-40 ascent horizontal physics is exactly
        // flat-ground movement with the cosine-scaled terminal, while steeper
        // slopes engage the opposing-force regime.
        if execute_slope_force
            && (self.slope_angle_radians * 57.295_780_181_884_766).abs() < 40.0
        {
            execute_slope_force = false;
        }
        if execute_slope_force {
            let angle_degrees = (self.slope_angle_radians * 57.295_780_181_884_766).abs();
            let angle_factor = (angle_degrees.clamp(40.0, 80.0) - 40.0) / 40.0;
            let mut slope_force = dt_scaled * 0.5 * (angle_factor * 0.5 + 0.5) * 0.4;
            if state.mode == crate::GameMode::Ship {
                slope_force *= 0.699_999_988;
            }
            // Opposing force requires motion toward the slope's uphill side —
            // velocity-direction-relative, matching goingLeft in the original.
            // Downhill traversal (e.g. the post-reversal slide-back) receives only
            // the baseline angle-scaled force; the canonical release fixture's
            // -0.0255/frame slide acceleration matches that baseline exactly.
            let moving_uphill = if self.slope_mirrored {
                self.x_velocity_per_frame < 0.0
            } else {
                self.x_velocity_per_frame > 0.0
            };
            let opposing_contact = (self.slope_contact_a || self.slope_contact_b)
                && moving_uphill;
            if opposing_contact {
                let mut multiplier = angle_factor * 0.699_999_988 + 1.350_000_02;
                match state.mode {
                    crate::GameMode::Ship => multiplier -= 0.25,
                    crate::GameMode::Ball => multiplier -= 0.280_000_001,
                    crate::GameMode::Spider => multiplier -= 0.2,
                    _ => {}
                }
                if self.on_ice {
                    multiplier *= 4.0;
                }
                // The original evaluates the input-reduction branch only for the
                // highest-priority active contact flag. Canonical ascent memory reads show
                // both flags raised together, and the oracle force is the unreduced
                // 1.4375 multiplier with input held in the climb direction.
                // The reduction checks the input on the non-contact side; under
                // horizontal mirroring the climb direction is leftward, so the
                // held-input roles swap (canonical mirrored ascent keeps the full
                // 1.4375 multiplier with the climb input held).
                let climb_input_held = if self.slope_mirrored {
                    left_held
                } else {
                    right_held
                };
                let other_input_held = if self.slope_mirrored {
                    right_held
                } else {
                    left_held
                };
                if (self.slope_contact_a && !climb_input_held)
                    || (!self.slope_contact_a && self.slope_contact_b && !other_input_held)
                {
                    multiplier *= 0.800_000_012;
                }
                let opposing_force = acceleration * multiplier;
                if opposing_force.abs() > slope_force.abs() {
                    slope_force = opposing_force;
                }
            } else if (self.slope_contact_a && right_held) || (self.slope_contact_b && left_held) {
                slope_force += acceleration;
            }
            self.x_velocity_per_frame += slope_force_sign * slope_force;
        }

        // Proportional friction is unconditional with no directional input. While input is
        // held it acts only as terminal-overshoot correction after the slope force has been
        // applied, which explains the alternating one-write/two-write oracle pattern.
        if !self.slope_contact_active
            && self.slope_fully_released
            && self.direction == 0
            && self.slope_friction_memory > 0.0
        {
            friction_coefficient = self.slope_friction_memory;
        }
        let apply_friction = (!execute_slope_force
            && (self.direction == 0 || self.sliding || self.slope_boosted))
            || self.x_velocity_per_frame.abs() > terminal;
        if apply_friction {
            let friction_scale = if self.on_ice || self.slope_boosted {
                0.150_000_006
            } else {
                1.0
            };
            self.x_velocity_per_frame -=
                self.x_velocity_per_frame * friction_coefficient * dt_scaled * friction_scale;
            let sign_crossed = (pre_tick_velocity > 0.0 && self.x_velocity_per_frame < 0.0)
                || (pre_tick_velocity < 0.0 && self.x_velocity_per_frame > 0.0);
            if self.x_velocity_per_frame.abs() < 0.009_999_999_78 || sign_crossed {
                self.x_velocity_per_frame = 0.0;
                self.sliding = false;
            }
        }
        if self.sliding && self.x_velocity_per_frame.abs() < 0.5 {
            self.sliding = false;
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
