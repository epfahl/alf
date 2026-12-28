//! Do creatures come to tell two foods apart, by what each is worth?
//!
//! Food A always nourishes. Food B is toxic, worthless, or as good as A, in worlds that are
//! otherwise the same. Creatures can sense both kinds, and start with random networks.

use alf_core::{Action, Config, FoodBConfig, Genome, LearningConfig, MutationConfig, Sense, World};
use alf_experiments::wiring::careful_follower;
use alf_experiments::{Output, SAMPLE, compete, evolve_all, mean, smell_worlds, still, summary};
use rayon::prelude::*;
use serde::Serialize;
use serde_json::json;

const SEEDS: u64 = 40;
/// Energy in a piece of food A, as in the middle world of `meal-size`.
const MEAL: f64 = 15.0;
/// Energy in a piece of food B.
const VALUES: [f64; 3] = [-15.0, 0.0, 15.0];
/// Whether creatures learn, and pass on what they learned.
const LEARNING: [bool; 2] = [false, true];
const SAMPLE_AT: [u64; 4] = [1_000, 3_000, 10_000, 30_000];
const CONTEST_TICKS: u64 = 5000;
/// How long a sample is watched for its habits.
const WATCH_TICKS: u64 = 1000;

fn world(value: f64) -> Config {
    let [_, (_, mut config)] = smell_worlds();
    let more = config.energy.food / MEAL;
    config.energy.food = MEAL;
    config.world.food_growth *= more;
    config.world.smell.half *= more;
    config.world.wear.as_mut().expect("this world has wear").per_meal /= more;
    config.world.food_b = Some(FoodBConfig { energy: value, growth: config.world.food_growth, trade: None });
    config
}

/// Random networks, half of the neurons adapting, and a third of the usual chance that connections
/// and rates of adapting are redrawn, as in `meal-size`.
fn evolving(value: f64, learning: bool) -> Config {
    let mut config = world(value);
    config.network.inputs.extend([Sense::FoodBHere, Sense::SmellB]);
    config.network.real_weights = true;
    config.network.adapting = 0.5;
    let usual = MutationConfig::default();
    config.mutation = MutationConfig {
        connection_redraw: usual.connection_redraw / 3.0,
        rate_redraw: usual.rate_redraw / 3.0,
        ..usual
    };
    config.learning = learning.then(|| LearningConfig { rate: 1.0, pass_on: true, ..Default::default() });
    config
}

#[derive(Serialize)]
struct Habits {
    /// How often creatures chose to eat on food A, on food B, and on neither.
    eats: [Option<f64>; 3],
    /// How often creatures were on a square with food B, relative to the share of squares with it.
    on_b: f64,
    /// The smell of food B where creatures were, relative to the average over the world.
    smell_b: f64,
}

/// Watches these creatures for a while in a fresh world, where nothing mutates or learns.
fn watch(value: f64, seed: u64, genomes: &[Genome]) -> Option<Habits> {
    let mut config = world(value);
    config.mutation = still();
    let mut world = World::with_genomes(config, seed, genomes.to_vec());
    let squares = world.squares().len();
    let mut chose = [(0.0, 0.0); 3];
    let (mut b_squares, mut smell_here, mut smell_all) = (0.0, 0.0, 0.0);
    while world.tick() < WATCH_TICKS && !world.creatures().is_empty() {
        world.step();
        world.take_ended();
        let stats = world.stats();
        let actions = &stats.actions;
        let kinds = [&actions.food_here, &actions.food_b_here, &actions.no_food_here];
        for (c, actions) in chose.iter_mut().zip(kinds) {
            c.0 += actions.total() as f64;
            c.1 += actions.get(Action::Eat) as f64;
        }
        let living = world.creatures();
        // Weighted by creatures, so that crowded and empty times count alike for both.
        let count = living.len() as f64;
        b_squares += count * stats.food_b as f64 / squares as f64;
        smell_here += living.iter().map(|c| world.smell_b_at(c.position)).sum::<f64>();
        smell_all += count * (0..squares).map(|p| world.smell_b_at(p)).sum::<f64>() / squares as f64;
    }
    (smell_all > 0.0).then(|| Habits {
        eats: chose.map(|(all, ate)| (all > 0.0).then_some(ate / all)),
        on_b: chose[1].0 / b_squares,
        smell_b: smell_here / smell_all,
    })
}

