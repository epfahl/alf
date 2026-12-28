//! Does it help if biases learn as well as weights?
//!
//! First for one creature alone, as in `learning-lab`. Then for populations that start with
//! random networks and pass on what they learn, as in `learning-spreads`.

use alf_core::{
    Action, Cause, Config, EnergyChange, FertilityConfig, Genome, LearningConfig, MutationConfig, Sense,
    World,
};
use alf_experiments::wiring::{Builder, forager};
use alf_experiments::{
    Output, SAMPLE, compete, describe_habits, evolve_all, mean, smell_worlds, still, summary,
};
use rayon::prelude::*;
use serde::Serialize;
use serde_json::json;

const SEEDS: u64 = 40;
/// Of a creature alone. Meals and eating are counted over the last stretch.
const LAB_TICKS: u64 = 20_000;
const STRETCH: u64 = 4000;
const SAMPLE_AT: [u64; 2] = [10_000, 30_000];
const CONTEST_TICKS: u64 = 5000;

#[derive(Serialize)]
struct Life {
    seed: u64,
    /// Per 1,000 ticks.
    meals: f64,
    /// Share of ticks without food in which it chose to eat.
    eats_nothing: f64,
    energy_spent: f64,
    weights: Vec<f64>,
    biases: Vec<f64>,
}

/// The world of `learning-lab`: plenty of energy, sparse food, no splitting, aging, or mutation.
fn lab() -> Config {
    let mut config = Config { mutation: still(), lifespan: None, ..Default::default() };
    config.world.starting_creatures = 1;
    config.world.wear = None;
    config.world.fertility = Some(FertilityConfig::default());
    config.world.smell.half = 1.0;
    config.energy.food = 30.0;
    config.world.food_growth = 0.000_13;
    config.energy.start = 1_000_000.0;
    config.splitting.never_at = 1e12;
    config.splitting.always_at = 2e12;
    config
}

fn live(config: &Config, genome: &Genome, seed: u64) -> Life {
    let mut world = World::with_genomes(config.clone(), seed, vec![genome.clone()]);
    let (mut meals, mut spent, mut without_food, mut ate) = (0.0, 0.0, 0u32, 0u32);
    while world.tick() < LAB_TICKS {
        world.step();
        if world.tick() <= LAB_TICKS - STRETCH {
            continue;
        }
        let stats = world.stats();
        meals += stats.energy_changes.get(Cause::Food) / config.energy.food;
        for cause in [Cause::Tick, Cause::Wait, Cause::Turn, Cause::Eat, Cause::Move] {
            spent -= stats.energy_changes.get(cause);
        }
        without_food += stats.actions.no_food_here.total() as u32;
        ate += stats.actions.no_food_here.get(Action::Eat) as u32;
    }
    let network = &world.creatures()[0].network;
    Life {
        seed,
        meals: meals * 1000.0 / STRETCH as f64,
        eats_nothing: f64::from(ate) / f64::from(without_food),
        energy_spent: spent / STRETCH as f64,
        weights: network.weights(),
        biases: network.biases(),
    }
}

/// The best hand-wired creature so far, from `same-opponents`.
fn careful_follower() -> Genome {
    let mut b = Builder::default();
    let here = [b.input(Sense::FoodHere), b.input(Sense::FoodHere)];
    for _ in 0..2 {
        let eat = b.neuron(Some(Action::Eat), -1.0);
        here.iter().for_each(|&h| b.connect(h, eat, 1));
    }
    let onward = b.adapting(Some(Action::MoveForward), 0.0, 0.2);
    let turn = b.adapting(Some(Action::TurnLeft), -0.3, 0.2);
    let smell = b.input(Sense::Smell);
    b.connect(smell, onward, 1);
    b.connect(smell, turn, -1);
    b.genome
}

/// The sparse world, with a third of the usual mutation and half of the neurons adapting.
fn evolving(full: bool, rate: f64, biases: bool) -> Config {
    let [_, (_, mut config)] = smell_worlds();
    config.network.real_weights = true;
    config.network.adapting = 0.5;
    if full {
        // Every neuron receives from every input and neuron.
        config.network.mean_incoming = 1000.0;
    }
    let usual = MutationConfig::default();
    config.mutation = MutationConfig {
        connection_redraw: usual.connection_redraw / 3.0,
        bias_sd: usual.bias_sd / 3.0,
        weight_sd: usual.weight_sd / 3.0,
        rate_redraw: usual.rate_redraw / 3.0,
        ..usual
    };
    config.learning = Some(LearningConfig { rate, pass_on: true, biases, ..Default::default() });
    config
}

