//! Do populations with graded neurons die out more often early on than those with on/off neurons?
//!
//! In `graded-outputs` and `graded-learning`, somewhat more graded populations died out in every
//! comparison, but each time within chance. Nearly all died within 4,000 ticks. So here many more random
//! populations of each kind run for 5,000 ticks, without learning, from seeds not used there.
//!
//! Decided beforehand: graded populations clearly die out more often if the difference in either world is
//! more than 3 standard errors.

use alf_core::{Action, Config, NetworkConfig, World};
use alf_experiments::{Output, gentle_rewiring, mean, small_meals};
use rayon::prelude::*;
use serde::Serialize;
use serde_json::json;

const POPULATIONS: u64 = 400;
const FIRST_SEED: u64 = 1001;
const TICKS: u64 = 5000;
/// Habits are counted from the start until this tick.
const EARLY: u64 = 100;

/// The default world, from a file so that later changes to the defaults don't alter results.
fn default_world() -> Config {
    serde_json::from_str(include_str!("../smell-config.json")).expect("smell-config.json is valid")
}

/// As in the recent experiments, with half of the neurons adapting.
fn sparse_world() -> Config {
    let mut config = small_meals(15.0);
    config.network.adapting = 0.5;
    config.mutation = gentle_rewiring();
    config
}

#[derive(Serialize)]
struct Life {
    seed: u64,
    extinct_tick: Option<u64>,
    /// The share of early choices that were to wait, and to eat when on food.
    waits: f64,
    eats_on_food: f64,
    /// The fewest creatures alive at once.
    fewest: usize,
}

fn live(config: &Config, seed: u64) -> Life {
    let mut world = World::new(config.clone(), seed);
    let (mut waits, mut choices, mut eats, mut on_food) = (0.0, 0.0, 0.0, 0.0);
    let mut fewest = usize::MAX;
    while world.tick() < TICKS && !world.creatures().is_empty() {
        world.step();
        world.take_ended();
        fewest = fewest.min(world.creatures().len());
        if world.tick() <= EARLY {
            let (here, off) = (&world.stats().actions.food_here, &world.stats().actions.no_food_here);
            waits += (here.get(Action::Wait) + off.get(Action::Wait)) as f64;
            choices += (here.total() + off.total()) as f64;
            eats += here.get(Action::Eat) as f64;
            on_food += here.total() as f64;
        }
    }
    let extinct_tick = world.creatures().is_empty().then(|| world.tick());
    Life { seed, extinct_tick, waits: waits / choices, eats_on_food: eats / f64::max(on_food, 1.0), fewest }
}

fn main() {
    let worlds = [("default", default_world()), ("sparse", sparse_world())];
    let mut output = Output::new(
        "graded-extinction",
        &json!({
            "worlds": worlds.each_ref().map(|(name, config)| json!({ "name": name, "config": config })),
            "populations": POPULATIONS, "first_seed": FIRST_SEED, "ticks": TICKS, "early": EARLY,
        }),
    );
    for (world, config) in &worlds {
        println!("{world} world");
        let died = [true, false].map(|graded| {
            let network = NetworkConfig { graded, ..config.network.clone() };
            let config = Config { network, ..config.clone() };
            let lives: Vec<_> = (FIRST_SEED..FIRST_SEED + POPULATIONS)
                .into_par_iter()
                .map(|seed| live(&config, seed))
                .collect();
            for life in &lives {
                output.row(&json!({ "world": world, "graded": graded, "life": life }));
            }
            let died = lives.iter().filter(|l| l.extinct_tick.is_some()).count();
            println!(
                "    {}: {died} of {POPULATIONS} died out; at first, waited {:.2} and ate on food {:.2} of the time",
                if graded { "graded" } else { "on/off" },
                mean(lives.iter().map(|l| l.waits)),
                mean(lives.iter().map(|l| l.eats_on_food)),
            );
            died as f64 / POPULATIONS as f64
        });
        let error = died.map(|p| p * (1.0 - p) / POPULATIONS as f64).iter().sum::<f64>().sqrt();
        let more = died[0] - died[1];
        let verdict = if more > 3.0 * error { "graded clearly die out MORE" } else { "not clearly more" };
        println!("    difference {more:.3} (standard error {error:.3}): {verdict}");
    }
}
