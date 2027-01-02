use serde::{Deserialize, Serialize};

pub mod camera;
pub mod checkpoint;
pub mod dynamic_collision;
pub mod runtime;
pub mod kernels;
pub mod level;
pub mod objectdb;
mod teleport_rand;
pub mod trace;
pub mod triggers;
pub mod ui;
pub mod version;
pub mod visual_rotation;
pub mod world;

pub use camera::FollowCamera;
pub use checkpoint::{PracticeCheckpointStore, SimulationSnapshot};
pub use kernels::{
    BallKernel, CubeKernel, GameplayKernel, PlatformerMotion, RobotKernel, ShipKernel, SpiderKernel, SwingKernel,
    UfoKernel, WaveKernel,
};
pub use dynamic_collision::apply_dynamic_collision;
pub use level::{StaticCollisionStats, StaticLevelCollision};
pub use runtime::LevelRuntime;
pub use trace::{InputEvent, InputKind, StateSample, Trace};
pub use triggers::{
    AreaTintState, AreaTintValue, HsvAdjust, PulseEffect, TriggerRuntime, TriggerScene,
    transform_color,
};
pub use ui::{compute_ui_layout, UiLayout, UI_REFERENCE_HEIGHT, UI_REFERENCE_WIDTH};
pub use visual_rotation::advance_visual_rotation;
pub use version::{GameVersion, VersionedBehavior};

/// Player speed multipliers and their empirically calibrated effective horizontal speeds.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum PlayerSpeed {
    Slow,
    #[default]
    Normal,
    Fast,
    Faster,
    Fastest,
}

impl PlayerSpeed {
    pub fn units_per_second(self) -> f64 {
        match self {
            Self::Slow => 251.16007804870605,
            Self::Normal => 311.5801048278809,
            Self::Fast => 387.420129776001,
            Self::Faster => 468.00012588500977,
            Self::Fastest => 576.0001945495605,
        }
    }

    pub fn cube_jump_velocity(self) -> f64 {
        match self {
            Self::Slow => 10.6200001,
            Self::Normal => 11.18,
            Self::Fast => 11.420000076293945,
            Self::Faster => 11.229999542236328,
            Self::Fastest => 11.229999542236328,
        }
    }

    /// Raw jump velocity memory used by `PlayerObject::ringJump`. Ordinary cube
    /// jumps expose the effective thousandth values above, but ring impulses read
    /// this unrounded player field before fixed-point encoding.
    pub fn ring_jump_velocity(self) -> f64 {
        match self {
            Self::Slow => 10.620032,
            Self::Normal => 11.180031776428223,
            Self::Fast => 11.420032,
            Self::Faster | Self::Fastest => 11.230032,
        }
    }

    pub fn cube_gravity(self) -> f64 {
        match self {
            Self::Slow => 0.848,
            Self::Normal => 0.864,
            Self::Fast => 0.86,
            Self::Faster => 0.864,
            Self::Fastest => 0.864,
        }
    }

    pub fn ball_flip_velocity(self) -> f64 {
        match self {
            Self::Slow => 3.1860001266002653,
            Self::Normal => 3.3540001332759855,
            Self::Fast => 3.4260001361370085,
            Self::Faster | Self::Fastest => 3.3690001338720323,
        }
    }

    pub fn robot_jump_velocity(self) -> f64 {
        match self {
            Self::Slow => 5.31,
            Self::Normal => 5.59,
            Self::Fast => 5.71,
            Self::Faster | Self::Fastest => 5.615,
        }
    }

    /// Robot gravity in units per 60 Hz frame; integration at 240 Hz applies one quarter.
    pub fn robot_gravity(self) -> f64 {
        match self {
            Self::Slow => 0.76,
            Self::Normal | Self::Fast => 0.776,
            Self::Faster | Self::Fastest => 0.78,
        }
    }

