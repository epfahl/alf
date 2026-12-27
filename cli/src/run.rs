use crate::{Result, create_run_folder, load_config, read_json};
use alf_core::{Action, Config, Creature, Sense, World};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(clap::Args)]
pub struct Args {
    #[arg(long, default_value_t = 1)]
    seed: u64,
    #[arg(long, default_value_t = 10_000)]
    ticks: u64,
    /// JSON configuration; fields left out keep their defaults
    #[arg(long)]
    config: Option<PathBuf>,
    /// Repeat an earlier run from its run.json
    #[arg(long, conflicts_with_all = ["seed", "ticks", "config"])]
    repeat: Option<PathBuf>,
    /// Folder name under runs/
    #[arg(long)]
    name: String,
    /// Ticks between measurements of sampled networks
    #[arg(long, default_value_t = 1000, value_parser = clap::value_parser!(u64).range(1..))]
    sample_every: u64,
    /// Networks measured each time
    #[arg(long, default_value_t = 20)]
    sample_size: usize,
}

/// Everything needed to repeat a run.
#[derive(Serialize, Deserialize)]
struct RunFile {
    seed: u64,
    ticks: u64,
    /// The code that ran it, if known.
    commit: Option<String>,
    /// True if the code differed from that commit, so the run may not be repeatable.
    uncommitted_changes: bool,
    config: Config,
}

pub fn main(args: Args) -> Result<()> {
    let commit = git(&["rev-parse", "HEAD"]);
    let uncommitted_changes = git(&["status", "--porcelain"]).is_none_or(|s| !s.is_empty());
    let (seed, ticks, config) = match &args.repeat {
        Some(path) => {
            let old: RunFile = read_json(path)?;
            old.config.validate()?;
            if old.commit != commit || old.uncommitted_changes || uncommitted_changes {
                eprintln!(
                    "warning: the code may differ from the original run (commit {})",
                    old.commit.as_deref().unwrap_or("unknown")
                );
            }
            (old.seed, old.ticks, old.config)
        }
        None => (args.seed, args.ticks, load_config(args.config.as_deref())?),
    };

    let folder = create_run_folder(&args.name)?;
    let run = RunFile { seed, ticks, commit, uncommitted_changes, config };
    serde_json::to_writer_pretty(File::create(folder.join("run.json"))?, &run)?;
    let mut tick_lines = Lines::create(&folder.join("ticks.jsonl"))?;
    let mut creature_lines = Lines::create(&folder.join("creatures.jsonl"))?;
    let mut network_lines = Lines::create(&folder.join("networks.jsonl"))?;

    let mut world = World::new(run.config, seed);
    tick_lines.write(world.stats())?;
    loop {
        if world.tick().is_multiple_of(args.sample_every) {
            for creature in evenly_spaced(world.creatures(), args.sample_size) {
                network_lines.write(&NetworkLine::new(world.tick(), creature))?;
            }
        }
        if world.tick() == ticks || world.creatures().is_empty() {
            break;
        }
        world.step();
        tick_lines.write(world.stats())?;
        for record in world.take_ended() {
            creature_lines.write(&record)?;
        }
    }
    for record in world.living_records() {
        creature_lines.write(&record)?;
    }
    for lines in [tick_lines, creature_lines, network_lines] {
        lines.finish()?;
    }
    println!("tick {}: {} creatures, {}", world.tick(), world.creatures().len(), folder.display());
    Ok(())
}

/// Picks creatures without random numbers, so that sampling can't affect a run.
fn evenly_spaced(creatures: &[Creature], count: usize) -> impl Iterator<Item = &Creature> {
    let count = count.min(creatures.len());
    (0..count).map(move |i| &creatures[i * creatures.len() / count])
}

#[derive(Serialize)]
struct NetworkLine {
    tick: u64,
    creature: u64,
    generation: u32,
    neurons: usize,
    connections: usize,
    /// Shortest path from each input to each action, counted in connections.
    /// `None` if there is no path.
    paths: BTreeMap<&'static str, BTreeMap<&'static str, Option<u32>>>,
}

impl NetworkLine {
    fn new(tick: u64, creature: &Creature) -> Self {
        let genome = &creature.genome;
        let paths_from = |sense| {
            Action::all()
                .filter(|&a| a != Action::Wait)
                .map(|a| (a.name(), genome.shortest_path(sense, a)))
                .collect()
        };
        Self {
            tick,
            creature: creature.id,
            generation: creature.generation,
            neurons: genome.neurons.len(),
            connections: genome.connections.len(),
            paths: Sense::all().map(|s| (s.name(), paths_from(s))).collect(),
        }
    }
}

/// Writes one JSON object per line.
struct Lines(BufWriter<File>);

impl Lines {
    fn create(path: &Path) -> Result<Self> {
        Ok(Self(BufWriter::new(File::create(path)?)))
    }

    fn write(&mut self, value: &impl Serialize) -> Result<()> {
        serde_json::to_writer(&mut self.0, value)?;
        Ok(self.0.write_all(b"\n")?)
    }

    fn finish(mut self) -> Result<()> {
        Ok(self.0.flush()?)
    }
}

/// The output of a git command run in this project's source folder.
fn git(args: &[&str]) -> Option<String> {
    let output = Command::new("git").arg("-C").arg(env!("CARGO_MANIFEST_DIR")).args(args).output().ok()?;
    output.status.success().then(|| String::from_utf8_lossy(&output.stdout).trim().to_string())
}
