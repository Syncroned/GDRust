mod play;
mod player_icon;
mod render_level;
use play::{PlayRequest, play_command};
use render_level::{RenderLevelRequest, render_level_command};

use std::path::PathBuf;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use gd_level::{LevelPackage, inspect_package};
use gd_sim::{
    world::CollisionBounds, world::SolidBox, FollowCamera, GameMode, GameplayKernel, InputState, LevelRuntime, PhysicsKernel, PlayerSpeed,
    PlayerState, StaticLevelCollision, TriggerRuntime, TriggerScene,
};

#[derive(Parser)]
#[command(name = "gdrt", about = "Geometry Dash runtime development tooling")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Inspect a .gmd/.gdlvl/.gmd2/.lvl file without discarding unknown data.
    Inspect { path: PathBuf },
    /// Print raw level-header key/value fields.
    Header { path: PathBuf },
    /// Print a compact object inventory.
    Objects {
        path: PathBuf,
        #[arg(long, default_value_t = 20)]
        limit: usize,
    },
    /// Run the current cube simulation over a level's supported static collision geometry.
    Simulate {
        path: PathBuf,
        #[arg(long, default_value_t = 240)]
        ticks: u64,
        #[arg(long)]
        hold: bool,
        /// Comma-separated tick numbers at which the jump input is tapped
        /// (held for eight ticks), for scripted-input validation runs.
        #[arg(long)]
        presses: Option<String>,
        #[arg(long)]
        trace: Option<PathBuf>,
    },
    /// Run many scripted-input simulations over one parsed level, one JSON line per chain.
    /// Batch file lines: `<ticks>\t<comma-separated presses>` (presses may be empty).
    SimulateBatch {
        path: PathBuf,
        #[arg(long)]
        batch_file: PathBuf,
    },
    /// Scan jump-arc reachability: fabricate a grounded player at each x in a range and
    /// simulate a single-press jump through real level geometry, reporting where each arc
    /// lands or dies. Route-planning infrastructure: exact arcs without analytic physics.
    /// Dump solid/hazard collision rectangles overlapping an x range (route-planner input).
    CollisionDump {
        path: PathBuf,
        #[arg(long)]
        x0: f64,
        #[arg(long)]
        x1: f64,
        /// Advance the trigger runtime to this tick (linear x progression) before dumping,
        /// so move-trigger-displaced geometry shows at runtime positions.
        #[arg(long)]
        at_tick: Option<u64>,
        /// Scripted inputs replayed while advancing (drives the true x trajectory).
        #[arg(long)]
        presses: Option<String>,
    },
    ArcScan {
        path: PathBuf,
        #[arg(long)]
        x0: f64,
        #[arg(long)]
        x1: f64,
        #[arg(long, default_value_t = 3.0)]
        step: f64,
        #[arg(long)]
        y: f64,
        #[arg(long, default_value_t = 200)]
        ticks: u64,
        /// Press timing offset within each probe (jump delay after fabrication).
        #[arg(long, default_value_t = 2)]
        press_tick: u64,
        /// Hold duration for the probe press; long holds chain auto-rejumps.
        #[arg(long, default_value_t = 8)]
        hold: u64,
    },
    /// Greedy model-predictive input threading: starting from a scripted-input prefix,
    /// decide jump_held per tick by cloning the simulation and evaluating both input
    /// choices over a constant-input lookahead horizon, choosing survival then progress.
    /// Closed-loop control analogous to human play, unlike open-loop beam search.
    MpcThread {
        path: PathBuf,
        #[arg(long, default_value_t = 42000)]
        ticks: u64,
        #[arg(long)]
        presses: Option<String>,
        #[arg(long, default_value_t = 1)]
        from_tick: u64,
        #[arg(long, default_value_t = 100)]
        horizon: u64,
    },
    /// Measure deterministic simulation throughput on a level.
    Bench {
        path: PathBuf,
        #[arg(long, default_value_t = 100_000)]
        ticks: u64,
        #[arg(long, default_value_t = 5)]
        parse_iterations: usize,
        /// Include trigger-runtime orchestration, camera updates and death-respawn timing.
        #[arg(long)]
        runtime: bool,
    },
    /// Render a static level view using externally supplied Geometry Dash sprite assets.
    RenderLevel {
        path: PathBuf,
        #[arg(long)]
        assets: PathBuf,
        #[arg(long)]
        objects: PathBuf,
        #[arg(long)]
        output: PathBuf,
        #[arg(long, default_value_t = 1139)]
        width: u32,
        #[arg(long, default_value_t = 640)]
        height: u32,
        /// Simulate this many fixed-step gameplay ticks before rendering.
        #[arg(long, default_value_t = 0)]
        ticks: u64,
        /// Hold primary input during the optional pre-render simulation.
        #[arg(long)]
        hold: bool,
        /// Override the camera with a fixed center x for composition captures.
        #[arg(long)]
        camera_x: Option<f64>,
        /// Override the camera center y for composition captures (defaults to
        /// the ground-level view).
        #[arg(long)]
        camera_y: Option<f64>,
        /// Scripted press schedule (start[:duration], comma separated, in ticks).
        #[arg(long)]
        presses: Option<String>,
    },
    /// Play a level interactively in a window (space/click jump, arrows platformer, R retry).
    Play {
        path: PathBuf,
        #[arg(long)]
        assets: PathBuf,
        #[arg(long)]
        objects: PathBuf,
    },
    /// Exercise the headless wgpu capture path and write a PNG.
    RenderProbe {
        output: PathBuf,
        #[arg(long, default_value_t = 320)]
        width: u32,
        #[arg(long, default_value_t = 180)]
        height: u32,
    },
}

