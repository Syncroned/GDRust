use crate::level::{ModePortal, SpeedPortal};
use crate::world::{GravityPortal, boxes_overlap, player_outer_box};
use crate::{
    BallKernel, CubeKernel, GameMode, InputState, PhysicsKernel, PlayerSpeed, PlayerState,
    RobotKernel, ShipKernel, SpiderKernel, SwingKernel, UfoKernel, WaveKernel,
};

/// Dispatching kernel for mode-specific player movement and mode-portal transitions.
///
/// Static rectangular object collision is currently oracle-validated only for cube gameplay.
/// The dispatcher still exposes all modes so open-level mode transitions can be tested without
/// silently discarding portal objects.
#[derive(Debug, Clone, PartialEq)]
pub struct GameplayKernel {
    pub cube: CubeKernel,
    pub ship: ShipKernel,
    pub ball: BallKernel,
    pub ufo: UfoKernel,
    pub wave: WaveKernel,
    pub robot: RobotKernel,
    pub spider: SpiderKernel,
    pub swing: SwingKernel,
    pub mode_portals: Vec<ModePortal>,
    pub speed_portals: Vec<SpeedPortal>,
    pub gravity_portals: Vec<GravityPortal>,
    active_mode: GameMode,
}

impl Default for GameplayKernel {
    fn default() -> Self {
        Self::normal_speed()
    }
}

impl GameplayKernel {
    pub fn normal_speed() -> Self {
        Self {
            cube: CubeKernel::normal_speed(),
            ship: ShipKernel::normal_speed(),
            ball: BallKernel::normal_speed(),
            ufo: UfoKernel::normal_speed(),
            wave: WaveKernel::normal_speed(),
            robot: RobotKernel::normal_speed(),
            spider: SpiderKernel::normal_speed(),
            swing: SwingKernel::normal_speed(),
            mode_portals: Vec::new(),
            speed_portals: Vec::new(),
            gravity_portals: Vec::new(),
            active_mode: GameMode::Cube,
        }
    }

    pub fn set_speed(&mut self, speed: PlayerSpeed) {
        self.cube.set_speed(speed);
        let units = speed.units_per_second();
        self.ship.speed_units_per_second = units;
        self.ball.speed_units_per_second = units;
        self.ufo.speed_units_per_second = units;
        self.wave.speed_units_per_second = units;
        self.robot.speed_units_per_second = units;
        self.spider.speed_units_per_second = units;
        self.swing.speed_units_per_second = units;
    }

    fn enter_mode(state: &mut PlayerState, mode: GameMode) {
        state.mode = mode;
        state.on_ground = matches!(
            mode,
            GameMode::Cube | GameMode::Ball | GameMode::Robot | GameMode::Spider
        );
    }
}

impl PhysicsKernel for GameplayKernel {
    fn step(&mut self, state: &mut PlayerState, input: InputState, dt_seconds: f64) {
        match self.active_mode {
            GameMode::Cube => self.cube.step(state, input, dt_seconds),
            GameMode::Ship => self.ship.step(state, input, dt_seconds),
            GameMode::Ball => self.ball.step(state, input, dt_seconds),
            GameMode::Ufo => self.ufo.step(state, input, dt_seconds),
            GameMode::Wave => self.wave.step(state, input, dt_seconds),
            GameMode::Robot => self.robot.step(state, input, dt_seconds),
            GameMode::Spider => self.spider.step(state, input, dt_seconds),
            GameMode::Swing => self.swing.step(state, input, dt_seconds),
        }

        if state.dead {
            return;
        }
        let outer = player_outer_box(state.x, state.y);
        let speed = self
            .speed_portals
            .iter()
            .find(|portal| boxes_overlap(outer, portal.collision))
            .map(|portal| portal.speed);
        if let Some(speed) = speed {
            self.set_speed(speed);
        }
        for portal in &self.gravity_portals {
            if boxes_overlap(outer, portal.collision)
                && state.upside_down != portal.inverse
                && !state.dead
            {
                state.upside_down = portal.inverse;
                state.velocity_y = 0.0;
                state.on_ground = false;
                break;
            }
        }
        for portal in &self.mode_portals {
            if portal.mode != self.active_mode && boxes_overlap(outer, portal.collision) {
                self.active_mode = portal.mode;
                Self::enter_mode(state, portal.mode);
                break;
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
        mode: String,
        #[serde(rename = "onGround")]
        on_ground: bool,
        #[serde(rename = "upsideDown")]
        upside_down: bool,
    }

    fn oracle_mode(mode: &str) -> GameMode {
        match mode {
            "cube" => GameMode::Cube,
            "ship" => GameMode::Ship,
            "ball" => GameMode::Ball,
            "ufo" => GameMode::Ufo,
            "wave" => GameMode::Wave,
            "robot" => GameMode::Robot,
            "spider" => GameMode::Spider,
            "swing" => GameMode::Swing,
            _ => panic!("unknown oracle mode {mode}"),
        }
    }

    #[test]
    fn matches_cube_to_ship_portal_oracle() {
        let oracle: OracleTrace = serde_json::from_str(include_str!(
            "../../../../fixtures/traces/cube_to_ship_portal.json"
        ))
        .unwrap();
        let mut kernel = GameplayKernel::normal_speed();
        kernel.mode_portals.push(ModePortal {
            collision: SolidBox::from_level_center(100.0, 15.0, 34.0, 86.0),
            mode: GameMode::Ship,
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
            assert_eq!(
                state.mode,
                oracle_mode(&sample.mode),
                "tick {}",
                sample.tick
            );
            assert_eq!(state.on_ground, sample.on_ground, "tick {}", sample.tick);
        }
    }

    #[test]
    fn matches_gravity_portal_oracles() {
        for (oracle_text, inverse_only) in [
            (
                include_str!("../../../../fixtures/traces/cube_inverse_gravity_portal.json"),
                true,
            ),
            (
                include_str!("../../../../fixtures/traces/cube_gravity_portal_roundtrip.json"),
                false,
            ),
        ] {
            let oracle: OracleTrace = serde_json::from_str(oracle_text).unwrap();
            let mut kernel = GameplayKernel::normal_speed();
            kernel.gravity_portals.push(GravityPortal {
                inverse: true,
                collision: SolidBox::from_level_center(100.0, 15.0, 25.0, 75.0),
            });
            if !inverse_only {
                kernel.gravity_portals.push(GravityPortal {
                    inverse: false,
                    collision: SolidBox::from_level_center(250.0, 15.0, 25.0, 75.0),
                });
            }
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
                        (actual - expected).abs() < 0.000_01,
                        "tick {} {}: actual {:?}, oracle {:?}",
                        sample.tick,
                        field,
                        actual,
                        expected
                    );
                }
                assert_eq!(
                    state.upside_down, sample.upside_down,
                    "tick {}",
                    sample.tick
                );
                assert_eq!(state.on_ground, sample.on_ground, "tick {}", sample.tick);
            }
        }
    }
}
