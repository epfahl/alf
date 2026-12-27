use crate::{Result, load_config};
use alf_core::{Action, Config, SensedActions, World};
use rayon::prelude::*;
use std::collections::BTreeSet;
use std::path::PathBuf;

#[derive(clap::Args)]
pub struct Args {
    /// Runs seeds 1 to this
    #[arg(long, default_value_t = 20)]
    seeds: u64,
    #[arg(long, default_value_t = 20_000)]
    ticks: u64,
    /// JSON configuration; fields left out keep their defaults
    #[arg(long)]
    config: Option<PathBuf>,
}

struct Outcome {
    seed: u64,
    last_tick: u64,
    /// First tick with at most half the starting number of creatures.
    half_tick: Option<u64>,
    /// Averages and counts below cover the last tenth of the run.
    mean_creatures: f64,
    mean_food: f64,
    fewest: usize,
    generation: u32,
    ancestors: usize,
    actions: SensedActions,
}

pub fn main(args: Args) -> Result<()> {
    let config = load_config(args.config.as_deref())?;
    let outcomes: Vec<_> =
        (1..=args.seeds).into_par_iter().map(|seed| outcome(&config, seed, args.ticks)).collect();

    println!(
        "Averages are over the last tenth of the run. \"eat +/-\" is how often creatures eat with/without"
    );
    println!("food on their square; \"move +/-\" is how often they move with/without food ahead.\n");
    println!(
        "{:>5} {:>8} {:>9} {:>7} {:>7} {:>10} {:>9}  {:>11}  {:>11}",
        "seed", "end tick", "creatures", "fewest", "food", "generation", "ancestors", "eat +/-", "move +/-"
    );
    for o in &outcomes {
        if o.ancestors == 0 {
            println!("{:>5} {:>8}   died out", o.seed, o.last_tick);
            continue;
        }
        let a = &o.actions;
        println!(
            "{:>5} {:>8} {:>9.0} {:>7} {:>7.0} {:>10} {:>9}  {:>4} / {:>4}  {:>4} / {:>4}",
            o.seed,
            o.last_tick,
            o.mean_creatures,
            o.fewest,
            o.mean_food,
            o.generation,
            o.ancestors,
            percent(a.food_here.share(Action::Eat)),
            percent(a.no_food_here.share(Action::Eat)),
            percent(a.food_ahead.share(Action::MoveForward)),
            percent(a.no_food_ahead.share(Action::MoveForward)),
        );
    }
    let survived = outcomes.iter().filter(|o| o.ancestors > 0).count();
    println!("\n{survived} of {} populations survived {} ticks", args.seeds, args.ticks);
    let halved = outcomes.iter().map(|o| o.half_tick).collect();
    println!("Half the starting number of creatures: {}", describe(halved));
    let extinct = outcomes.iter().map(|o| (o.ancestors == 0).then_some(o.last_tick)).collect();
    println!("Extinction: {}", describe(extinct));
    Ok(())
}

/// Summarizes when something happened across seeds. `None` means it had not happened by
/// the end of the run, which counts as later than every tick that is known.
fn describe(mut ticks: Vec<Option<u64>>) -> String {
    ticks.sort_unstable_by_key(|t| t.unwrap_or(u64::MAX));
    let show = |t: Option<u64>| t.map_or("not reached".into(), |t| format!("tick {t}"));
    let (Some(&first), Some(&last)) = (ticks.first(), ticks.last()) else { return "no seeds".into() };
    // The tick by which it had happened in at least half of the seeds.
    let median = ticks[(ticks.len() - 1) / 2];
    format!("first seed {}; half of seeds {}; last seed {}", show(first), show(median), show(last))
}

fn percent(share: Option<f64>) -> String {
    share.map_or("-".into(), |s| format!("{:.0}%", 100.0 * s))
}

fn outcome(config: &Config, seed: u64, ticks: u64) -> Outcome {
    let mut world = World::new(config.clone(), seed);
    let window = (ticks / 10).max(1);
    let start = world.creatures().len();
    let mut half_tick = None;
    let (mut creatures, mut food) = (0, 0);
    let mut fewest = world.creatures().len();
    let mut actions = SensedActions::default();
    while world.tick() < ticks && !world.creatures().is_empty() {
        world.step();
        world.take_ended();
        let stats = world.stats();
        fewest = fewest.min(stats.creatures);
        if half_tick.is_none() && stats.creatures * 2 <= start {
            half_tick = Some(stats.tick);
        }
        if world.tick() + window > ticks {
            creatures += stats.creatures;
            food += stats.food;
            actions.merge(&stats.actions);
        }
    }
    Outcome {
        seed,
        last_tick: world.tick(),
        half_tick,
        mean_creatures: creatures as f64 / window as f64,
        mean_food: food as f64 / window as f64,
        fewest,
        generation: world.creatures().iter().map(|c| c.generation).max().unwrap_or(0),
        ancestors: world.creatures().iter().map(|c| c.ancestor).collect::<BTreeSet<_>>().len(),
        actions,
    }
}
