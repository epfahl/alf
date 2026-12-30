//! Do creatures do better if neurons output a rectified linear unit (ReLU) instead of a sigmoid?
//!
//! `x` is a neuron's total and bias, less what it is used to. A sigmoid neuron outputs
//! `1 / (1 + exp(-4 x))`: 0.5 at `x` = 0, and hardly more for 2 than for 1. A ReLU outputs `max(0, x)`, up
//! to 10: nothing below 0, and the amount above it. The chance of an action follows from `x` in both
//! kinds, so they differ only in what neurons pass on to each other.
//!
//! Three kinds of populations evolve from random networks, by mutation and learning that is passed on:
//! ReLUs with 6 hidden neurons, sigmoids with 6, and sigmoids with none. The worlds are those of
//! `hidden-neurons`. Then 100 creatures with ReLUs share a world with 100 of each other kind, without
//! mutation or learning.
//!
//! Decided beforehand, with a limit of 3 standard errors after the full time:
//!
//! - ReLUs become the default if they end with clearly more than half of the living against sigmoids with
//!   6 hidden neurons in one world, and not clearly less in the other. If not, sigmoids stay.
//! - Hidden neurons pay with ReLUs if these end with clearly more than half against sigmoids with none.

use alf_core::{
    Action, Activation, ByAction, Config, FoodBConfig, Genome, LearningConfig, Sense, TradeConfig, World,
};
use alf_experiments::{
    Contest, Output, SAMPLE, compete, gentle_rewiring, mean, sample, share_by_population, small_meals, still,
};
use rayon::prelude::*;
use serde::Serialize;
use serde_json::json;

const POPULATIONS: u64 = 60;
const SAMPLE_AT: [u64; 2] = [10_000, 50_000];
/// Habits are counted over this many ticks before each sample.
const WATCH_TICKS: u64 = 500;
const CONTEST_TICKS: u64 = 3000;
/// How many populations of the other size each one meets.
const OPPONENTS: usize = 10;
const KINDS: [(&str, Activation, usize); 3] = [
    ("ReLU, 6 hidden", Activation::Relu, 6),
    ("sigmoid, 6 hidden", Activation::Sigmoid, 6),
    ("sigmoid, 0 hidden", Activation::Sigmoid, 0),
];
/// Correlation length of the regions, which puts borders about 50 squares apart.
const WORLDS: [(&str, Option<f64>); 2] = [("toxic everywhere", None), ("regions", Some(16.0))];

fn world(region: Option<f64>) -> Config {
    let mut config = small_meals(15.0);
    let trade = region.map(|correlation_length| TradeConfig { correlation_length });
    config.world.food_b = Some(FoodBConfig { energy: -5.0, growth: config.world.food_growth, trade });
    config
}

fn evolving(region: Option<f64>, activation: Activation, hidden: usize) -> Config {
    let mut config = world(region);
    config.network.inputs.extend([Sense::FoodBHere, Sense::SmellB]);
    config.network.adapting = 0.5;
    config.network.hidden = hidden;
    config.network.activation = activation;
    config.mutation = gentle_rewiring();
    config.learning = Some(LearningConfig { rate: 1.0, pass_on: true, ..Default::default() });
    config
}

/// A population at one of the ticks in `SAMPLE_AT`.
#[derive(Serialize)]
struct Seen {
    creatures: usize,
    /// How often creatures chose to eat on nourishing food, on toxic food, and on neither.
    eats: [Option<f64>; 3],
    #[serde(skip)]
    genomes: Vec<Genome>,
}

/// One entry for each tick in `SAMPLE_AT` that the population lived to see.
fn evolve(config: &Config, seed: u64) -> Vec<Seen> {
    let mut world = World::new(config.clone(), seed);
    let mut found = Vec::new();
    for tick in SAMPLE_AT {
        // On nourishing food, on toxic food, and on neither: how many choices, and how many to eat.
        let mut chose = [[0.0; 2]; 3];
        while world.tick() < tick && !world.creatures().is_empty() {
            world.step();
            world.take_ended();
            if world.tick() <= tick - WATCH_TICKS {
                continue;
            }
            let actions = &world.stats().actions;
            let count = |a: &ByAction| [a.total() as f64, a.get(Action::Eat) as f64];
            let toxic = count(&actions.toxic_here);
            let (a, b) = (count(&actions.food_here), count(&actions.food_b_here));
            let good = [0, 1].map(|k| a[k] + b[k] - toxic[k]);
            for (sum, new) in chose.iter_mut().zip([good, toxic, count(&actions.no_food_here)]) {
                (0..2).for_each(|k| sum[k] += new[k]);
            }
        }
        if world.creatures().is_empty() {
            break;
        }
        let eats = chose.map(|[all, ate]| (all > 0.0).then_some(ate / all));
        found.push(Seen { creatures: world.creatures().len(), eats, genomes: sample(&world) });
    }
    found
}

