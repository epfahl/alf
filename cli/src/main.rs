//! Runs the simulation without a display. See "Commands of `cli`" in `ARCHITECTURE.md`.

mod compare;
mod run;
mod sweep;

use alf_core::Config;
use clap::{Parser, Subcommand};
use std::error::Error;
use std::fs::{self, File};
use std::io::BufReader;
use std::path::{Path, PathBuf};

pub type Result<T> = std::result::Result<T, Box<dyn Error + Send + Sync>>;

#[derive(Parser)]
#[command(about = "Evolving creatures, without a display")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Run one world and record everything
    Run(run::Args),
    /// Run many seeds and print one line for each: do populations persist?
    Sweep(sweep::Args),
    /// Compare evolved and random creatures in fresh worlds: do they live longer?
    Compare(compare::Args),
    /// Print the default configuration
    Config,
}

fn main() -> Result<()> {
    match Cli::parse().command {
        Command::Run(args) => run::main(args),
        Command::Sweep(args) => sweep::main(args),
        Command::Compare(args) => compare::main(args),
        Command::Config => {
            println!("{}", serde_json::to_string_pretty(&Config::default())?);
            Ok(())
        }
    }
}

/// Reads a configuration; fields it leaves out keep their defaults.
fn load_config(path: Option<&Path>) -> Result<Config> {
    let config: Config = match path {
        Some(path) => read_json(path)?,
        None => Config::default(),
    };
    config.validate()?;
    Ok(config)
}

fn read_json<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T> {
    let file = File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    serde_json::from_reader(BufReader::new(file)).map_err(|e| format!("{}: {e}", path.display()).into())
}

/// Creates `runs/<name>`, refusing to reuse a folder that exists.
fn create_run_folder(name: &str) -> Result<PathBuf> {
    fs::create_dir_all("runs")?;
    let folder = Path::new("runs").join(name);
    fs::create_dir(&folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    Ok(folder)
}
