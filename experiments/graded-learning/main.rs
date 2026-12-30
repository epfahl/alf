//! How well does learning work with graded neurons, and what does it add?
//!
//! With on/off neurons, learning compares whether a neuron fired with its chance of firing. With graded
//! neurons, it compares whether an action was picked with the chance it had, and only output neurons
//! learn.
//!
//! 1. **Lab.** As in `learning-lab`, a creature alone has to learn to eat, and to follow the smell of
//!    food. The rate at which graded creatures with both to learn find the most food in the end is used
//!    in part 2. If they don't clearly learn to eat, the program stops.
//! 2. **Populations.** Graded with learning, graded without, and on/off with learning evolve from random
//!    networks, in the sparse world and in one where the toxic food depends on the place (F35). Learned
//!    weights are passed on. Then 100 creatures of one kind meet 100 of another. Learning and mutation
//!    are off in these contests, so they compare what was inherited.
//!
//! Decided beforehand, with a limit of 3 standard errors: the new rule replaces the old one unless
//! graded creatures that learned do clearly worse than on/off ones that learned, at the last sample in
//! either world. The comparison with graded creatures that don't learn only tells where learning helps.
//!
//! With `lab` as an argument, only part 1 runs, and nothing is written.

use alf_core::{
    Action, Cause, Config, FoodBConfig, Genome, LearningConfig, NetworkConfig, Sense, TradeConfig, World,
};
use alf_experiments::wiring::Builder;
use alf_experiments::{
    Contest, Output, SAMPLE, compete, evolve_all, gentle_rewiring, over_populations, share_by_population,
    small_meals, still,
};
use rayon::prelude::*;
use serde::Serialize;
use serde_json::json;

const RATES: [f64; 3] = [0.3, 1.0, 3.0];
/// The rate of on/off creatures in part 2, as in earlier experiments.
const ON_OFF_RATE: f64 = 1.0;

const LAB_SEEDS: u64 = 40;
const LAB_TICKS: u64 = 20_000;
/// Meals are counted in the last stretch of this many ticks.
const STRETCH: u64 = 4000;
/// Creatures in the lab hold far more energy than usual, so that they never starve. Their rate is raised
/// to match, so that a meal changes weights about as much as for a creature that holds `USUAL_ENERGY`.
const LAB_ENERGY: f64 = 1e6;
const USUAL_ENERGY: f64 = 75.0;
/// Weight of the connections wired by hand from "food here" to each of the two neurons for eating.
const EATS: f64 = 1.5;

const POPULATIONS: u64 = 40;
const SAMPLE_AT: [u64; 3] = [3_000, 10_000, 50_000];
const CONTEST_TICKS: u64 = 5000;
/// How many populations of the other kind each one meets.
const OPPONENTS: usize = 5;

/// Weights at the start. `None` means that there is no connection.
#[derive(Clone, Copy, Serialize)]
struct Start {
    name: &'static str,
    food_to_eat: f64,
    /// To "move forward". To "turn left" it is the opposite.
    smell: Option<f64>,
}

const STARTS: [Start; 5] = [
    Start { name: "eating to learn", food_to_eat: 0.0, smell: None },
    Start { name: "smell to learn", food_to_eat: EATS, smell: Some(0.0) },
    Start { name: "both to learn", food_to_eat: 0.0, smell: Some(0.0) },
    // For comparison. They don't learn.
    Start { name: "hand-wired to eat", food_to_eat: EATS, smell: None },
    Start { name: "hand-wired to eat and follow smell", food_to_eat: EATS, smell: Some(1.0) },
];

/// The creature of `learning-lab`: two neurons for eating, and one each for moving and turning, which
/// adapt.
fn wire(start: &Start, graded: bool, rate: f64) -> Genome {
    let mut b = Builder::default();
    let here = b.input(Sense::FoodHere);
    for _ in 0..2 {
        // Tries to eat about 12% of the time before it has learned anything, with either kind of neuron.
        let eat = b.neuron(Some(Action::Eat), if graded { -0.15 } else { -0.5 });
        b.connect(here, eat, start.food_to_eat);
    }
    let onward = b.adapting(Some(Action::MoveForward), 0.0, 0.2);
    let turn = b.adapting(Some(Action::TurnLeft), -0.3, 0.2);
    if let Some(weight) = start.smell {
        let smell = b.input(Sense::Smell);
        b.connect(smell, onward, weight);
        b.connect(smell, turn, -weight);
    }
    Genome { graded, learning_rate: rate * LAB_ENERGY / USUAL_ENERGY, ..b.genome }
}

