//! Can one creature learn to eat, and to follow a smell, within its life?
//!
//! Each creature lives alone, with plenty of energy, and never splits, ages, or mutates. So
//! only learning can improve it. How well it does is the number of meals it finds.

use alf_core::{Action, Cause, Config, EnergyChange, FertilityConfig, Genome, LearningConfig, Sense, World};
use alf_experiments::wiring::Builder;
use alf_experiments::{Output, mean, still};
use rayon::prelude::*;
use serde::Serialize;
use serde_json::json;

const SEEDS: u64 = 40;
/// A creature in a normal world lives for about 70 ticks between splits.
const TICKS: u64 = 20_000;
/// Meals are counted in the first and the last stretch of this many ticks, and over all.
const STRETCH: u64 = 4000;
const RATES: [f64; 5] = [0.03, 0.1, 0.3, 1.0, 3.0];
const KEEPS: [f64; 6] = [0.0, 0.8, 0.9, 0.95, 0.98, 0.99];
/// Weight of the connections that are wired by hand from "food here" to eating.
const EATS: f64 = 1.5;

/// Weights at the start. `None` means that there is no connection.
#[derive(Clone, Copy, Serialize)]
struct Start {
    name: &'static str,
    food_to_eat: f64,
    /// To "move forward". To "turn left" it is the opposite.
    smell: Option<f64>,
}

const STARTS: [Start; 7] = [
    // For comparison. They don't learn.
    Start { name: "hand-wired to eat", food_to_eat: EATS, smell: None },
    Start { name: "hand-wired to eat and follow smell", food_to_eat: EATS, smell: Some(1.0) },
    Start { name: "hand-wired to eat and follow smell strongly", food_to_eat: EATS, smell: Some(4.0) },
    Start { name: "hand-wired to eat and flee smell", food_to_eat: EATS, smell: Some(-1.0) },
    // These have something to learn.
    Start { name: "eating to learn", food_to_eat: 0.0, smell: None },
    Start { name: "smell to learn", food_to_eat: EATS, smell: Some(0.0) },
    Start { name: "both to learn", food_to_eat: 0.0, smell: Some(0.0) },
];
const TO_LEARN: usize = 4;

/// Two neurons for eating, and one each for moving and turning, which adapt at 0.2. With
/// eating wired in, it is the creature of `smell-steps`, but with one input for food.
fn wire(start: &Start) -> Genome {
    let mut b = Builder::default();
    let here = b.input(Sense::FoodHere);
    for _ in 0..2 {
        // Tries to eat now and then, about 12% of the time, before it has learned anything.
        let eat = b.neuron(Some(Action::Eat), -0.5);
        b.connect(here, eat, start.food_to_eat);
    }
    let onward = b.adapting(Some(Action::MoveForward), 0.0, 0.2);
    let turn = b.adapting(Some(Action::TurnLeft), -0.3, 0.2);
    if let Some(weight) = start.smell {
        let smell = b.input(Sense::Smell);
        b.connect(smell, onward, weight);
        b.connect(smell, turn, -weight);
    }
    b.genome
}

#[derive(Serialize)]
struct Life {
    seed: u64,
    /// Meals per 1,000 ticks.
    meals_first: f64,
    meals_last: f64,
    meals: f64,
    /// Share of the last stretch spent waiting, whether chosen or forced by fatigue.
    waiting: f64,
    /// Meals eaten before the weights to eating first averaged half of the hand-wired ones.
    meals_to_learn_eating: Option<f64>,
    /// The same for smell: until it averages 0.5 toward food.
    meals_to_learn_smell: Option<f64>,
    /// Weights at the end, in the order they are wired.
    weights: Vec<f64>,
}

