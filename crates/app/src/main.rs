use std::path::PathBuf;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use gd_level::{LevelPackage, inspect_package};
use gd_render::assets::{SpriteLibrary, load_object_visuals};
use gd_render::sprites::SpriteInstance;
use gd_render::{CameraStateLike, HeadlessRenderer};
use gd_sim::{
    GameMode, GameplayKernel, InputState, PhysicsKernel, PlayerSpeed, PlayerState,
    StaticLevelCollision,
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
        #[arg(long)]
        trace: Option<PathBuf>,
    },
    /// Measure deterministic simulation throughput on a level.
    Bench {
        path: PathBuf,
        #[arg(long, default_value_t = 100_000)]
        ticks: u64,
        #[arg(long, default_value_t = 5)]
        parse_iterations: usize,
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

fn header_value<'a>(package: &'a LevelPackage, key: &str) -> Option<&'a str> {
    package
        .level
        .header
        .fields
        .iter()
        .find(|field| field.key == key)
        .map(|field| field.value.as_str())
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

fn start_speed(package: &LevelPackage) -> PlayerSpeed {
    match header_value(package, "kA4").and_then(|value| value.parse::<u8>().ok()) {
        Some(1) => PlayerSpeed::Slow,
        Some(2) => PlayerSpeed::Fast,
        Some(3) => PlayerSpeed::Faster,
        Some(4) => PlayerSpeed::Fastest,
        _ => PlayerSpeed::Normal,
    }
}

fn level_color_channels(package: &LevelPackage) -> std::collections::HashMap<i32, [f32; 4]> {
    let mut channels = std::collections::HashMap::new();
    let Some(encoded) = package
        .level
        .header
        .fields
        .iter()
        .find(|field| field.key == "kS38")
        .map(|field| field.value.as_str())
    else {
        return channels;
    };
    for entry in encoded.split('|').filter(|entry| !entry.is_empty()) {
        let mut red = 255.0f32;
        let mut green = 255.0f32;
        let mut blue = 255.0f32;
        let mut alpha = 1.0f32;
        let mut channel = None;
        let parts: Vec<&str> = entry.split('_').collect();
        for [key, value] in parts.as_chunks::<2>().0 {
            match *key {
                "1" => red = value.parse().unwrap_or(red),
                "2" => green = value.parse().unwrap_or(green),
                "3" => blue = value.parse().unwrap_or(blue),
                "6" => channel = value.parse().ok(),
                "7" => alpha = value.parse().unwrap_or(alpha),
                _ => {}
            }
        }
        if let Some(channel) = channel {
            channels.insert(channel, [red / 255.0, green / 255.0, blue / 255.0, alpha]);
        }
    }
    channels
}

fn object_channel(object: &gd_level::LevelObject, key: &str, fallback: i32) -> i32 {
    object
        .get(key)
        .and_then(|value| value.parse::<i32>().ok())
        .unwrap_or(fallback)
}

