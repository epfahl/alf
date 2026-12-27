//! How much food must the world start with for populations to last?

use alf_core::{Config, World};
use alf_experiments::{Output, original};
use rayon::prelude::*;
use serde_json::json;

const SEEDS: u64 = 100;
const TICKS: u64 = 5000;
const LEVELS: [f64; 9] = [0.05, 0.1, 0.2, 0.25, 0.3, 0.35, 0.4, 0.5, 0.6];

fn main() {
    let base = original();
    let mut output = Output::new(
        "starting-food",
        &json!({ "seeds": SEEDS, "ticks": TICKS, "starting_food": LEVELS, "config": base }),
    );
    for level in LEVELS {
        let mut config = base.clone();
        config.world.starting_food = Some(level);
        let runs: Vec<_> = (1..=SEEDS).into_par_iter().map(|seed| (seed, run(&config, seed))).collect();
        for (seed, (half, extinct)) in &runs {
            output.row(&json!({
                "starting_food": level, "seed": seed, "half_gone_tick": half, "extinct_tick": extinct,
            }));
        }
        let survived = runs.iter().filter(|r| r.1.1.is_none()).count();
        println!(
            "{level}: half the creatures gone by {:?}, half the populations extinct by {:?}, {survived} survived",
            median(runs.iter().map(|r| r.1.0)),
            median(runs.iter().map(|r| r.1.1)),
        );
    }
}

/// The ticks at which half the creatures, then all of them, were gone.
fn run(config: &Config, seed: u64) -> (Option<u64>, Option<u64>) {
    let mut world = World::new(config.clone(), seed);
    let start = world.creatures().len();
    let mut half = None;
    while world.tick() < TICKS && !world.creatures().is_empty() {
        world.step();
        world.take_ended();
        if half.is_none() && world.creatures().len() * 2 <= start {
            half = Some(world.tick());
        }
    }
    (half, world.creatures().is_empty().then(|| world.tick()))
}

/// The tick by which it had happened in half the runs, or `None` if it hadn't.
fn median(ticks: impl Iterator<Item = Option<u64>>) -> Option<u64> {
    let mut ticks: Vec<_> = ticks.map(|t| t.unwrap_or(u64::MAX)).collect();
    ticks.sort_unstable();
    Some(ticks[(ticks.len() - 1) / 2]).filter(|&t| t != u64::MAX)
}