/// The default world, from a file so that later changes to the defaults don't alter results. But with
/// little food, and a creature that never dies or splits.
fn lab() -> Config {
    let mut config: Config =
        serde_json::from_str(include_str!("../smell-config.json")).expect("smell-config.json is valid");
    config.mutation = still();
    config.lifespan = None;
    config.world.starting_creatures = 1;
    config.world.wear = None;
    config.world.smell.half = 1.0;
    config.energy.food = 30.0;
    // With nobody else eating, food is about as sparse as in the sparse world.
    config.world.food_growth = 0.000_13;
    config.energy.start = LAB_ENERGY;
    config.splitting.never_at = 1e12;
    config.splitting.always_at = 2e12;
    config.learning = Some(LearningConfig::default());
    config
}

/// Meals per 1,000 ticks in the last stretch.
fn live(config: &Config, genome: Genome, seed: u64) -> f64 {
    let mut world = World::with_genomes(config.clone(), seed, vec![genome]);
    let mut meals = 0.0;
    while world.tick() < LAB_TICKS {
        world.step();
        if world.tick() > LAB_TICKS - STRETCH {
            meals += world.stats().energy_changes.get(Cause::Food) / config.energy.food;
        }
    }
    meals * 1000.0 / STRETCH as f64
}

#[derive(Serialize)]
struct Lesson {
    graded: bool,
    start: &'static str,
    /// 0 if it doesn't learn.
    rate: f64,
    /// Per 1,000 ticks in the last stretch, for each creature.
    meals: Vec<f64>,
}

impl Lesson {
    /// The average over creatures, and its standard error.
    fn average(&self) -> (f64, f64) {
        let (average, error, _) = over_populations(self.meals.iter().copied());
        (average, error)
    }
}

/// The best rate for graded creatures, or `None` if they didn't learn to eat.
fn run_lab(config: &Config) -> (Vec<Lesson>, Option<f64>) {
    let mut kinds = Vec::new();
    for graded in [true, false] {
        for start in &STARTS {
            kinds.push((graded, start, 0.0));
            if start.name.ends_with("to learn") {
                kinds.extend(RATES.map(|rate| (graded, start, rate)));
            }
        }
    }
    let jobs: Vec<_> = kinds.iter().flat_map(|k| (1..=LAB_SEEDS).map(move |seed| (k, seed))).collect();
    let meals: Vec<f64> = jobs
        .into_par_iter()
        .map(|(&(graded, start, rate), seed)| live(config, wire(start, graded, rate), seed))
        .collect();
    let lessons: Vec<Lesson> = kinds
        .iter()
        .zip(meals.chunks(LAB_SEEDS as usize))
        .map(|(&(graded, start, rate), meals)| Lesson {
            graded,
            start: start.name,
            rate,
            meals: meals.to_vec(),
        })
        .collect();
    for l in &lessons {
        let (average, error) = l.average();
        let kind = if l.graded { "graded" } else { "on/off" };
        println!("{kind}, {}, rate {}: {average:.1} ({error:.1}) meals per 1,000 ticks", l.start, l.rate);
    }
    let find = |start, rate| {
        let found = lessons.iter().find(|l| l.graded && l.start == start && l.rate == rate);
        found.expect("it was tried").average()
    };
    let best = RATES
        .into_iter()
        .max_by(|&a, &b| find("both to learn", a).0.total_cmp(&find("both to learn", b).0))
        .expect("there are rates");
    let (before, after) = (find("eating to learn", 0.0), find("eating to learn", best));
    let learned = after.0 - before.0 > 3.0 * before.1.hypot(after.1);
    println!(
        "best rate for graded creatures: {best}, which {} to eat",
        if learned { "learned" } else { "DIDN'T learn" }
    );
    (lessons, learned.then_some(best))
}

/// As in the recent experiments, with half of the neurons adapting.
fn sparse() -> Config {
    let mut config = small_meals(15.0);
    config.network.adapting = 0.5;
    config.mutation = gentle_rewiring();
    config
}

/// Food A gives 15 energy and food B costs 5, and in half of the world it is the other way around, with
/// borders about 50 squares apart. As in `toxic-regions`.
fn regions() -> Config {
    let mut config = sparse();
    let trade = Some(TradeConfig { correlation_length: 16.0 });
    config.world.food_b = Some(FoodBConfig { energy: -5.0, growth: config.world.food_growth, trade });
    config.network.inputs.extend([Sense::FoodBHere, Sense::SmellB]);
    config
}