fn main() {
    let kinds: Vec<_> = VALUES.iter().flat_map(|&v| LEARNING.map(|l| (v, l))).collect();
    let configs: Vec<_> = kinds.iter().map(|&(v, l)| evolving(v, l)).collect();
    let mut output = Output::new(
        "two-foods",
        &json!({
            "seeds": SEEDS, "meal": MEAL, "values": VALUES, "learning": LEARNING, "sample_at": SAMPLE_AT,
            "contest_ticks": CONTEST_TICKS, "watch_ticks": WATCH_TICKS, "evolving": configs,
        }),
    );
    let groups = evolve_all(&configs, SEEDS, &SAMPLE_AT);
    let frozen = |genomes: &[Genome]| -> Vec<Genome> {
        genomes.iter().map(|g| Genome { learning_rate: 0.0, ..g.clone() }).collect()
    };
    for ((&(value, learning), config), group) in kinds.iter().zip(&configs).zip(&groups) {
        let alive = group.iter().filter(|e| e.habits.is_some()).count();
        let average = |f: &dyn Fn(&alf_experiments::Habits) -> f64| {
            mean(group.iter().filter_map(|e| e.habits.as_ref()).map(f))
        };
        println!(
            "B worth {value}, learning {learning}: {alive} of {SEEDS} survived, {:.0} creatures",
            average(&|h| h.creatures)
        );
        for e in group {
            output.row(&json!({
                "value": value, "learning": learning, "seed": e.seed, "habits": e.habits,
                "extinct_tick": e.extinct_tick,
            }));
        }
        // Before any evolution, then at each sample.
        for i in 0..=SAMPLE_AT.len() {
            let tick = if i == 0 { 0 } else { SAMPLE_AT[i - 1] };
            let watched: Vec<_> = group
                .par_iter()
                .map(|e| {
                    let genomes = if i == 0 {
                        let random = World::new(config.clone(), 2_000_000 + e.seed);
                        random.creatures().iter().take(SAMPLE).map(|c| c.genome.clone()).collect()
                    } else {
                        e.samples.get(i - 1)?.clone()
                    };
                    watch(value, 1_000_000 + e.seed, &frozen(&genomes))
                })
                .collect();
            output.row(&json!({ "value": value, "learning": learning, "tick": tick, "watched": watched }));
            let known: Vec<_> = watched.iter().flatten().collect();
            let eats = [0, 1, 2].map(|k| mean(known.iter().filter_map(|h| h.eats[k])));
            println!(
                "  tick {tick}: eats on A {:.2}, on B {:.2}, on neither {:.2}; on B squares {:.2} times as often as \
                 chance; smell of B {:.2} times the average; {} populations",
                eats[0],
                eats[1],
                eats[2],
                mean(known.iter().map(|h| h.on_b)),
                mean(known.iter().map(|h| h.smell_b)),
                known.len()
            );
        }
    }

    println!("Contests, without learning or mutation");
    let last = SAMPLE_AT.len() - 1;
    let mut contest = |name: &str, value: f64, first: usize, second: Option<usize>| {
        let mut arena = world(value);
        arena.mutation = still();
        let shares: Vec<_> = (0..SEEDS as usize)
            .into_par_iter()
            .filter_map(|n| {
                let ours = frozen(groups[first][n].samples.get(last)?);
                let theirs = match second {
                    // From a different seed, so that they didn't grow up in the same place.
                    Some(k) => frozen(groups[k][(n + 7) % SEEDS as usize].samples.get(last)?),
                    None => vec![careful_follower(); SAMPLE],
                };
                Some(compete(&arena, 6_000_000 + n as u64, &ours, &theirs, CONTEST_TICKS))
            })
            .collect();
        output.row(&json!({ "contest": name, "world": value, "shares": shares }));
        println!("  B worth {value}: {name}: {}", summary(shares.into_iter()));
    };
    // `kinds` lists each value without learning, then with it.
    let (toxic, good) = (0, 2 * (VALUES.len() - 1));
    for value in [VALUES[0], VALUES[2]] {
        contest("raised where B is toxic, against raised where it is good", value, toxic, Some(good));
        contest("the same, with learning", value, toxic + 1, Some(good + 1));
    }
    for (k, &value) in VALUES.iter().enumerate() {
        contest("learning, against no learning", value, 2 * k + 1, Some(2 * k));
    }
    // It senses only food A, so it never eats B except by accident.
    contest("no learning, against the careful follower", VALUES[0], toxic, None);
    contest("learning, against the careful follower", VALUES[0], toxic + 1, None);
}