fn main() {
    let lab = lab();
    let kinds = [(false, 0.3), (false, 1.0), (true, 0.3)];
    let configs: Vec<_> =
        kinds.iter().flat_map(|&(full, rate)| [false, true].map(|b| evolving(full, rate, b))).collect();
    let mut output = Output::new(
        "learning-biases",
        &json!({
            "seeds": SEEDS, "lab_ticks": LAB_TICKS, "stretch": STRETCH, "sample_at": SAMPLE_AT,
            "contest_ticks": CONTEST_TICKS, "lab": lab, "evolving": configs,
        }),
    );

    println!("One creature alone. Biases are listed for eat, eat, move forward, turn left");
    for (start, food_to_eat, smell) in [("eats, smell to learn", 1.5, 0.0), ("both to learn", 0.0, 0.0)] {
        // Whether biases learn, and over how many ticks the usual energy change is averaged and
        // subtracted, if at all.
        let ways = [(false, None), (true, None), (false, Some(100.0)), (true, Some(100.0))];
        let mut rules = vec![(0.0, false, None)];
        for rate in [0.3, 1.0, 3.0] {
            rules.extend(ways.map(|(biases, average_ticks)| (rate, biases, average_ticks)));
        }
        for (rate, biases, average_ticks) in rules {
            let mut config = lab.clone();
            // Energy is far above normal here, so relative changes would be tiny.
            let energy_change = EnergyChange::PerFood;
            config.learning =
                Some(LearningConfig { rate, biases, average_ticks, energy_change, ..Default::default() });
            let genome = Genome { learning_rate: rate, ..forager(food_to_eat, Some(smell)) };
            let lives: Vec<_> =
                (1..=SEEDS).into_par_iter().map(|seed| live(&config, &genome, seed)).collect();
            for life in &lives {
                output.row(&json!({ "start": start, "rate": rate, "biases_learn": biases, "average_ticks": average_ticks, "life": life }));
            }
            let average = |f: &dyn Fn(&Life) -> f64| mean(lives.iter().map(f));
            let list = |f: &dyn Fn(&Life) -> &Vec<f64>| {
                (0..4).map(|i| format!("{:.2}", average(&|l| f(l)[i]))).collect::<Vec<_>>().join(" ")
            };
            println!(
                "  {start}, rate {rate}, biases learn {biases}, average {average_ticks:?}: meals {:.1}, eats nothing {:.3}, energy per tick {:.3}; \
                 weights {}; biases {}",
                average(&|l| l.meals),
                average(&|l| l.eats_nothing),
                average(&|l| l.energy_spent),
                list(&|l| &l.weights),
                list(&|l| &l.biases),
            );
        }
    }

    println!("Populations from random networks");
    // No learning and no mutation, so only the inherited networks count.
    let [_, (_, mut arena)] = smell_worlds();
    arena.mutation = still();
    let groups = evolve_all(&configs, SEEDS, &SAMPLE_AT);
    let frozen = |genomes: &[Genome]| -> Vec<Genome> {
        genomes.iter().map(|g| Genome { learning_rate: 0.0, ..g.clone() }).collect()
    };
    let careful = vec![careful_follower(); SAMPLE];
    for (k, &(full, rate)) in kinds.iter().enumerate() {
        let (fixed, learned) = (&groups[2 * k], &groups[2 * k + 1]);
        println!("full wiring {full}, rate {rate}");
        for (biases, group) in [(false, fixed), (true, learned)] {
            for e in group {
                output.row(&json!({
                    "full_wiring": full, "rate": rate, "biases_learn": biases, "seed": e.seed, "habits": e.habits,
                }));
            }
            println!("  biases learn {biases}: {}", describe_habits(group));
        }
        for (i, tick) in SAMPLE_AT.iter().enumerate() {
            let mut meet = |name: &str, contests: Vec<Option<f64>>| {
                output.row(&json!({
                    "full_wiring": full, "rate": rate, "tick": tick, "contest": name, "shares": contests,
                }));
                println!("  tick {tick}, {name}: {}", summary(contests.into_iter()));
            };
            for (name, group) in [
                ("biases fixed, against the careful follower", fixed),
                ("biases learn, against the careful follower", learned),
            ] {
                let shares = group.par_iter().filter_map(|e| {
                    Some(compete(
                        &arena,
                        5_000_000 + e.seed,
                        &frozen(e.samples.get(i)?),
                        &careful,
                        CONTEST_TICKS,
                    ))
                });
                meet(name, shares.collect());
            }
            let shares = (0..learned.len()).into_par_iter().filter_map(|n| {
                let ours = frozen(learned[n].samples.get(i)?);
                let theirs = frozen(fixed[(n + 7) % fixed.len()].samples.get(i)?);
                Some(compete(&arena, 6_000_000 + n as u64, &ours, &theirs, CONTEST_TICKS))
            });
            meet("biases learn, against biases fixed", shares.collect());
        }
    }
}