pub(crate) fn header_value<'a>(package: &'a LevelPackage, key: &str) -> Option<&'a str> {
    package
        .level
        .header
        .fields
        .iter()
        .find(|field| field.key == key)
        .map(|field| field.value.as_str())
}

fn configure_gameplay_kernel(kernel: &mut GameplayKernel, collision: &StaticLevelCollision) {
    for mode_kernel in [
        &mut kernel.ship.solids,
        &mut kernel.wave.solids,
        &mut kernel.ball.solids,
        &mut kernel.ufo.solids,
        &mut kernel.robot.solids,
        &mut kernel.spider.solids,
        &mut kernel.swing.solids,
    ] {
        *mode_kernel = collision.solids.clone();
    }
    for mode_kernel in [
        &mut kernel.ship.hazards,
        &mut kernel.wave.hazards,
        &mut kernel.ball.hazards,
        &mut kernel.ufo.hazards,
        &mut kernel.robot.hazards,
        &mut kernel.spider.hazards,
        &mut kernel.swing.hazards,
    ] {
        *mode_kernel = collision.hazards.clone();
    }
    kernel.cube.solids = collision.solids.clone();
    kernel.cube.hazards = collision.hazards.clone();
    kernel.cube.slopes = collision.slopes.clone();
    kernel.cube.pads = collision.pads.clone();
    kernel.cube.rings = collision.rings.clone();
    kernel.secondary_cube = kernel.cube.clone();
    kernel.spider.spider_pads = collision.spider_pads.clone();
    kernel.spider.spider_orbs = collision.spider_orbs.clone();
    kernel.secondary_ship = kernel.ship.clone();
    kernel.secondary_ball = kernel.ball.clone();
    kernel.secondary_ufo = kernel.ufo.clone();
    kernel.secondary_wave = kernel.wave.clone();
    kernel.secondary_robot = kernel.robot.clone();
    kernel.secondary_spider = kernel.spider.clone();
    kernel.secondary_swing = kernel.swing.clone();
    kernel.mode_portals = collision.mode_portals.clone();
    kernel.speed_portals = collision.speed_portals.clone();
    kernel.gravity_portals = collision.gravity_portals.clone();
    kernel.size_portals = collision.size_portals.clone();
    kernel.dash_stops = collision.dash_stops.clone();
    kernel.teleport_portals = collision.teleport_portals.clone();
    kernel.toggle_orbs = collision.toggle_orbs.clone();
    kernel.collectibles = collision.collectibles.clone();
    kernel.checkpoints = collision.checkpoints.clone();
    kernel.dual_portals = collision.dual_portals.clone();
    kernel.mirror_portals = collision.mirror_portals.clone();
    kernel.force_objects = collision.force_objects.clone();
    kernel.dynamic_bindings = collision.dynamic_bindings.clone();
}

fn start_mode(package: &LevelPackage) -> GameMode {
    match header_value(package, "kA2").and_then(|value| value.parse::<u8>().ok()) {
        Some(1) => GameMode::Ship,
        Some(2) => GameMode::Ball,
        Some(3) => GameMode::Ufo,
        Some(4) => GameMode::Wave,
        Some(5) => GameMode::Robot,
        Some(6) => GameMode::Spider,
        Some(7) => GameMode::Swing,
        _ => GameMode::Cube,
    }
}

fn platformer_mode(package: &LevelPackage) -> bool {
    header_value(package, "kA22")
        .is_some_and(|value| value == "1" || value.eq_ignore_ascii_case("true"))
}

fn start_speed(package: &LevelPackage) -> PlayerSpeed {
    match header_value(package, "kA4").and_then(|value| value.parse::<u8>().ok()) {
        Some(1) => PlayerSpeed::Slow,
        Some(2) => PlayerSpeed::Fast,
        Some(3) => PlayerSpeed::Faster,
        Some(4) => PlayerSpeed::Fastest,
        _ => PlayerSpeed::Normal,
    }
}



/// Outcome of a simulated rollout: (survived, ticks survived, final x).
type RolloutOutcome = (u8, u64, f64);

fn step_once(
    kernel: &mut GameplayKernel,
    state: &mut PlayerState,
    trigger_runtime: &mut TriggerRuntime,
    jump_held: bool,
) {
    kernel.step(
        state,
        InputState {
            jump_held,
            player2_jump_held: false,
            move_left_held: false,
            move_right_held: false,
        },
        1.0 / 240.0,
    );
    trigger_runtime.advance_with_player_input(state.x, state.y, 1.0 / 240.0, false, jump_held);
    kernel.sync_dynamic_collision(&trigger_runtime.scene, state.x, None);
}



/// Rollout comparison. In waypoint mode the score (which encodes ordered waypoint
/// progress) dominates everything — survival-time-first ordering is exactly the
/// route-blindness failure mode: a rollout that dies after crossing a waypoint must
/// beat one that survives longer on the wrong route.
fn outcome_better(cand: &RolloutOutcome, inc: &RolloutOutcome, wp_mode: bool) -> bool {
    if wp_mode {
        if (cand.2 - inc.2).abs() > 1e-6 {
            return cand.2 > inc.2;
        }
        if cand.0 != inc.0 {
            return cand.0 > inc.0;
        }
        return cand.1 > inc.1;
    }
    if cand.0 != inc.0 {
        return cand.0 > inc.0;
    }
    if cand.0 == 1 {
        return cand.2 > inc.2 + 1e-9;
    }
    if cand.1 != inc.1 {
        return cand.1 > inc.1;
    }
    cand.2 > inc.2 + 1e-9
}