fn live(config: &Config, learning: Option<&LearningConfig>, start: &Start, seed: u64) -> Life {
    let mut config = config.clone();
    config.learning = learning.cloned();
    let food = config.energy.food;
    let learning_rate = learning.map_or(0.0, |l| l.rate);
    let genome = Genome { learning_rate, ..wire(start) };
    let mut world = World::with_genomes(config, seed, vec![genome]);
    let (mut first, mut last, mut all, mut waiting) = (0.0, 0.0, 0.0, 0.0);
    let (mut learned, mut learned_smell) = (None, None);
    while world.tick() < TICKS {
        world.step();
        let meals = world.stats().energy_changes.get(Cause::Food) / food;
        all += meals;
        let creature = &world.creatures()[0];
        if world.tick() <= STRETCH {
            first += meals;
        }
        if world.tick() > TICKS - STRETCH {
            last += meals;
            waiting += f64::from(u8::from(creature.last_action == Action::Wait));
        }
        if meals > 0.0 {
            let weights = creature.network.weights();
            if learned.is_none() {
                learned = (weights[0] + weights[1] >= EATS).then_some(all);
            }
            if learned_smell.is_none() && start.smell.is_some() {
                learned_smell = (weights[2] - weights[3] >= 1.0).then_some(all);
            }
        }
    }
    let per_thousand = |meals: f64, ticks: u64| meals * 1000.0 / ticks as f64;
    Life {
        seed,
        meals_first: per_thousand(first, STRETCH),
        meals_last: per_thousand(last, STRETCH),
        meals: per_thousand(all, TICKS),
        waiting: waiting / STRETCH as f64,
        meals_to_learn_eating: learned,
        meals_to_learn_smell: learned_smell,
        weights: world.creatures()[0].network.weights(),
    }
}

fn world() -> Config {
    // Never dies of age.
    let mut config = Config { mutation: still(), lifespan: None, ..Default::default() };
    config.world.starting_creatures = 1;
    config.world.wear = None;
    config.world.fertility = Some(FertilityConfig::default());
    config.world.smell.half = 1.0;
    config.energy.food = 30.0;
    // With nobody else eating, food is as sparse as in the sparse world: about 8% of squares.
    config.world.food_growth = 0.000_13;
    // Never starves or splits.
    config.energy.start = 1_000_000.0;
    config.splitting.never_at = 1e12;
    config.splitting.always_at = 2e12;
    config
}

fn main() {
    let config = world();
    let rule = |rate, keep, average_ticks| LearningConfig {
        rate,
        keep,
        average_ticks,
        // Energy is far above normal here, so relative changes would be tiny.
        energy_change: EnergyChange::PerFood,
        pass_on: false,
    };
    let mut rules: Vec<LearningConfig> = Vec::new();
    for keep in KEEPS {
        rules.extend(RATES.map(|rate| rule(rate, keep, None)));
    }
    rules.extend(RATES.map(|rate| rule(rate, 0.95, Some(100.0))));

    let mut settings: Vec<(&Start, Option<&LearningConfig>)> = STARTS.iter().map(|s| (s, None)).collect();
    for start in &STARTS[TO_LEARN..] {
        settings.extend(rules.iter().map(|r| (start, Some(r))));
    }
    let mut output = Output::new(
        "learning-lab",
        &json!({
            "seeds": SEEDS, "ticks": TICKS, "stretch": STRETCH, "starts": STARTS, "rules": rules,
            "config": config,
        }),
    );
    let jobs: Vec<_> = settings.iter().flat_map(|s| (1..=SEEDS).map(move |seed| (s, seed))).collect();
    let mut lives: Vec<_> =
        jobs.into_par_iter().map(|((start, rule), seed)| live(&config, *rule, start, seed)).collect();
    let mut food = World::new(config.clone(), 1);
    (0..100).for_each(|_| food.step());
    println!("food on {} squares", food.stats().food);
    for (start, rule) in &settings {
        let group: Vec<_> = lives.drain(..SEEDS as usize).collect();
        for life in &group {
            output.row(&json!({ "start": start.name, "rule": rule, "life": life }));
        }
        let average = |f: &dyn Fn(&Life) -> f64| mean(group.iter().map(f));
        let name = rule.map_or("no learning".into(), |r| {
            let usual = if r.average_ticks.is_some() { ", minus average" } else { "" };
            format!("keep {}, rate {}{usual}", r.keep, r.rate)
        });
        let learned = |f: &dyn Fn(&Life) -> Option<f64>| {
            let meals: Vec<_> = group.iter().filter_map(f).collect();
            format!("{} after {:.0} meals", meals.len(), mean(meals.iter().copied()))
        };
        let weights: Vec<_> = (0..group[0].weights.len())
            .map(|i| format!("{:.2}", average(&|l: &Life| l.weights[i])))
            .collect();
        println!(
            "{}, {name}: meals per 1,000 ticks {:.1} at first, {:.1} at the end; waiting {:.0}%; learned to eat: \
             {}; to follow smell: {}; weights {}",
            start.name,
            average(&|l| l.meals_first),
            average(&|l| l.meals_last),
            100.0 * average(&|l| l.waiting),
            learned(&|l| l.meals_to_learn_eating),
            learned(&|l| l.meals_to_learn_smell),
            weights.join(" "),
        );
    }
}
