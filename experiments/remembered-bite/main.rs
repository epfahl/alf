//! Can a creature built from today's neurons remember what its last bite did, and does that pay
//! when the toxic food depends on the place?
//!
//! The world of `toxic-regions`: food A gives 15 energy and food B costs 5, and in half of the
//! world it is the other way around. Also with a toxin that costs 15. Creatures are wired by hand. All of them follow the smell of
//! both foods in the same way, and differ only in what they eat.

use alf_core::{Action, ByAction, Config, FoodBConfig, Genome, LearningConfig, MutationConfig};
use alf_core::{Sense, TradeConfig, World};
use alf_experiments::wiring::Builder;
use alf_experiments::{Output, SAMPLE, compete, evolve_all, mean, smell_worlds, still, summary};
use rayon::prelude::*;
use serde::Serialize;
use serde_json::json;

const SEEDS: u64 = 40;
const MEAL: f64 = 15.0;
/// Energy of a toxic piece. The first is that of `toxic-regions`.
const TOXINS: [f64; 2] = [-5.0, -15.0];
/// Correlation lengths of the regions. Borders are about 3 times this far apart. With `None`, B is
/// toxic everywhere.
const REGIONS: [Option<f64>; 4] = [None, Some(16.0), Some(8.0), Some(4.0)];
const EVOLVE_TICKS: u64 = 10_000;
const WATCH_TICKS: u64 = 3000;
/// Habits are counted over the last of those ticks.
const COUNT_TICKS: u64 = 1000;
const CONTEST_TICKS: u64 = 5000;

/// The world of `toxic-regions`.
fn world(region: Option<f64>, toxin: f64) -> Config {
    let [_, (_, mut config)] = smell_worlds();
    let more = config.energy.food / MEAL;
    config.energy.food = MEAL;
    config.world.food_growth *= more;
    config.world.smell.half *= more;
    config.world.wear.as_mut().expect("this world has wear").per_meal /= more;
    let trade = region.map(|correlation_length| TradeConfig { correlation_length });
    config.world.food_b = Some(FoodBConfig { energy: toxin, growth: config.world.food_growth, trade });
    config.mutation = still();
    config
}

/// The populations of `toxic-regions` that learned and passed it on.
fn evolving(region: Option<f64>) -> Config {
    let mut config = world(region, TOXINS[0]);
    config.network.inputs.extend([Sense::FoodBHere, Sense::SmellB]);
    config.network.real_weights = true;
    config.network.adapting = 0.5;
    let usual = MutationConfig::default();
    config.mutation = MutationConfig {
        connection_redraw: usual.connection_redraw / 3.0,
        rate_redraw: usual.rate_redraw / 3.0,
        ..usual
    };
    config.learning = Some(LearningConfig { rate: 1.0, pass_on: true, ..Default::default() });
    config
}

#[derive(Clone, Copy, PartialEq)]
enum Diet {
    OnlyA,
    OnlyB,
    Both,
    /// Eats both. After a toxic bite of one food, eats only the other, until that one is toxic.
    Remembers,
    /// The same, but it forgets a toxic bite after 55 ticks on average.
    RemembersForAWhile,
}

/// Weights and biases are far apart, so that these neurons hardly ever do the unexpected: at a
/// total of 4 or more above or below the threshold, less than once in 10 million ticks.
fn wire(diet: Diet) -> Genome {
    let mut b = Builder::default();
    let here = [b.input(Sense::FoodHere), b.input(Sense::FoodBHere)];
    let smells = [b.input(Sense::Smell), b.input(Sense::SmellB)];
    // Wandering, as in the careful follower, but by the smell of both foods.
    let onward = b.adapting(Some(Action::MoveForward), 0.0, 0.2);
    let turn = b.adapting(Some(Action::TurnLeft), -0.3, 0.2);
    for smell in smells {
        b.connect(smell, onward, 1);
        b.connect(smell, turn, -1);
    }
    // Two votes to eat, so that eating wins over moving or turning.
    let eat = |b: &mut Builder, food: u32| {
        [0, 1].map(|_| {
            let neuron = b.neuron(Some(Action::Eat), -4.0);
            b.connect(food, neuron, 8);
            neuron
        })
    };
    match diet {
        Diet::OnlyA => {
            eat(&mut b, here[0]);
        }
        Diet::OnlyB => {
            eat(&mut b, here[1]);
        }
        Diet::Both => {
            eat(&mut b, here[0]);
            eat(&mut b, here[1]);
        }
        Diet::Remembers | Diet::RemembersForAWhile => {
            // Fires on the tick after energy dropped by more than 4, which only a toxic bite does.
            // At a rate of 1 it responds to the change in energy, which is sensed divided by 100.
            let energy = b.input(Sense::Energy);
            let hurt = b.adapting(None, -4.0, 1.0);
            b.connect(energy, hurt, -100);
            // Which food was here one tick ago, and two ticks ago, when the bite was taken. Then
            // whether that food was the one that hurt.
            let hurt_by = here.map(|food| {
                let one_ago = b.neuron(None, -4.0);
                b.connect(food, one_ago, 8);
                let two_ago = b.neuron(None, -4.0);
                b.connect(one_ago, two_ago, 8);
                let both = b.neuron(None, -12.0);
                b.connect(two_ago, both, 8);
                b.connect(hurt, both, 8);
                both
            });
            // For each food, a memory that keeps itself on. That food's toxic bite turns it on, and the
            // other's turns it off. With a weight of 5 it stays on with a chance of 1 / (1 + exp(-4)) per
            // tick, which is 0.982.
            let itself = if diet == Diet::Remembers { 8 } else { 5 };
            for (k, food) in here.into_iter().enumerate() {
                let memory = b.neuron(None, -4.0);
                b.connect(memory, memory, itself);
                b.connect(hurt_by[k], memory, 8);
                b.connect(hurt_by[1 - k], memory, -16);
                for neuron in eat(&mut b, food) {
                    b.connect(memory, neuron, -8);
                }
            }
        }
    }
    b.genome
}