fn main() {
    let configs: Vec<_> = WORLDS
        .iter()
        .flat_map(|&(_, region)| KINDS.map(|(_, a, hidden)| evolving(region, a, hidden)))
        .collect();
    let mut output = Output::new(
        "relu",
        &json!({
            "populations": POPULATIONS, "sample_at": SAMPLE_AT, "watch_ticks": WATCH_TICKS,
            "contest_ticks": CONTEST_TICKS, "opponents": OPPONENTS, "creatures_per_side": SAMPLE,
            "kinds": KINDS, "worlds": WORLDS, "evolving": configs,
        }),
    );
    let n = POPULATIONS as usize;
    let jobs: Vec<_> = configs.iter().flat_map(|c| (1..=POPULATIONS).map(move |seed| (c, seed))).collect();
    let runs: Vec<_> = jobs.into_par_iter().with_max_len(1).map(|(c, seed)| evolve(c, seed)).collect();

    for (&(name, region), runs) in WORLDS.iter().zip(runs.chunks(KINDS.len() * n)) {
        println!("{name}");
        let kinds: Vec<_> = runs.chunks(n).collect();
        let arena = Config { mutation: still(), ..world(region) };
        for (at, tick) in SAMPLE_AT.into_iter().enumerate() {
            for ((kind, ..), populations) in KINDS.into_iter().zip(&kinds) {
                let seen: Vec<_> = populations.iter().map(|run| run.get(at)).collect();
                output.row(&json!({ "world": name, "tick": tick, "kind": kind, "populations": seen }));
                let alive: Vec<_> = seen.into_iter().flatten().collect();
                let eats = [0, 1, 2].map(|e| mean(alive.iter().filter_map(|s| s.eats[e])));
                println!(
                    "    tick {tick}, {kind}: {} of {n} alive, {:.0} creatures; eats on nourishing {:.2}, \
                     toxic {:.2}, neither {:.2}",
                    alive.len(),
                    mean(alive.iter().map(|s| s.creatures as f64)),
                    eats[0],
                    eats[1],
                    eats[2],
                );
            }
            // Contests are without learning, so that only what creatures are born with counts.
            let born = |run: &Vec<Seen>| -> Option<Vec<Genome>> {
                let genomes = run.get(at)?.genomes.iter();
                Some(genomes.map(|g| Genome { learning_rate: 0.0, ..g.clone() }).collect())
            };
            for other in 1..KINDS.len() {
                let contests: Vec<Contest> = (0..n * OPPONENTS)
                    .into_par_iter()
                    .with_max_len(1)
                    .filter_map(|k| {
                        // Never the same seed, because those started on the same ground.
                        let (i, j) = (k / OPPONENTS, (k / OPPONENTS + 1 + 3 * (k % OPPONENTS)) % n);
                        let (first, second) = (born(&kinds[0][i])?, born(&kinds[other][j])?);
                        let world_seed = 6_000_000 + k as u64;
                        let first_share = compete(&arena, world_seed, &first, &second, CONTEST_TICKS);
                        Some(Contest {
                            first_seed: i as u64 + 1,
                            second_seed: j as u64 + 1,
                            world_seed,
                            first_share,
                        })
                    })
                    .collect();
                let against = KINDS[other].0;
                output.row(&json!({ "world": name, "tick": tick, "against": against, "contests": contests }));
                let (share, error) = share_by_population(&contests, POPULATIONS);
                let verdict = if share > 0.5 + 3.0 * error {
                    "ReLUs do clearly BETTER"
                } else if share < 0.5 - 3.0 * error {
                    "ReLUs do clearly WORSE"
                } else {
                    "no clear difference"
                };
                println!(
                    "    tick {tick}: ReLUs against {against}: share {share:.3} (standard error {error:.3}), {} \
                     contests: {verdict}",
                    contests.len()
                );
            }
        }
    }
}