fn kernel_sync_for_dump(collision: &mut StaticLevelCollision, trigger_runtime: &TriggerRuntime) {
    collision.solids.clear_dynamic();
    collision.hazards.clear_dynamic();
    gd_sim::apply_dynamic_collision(
        &collision.dynamic_bindings,
        &trigger_runtime.scene,
        &mut collision.solids,
        &mut collision.hazards,
    );
}

fn mpc_waypoints() -> &'static Vec<(f64, f64)> {
    use std::sync::OnceLock;
    static WP: OnceLock<Vec<(f64, f64)>> = OnceLock::new();
    WP.get_or_init(|| {
        std::env::var("GDRT_MPC_WP")
            .unwrap_or_default()
            .split(';')
            .filter_map(|pair| {
                let (x, y) = pair.split_once(',')?;
                Some((x.parse::<f64>().ok()?, y.parse::<f64>().ok()?))
            })
            .collect()
    })
}

fn wp_score(target: usize, best_dist: f64, x: f64, wps: &[(f64, f64)]) -> f64 {
    if wps.is_empty() {
        return x;
    }
    if target >= wps.len() {
        return target as f64 * 1e6 + x;
    }
    let d = if best_dist.is_finite() && best_dist < 1e30 { best_dist } else { 1e5 };
    target as f64 * 1e6 - d + x * 1e-3
}