fn part_tint(
    role: &str,
    primary: i32,
    secondary: i32,
    channels: &std::collections::HashMap<i32, [f32; 4]>,
) -> [f32; 4] {
    if role == "black" {
        return [0.0, 0.0, 0.0, 1.0];
    }
    let channel = if role == "detail" && secondary >= 0 {
        secondary
    } else {
        primary
    };
    channels
        .get(&channel)
        .copied()
        .unwrap_or([1.0, 1.0, 1.0, 1.0])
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
            trace,
        } => {
            let package = LevelPackage::open(&path)
                .with_context(|| format!("failed to load {}", path.display()))?;
            let collision = StaticLevelCollision::from_level(&package.level);
            let stats = collision.stats.clone();
            let mut kernel = GameplayKernel::normal_speed();
            kernel.set_speed(start_speed(&package));
            kernel.cube.solids = collision.solids.clone();
            kernel.cube.hazards = collision.hazards.clone();
            kernel.cube.slopes = collision.slopes.clone();
            kernel.mode_portals = collision.mode_portals;
            kernel.speed_portals = collision.speed_portals;
            kernel.cube.pads = collision.pads;
            kernel.cube.rings = collision.rings;
            kernel.ship.solids = collision.solids.clone();
            kernel.ship.hazards = collision.hazards.clone();
            kernel.wave.solids = collision.solids.clone();
            kernel.wave.hazards = collision.hazards.clone();
            kernel.ball.solids = collision.solids.clone();
            kernel.ball.hazards = collision.hazards.clone();
            kernel.ufo.solids = collision.solids.clone();
            kernel.ufo.hazards = collision.hazards.clone();
            kernel.robot.solids = collision.solids.clone();
            kernel.robot.hazards = collision.hazards.clone();
            kernel.spider.solids = collision.solids.clone();
            kernel.spider.hazards = collision.hazards.clone();
            kernel.spider.spider_pads = collision.spider_pads.clone();
            kernel.spider.spider_orbs = collision.spider_orbs.clone();
            kernel.spider.spider_pads = collision.spider_pads.clone();
            kernel.spider.spider_orbs = collision.spider_orbs.clone();
            kernel.swing.solids = collision.solids.clone();
            kernel.swing.hazards = collision.hazards.clone();
            kernel.gravity_portals = collision.gravity_portals;
            kernel.size_portals = collision.size_portals;
            kernel.dash_stops = collision.dash_stops;
            kernel.teleport_portals = collision.teleport_portals;
            let mut state = PlayerState {
                y: 105.0,
                ..PlayerState::default()
            };
            kernel.set_start_mode(&mut state, start_mode(&package));
            state.mini = header_value(&package, "kA3") == Some("1");
            state.scale = if state.mini { 0.6 } else { 1.0 };
            state.upside_down = header_value(&package, "kA11") == Some("1");
            let mut samples = Vec::new();
            for tick in 1..=ticks {
                kernel.step(
                    &mut state,
                    InputState {
                        jump_held: hold && tick >= 2,
                        player2_jump_held: false,
                    },
                    1.0 / 240.0,
                );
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
            println!(
                "{}",
                serde_json::to_string_pretty(&serde_json::json!({
                    "collision": stats,
                    "ticks_simulated": samples.len(),
                    "dead": state.dead,
                    "final": last,
                    "warning": "only supported solid/hazard hitboxes, portals, pads/rings and spider interaction objects are currently imported; triggers, moving objects and rotated/ceiling slope variants are not yet active"
                }))?
            );
        }
        Command::Bench {
            path,
            ticks,
            parse_iterations,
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
            kernel.cube.solids = collision.solids.clone();
            kernel.cube.hazards = collision.hazards.clone();
            kernel.cube.slopes = collision.slopes.clone();
            kernel.mode_portals = collision.mode_portals;
            kernel.speed_portals = collision.speed_portals;
            kernel.cube.pads = collision.pads;
            kernel.cube.rings = collision.rings;
            kernel.wave.solids = collision.solids.clone();
            kernel.wave.hazards = collision.hazards.clone();
            kernel.ball.solids = collision.solids.clone();
            kernel.ball.hazards = collision.hazards.clone();
            kernel.ufo.solids = collision.solids.clone();
            kernel.ufo.hazards = collision.hazards.clone();
            kernel.robot.solids = collision.solids.clone();
            kernel.robot.hazards = collision.hazards.clone();
            kernel.spider.solids = collision.solids.clone();
            kernel.spider.hazards = collision.hazards.clone();
            kernel.swing.solids = collision.solids.clone();
            kernel.swing.hazards = collision.hazards.clone();
            kernel.ship.solids = collision.solids;
            kernel.ship.hazards = collision.hazards;
            kernel.gravity_portals = collision.gravity_portals;
            kernel.size_portals = collision.size_portals;
            kernel.dash_stops = collision.dash_stops;
            kernel.teleport_portals = collision.teleport_portals;
            let mut state = PlayerState {
                y: 105.0,
                ..PlayerState::default()
            };
            kernel.set_start_mode(&mut state, start_mode(&package));
            let initial_state = state.clone();
            let simulation_started = std::time::Instant::now();
            let mut resets = 0_u64;
            let mut simulated_ticks = 0_u64;
            while simulated_ticks < ticks {
                kernel.step(
                    &mut state,
                    InputState {
                        jump_held: false,
                        player2_jump_held: false,
                    },
                    1.0 / 240.0,
                );
                simulated_ticks += 1;
                if state.dead {
                    state = initial_state.clone();
                    resets += 1;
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
                    "death_resets": resets,
                    "simulation_ms": simulation_elapsed.as_secs_f64() * 1000.0,
                    "nanoseconds_per_tick": simulation_elapsed.as_nanos() as f64 / simulated_ticks as f64,
                    "ticks_per_second": simulated_ticks as f64 / simulation_elapsed.as_secs_f64(),
                    "final_state": {
                        "x": state.x,
                        "y": state.y,
                        "dead": state.dead,
                        "mode": state.mode,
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
        } => {
            let package = LevelPackage::open(&path)
                .with_context(|| format!("failed to load {}", path.display()))?;
            let visuals = load_object_visuals(&objects)
                .with_context(|| format!("failed to load {}", objects.display()))?;
            let library = SpriteLibrary::load_hd(&assets)
                .with_context(|| format!("failed to load sprite sheets in {}", assets.display()))?;
            let mut renderer = HeadlessRenderer::new(width, height)?;
            let mut texture_cache = std::collections::HashMap::new();
            let mut instances = Vec::new();
            let mut missing_textures = std::collections::BTreeSet::new();
            let color_channels = level_color_channels(&package);
            let mut render_objects = Vec::new();
            for object in &package.level.objects {
                let Some(id) = object.id() else { continue };
                let Some(visual) = visuals.get(&(id as u32)) else {
                    continue;
                };
                let parse_i32 = |key: &str, fallback: i32| {
                    object
                        .get(key)
                        .and_then(|value| value.parse::<i32>().ok())
                        .unwrap_or(fallback)
                };
                render_objects.push((
                    object,
                    visual,
                    parse_i32("24", visual.default_z_layer),
                    parse_i32("25", visual.default_z_order),
                ));
            }
            render_objects
                .sort_by_key(|(object, _, layer, order)| (*layer, *order, object.ordinal));
            for (object, visual, _, _) in render_objects {
                let (Some(x), Some(level_y)) = (object.x(), object.y()) else {
                    continue;
                };
                let uniform_scale = object
                    .get("32")
                    .and_then(|value| value.parse::<f32>().ok())
                    .unwrap_or(1.0);
                let object_scale_x = object
                    .get("128")
                    .and_then(|value| value.parse::<f32>().ok())
                    .unwrap_or(1.0)
                    * uniform_scale;
                let object_scale_y = object
                    .get("129")
                    .and_then(|value| value.parse::<f32>().ok())
                    .unwrap_or(1.0)
                    * uniform_scale;
                let object_alpha = object
                    .get("35")
                    .and_then(|value| value.parse::<f32>().ok())
                    .unwrap_or(1.0);
                let object_rotation = object
                    .get("6")
                    .and_then(|value| value.parse::<f32>().ok())
                    .unwrap_or(0.0);
                let object_flip_x = object.get("4") == Some("1");
                let object_flip_y = object.get("5") == Some("1");
                let primary_channel = object_channel(object, "21", visual.default_primary_channel);
                let secondary_channel =
                    object_channel(object, "22", visual.default_secondary_channel);
                for part in &visual.sprites {
                    let texture = *texture_cache
                        .entry(part.texture_name.clone())
                        .or_insert_with(|| {
                            library
                                .frame(&part.texture_name)
                                .map(|frame| renderer.upload_sprite(frame))
                        });
                    let Some(texture) = texture else {
                        missing_textures.insert(part.texture_name.clone());
                        continue;
                    };
                    let local_center_x = (part.x + part.w * 0.5) * object_scale_x;
                    let local_center_y = (part.y + part.h * 0.5) * object_scale_y;
                    let local_angle = -object_rotation.to_radians();
                    let (sin, cos) = local_angle.sin_cos();
                    let rotated_center_x = local_center_x * cos - local_center_y * sin;
                    let rotated_center_y = local_center_x * sin + local_center_y * cos;
                    instances.push(SpriteInstance {
                        texture,
                        center_x: x + rotated_center_x,
                        center_y: level_y + 90.0 + rotated_center_y,
                        width: part.w * object_scale_x.abs() * part.sx.abs(),
                        height: part.h * object_scale_y.abs() * part.sy.abs(),
                        rotation_degrees: object_rotation + part.rot,
                        flip_x: object_flip_x ^ part.flip_x,
                        flip_y: object_flip_y ^ part.flip_y,
                        tint: {
                            let mut tint = part_tint(
                                &part.role,
                                primary_channel,
                                secondary_channel,
                                &color_channels,
                            );
                            tint[3] *= object_alpha;
                            tint
                        },
                        additive: part.role == "glow",
                    });
                }
            }
            let white_pixel = image::RgbaImage::from_pixel(1, 1, image::Rgba([255, 255, 255, 255]));
            let ground_texture = renderer.upload_sprite(&white_pixel);
            instances.insert(
                0,
                SpriteInstance {
                    texture: ground_texture,
                    center_x: 74.8,
                    center_y: 45.0,
                    width: 569.6,
                    height: 90.0,
                    rotation_degrees: 0.0,
                    flip_x: false,
                    flip_y: false,
                    tint: color_channels
                        .get(&1001)
                        .copied()
                        .unwrap_or([0.0, 0.4, 1.0, 1.0]),
                    additive: false,
                },
            );
            if let Some(player_frame) = library.frame("player_01_001.png") {
                let player_texture = renderer.upload_sprite(player_frame);
                instances.push(SpriteInstance {
                    texture: player_texture,
                    center_x: 0.0,
                    center_y: 105.0,
                    width: 30.0,
                    height: 30.0,
                    rotation_degrees: 0.0,
                    flip_x: false,
                    flip_y: false,
                    tint: [1.0, 1.0, 1.0, 1.0],
                    additive: false,
                });
            }
            renderer.draw_sprites(
                &instances,
                CameraStateLike {
                    x: -210.0,
                    y: 35.0,
                    zoom: 1.0,
                },
                {
                    let color = color_channels
                        .get(&1000)
                        .copied()
                        .unwrap_or([0.02, 0.03, 0.08, 1.0]);
                    [
                        f64::from(color[0]),
                        f64::from(color[1]),
                        f64::from(color[2]),
                        1.0,
                    ]
                },
            )?;
            renderer.readback()?.save(&output)?;
            println!(
                "{}",
                serde_json::to_string_pretty(&serde_json::json!({
                    "output": output,
                    "objects": package.level.objects.len(),
                    "sprite_instances": instances.len(),
                    "library_frames": library.len(),
                    "missing_textures": missing_textures,
                    "warning": "initial sprite compositor: glow blending, exact color-channel inheritance, child-object hierarchies and camera effects are incomplete"
                }))?
            );
        }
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
