//! Does learning pay in a normal world, where creatures starve, split, and compete?
//!
//! Learners share a world with creatures that are the same but can't learn. There is no
//! mutation. Then populations of learners live by themselves, to see what they learn over
//! many generations.

use alf_core::{Action, Config, EnergyChange, Genome, LearningConfig, Sense, World};
use alf_experiments::wiring::Builder;
use alf_experiments::{Output, SAMPLE, compete, mean, sample, smell_worlds, still, summary};
use rayon::prelude::*;
use serde::Serialize;
use serde_json::json;

const SEEDS: u64 = 40;
const CONTEST_TICKS: u64 = 5000;
const RATES: [f64; 4] = [0.3, 1.0, 3.0, 10.0];
/// Rates for the populations that live by themselves, and when they are sampled.
const ALONE_RATES: [f64; 3] = [0.3, 1.0, 3.0];
const SAMPLE_AT: [u64; 3] = [3_000, 10_000, 30_000];
/// Weight of connections that are wired by hand from "food here" to eating.
const EATS: f64 = 1.5;

/// Weights at the start.
#[derive(Clone, Copy, Serialize)]
struct Start {
    name: &'static str,
    food_to_eat: f64,
    /// To "move forward". To "turn left" it is the opposite.
    smell: f64,
}

const SMELL_TO_LEARN: Start = Start { name: "smell to learn", food_to_eat: EATS, smell: 0.0 };
const BOTH_TO_LEARN: Start = Start { name: "both to learn", food_to_eat: 0.0, smell: 0.0 };
const FOLLOWER: Start = Start { name: "hand-wired follower", food_to_eat: EATS, smell: 1.0 };
const STRONG: Start = Start { name: "strong hand-wired follower", food_to_eat: EATS, smell: 4.0 };

/// The creature of `learning-lab`.
fn wire(start: &Start, learning_rate: f64) -> Genome {
    let mut b = Builder::default();
    let here = b.input(Sense::FoodHere);
    for _ in 0..2 {
        let eat = b.neuron(Some(Action::Eat), -0.5);
        b.connect(here, eat, start.food_to_eat);
    }
    let onward = b.adapting(Some(Action::MoveForward), 0.0, 0.2);
    let turn = b.adapting(Some(Action::TurnLeft), -0.3, 0.2);
    let smell = b.input(Sense::Smell);
    b.connect(smell, onward, start.smell);
    b.connect(smell, turn, -start.smell);
    b.genome.learning_rate = learning_rate;
    b.genome
}

/// Weights averaged over a population: from food to eating, and from smell toward food.
fn weights(genomes: &[Genome]) -> [f64; 2] {
    let w = |i: usize| mean(genomes.iter().map(|g| g.connections[i].2));
    [(w(0) + w(1)) / 2.0, (w(2) - w(3)) / 2.0]
}

/// Lets learners live by themselves, and samples the weights that offspring get.
fn alone(config: &Config, start: &Start, rate: f64, seed: u64) -> Vec<Vec<Genome>> {
    let genomes = vec![wire(start, rate); config.world.starting_creatures];
    let mut world = World::with_genomes(config.clone(), seed, genomes);
    let mut samples = Vec::new();
    while world.tick() < SAMPLE_AT[SAMPLE_AT.len() - 1] && !world.creatures().is_empty() {
        world.step();
        world.take_ended();
        if SAMPLE_AT.contains(&world.tick()) && !world.creatures().is_empty() {
            samples.push(sample(&world));
        }
    }
    samples
}

fn main() {
    let [_, (_, mut base)] = smell_worlds();
    base.mutation = still();
    let learning = |energy_change, pass_on| {
        let mut config = base.clone();
        config.learning = Some(LearningConfig { energy_change, pass_on, ..Default::default() });
        config
    };
    let changes = [EnergyChange::PerFood, EnergyChange::Relative];
    let mut output = Output::new(
        "learning-world",
        &json!({
            "seeds": SEEDS, "contest_ticks": CONTEST_TICKS, "rates": RATES, "alone_rates": ALONE_RATES,
            "sample_at": SAMPLE_AT, "starts": [SMELL_TO_LEARN, BOTH_TO_LEARN, FOLLOWER, STRONG],
            "config": learning(EnergyChange::Relative, true),
        }),
    );

    println!("Learners against the same creatures without learning");
    for start in [SMELL_TO_LEARN, BOTH_TO_LEARN] {
        let mut settings = vec![(changes[0], false, 0.0)];
        for change in changes {
            for pass_on in [false, true] {
                settings.extend(RATES.map(|rate| (change, pass_on, rate)));
            }
        }
        for (change, pass_on, rate) in settings {
            let config = learning(change, pass_on);
            let (learners, others) = (vec![wire(&start, rate); SAMPLE], vec![wire(&start, 0.0); SAMPLE]);
            let shares: Vec<_> = (1..=SEEDS)
                .into_par_iter()
                .map(|seed| compete(&config, 3_000_000 + seed, &learners, &others, CONTEST_TICKS))
                .collect();
            output.row(&json!({
                "start": start.name, "energy_change": change, "pass_on": pass_on, "rate": rate, "shares": shares,
            }));
            let offspring = if pass_on { "learned" } else { "birth" };
            println!(
                "{}, {change:?}, {offspring} weights, rate {rate}: {}",
                start.name,
                summary(shares.into_iter())
            );
        }
    }

    println!("Populations of learners that pass on what they learned, then stop learning");
    let mut settings = Vec::new();
    for start in [BOTH_TO_LEARN, STRONG] {
        for change in changes {
            settings.extend(ALONE_RATES.map(|rate| (start, change, rate)));
        }
    }
    let jobs: Vec<_> = settings.iter().flat_map(|s| (1..=SEEDS).map(move |seed| (s, seed))).collect();
    let mut populations: Vec<_> = jobs
        .into_par_iter()
        .map(|((start, change, rate), seed)| alone(&learning(*change, true), start, *rate, seed))
        .collect();
    for (start, change, rate) in &settings {
        let group: Vec<_> = populations.drain(..SEEDS as usize).collect();
        for (i, tick) in SAMPLE_AT.iter().enumerate() {
            let samples: Vec<_> = group.iter().filter_map(|p| p.get(i)).collect();
            let average = |k: usize| mean(samples.iter().map(|s| weights(s)[k]));
            println!(
                "{}, {change:?}, rate {rate}, tick {tick}: {} survived; weights to eating {:.2}, toward smell {:.2}",
                start.name,
                samples.len(),
                average(0),
                average(1)
            );
            for opponent in [FOLLOWER, STRONG] {
                let shares: Vec<_> = group
                    .par_iter()
                    .enumerate()
                    .filter_map(|(seed, p)| {
                        let frozen: Vec<_> =
                            p.get(i)?.iter().map(|g| Genome { learning_rate: 0.0, ..g.clone() }).collect();
                        let opponents = vec![wire(&opponent, 0.0); SAMPLE];
                        let world = 4_000_000 + seed as u64;
                        Some(compete(&base, world, &frozen, &opponents, CONTEST_TICKS))
                    })
                    .collect();
                output.row(&json!({
                    "alone": start.name, "energy_change": change, "rate": rate, "tick": tick,
                    "weights": samples.iter().map(|s| weights(s)).collect::<Vec<_>>(),
                    "against": opponent.name, "shares": shares,
                }));
                println!("  against the {}: {}", opponent.name, summary(shares.into_iter()));
            }
        }
    }
}
