//! The viewer. It only reads the world, so a seed plays out as it does in `alf run`.

mod app;
mod charts;
mod colors;
mod families;
mod grid;
mod inspector;
mod network_view;
mod playback;
mod settings;

use alf_core::{Config, RunFile};
use app::{App, Source};
use clap::Parser;
use eframe::egui;
use std::error::Error;
use std::fs;
use std::path::PathBuf;

#[derive(Parser)]
#[command(about = "Watch evolving creatures")]
struct Args {
    /// A run.json written by `alf run`
    run: Option<PathBuf>,
    #[arg(long, default_value_t = 1, conflicts_with = "run")]
    seed: u64,
    /// JSON configuration; fields left out keep their defaults
    #[arg(long, conflicts_with = "run")]
    config: Option<PathBuf>,
    /// Go to this tick before showing anything
    #[arg(long)]
    tick: Option<u64>,
}

fn main() -> Result<(), Box<dyn Error>> {
    let args = Args::parse();
    let read = |path: &PathBuf| fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()));
    let source = if let Some(path) = &args.run {
        let run: RunFile = serde_json::from_str(&read(path)?)?;
        let commit = run.commit.as_deref().map_or("an unknown commit", |c| c.get(..7).unwrap_or(c));
        let changes = if run.uncommitted_changes { " with uncommitted changes" } else { "" };
        let origin = format!("{}, recorded at {commit}{changes}", path.display());
        Source { config: run.config, seed: run.seed, origin: Some(origin) }
    } else {
        let config = match &args.config {
            Some(path) => serde_json::from_str(&read(path)?)?,
            None => Config::default(),
        };
        Source { config, seed: args.seed, origin: None }
    };
    source.config.validate()?;

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 900.0])
            .with_min_inner_size([900.0, 600.0]),
        ..Default::default()
    };
    eframe::run_native("alf", options, Box::new(move |cc| Ok(Box::new(App::new(cc, source, args.tick)))))?;
    Ok(())
}
