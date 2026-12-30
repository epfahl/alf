//! Do creatures do at least as well if neurons put out real numbers, instead of 1 or 0 at random?
//!
//! - **On/off:** a neuron puts out 1 with chance `p`, or else 0. The action with the most votes is
//!   taken, and ties are broken at random.
//! - **Graded** (`network.graded`): a neuron puts out `p` itself. An action is picked by a softmax over
//!   how strongly each output neuron is driven, in which doing nothing has a score of 0.
//!
//! 40 populations of each kind evolve from random networks, without learning, in the default world and
//! in the sparse world where following the smell of food pays. Then 100 creatures of one kind share a
//! world with 100 of the other kind, without mutation.
//!
//! Decided beforehand: graded neurons replace on/off ones unless they are clearly worse in either world.
//! Clearly worse means a share of the living below 50%, or more populations that die out, by more than
//! 3 standard errors. A tie counts in their favor, because they are simpler to build on.

use alf_core::{Config, NetworkConfig};
use alf_experiments::{
    Contest, Habits, Output, SAMPLE, compete, evolve_all, gentle_rewiring, mean, over_populations,
    small_meals, still,
};
use rayon::prelude::*;
use serde::Serialize;
use serde_json::json;

const POPULATIONS: u64 = 40;
const EVOLVE_TICKS: u64 = 100_000;
const CONTEST_TICKS: u64 = 5000;
/// How many populations of the other kind each one meets.
const OPPONENTS: usize = 10;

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
#[serde(tag = "result", rename_all = "snake_case")]
enum Row<'a> {
    Population {
        world: &'a str,
        graded: bool,
        seed: u64,
        extinct_tick: Option<u64>,
        habits: &'a Option<Habits>,
    },
    /// `first` is the graded kind.
    Contest {
        world: &'a str,
        #[serde(flatten)]
        contest: &'a Contest,
    },
}

/// The average share of the graded kind, and its standard error. Each population takes part in several
/// contests, so the error combines the variation among populations of either kind.
fn shares(contests: &[Contest]) -> (f64, f64) {
    let by = |seed: fn(&Contest) -> u64| {
        over_populations(
            (1..=POPULATIONS)
                .map(|s| mean(contests.iter().filter(|c| seed(c) == s).filter_map(|c| c.first_share))),
        )
    };
    let (graded, on_off) = (by(|c| c.first_seed), by(|c| c.second_seed));
    (graded.0, graded.1.hypot(on_off.1))
}

fn main() {
    let worlds = [("default", default_world()), ("sparse", sparse_world())];
    let kinds = |config: &Config| {
        [true, false].map(|graded| Config {
            network: NetworkConfig { graded, ..config.network.clone() },
            ..config.clone()
        })
    };
    let mut output = Output::new(
        "graded-outputs",
        &json!({
            "worlds": worlds.each_ref().map(|(name, config)| json!({ "name": name, "config": config })),
            "populations": POPULATIONS, "evolve_ticks": EVOLVE_TICKS, "contest_ticks": CONTEST_TICKS,
            "creatures_per_side": SAMPLE, "opponents": OPPONENTS,
        }),
    );
    // All at once, so that no thread waits at the end of a world.
    let configs: Vec<Config> = worlds.iter().flat_map(|(_, config)| kinds(config)).collect();
    let evolved = evolve_all(&configs, POPULATIONS, &[EVOLVE_TICKS]);
    for ((world, config), kinds) in worlds.iter().zip(evolved.chunks(2)) {
        let [graded, on_off] = kinds else { unreachable!("two kinds") };
        let mut config = config.clone();
        config.mutation = still();
        let n = POPULATIONS as usize;
        let contests: Vec<Contest> = (0..n * OPPONENTS)
            .into_par_iter()
            .with_max_len(1)
            .filter_map(|k| {
                let (i, meeting) = (k / OPPONENTS, k % OPPONENTS);
                // Never the same seed, because those started from similar networks on the same ground.
                let (a, b) = (&graded[i], &on_off[(i + 1 + 3 * meeting) % n]);
                let world_seed = 6_000_000 + k as u64;
                let (first, second) = (a.samples.first()?, b.samples.first()?);
                let first_share = compete(&config, world_seed, first, second, CONTEST_TICKS);
                Some(Contest { first_seed: a.seed, second_seed: b.seed, world_seed, first_share })
            })
            .collect();

        println!("{world} world");
        let mut survived = [0.0; 2];
        for (k, (name, group)) in [("graded", graded), ("on/off", on_off)].into_iter().enumerate() {
            group.iter().for_each(|e| {
                output.row(&Row::Population {
                    world,
                    graded: k == 0,
                    seed: e.seed,
                    extinct_tick: e.extinct_tick,
                    habits: &e.habits,
                });
            });
            let habits: Vec<_> = group.iter().filter_map(|e| e.habits.as_ref()).collect();
            survived[k] = habits.len() as f64 / n as f64;
            let average = |f: fn(&Habits) -> f64| mean(habits.iter().map(|h| f(h)));
            println!(
                "    {name}: {} of {n} survived, {:.0} creatures, waiting {:.2}, moving {:.2}, eating on food \
                 {:.2} and off food {:.2} of the time",
                habits.len(),
                average(|h| h.creatures),
                average(|h| h.chose_rest),
                average(|h| h.chose_move),
                average(|h| h.eat_on_food.unwrap_or(f64::NAN)),
                average(|h| h.eat_off_food.unwrap_or(f64::NAN)),
            );
        }
        contests.iter().for_each(|contest| output.row(&Row::Contest { world, contest }));
        let (share, error) = shares(&contests);
        let fewer = survived[1] - survived[0];
        let fewer_error = survived.map(|s| s * (1.0 - s) / n as f64).iter().sum::<f64>().sqrt();
        let verdict = if share < 0.5 - 3.0 * error || fewer > 3.0 * fewer_error {
            "graded is clearly WORSE"
        } else if share > 0.5 + 3.0 * error {
            "graded is clearly BETTER"
        } else {
            "no clear difference"
        };
        println!(
            "    graded share {share:.3} (standard error {error:.3}), {} contests: {verdict}",
            contests.len()
        );
    }
}
