//! Do creatures do better with fewer hidden neurons than the usual 6?
//!
//! The same worlds and settings as `network-size`, with 0, 1, 3, or 6 hidden neurons, and for
//! longer, since a small network may start faster and then get no further.

use alf_core::{Action, ByAction, Config, FoodBConfig, Genome, LearningConfig, MutationConfig};
use alf_core::{Sense, TradeConfig, World};
use alf_experiments::{Output, compete, mean, sample, smell_worlds, still, summary};
use rayon::prelude::*;
use serde::Serialize;
use serde_json::json;

const SEEDS: u64 = 40;
const MEAL: f64 = 15.0;
const TOXIN: f64 = -5.0;
/// Correlation length of the regions, which puts borders about 50 squares apart.
const REGIONS: [Option<f64>; 2] = [None, Some(16.0)];
const HIDDEN: [usize; 4] = [0, 1, 3, 6];
const WAYS: [&str; 2] = ["mutation", "learning"];
const SAMPLE_AT: [u64; 4] = [1_000, 3_000, 10_000, 30_000];
/// Habits are counted over this many ticks before each sample.
const WATCH_TICKS: u64 = 500;
const CONTEST_TICKS: u64 = 3000;

fn world(region: Option<f64>) -> Config {
    let [_, (_, mut config)] = smell_worlds();
    let more = config.energy.food / MEAL;
    config.energy.food = MEAL;
    config.world.food_growth *= more;
    config.world.smell.half *= more;
    config.world.wear.as_mut().expect("this world has wear").per_meal /= more;
    let trade = region.map(|correlation_length| TradeConfig { correlation_length });
    config.world.food_b = Some(FoodBConfig { energy: TOXIN, growth: config.world.food_growth, trade });
    config
}

/// Weights and biases of an average random network.
fn values(config: &Config) -> f64 {
    let neurons = (config.network.hidden + config.network.outputs.len()) as f64;
    neurons * (1.0 + config.network.mean_incoming)
}

/// As in `toxic-regions`, apart from the number of hidden neurons.
fn evolving(region: Option<f64>, hidden: usize, way: usize) -> Config {
    let mut config = world(region);
    config.network.inputs.extend([Sense::FoodBHere, Sense::SmellB]);
    config.network.real_weights = true;
    config.network.adapting = 0.5;
    config.network.hidden = hidden;
    let usual = MutationConfig::default();
    config.mutation = MutationConfig {
        connection_redraw: usual.connection_redraw / 3.0,
        rate_redraw: usual.rate_redraw / 3.0,
        ..usual
    };
    config.learning = (way == 1).then(|| LearningConfig { rate: 1.0, pass_on: true, ..Default::default() });
    config
}

#[derive(Serialize)]
struct Habits {
    creatures: usize,
    /// How often creatures chose to eat on nourishing food, on toxic food, and on neither.
    eats: [Option<f64>; 3],
}

/// A sample and the habits before it, at each requested tick that the population lived to see.
fn evolve(config: &Config, seed: u64) -> Vec<(Vec<Genome>, Habits)> {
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
        found.push((sample(&world), Habits { creatures: world.creatures().len(), eats }));
    }
    found
}

fn main() {
    let mut kinds = Vec::new();
    for region in REGIONS {
        for hidden in HIDDEN {
            kinds.extend([0, 1].map(|way| (region, hidden, way)));
        }
    }
    let configs: Vec<_> = kinds.iter().map(|&(r, h, w)| evolving(r, h, w)).collect();
    let mut output = Output::new(
        "smaller-networks",
        &json!({
            "seeds": SEEDS, "meal": MEAL, "toxin": TOXIN, "regions": REGIONS, "hidden": HIDDEN, "ways": WAYS,
            "sample_at": SAMPLE_AT, "watch_ticks": WATCH_TICKS, "contest_ticks": CONTEST_TICKS,
            "evolving": configs,
        }),
    );
    let jobs: Vec<_> = (1..=SEEDS).flat_map(|seed| configs.iter().map(move |c| (c, seed))).collect();
    let runs: Vec<_> = jobs.into_par_iter().with_max_len(1).map(|(c, seed)| evolve(c, seed)).collect();
    let group = |kind: usize| runs.iter().skip(kind).step_by(configs.len()).collect::<Vec<_>>();

    for (k, (&(region, hidden, way), config)) in kinds.iter().zip(&configs).enumerate() {
        println!("regions {region:?}, {hidden} hidden, {} ({:.0} values)", WAYS[way], values(config));
        for (i, tick) in SAMPLE_AT.iter().enumerate() {
            let habits: Vec<_> = group(k).iter().map(|run| run.get(i).map(|r| &r.1)).collect();
            output.row(&json!({
                "region": region, "hidden": hidden, "way": WAYS[way], "tick": tick, "habits": habits,
            }));
            let known: Vec<_> = habits.into_iter().flatten().collect();
            let eats = [0, 1, 2].map(|e| mean(known.iter().filter_map(|h| h.eats[e])));
            println!(
                "  tick {tick}: {} populations, {:.0} creatures; eats on nourishing {:.2}, toxic {:.2}, neither {:.2}",
                known.len(),
                mean(known.iter().map(|h| h.creatures as f64)),
                eats[0],
                eats[1],
                eats[2],
            );
        }
    }

    println!("Contests in new worlds, without learning or mutation");
    let find = |region, hidden, way| {
        kinds.iter().position(|&k| k == (region, hidden, way)).expect("one of the kinds")
    };
    for region in REGIONS {
        let arena = Config { mutation: still(), ..world(region) };
        let mut pairs = Vec::new();
        for hidden in HIDDEN {
            pairs.push(((hidden, 1), (hidden, 0)));
            if hidden < 6 {
                pairs.extend([0, 1].map(|way| ((hidden, way), (6, way))));
            }
        }
        for (i, tick) in SAMPLE_AT.iter().enumerate() {
            for &(first, second) in &pairs {
                // Pairs survivors in order, from different seeds.
                let samples = |(hidden, way): (usize, usize)| -> Vec<Vec<Genome>> {
                    let frozen = |g: &Genome| Genome { learning_rate: 0.0, ..g.clone() };
                    let runs = group(find(region, hidden, way));
                    runs.iter().filter_map(|run| Some(run.get(i)?.0.iter().map(frozen).collect())).collect()
                };
                let (ours, theirs) = (samples(first), samples(second));
                let shares: Vec<_> = (0..ours.len().min(theirs.len()))
                    .into_par_iter()
                    .map(|n| {
                        let other = &theirs[(n + 7) % theirs.len()];
                        compete(&arena, 6_000_000 + n as u64, &ours[n], other, CONTEST_TICKS)
                    })
                    .collect();
                let name = |(hidden, way): (usize, usize)| format!("{hidden} hidden, {}", WAYS[way]);
                output.row(&json!({
                    "region": region, "tick": tick, "first": name(first), "second": name(second),
                    "shares": shares,
                }));
                println!(
                    "  regions {region:?}, tick {tick}: {}, against {}: {}",
                    name(first),
                    name(second),
                    summary(shares.into_iter())
                );
            }
        }
    }
}