    /// Nominal wave vertical velocity in units per 60 Hz frame.
    ///
    /// Unlike the minute floating-point horizontal calibration error, the executable stores
    /// these exact speed-table values in vertical velocity.
    pub fn wave_velocity(self) -> f64 {
        match self {
            Self::Slow => 4.186,
            Self::Normal => 5.193,
            Self::Fast => 6.457,
            Self::Faster => 7.8,
            Self::Fastest => 9.6,
        }
    }
}

/// Geometry Dash game modes relevant to the 2.2 runtime.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum GameMode {
    #[default]
    Cube,
    Ship,
    Ball,
    Ufo,
    Wave,
    Robot,
    Spider,
    Swing,
}

/// Snapshot of player state at a simulation boundary.
///
/// The field set is deliberately observational rather than architectural: it matches what the
/// differential harness must compare, not a preferred internal physics representation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlayerState {
    pub tick: u64,
    pub x: f64,
    pub y: f64,
    pub velocity_x: f64,
    pub velocity_y: f64,
    pub rotation: f32,
    pub gravity_sign: i8,
    /// Gravity-trigger multiplier. Ordinary gameplay keeps this at exactly 1.
    pub gravity_multiplier: f64,
    pub mode: GameMode,
    pub upside_down: bool,
    pub mini: bool,
    pub scale: f64,
    pub dashing: bool,
    /// Vertical displacement per unit of horizontal travel while `dashing` in a
    /// non-platformer mode. Zero is the ordinary horizontal dash.
    pub dash_slope: f64,
    /// Platformer dash force vector in 60 Hz velocity units. The original uses this
    /// both as the post-release horizontal velocity and as the dash displacement force.
    pub dash_force_x_per_frame: f64,
    pub dash_force_y_per_frame: f64,
    /// Platformer dash custom properties captured from the activating ring.
    pub dash_end_boost: f64,
    pub dash_max_duration: f64,
    pub dash_elapsed_seconds: f64,
    pub dash_stop_slide: bool,
    pub dash_allow_collide: bool,
    pub pad_boosted: bool,
    pub pad_gravity_suppressed: bool,
    pub on_ground: bool,
    pub dead: bool,
    /// Whether the flat floor/ceiling boundary is in dual-play mode. In the translated 2.2
    /// executable this boundary clamps position but preserves accumulated vertical velocity while
    /// a second player is active.
    pub dual_active: bool,
    /// Oracle-backed dual-mode companion state. This is observational state for the initial
    /// dual implementation; nested dual players are impossible in Geometry Dash.
    pub dual_player: Option<Box<PlayerState>>,
}

impl Default for PlayerState {
    fn default() -> Self {
        Self {
            tick: 0,
            x: 0.0,
            y: 0.0,
            velocity_x: 0.0,
            velocity_y: 0.0,
            rotation: 0.0,
            gravity_sign: 1,
            gravity_multiplier: 1.0,
            mode: GameMode::Cube,
            upside_down: false,
            mini: false,
            scale: 1.0,
            dashing: false,
            dash_slope: 0.0,
            dash_force_x_per_frame: 0.0,
            dash_force_y_per_frame: 0.0,
            dash_end_boost: 1.0,
            dash_max_duration: 0.0,
            dash_elapsed_seconds: 0.0,
            dash_stop_slide: false,
            dash_allow_collide: false,
            pad_boosted: false,
            pad_gravity_suppressed: false,
            on_ground: false,
            dead: false,
            dual_active: false,
            dual_player: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CameraState {
    pub x: f32,
    pub y: f32,
    pub zoom: f32,
    pub rotation: f32,
    /// Remaining 2.2 smooth-teleport camera easing time in simulation seconds.
    pub teleport_ease: f32,
}

impl Default for CameraState {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 35.0,
            zoom: 1.0,
            rotation: 0.0,
            teleport_ease: 0.0,
        }
    }
}

/// Deterministic fixed-step scheduler. Rendering code supplies a frame delta; simulation steps are
/// emitted only at exact simulation boundaries. The canonical 2.2 rate is currently modeled as
/// 240 Hz from translated executable evidence and remains subject to binary verification.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FixedStepSchedule {
    pub ticks_per_second: f64,
    pub accumulator_seconds: f64,
    pub tick: u64,
}

