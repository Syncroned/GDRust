use crate::level::ModePortal;
use crate::world::{boxes_overlap, player_outer_box};
use crate::{
    BallKernel, CubeKernel, GameMode, InputState, PhysicsKernel, PlayerState, RobotKernel,
    ShipKernel, SpiderKernel, SwingKernel, UfoKernel, WaveKernel,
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
            active_mode: GameMode::Cube,
        }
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
}