/// Simulate `horizon` ticks from a clone of the given state. When `depth` is zero the input
/// is held constant at `first_action`; otherwise each rollout tick greedily chooses the input
/// with the better lower-depth rollout outcome — competent multi-input continuation, which a
/// constant-input rollout cannot represent.
fn greedy_rollout(
    kernel: &GameplayKernel,
    state: &PlayerState,
    trigger_runtime: &TriggerRuntime,
    first_action: bool,
    horizon: u64,
    depth: u32,
) -> RolloutOutcome {
    let mut kernel = kernel.clone();
    let mut state = state.clone();
    let mut trigger_runtime = trigger_runtime.clone();
    let mut held = first_action;
    let wps = mpc_waypoints();
    let mut target = 0usize;
    let mut best_dist = f64::MAX;
    for htick in 0..horizon {
        if depth > 0 && htick > 0 {
            let mut best: Option<RolloutOutcome> = None;
            let mut chosen = held;
            for action in [false, true] {
                let outcome = greedy_rollout(&kernel, &state, &trigger_runtime, action, horizon - htick, depth - 1);
                let better = match best {
                    None => true,
                    Some(b) => outcome_better(&outcome, &b, !wps.is_empty()),
                };
                if better {
                    best = Some(outcome);
                    chosen = action;
                }
            }
            held = chosen;
        }
        step_once(&mut kernel, &mut state, &mut trigger_runtime, held);
        if target < wps.len() {
            let (wx, wy) = wps[target];
            let d = ((state.x - wx).powi(2) + (state.y - wy).powi(2)).sqrt();
            if d < 45.0 {
                target += 1;
                best_dist = f64::MAX;
            } else if d < best_dist {
                best_dist = d;
            }
        }
        if state.dead {
            return (0, htick, wp_score(target, best_dist, state.x, wps));
        }
    }
    (1, horizon, wp_score(target, best_dist, state.x, wps))
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Command::Inspect { path } => {
            let package = LevelPackage::open(&path)
                .with_context(|| format!("failed to load {}", path.display()))?;
            let inspection = inspect_package(&package);
            println!("{}", serde_json::to_string_pretty(&inspection)?);
        }
        Command::Header { path } => {
            let package = LevelPackage::open(&path)
                .with_context(|| format!("failed to load {}", path.display()))?;
            for field in &package.level.header.fields {
                println!("{}={}", field.key, field.value);
            }
        }
        Command::Objects { path, limit } => {
            let package = LevelPackage::open(&path)
                .with_context(|| format!("failed to load {}", path.display()))?;
            for object in package.level.objects.iter().take(limit) {
                println!(
                    "#{} id={} x={} y={} props={}",
                    object.ordinal,
                    object.id().map_or_else(|| "?".into(), |id| id.to_string()),
                    object.get("2").unwrap_or("?"),
                    object.get("3").unwrap_or("?"),
                    object.properties.len()
                );
            }
            if package.level.objects.len() > limit {
                println!("... {} more", package.level.objects.len() - limit);
            }
        }
        Command::Simulate {
            path,
            ticks,
            hold,
            presses,
            trace,
        } => {
            let press_ticks: Vec<(u64, u64)> = presses
                .as_deref()
                .map(|value| {
                    value
                        .split(',')
                        .filter_map(|entry| {
                            let entry = entry.trim();
                            if let Some((tick, duration)) = entry.split_once(':') {
                                Some((tick.parse::<u64>().ok()?, duration.parse::<u64>().ok()?))
                            } else {
                                Some((entry.parse::<u64>().ok()?, 8))
                            }
                        })
                        .collect()
                })
                .unwrap_or_default();
            let package = LevelPackage::open(&path)
                .with_context(|| format!("failed to load {}", path.display()))?;
            let collision = StaticLevelCollision::from_level(&package.level);
            let stats = collision.stats.clone();
            let mut kernel = GameplayKernel::normal_speed();
            kernel.set_speed(start_speed(&package));
            kernel.set_platformer(platformer_mode(&package));
            configure_gameplay_kernel(&mut kernel, &collision);
            let mut state = PlayerState {
                y: 105.0,
                ..PlayerState::default()
            };
            kernel.set_start_mode(&mut state, start_mode(&package));
            state.mini = header_value(&package, "kA3") == Some("1");
            state.scale = if state.mini { 0.6 } else { 1.0 };
            state.upside_down = header_value(&package, "kA11") == Some("1");
            let mut trigger_runtime = TriggerRuntime::new(TriggerScene::from_level(&package.level));
            kernel.sync_dynamic_collision(&trigger_runtime.scene, state.x, None);
            let mut camera = gd_sim::CameraState::default();
            let follow_camera = FollowCamera::default();
            let mut samples = Vec::new();
            for tick in 1..=ticks {
                let tapped = press_ticks
                    .iter()
                    .any(|(press, duration)| tick >= *press && tick < press + duration);
                let jump_held = (hold && tick >= 2) || tapped;
                kernel.step(
                    &mut state,
                    InputState {
                        jump_held,
                        player2_jump_held: false,
                        move_left_held: false,
                        move_right_held: false,
                    },
                    1.0 / 240.0,
                );
                follow_camera.update(&state, &mut camera);
                trigger_runtime.advance_with_player_input(
                    state.x,
                    state.y,
                    1.0 / 240.0,
                    hold && tick == 2,
                    jump_held,
                );
                kernel.sync_dynamic_collision(&trigger_runtime.scene, state.x, None);
                samples.push(state.clone());
                if state.dead {
                    break;
                }
            }
            if let Some(trace) = trace {
                std::fs::write(&trace, serde_json::to_string_pretty(&samples)?)
                    .with_context(|| format!("failed to write {}", trace.display()))?;
            }
            let last = samples.last();
            let max_abs_y = samples.iter().map(|s| s.y.abs()).fold(0.0_f64, f64::max);
            println!(
                "{}",
                serde_json::to_string_pretty(&serde_json::json!({
                    "collision": stats,
                    "ticks_simulated": samples.len(),
                    "dead": state.dead,
                    "max_abs_y": max_abs_y,
                    "camera": camera,
                    "final": last,
                    "triggers": {
                        "active_tweens": trigger_runtime.active_tween_count(),
                        "pulses": trigger_runtime.pulses.len(),
                        "area_effects": trigger_runtime.areas.len(),
                        "camera_transform": {
                            "zoom": trigger_runtime.camera_transform.zoom,
                            "offset": trigger_runtime.camera_transform.offset,
                            "rotation_degrees": trigger_runtime.camera_transform.rotation_degrees
                        },
                        "active_objects": trigger_runtime.scene.objects.iter().filter(|object| object.active).count(),
                        "inactive_objects": trigger_runtime.scene.objects.iter().filter(|object| !object.active).count()
                    },
                    "warning": "trigger state now advances with gameplay, but dynamic trigger transforms are not yet coupled back into collision or live rendering; rotated/ceiling slope variants are not yet active"
                }))?
            );
        }
        Command::SimulateBatch { path, batch_file } => {
            let batch = std::fs::read_to_string(&batch_file)
                .with_context(|| format!("failed to read {}", batch_file.display()))?;
            let package = LevelPackage::open(&path)
                .with_context(|| format!("failed to load {}", path.display()))?;
            let collision = StaticLevelCollision::from_level(&package.level);
            let mut template = GameplayKernel::normal_speed();
            template.set_speed(start_speed(&package));
            template.set_platformer(platformer_mode(&package));
            configure_gameplay_kernel(&mut template, &collision);
            let mut start_state = PlayerState {
                y: 105.0,
                ..PlayerState::default()
            };
            template.set_start_mode(&mut start_state, start_mode(&package));
            start_state.mini = header_value(&package, "kA3") == Some("1");
            start_state.scale = if start_state.mini { 0.6 } else { 1.0 };
            start_state.upside_down = header_value(&package, "kA11") == Some("1");
            let template_scene = TriggerScene::from_level(&package.level);
            let mut out = String::new();
            // Prefix-checkpoint cache: batch lines in beam/fuzz workloads share long identical
            // press prefixes. Checkpointing (kernel, state, trigger runtime) clones at fixed tick
            // boundaries lets later lines resume from the deepest boundary whose pre-boundary
            // press events match exactly, instead of resimulating the shared prefix every time.
            const CHECKPOINT_STRIDE: u64 = 500;
            type CheckpointKey = (u64, u64);
            #[allow(clippy::type_complexity)]
            let mut checkpoints: std::collections::HashMap<
                CheckpointKey,
                (GameplayKernel, PlayerState, TriggerRuntime, f64),
            > = std::collections::HashMap::new();
            fn presses_hash(presses: &[(u64, u64)], boundary: u64) -> u64 {
                // FNV-1a over events starting at or before the boundary. Events starting exactly
                // at the boundary are included because they are already active during that tick.
                let mut events: Vec<(u64, u64)> = presses
                    .iter()
                    .copied()
                    .filter(|(press, _)| *press <= boundary)
                    .collect();
                events.sort_unstable();
                let mut hash = 0xcbf29ce484222325_u64;
                for (press, duration) in events {
                    for value in [press, duration] {
                        for byte in value.to_le_bytes() {
                            hash ^= u64::from(byte);
                            hash = hash.wrapping_mul(0x100000001b3);
                        }
                    }
                }
                hash
            }
            for line in batch.lines() {
                let mut parts = line.split('\t');
                let ticks_text = parts.next().unwrap_or("");
                let presses_text = parts.next().unwrap_or("");
                let trace_stride: u64 = parts
                    .next()
                    .and_then(|s| s.trim().parse().ok())
                    .unwrap_or(0);
                let ticks: u64 = ticks_text.trim().parse().unwrap_or(0);
                let press_ticks: Vec<(u64, u64)> = presses_text
                    .split(',')
                    .filter_map(|entry| {
                        let entry = entry.trim();
                        if entry.is_empty() {
                            return None;
                        }
                        if let Some((tick, duration)) = entry.split_once(':') {
                            Some((tick.parse::<u64>().ok()?, duration.parse::<u64>().ok()?))
                        } else {
                            Some((entry.parse::<u64>().ok()?, 8))
                        }
                    })
                    .collect();
                let mut resume_boundary = 0_u64;
                let mut resumed: Option<(GameplayKernel, PlayerState, TriggerRuntime, f64)> =
                    None;
                if ticks > CHECKPOINT_STRIDE {
                    let mut boundary = ticks / CHECKPOINT_STRIDE * CHECKPOINT_STRIDE;
                    while boundary >= CHECKPOINT_STRIDE {
                        let key = (boundary, presses_hash(&press_ticks, boundary));
                        if let Some(snapshot) = checkpoints.get(&key) {
                            resume_boundary = boundary;
                            resumed = Some(snapshot.clone());
                            break;
                        }
                        boundary -= CHECKPOINT_STRIDE;
                    }
                }
                let (mut kernel, mut state, mut trigger_runtime, mut max_abs_y) = match resumed {
                    Some(snapshot) => snapshot,
                    None => {
                        let mut kernel = template.clone();
                        let mut state = start_state.clone();
                        let trigger_runtime = TriggerRuntime::new(template_scene.clone());
                        kernel.sync_dynamic_collision(&trigger_runtime.scene, state.x, None);
                        (kernel, state, trigger_runtime, 0.0)
                    }
                };
                let mut last_tick = resume_boundary;
                let mut last_sync_x = f64::NEG_INFINITY;
                let mut trace: Vec<(u64, f64, f64)> = Vec::new();
                let mut next_checkpoint = resume_boundary + CHECKPOINT_STRIDE;
                for tick in (resume_boundary + 1)..=ticks {
                    let jump_held = press_ticks
                        .iter()
                        .any(|(press, duration)| tick >= *press && tick < press + duration);
                    kernel.step(
                        &mut state,
                        InputState {
                            jump_held,
                            player2_jump_held: false,
                            move_left_held: false,
                            move_right_held: false,
                        },
                        1.0 / 240.0,
                    );
                    trigger_runtime.advance_with_player_input(
                        state.x,
                        state.y,
                        1.0 / 240.0,
                        false,
                        jump_held,
                    );
                    // Dynamic collision geometry only changes when the scene is dirty
                    // (tween/area activity or a fresh trigger fire); otherwise entries
                    // are static and only the player-window fringe matters. Resyncing
                    // every 400 units keeps full coverage inside the +/-1000 window.
                    if trigger_runtime.scene_dirty() || (state.x - last_sync_x).abs() > 400.0 {
                        kernel.sync_dynamic_collision(&trigger_runtime.scene, state.x, None);
                        last_sync_x = state.x;
                    }
                    max_abs_y = max_abs_y.max(state.y.abs());
                    last_tick = tick;
                    if trace_stride > 0 && tick % trace_stride == 0 {
                        trace.push((tick, state.x, state.y));
                    }
                    if tick == next_checkpoint && !state.dead {
                        let key = (tick, presses_hash(&press_ticks, tick));
                        checkpoints.entry(key).or_insert_with(|| {
                            (kernel.clone(), state.clone(), trigger_runtime.clone(), max_abs_y)
                        });
                        next_checkpoint += CHECKPOINT_STRIDE;
                    }
                    if state.dead {
                        break;
                    }
                }
                let mut line_out = serde_json::json!({
                    "dead": state.dead,
                    "max_abs_y": max_abs_y,
                    "final": {
                        "x": state.x,
                        "y": state.y,
                        "tick": last_tick,
                        "mode": state.mode,
                        "on_ground": state.on_ground,
                        "upside_down": state.upside_down,
                    }
                });
                if trace_stride > 0 {
                    line_out["trace"] = serde_json::json!(trace);
                }
                out.push_str(&line_out.to_string());
                out.push('\n');
            }
            print!("{}", out);
        }
        Command::CollisionDump {
            path,
            x0,
            x1,
            at_tick,
            presses,
        } => {
            let package = LevelPackage::open(&path)
                .with_context(|| format!("failed to load {}", path.display()))?;
            let mut collision = StaticLevelCollision::from_level(&package.level);
            if let Some(target) = at_tick {
                let scene = TriggerScene::from_level(&package.level);
                let mut trigger_runtime = TriggerRuntime::new(scene);
                let press_ticks: Vec<(u64, u64)> = presses
                    .unwrap_or_default()
                    .split(',')
                    .filter_map(|entry| {
                        let entry = entry.trim();
                        if entry.is_empty() {
                            return None;
                        }
                        if let Some((tick, duration)) = entry.split_once(':') {
                            Some((tick.parse::<u64>().ok()?, duration.parse::<u64>().ok()?))
                        } else {
                            Some((entry.parse::<u64>().ok()?, 8))
                        }
                    })
                    .collect();
                let mut kernel = GameplayKernel::normal_speed();
                kernel.set_speed(start_speed(&package));
                configure_gameplay_kernel(&mut kernel, &collision);
                let mut state = PlayerState {
                    y: 105.0,
                    ..PlayerState::default()
                };
                kernel.set_start_mode(&mut state, start_mode(&package));
                for tick in 1..target {
                    let jump_held = press_ticks
                        .iter()
                        .any(|(press, duration)| tick >= *press && tick < press + duration);
                    kernel.step(
                        &mut state,
                        InputState {
                            jump_held,
                            player2_jump_held: false,
                            move_left_held: false,
                            move_right_held: false,
                        },
                        1.0 / 240.0,
                    );
                    trigger_runtime.advance_with_player_input(state.x, state.y, 1.0 / 240.0, false, jump_held);
                    if state.dead {
                        break;
                    }
                }
                kernel_sync_for_dump(&mut collision, &trigger_runtime);
            }
            let area = SolidBox {
                left: x0,
                right: x1,
                bottom: -1e5,
                top: 1e5,
                breakable: false,
                ice: false,
            };
            let solids: Vec<_> = collision
                .solids
                .overlapping(area)
                .iter()
                .map(|b| serde_json::json!({"l": b.left, "r": b.right, "b": b.bottom, "t": b.top}))
                .collect();
            let hazards: Vec<_> = collision
                .hazards
                .overlapping(area)
                .iter()
                .map(|h| {
                    let b = h.bounds();
                    serde_json::json!({"l": b.left, "r": b.right, "b": b.bottom, "t": b.top})
                })
                .collect();
            let slopes: Vec<_> = collision
                .slopes
                .overlapping(area)
                .iter()
                .map(|s| {
                    let b = &s.bounds;
                    serde_json::json!({"l": b.left, "r": b.right, "b": b.bottom, "t": b.top})
                })
                .collect();
            let dynamic: Vec<_> = collision
                .dynamic_bindings
                .iter()
                .filter(|d| d.x >= x0 - 60.0 && d.x <= x1 + 60.0)
                .map(|d| {
                    serde_json::json!({
                        "x": d.x, "y": d.level_y, "w": d.width, "h": d.height,
                        "shape": format!("{:?}", d.shape),
                    })
                })
                .collect();
            let pads: Vec<_> = collision
                .pads
                .iter()
                .filter(|p| p.collision.left <= x1 + 60.0 && p.collision.right >= x0 - 60.0)
                .map(|p| {
                    serde_json::json!({
                        "kind": format!("{:?}", p.kind),
                        "l": p.collision.left, "r": p.collision.right,
                        "b": p.collision.bottom, "t": p.collision.top,
                    })
                })
                .collect();
            println!(
                "{}",
                serde_json::json!({"solids": solids, "hazards": hazards, "slopes": slopes, "dynamic": dynamic, "pads": pads})
            );
        }
        Command::ArcScan {
            path,
            x0,
            x1,
            step,
            y,
            ticks,
            press_tick,
            hold,
        } => {
            let package = LevelPackage::open(&path)
                .with_context(|| format!("failed to load {}", path.display()))?;
            let collision = StaticLevelCollision::from_level(&package.level);
            let mut template = GameplayKernel::normal_speed();
            template.set_speed(start_speed(&package));
            template.set_platformer(platformer_mode(&package));
            configure_gameplay_kernel(&mut template, &collision);
            let template_scene = TriggerScene::from_level(&package.level);
            let mut out = String::new();
            let mut x = x0;
            while x <= x1 {
                let mut kernel = template.clone();
                let mut state = PlayerState {
                    x,
                    y,
                    on_ground: true,
                    ..PlayerState::default()
                };
                template.set_start_mode(&mut state, start_mode(&package));
                state.x = x;
                state.y = y;
                state.on_ground = true;
                state.mini = header_value(&package, "kA3") == Some("1");
                state.scale = if state.mini { 0.6 } else { 1.0 };
                let mut trigger_runtime = TriggerRuntime::new(template_scene.clone());
                kernel.sync_dynamic_collision(&trigger_runtime.scene, state.x, None);
                let mut landing = None;
                let mut death = None;
                let mut apex = state.y;
                for tick in 1..=ticks {
                    let jump_held = tick >= press_tick && tick < press_tick + hold;
                    kernel.step(
                        &mut state,
                        InputState {
                            jump_held,
                            player2_jump_held: false,
                            move_left_held: false,
                            move_right_held: false,
                        },
                        1.0 / 240.0,
                    );
                    trigger_runtime.advance_with_player_input(
                        state.x,
                        state.y,
                        1.0 / 240.0,
                        false,
                        jump_held,
                    );
                    kernel.sync_dynamic_collision(&trigger_runtime.scene, state.x, None);
                    apex = apex.max(state.y);
                    if state.dead {
                        death = Some((tick, state.x, state.y));
                        break;
                    }
                    if hold <= 12 && tick > press_tick + 4 && state.on_ground {
                        landing = Some((tick, state.x, state.y));
                        break;
                    }
                }
                out.push_str(&serde_json::json!({
                    "x0": x,
                    "apex": apex,
                    "landing": landing,
                    "death": death,
                    "final_x": state.x,
                    "final_y": state.y,
                    "final_tick": state.tick,
                }).to_string());
                out.push('\n');
                x += step;
            }
            print!("{}", out);
        }
        Command::MpcThread {
            path,
            ticks,
            presses,
            from_tick,
            horizon,
        } => {
            let package = LevelPackage::open(&path)
                .with_context(|| format!("failed to load {}", path.display()))?;
            let collision = StaticLevelCollision::from_level(&package.level);
            let mut template = GameplayKernel::normal_speed();
            template.set_speed(start_speed(&package));
            template.set_platformer(platformer_mode(&package));
            configure_gameplay_kernel(&mut template, &collision);
            let mut start_state = PlayerState {
                y: 105.0,
                ..PlayerState::default()
            };
            template.set_start_mode(&mut start_state, start_mode(&package));
            start_state.mini = header_value(&package, "kA3") == Some("1");
            start_state.scale = if start_state.mini { 0.6 } else { 1.0 };
            start_state.upside_down = header_value(&package, "kA11") == Some("1");
            let template_scene = TriggerScene::from_level(&package.level);
            let press_ticks: Vec<(u64, u64)> = presses
                .unwrap_or_default()
                .split(',')
                .filter_map(|entry| {
                    let entry = entry.trim();
                    if entry.is_empty() {
                        return None;
                    }
                    if let Some((tick, duration)) = entry.split_once(':') {
                        Some((tick.parse::<u64>().ok()?, duration.parse::<u64>().ok()?))
                    } else {
                        Some((entry.parse::<u64>().ok()?, 8))
                    }
                })
                .collect();
            let held_at = |presses: &[(u64, u64)], tick: u64| -> bool {
                presses
                    .iter()
                    .any(|(press, duration)| tick >= *press && tick < press + duration)
            };
            let mut kernel = template.clone();
            let mut state = start_state.clone();
            let mut trigger_runtime = TriggerRuntime::new(template_scene.clone());
            kernel.sync_dynamic_collision(&trigger_runtime.scene, state.x, None);
            // run the scripted prefix up to from_tick
            for tick in 1..from_tick {
                let jump_held = held_at(&press_ticks, tick);
                kernel.step(
                    &mut state,
                    InputState {
                        jump_held,
                        player2_jump_held: false,
                        move_left_held: false,
                        move_right_held: false,
                    },
                    1.0 / 240.0,
                );
                trigger_runtime.advance_with_player_input(
                    state.x,
                    state.y,
                    1.0 / 240.0,
                    false,
                    jump_held,
                );
                kernel.sync_dynamic_collision(&trigger_runtime.scene, state.x, None);
                if state.dead {
                    break;
                }
            }
            // greedy per-tick control from here on
            let mut generated: Vec<(u64, u64)> = Vec::new();
            let mut current_held = false;
            let mut hold_start = 0_u64;
            let mut steps = 0_u64;
            for tick in from_tick..=ticks {
                if state.dead {
                    break;
                }
                // evaluate both input choices over the horizon using recursive greedy
                // continuation: rollouts re-decide input per tick, so multi-jump sequences
                // are representable (constant-input continuation cannot thread spike fields)
                let depth: u32 = std::env::var("GDRT_MPC_DEPTH")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(1);
                let mut best: Option<(bool, u8, u64, f64)> = None;
                let mut evals_debug: Vec<(bool, u8, u64, f64)> = Vec::new();
                for action in [false, true] {
                    let (survived, survived_ticks, x) =
                        greedy_rollout(&kernel, &state, &trigger_runtime, action, horizon, depth);
                    let outcome = (action, survived, survived_ticks, x);
                    let better = match &best {
                        None => true,
                        Some((_, s_b, t_b, x_b)) => {
                            let wp_mode = !mpc_waypoints().is_empty();
                            outcome_better(
                                &(outcome.1, outcome.2, outcome.3),
                                &(*s_b, *t_b, *x_b),
                                wp_mode,
                            )
                        }
                    };
                    if better {
                        best = Some(outcome);
                    }
                    evals_debug.push(outcome);
                }
                let mut chosen = best.map(|(action, _, _, _)| action).unwrap_or(false);
                // tie-break toward fewer input transitions: if both survive and progress
                // is effectively equal, keep the current input state

                if chosen != current_held {
                    if current_held {
                        generated.push((hold_start, tick - hold_start));
                    } else {
                        hold_start = tick;
                    }
                    current_held = chosen;
                }
                if std::env::var("GDRT_MPC_DEBUG").is_ok() {
                    eprintln!(
                        "mpc t{} x{:.1} y{:.1} held{} chosen{} evals={:?}",
                        tick, state.x, state.y, current_held, chosen, evals_debug
                    );
                }
                kernel.step(
                    &mut state,
                    InputState {
                        jump_held: chosen,
                        player2_jump_held: false,
                        move_left_held: false,
                        move_right_held: false,
                    },
                    1.0 / 240.0,
                );
                trigger_runtime.advance_with_player_input(
                    state.x,
                    state.y,
                    1.0 / 240.0,
                    false,
                    chosen,
                );
                kernel.sync_dynamic_collision(&trigger_runtime.scene, state.x, None);
                steps = tick;
                let _ = chosen;
            }
            if current_held {
                generated.push((hold_start, steps + 1 - hold_start));
            }
            let mut all: Vec<(u64, u64)> = press_ticks
                .iter()
                .copied()
                .filter(|(press, _)| *press < from_tick)
                .collect();
            all.extend(generated.iter().copied());
            all.sort_unstable();
            println!(
                "{}",
                serde_json::json!({
                    "dead": state.dead,
                    "final": {
                        "x": state.x,
                        "y": state.y,
                        "tick": steps,
                        "mode": state.mode,
                    },
                    "presses": all
                        .iter()
                        .map(|(press, duration)| format!("{press}:{duration}"))
                        .collect::<Vec<_>>()
                        .join(","),
                })
            );
        }
        Command::Bench {
            path,
            ticks,
            parse_iterations,
            runtime,
        } => {
            let started = std::time::Instant::now();
            let mut package = None;
            for _ in 0..parse_iterations {
                package = Some(
                    LevelPackage::open(&path)
                        .with_context(|| format!("failed to load {}", path.display()))?,
                );
            }
            let parse_elapsed = started.elapsed();
            let package = package.expect("parse iterations must be nonzero");
            let collision = StaticLevelCollision::from_level(&package.level);
            let mut kernel = GameplayKernel::normal_speed();
            kernel.set_speed(start_speed(&package));
            kernel.set_platformer(platformer_mode(&package));
            configure_gameplay_kernel(&mut kernel, &collision);
            let mut state = PlayerState {
                y: 105.0,
                ..PlayerState::default()
            };
            kernel.set_start_mode(&mut state, start_mode(&package));
            let initial_state = state.clone();
            let simulation_started = std::time::Instant::now();
            let mut resets = 0_u64;
            let mut simulated_ticks = 0_u64;
            let input = InputState {
                jump_held: false,
                player2_jump_held: false,
                move_left_held: false,
                move_right_held: false,
            };
            let mut runtime_state = None;
            if runtime {
                let scene = TriggerScene::from_level(&package.level);
                let mut level_runtime = LevelRuntime::new(
                    state.clone(),
                    kernel.clone(),
                    TriggerRuntime::new(scene),
                );
                while simulated_ticks < ticks {
                    level_runtime.step(input, 1.0 / 240.0);
                    simulated_ticks += 1;
                }
                state = level_runtime.player;
                runtime_state = Some(serde_json::json!({
                    "completed": level_runtime.completed,
                    "active_tweens": level_runtime.trigger_runtime.active_tween_count(),
                    "active_tween_targets": level_runtime.trigger_runtime.active_tween_target_count(),
                    "collision_candidates": level_runtime.trigger_runtime.collision_candidate_ordinals().map_or(usize::MAX, |set| set.len()),
                    "dynamic_bindings": level_runtime.kernel.dynamic_bindings.len(),
                    "dynamic_solids": level_runtime.kernel.cube.solids.dynamic_len(),
                    "dynamic_hazards": level_runtime.kernel.cube.hazards.dynamic_len(),
                    "camera_x": level_runtime.camera.x,
                    "camera_y": level_runtime.camera.y,
                }));
            } else {
                while simulated_ticks < ticks {
                    kernel.step(&mut state, input, 1.0 / 240.0);
                    simulated_ticks += 1;
                    if state.dead {
                        state = initial_state.clone();
                        resets += 1;
                    }
                }
            }
            let simulation_elapsed = simulation_started.elapsed();
            println!(
                "{}",
                serde_json::to_string_pretty(&serde_json::json!({
                    "path": path,
                    "objects": package.level.objects.len(),
                    "parse_iterations": parse_iterations,
                    "parse_total_ms": parse_elapsed.as_secs_f64() * 1000.0,
                    "parse_average_ms": parse_elapsed.as_secs_f64() * 1000.0 / parse_iterations as f64,
                    "requested_ticks": ticks,
                    "simulated_ticks": simulated_ticks,
                    "runtime_orchestration": runtime,
                    "runtime_state": runtime_state,
                    "death_resets": resets,
                    "simulation_ms": simulation_elapsed.as_secs_f64() * 1000.0,
                    "nanoseconds_per_tick": simulation_elapsed.as_nanos() as f64 / simulated_ticks as f64,
                    "ticks_per_second": simulated_ticks as f64 / simulation_elapsed.as_secs_f64(),
                    "final_state": {
                        "x": state.x,
                        "y": state.y,
                        "dead": state.dead,
                        "mode": state.mode,
                        "mirrored": kernel.mirrored,
                    }
                }))?
            );
        }
        Command::RenderLevel {
            path,
            assets,
            objects,
            output,
            width,
            height,
            ticks,
            hold,
            camera_x,
            camera_y,
            presses,
        } => render_level_command(RenderLevelRequest {
                path,
                assets,
                objects,
                output,
                width,
                height,
                ticks,
                hold,
                camera_x,
                camera_y,
                presses,
            })?,
        Command::Play {
            path,
            assets,
            objects,
        } => play_command(PlayRequest {
            path,
            assets,
            objects,
        })?,
        Command::RenderProbe {
            output,
            width,
            height,
        } => {
            let mut renderer = gd_render::HeadlessRenderer::new(width, height)?;
            renderer.capture_png([0.02, 0.03, 0.08, 1.0], &output)?;
            println!("wrote {} ({})", output.display(), renderer.adapter_report());
        }
    }
    Ok(())
}
