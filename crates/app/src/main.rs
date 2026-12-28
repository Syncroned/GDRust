use std::path::PathBuf;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use gd_level::{LevelPackage, inspect_package};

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
