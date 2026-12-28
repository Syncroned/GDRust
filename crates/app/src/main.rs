use std::path::PathBuf;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use gd_level::{LevelPackage, inspect_package};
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
                    "warning": "only unrotated solid/hazard hitboxes and mode/speed portals are currently imported; triggers, slopes, circular hazards and moving objects are not yet active"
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
