use std::path::PathBuf;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use gd_level::{LevelPackage, inspect_package};
use gd_render::assets::{SpriteLibrary, load_object_visuals};
use gd_render::sprites::SpriteInstance;
use gd_render::{CameraStateLike, HeadlessRenderer};
use gd_sim::{GameplayKernel, InputState, PhysicsKernel, PlayerState, StaticLevelCollision};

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

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Command::Inspect { path } => {
            let package = LevelPackage::open(&path)
                .with_context(|| format!("failed to load {}", path.display()))?;
            let inspection = inspect_package(&package);
            println!("{}", serde_json::to_string_pretty(&inspection)?);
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
            kernel.cube.solids = collision.solids;
            kernel.cube.hazards = collision.hazards;
            kernel.mode_portals = collision.mode_portals;
            kernel.speed_portals = collision.speed_portals;
            kernel.cube.pads = collision.pads;
            kernel.cube.rings = collision.rings;
            kernel.gravity_portals = collision.gravity_portals;
            let mut state = PlayerState {
                y: 105.0,
                ..PlayerState::default()
            };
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
                    "warning": "only unrotated solid/hazard hitboxes and mode/speed portals and jump pads/rings are currently imported; triggers, slopes, circular hazards and moving objects are not yet active"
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
            for object in &package.level.objects {
                let (Some(id), Some(x), Some(level_y)) = (object.id(), object.x(), object.y())
                else {
                    continue;
                };
                let Some(visual) = visuals.get(&(id as u32)) else {
                    continue;
                };
                let object_scale_x = object
                    .get("128")
                    .and_then(|value| value.parse::<f32>().ok())
                    .unwrap_or(1.0);
                let object_scale_y = object
                    .get("129")
                    .and_then(|value| value.parse::<f32>().ok())
                    .unwrap_or(1.0);
                let object_rotation = object
                    .get("6")
                    .and_then(|value| value.parse::<f32>().ok())
                    .unwrap_or(0.0);
                let object_flip_x = object.get("4") == Some("1");
                let object_flip_y = object.get("5") == Some("1");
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
                    instances.push(SpriteInstance {
                        texture,
                        center_x: x + local_center_x,
                        center_y: level_y + 90.0 + local_center_y,
                        width: part.w * object_scale_x.abs() * part.sx.abs(),
                        height: part.h * object_scale_y.abs() * part.sy.abs(),
                        rotation_degrees: object_rotation + part.rot,
                        flip_x: object_flip_x ^ part.flip_x,
                        flip_y: object_flip_y ^ part.flip_y,
                    });
                }
            }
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
                });
            }
            renderer.draw_sprites(
                &instances,
                CameraStateLike {
                    x: -210.0,
                    y: 35.0,
                    zoom: 1.0,
                },
                [0.02, 0.03, 0.08, 1.0],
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
                    "warning": "initial sprite compositor: colors, glow blending, z ordering, children, rotated-origin composition and camera effects are incomplete"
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