const KINDS: [&str; 3] = ["graded, learning", "graded, not learning", "on/off, learning"];

fn kinds(config: &Config, rate: f64) -> [Config; 3] {
    [(true, Some(rate)), (true, None), (false, Some(ON_OFF_RATE))].map(|(graded, rate)| Config {
        network: NetworkConfig { graded, ..config.network.clone() },
        learning: rate.map(|rate| LearningConfig { rate, pass_on: true, ..Default::default() }),
        ..config.clone()
    })
}

fn main() {
    let lab = lab();
    if std::env::args().nth(1).as_deref() == Some("lab") {
        run_lab(&lab);
        return;
    }
    let worlds = [("sparse", sparse()), ("regions", regions())];
    let mut output = Output::new(
        "graded-learning",
        &json!({
            "lab": lab, "lab_seeds": LAB_SEEDS, "lab_ticks": LAB_TICKS, "stretch": STRETCH, "starts": STARTS,
            "rates": RATES, "on_off_rate": ON_OFF_RATE, "usual_energy": USUAL_ENERGY,
            "worlds": worlds.each_ref().map(|(name, config)| json!({ "name": name, "config": config })),
            "kinds": KINDS, "populations": POPULATIONS, "sample_at": SAMPLE_AT, "contest_ticks": CONTEST_TICKS,
            "creatures_per_side": SAMPLE, "opponents": OPPONENTS,
        }),
    );
    let (lessons, best) = run_lab(&lab);
    lessons.iter().for_each(|l| output.row(&json!({ "result": "lab", "lesson": l })));
    let Some(rate) = best else { return };
    output.row(&json!({ "result": "rate", "graded_rate": rate }));

    let configs: Vec<Config> = worlds.iter().flat_map(|(_, config)| kinds(config, rate)).collect();
    let evolved = evolve_all(&configs, POPULATIONS, &SAMPLE_AT);
    for ((world, config), groups) in worlds.iter().zip(evolved.chunks(KINDS.len())) {
        println!("{world} world");
        for (kind, group) in KINDS.iter().zip(groups) {
            for e in group {
                output.row(&json!({
                    "result": "population", "world": world, "kind": kind, "seed": e.seed,
                    "extinct_tick": e.extinct_tick, "habits": e.habits,
                }));
            }
            let habits: Vec<_> = group.iter().filter_map(|e| e.habits.as_ref()).collect();
            let (creatures, error, _) = over_populations(habits.iter().map(|h| h.creatures));
            println!(
                "    {kind}: {} of {POPULATIONS} survived, {creatures:.0} ({error:.0}) creatures",
                habits.len()
            );
        }
        let mut arena = config.clone();
        arena.mutation = still();
        let n = POPULATIONS as usize;
        for (against, name) in [(2, "on/off, learning"), (1, "graded, not learning")] {
            for (at, tick) in SAMPLE_AT.iter().enumerate() {
                let contests: Vec<Contest> = (0..n * OPPONENTS)
                    .into_par_iter()
                    .with_max_len(1)
                    .filter_map(|k| {
                        // Never the same seed, because those started from similar networks on the same
                        // ground.
                        let (i, j) = (k / OPPONENTS, (k / OPPONENTS + 1 + 7 * (k % OPPONENTS)) % n);
                        let (a, b) = (&groups[0][i], &groups[against][j]);
                        let world_seed = 7_000_000 + k as u64;
                        let (first, second) = (a.samples.get(at)?, b.samples.get(at)?);
                        let first_share = compete(&arena, world_seed, first, second, CONTEST_TICKS);
                        Some(Contest { first_seed: a.seed, second_seed: b.seed, world_seed, first_share })
                    })
                    .collect();
                for contest in &contests {
                    output.row(&json!({
                        "result": "contest", "world": world, "against": name, "tick": tick, "contest": contest,
                    }));
                }
                let (share, error) = share_by_population(&contests, POPULATIONS);
                let verdict = match (share - 0.5) / error {
                    z if z > 3.0 => "clearly BETTER",
                    z if z < -3.0 => "clearly WORSE",
                    _ => "no clear difference",
                };
                println!(
                    "    tick {tick}, graded and learning against {name}: share {share:.3} ({error:.3}), {} \
                     contests: {verdict}",
                    contests.len()
                );
            }
        }
    }
}
