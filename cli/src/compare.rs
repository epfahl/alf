use crate::{Result, load_config};
use alf_core::{Config, End, Genome, World};
use rayon::prelude::*;
use std::path::PathBuf;

#[derive(clap::Args)]
pub struct Args {
    /// Runs seeds 1 to this
    #[arg(long, default_value_t = 20)]
    seeds: u64,
    /// Ticks to evolve before the comparison
    #[arg(long, default_value_t = 20_000)]
    ticks: u64,
    /// Longest time to follow creatures in the fresh worlds
    #[arg(long, default_value_t = 2000)]
    limit: u64,
    /// JSON configuration; fields left out keep their defaults
    #[arg(long)]
    config: Option<PathBuf>,
}

struct Survival {
    /// Median ticks until starving in a world where nobody splits.
    lifetime: u64,
    /// Share that split before starving, under the normal rules.
    split: f64,
}

pub fn main(args: Args) -> Result<()> {
    let config = load_config(args.config.as_deref())?;
    let results: Vec<_> = (1..=args.seeds)
        .into_par_iter()
        .map(|seed| {
            let mut world = World::new(config.clone(), seed);
            let random: Vec<_> = world.creatures().iter().map(|c| c.genome.clone()).collect();
            while world.tick() < args.ticks && !world.creatures().is_empty() {
                world.step();
                world.take_ended();
            }
            let living = world.creatures();
            if living.is_empty() {
                return (seed, None);
            }
            // As many evolved as random, repeating some if fewer are alive.
            let evolved =
                (0..random.len()).map(|i| living[i * living.len() / random.len()].genome.clone()).collect();
            // A seed that neither the evolved nor the random creatures have met.
            let fresh = seed + 1_000_000;
            let test = |genomes| survival(&config, fresh, genomes, args.limit);
            (seed, Some((test(evolved), test(random))))
        })
        .collect();

    println!("Lifetime: median ticks until starving when nobody splits (followed for {}).", args.limit);
    println!("Split: share that split before starving, under the normal rules.\n");
    println!("{:>5}  {:>19}  {:>19}", "", "lifetime", "split");
    println!("{:>5}  {:>9} {:>9}  {:>9} {:>9}", "seed", "evolved", "random", "evolved", "random");
    let lifetime = |s: &Survival| capped(s.lifetime, args.limit);
    let mut longer = 0;
    let mut survived = 0;
    for (seed, result) in &results {
        let Some((evolved, random)) = result else {
            println!("{seed:>5}  died out");
            continue;
        };
        survived += 1;
        longer += usize::from(evolved.lifetime > random.lifetime);
        println!(
            "{seed:>5}  {:>9} {:>9}  {:>8.0}% {:>8.0}%",
            lifetime(evolved),
            lifetime(random),
            100.0 * evolved.split,
            100.0 * random.split
        );
    }
    println!("\nEvolved creatures lived longer in {longer} of {survived} surviving populations");
    Ok(())
}

/// The median lifetime, marked if it reached the limit and so may be longer.
fn capped(ticks: u64, limit: u64) -> String {
    if ticks >= limit { format!("{limit}+") } else { ticks.to_string() }
}

fn survival(config: &Config, seed: u64, genomes: Vec<Genome>, limit: u64) -> Survival {
    let count = genomes.len();
    let mut no_splits = config.clone();
    no_splits.splitting.never_at = 1e300;
    no_splits.splitting.always_at = 2e300;
    // Only starving should end a life here.
    no_splits.lifespan = None;
    let mut lifetimes: Vec<u64> =
        follow(no_splits, seed, genomes.clone(), limit).into_iter().map(|(tick, _)| tick).collect();
    lifetimes.resize(count, limit);
    lifetimes.sort_unstable();
    let ends = follow(config.clone(), seed, genomes, limit);
    let split = ends.iter().filter(|(_, end)| *end == End::Split).count();
    Survival { lifetime: lifetimes[count / 2], split: split as f64 / count as f64 }
}

/// When and how the creatures placed at the start ended, for those that did.
fn follow(config: Config, seed: u64, genomes: Vec<Genome>, limit: u64) -> Vec<(u64, End)> {
    let count = genomes.len();
    let mut world = World::with_genomes(config, seed, genomes);
    let mut ends = Vec::with_capacity(count);
    while world.tick() < limit && ends.len() < count {
        world.step();
        ends.extend(
            world
                .take_ended()
                .into_iter()
                .filter(|r| r.parent.is_none())
                .filter_map(|r| r.end_tick.zip(r.end)),
        );
    }
    ends
}