impl Default for FixedStepSchedule {
    fn default() -> Self {
        Self::new(240.0)
    }
}

impl FixedStepSchedule {
    pub fn new(ticks_per_second: f64) -> Self {
        Self {
            ticks_per_second,
            accumulator_seconds: 0.0,
            tick: 0,
        }
    }

    pub fn step_seconds(&self) -> f64 {
        1.0 / self.ticks_per_second
    }

    pub fn advance(&mut self, frame_seconds: f64, max_steps: usize) -> Vec<u64> {
        self.accumulator_seconds += frame_seconds;
        let step = self.step_seconds();
        let mut ticks = Vec::new();
        while self.accumulator_seconds + f64::EPSILON >= step && ticks.len() < max_steps {
            self.accumulator_seconds -= step;
            self.tick += 1;
            ticks.push(self.tick);
        }
        ticks
    }
}

/// A physics kernel must be deterministic and independent of rendering. This trait is the seam
/// where reverse-engineered 2.2 behavior is inserted without coupling parsing, rendering, or tests.
pub trait PhysicsKernel {
    fn step(&mut self, state: &mut PlayerState, input: InputState, dt_seconds: f64);
}

impl PhysicsKernel for Box<dyn PhysicsKernel> {
    fn step(&mut self, state: &mut PlayerState, input: InputState, dt_seconds: f64) {
        self.as_mut().step(state, input, dt_seconds);
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct InputState {
    pub jump_held: bool,
    pub player2_jump_held: bool,
    /// Geometry Dash 2.2 platformer directional input (PlayerButton::Left).
    pub move_left_held: bool,
    /// Geometry Dash 2.2 platformer directional input (PlayerButton::Right).
    pub move_right_held: bool,
}

/// Non-canonical scaffold kernel. It deliberately does not approximate Geometry Dash movement;
/// it only exercises deterministic scheduling and tracing until the verified 2.2 kernel replaces it.
pub struct NullPhysicsKernel;

impl PhysicsKernel for NullPhysicsKernel {
    fn step(&mut self, state: &mut PlayerState, _input: InputState, _dt_seconds: f64) {
        state.tick += 1;
    }
}

pub struct Simulation<K: PhysicsKernel> {
    pub state: PlayerState,
    pub camera: CameraState,
    pub kernel: K,
    pub ticks_per_second: f64,
}

impl<K: PhysicsKernel> Simulation<K> {
    pub fn new(kernel: K, ticks_per_second: f64) -> Self {
        Self {
            state: PlayerState::default(),
            camera: CameraState::default(),
            kernel,
            ticks_per_second,
        }
    }

    pub fn step(&mut self, input: InputState) {
        self.kernel
            .step(&mut self.state, input, 1.0 / self.ticks_per_second);
        FollowCamera::default().update(&self.state, &mut self.camera);
    }

    pub fn sample(&self) -> StateSample {
        StateSample {
            tick: self.state.tick,
            x: self.state.x,
            y: self.state.y,
            velocity_x: self.state.velocity_x,
            velocity_y: self.state.velocity_y,
            rotation: self.state.rotation,
            gravity_sign: self.state.gravity_sign,
            mode: self.state.mode,
            on_ground: self.state.on_ground,
            dead: self.state.dead,
            camera_x: self.camera.x,
            camera_y: self.camera.y,
            camera_zoom: self.camera.zoom,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scheduler_is_frame_rate_independent() {
        let mut schedule = FixedStepSchedule::new(240.0);
        let a = schedule.advance(1.0 / 60.0, 20);
        assert_eq!(a.len(), 4);
        let b = schedule.advance(1.0 / 240.0, 20);
        assert_eq!(b.len(), 1);
    }

    #[test]
    fn default_camera_matches_flat_ground_oracle_offsets() {
        let mut simulation = Simulation::new(CubeKernel::normal_speed(), 240.0);
        simulation.state.y = 105.0;
        simulation.step(InputState::default());
        assert!((simulation.camera.x - -208.501_74).abs() < 0.000_1);
        assert_eq!(simulation.camera.y, 0.0);
        assert_eq!(simulation.camera.zoom, 1.0);
    }
    #[derive(Deserialize)]
    struct CameraOracleTrace {
        samples: Vec<CameraOracleSample>,
    }

    #[derive(Deserialize)]
    struct CameraOracleSample {
        tick: u32,
        camera: CameraOracleValue,
    }

    #[derive(Deserialize)]
    struct CameraOracleValue {
        x: f32,
        y: f32,
        zoom: f32,
    }

    #[test]
    #[ignore = "oracle ship-contact rect proven wrong vs real 2.2091 (30x12 not 30x30) — PARITY_BOARD handoffs 156-163; regenerating needs real-binary fixtures"]
    fn deadzone_camera_matches_empty_level_oracles() {
        let cases: [(Box<dyn PhysicsKernel>, &str, bool); 15] = [
            (Box::new(CubeKernel::normal_speed()), "cube_hold_normal.json", true),
            (Box::new(ShipKernel::normal_speed()), "ship_free_empty.json", false),
            (Box::new(ShipKernel::normal_speed()), "ship_hold_empty.json", true),
            (Box::new(UfoKernel::normal_speed()), "ufo_free_empty.json", false),
            (Box::new(UfoKernel::normal_speed()), "ufo_hold_empty.json", true),
            (Box::new(WaveKernel::normal_speed()), "wave_free_empty.json", false),
            (Box::new(WaveKernel::normal_speed()), "wave_hold_empty.json", true),
            (Box::new(BallKernel::normal_speed()), "ball_free_empty.json", false),
            (Box::new(BallKernel::normal_speed()), "ball_hold_empty.json", true),
            (Box::new(RobotKernel::normal_speed()), "robot_free_empty.json", false),
            (Box::new(RobotKernel::normal_speed()), "robot_hold_empty.json", true),
            (Box::new(SpiderKernel::normal_speed()), "spider_free_empty.json", false),
            (Box::new(SpiderKernel::normal_speed()), "spider_hold_empty.json", true),
            (Box::new(SwingKernel::normal_speed()), "swing_free_empty.json", false),
            (Box::new(SwingKernel::normal_speed()), "swing_hold_empty.json", true),
        ];
        for (kernel, fixture, held) in cases {
            let text = std::fs::read_to_string(format!(
                "{}/../../fixtures/traces/{fixture}",
                env!("CARGO_MANIFEST_DIR")
            ))
                .unwrap_or_else(|error| panic!("{fixture}: {error}"));
            let oracle: CameraOracleTrace = serde_json::from_str(&text).unwrap();
            let mut simulation = Simulation::new(kernel, 240.0);
            simulation.state.y = 105.0;
            for sample in oracle.samples.iter().skip(1) {
                simulation.step(InputState {
                    jump_held: held,
                    ..InputState::default()
                });
                assert_eq!(simulation.state.tick, u64::from(sample.tick), "{fixture} tick");
                for (field, actual, expected) in [
                    ("camera.x", simulation.camera.x, sample.camera.x),
                    ("camera.y", simulation.camera.y, sample.camera.y),
                    ("camera.zoom", simulation.camera.zoom, sample.camera.zoom),
                ] {
                    assert!(
                        (actual - expected).abs() < 0.000_1,
                        "{fixture} tick {} {field}: actual {actual:?}, oracle {expected:?}",
                        sample.tick
                    );
                }
            }
        }
    }

}