#[derive(Serialize)]
struct Habits {
    creatures: usize,
    /// How often creatures chose to eat on nourishing food, on toxic food, and on neither.
    eats: [Option<f64>; 3],
    toxic_bites_per_100_nourishing: f64,
}

fn watch(config: &Config, seed: u64, genomes: &[Genome]) -> Option<Habits> {
    let mut world = World::with_genomes(config.clone(), seed, genomes.to_vec());
    // On nourishing food, on toxic food, and on neither: how many choices, and how many to eat.
    let mut chose = [[0.0; 2]; 3];
    while world.tick() < WATCH_TICKS && !world.creatures().is_empty() {
        world.step();
        world.take_ended();
        if world.tick() <= WATCH_TICKS - COUNT_TICKS {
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
    (!world.creatures().is_empty()).then(|| Habits {
        creatures: world.creatures().len(),
        eats: chose.map(|[all, ate]| (all > 0.0).then_some(ate / all)),
        toxic_bites_per_100_nourishing: 100.0 * chose[1][1] / chose[0][1],
    })
}

fn main() {
    let all = |diet: Diet| vec![wire(diet); SAMPLE];
    let half = [vec![wire(Diet::OnlyA); SAMPLE / 2], vec![wire(Diet::OnlyB); SAMPLE / 2]].concat();
    let kinds = [
        ("eats only A", all(Diet::OnlyA)),
        ("half eat only A, half only B", half),
        ("eats both", all(Diet::Both)),
        ("remembers", all(Diet::Remembers)),
        ("remembers for a while", all(Diet::RemembersForAWhile)),
    ];
    let configs = REGIONS.map(evolving);
    let mut output = Output::new(
        "remembered-bite",
        &json!({
            "seeds": SEEDS, "meal": MEAL, "toxins": TOXINS, "regions": REGIONS, "evolve_ticks": EVOLVE_TICKS,
            "watch_ticks": WATCH_TICKS, "count_ticks": COUNT_TICKS, "contest_ticks": CONTEST_TICKS,
            "creatures": kinds.iter().map(|k| json!({ "name": k.0, "genome": k.1.last() })).collect::<Vec<_>>(),
            "evolving": configs,
        }),
    );
    let evolved = evolve_all(&configs, SEEDS, &[EVOLVE_TICKS]);
    for toxin in TOXINS {
        for (region, evolved) in REGIONS.iter().zip(&evolved) {
            let config = world(*region, toxin);
            println!("toxin {toxin}, regions {region:?}");
            for (name, genomes) in &kinds {
                let watched: Vec<_> = (1..=SEEDS)
                    .into_par_iter()
                    .map(|seed| watch(&config, 1_000_000 + seed, genomes))
                    .collect();
                output
                    .row(&json!({ "toxin": toxin, "region": region, "creatures": name, "watched": watched }));
                let known: Vec<_> = watched.iter().flatten().collect();
                let eats = [0, 1, 2].map(|k| mean(known.iter().filter_map(|h| h.eats[k])));
                println!(
                    "  {name}: {} of {SEEDS} survived, {:.0} creatures; eats on nourishing {:.2}, toxic {:.2}; {:.1} \
                     toxic bites per 100 nourishing",
                    known.len(),
                    mean(known.iter().map(|h| h.creatures as f64)),
                    eats[0],
                    eats[1],
                    mean(known.iter().map(|h| h.toxic_bites_per_100_nourishing)),
                );
            }
            let mut report = |first: &str, second: &str, shares: Vec<Option<f64>>| {
                output.row(&json!({
                    "toxin": toxin, "region": region, "first": first, "second": second, "shares": shares,
                }));
                println!("  {first}, against {second}: {}", summary(shares.into_iter()));
            };
            for (a, b) in [(3, 1), (3, 2), (4, 1), (4, 2), (4, 3)] {
                let contest =
                    |seed| compete(&config, 5_000_000 + seed, &kinds[a].1, &kinds[b].1, CONTEST_TICKS);
                report(kinds[a].0, kinds[b].0, (1..=SEEDS).into_par_iter().map(contest).collect());
            }
            // They evolved with the first toxin only.
            if toxin == TOXINS[0] {
                let (name, ours) = &kinds[4];
                let shares = evolved.par_iter().filter_map(|e| {
                    let theirs = e.samples.first()?.iter();
                    let theirs: Vec<_> = theirs.map(|g| Genome { learning_rate: 0.0, ..g.clone() }).collect();
                    Some(compete(&config, 6_000_000 + e.seed, ours, &theirs, CONTEST_TICKS))
                });
                report(name, "evolved here with learning", shares.collect());
            }
        }
    }
}
