//! Does evolution find creatures that combine two senses, where that pays a lot? And do hidden neurons
//! help it to?
//!
//! In the world of `ground-and-food`, the ground decides which of two foods is good. Hand-wired creatures
//! that ate only the good food took over nearly every world, with or without hidden neurons (F53).
//! Here populations with 0 and with 6 hidden neurons evolve from random networks, by mutation and
//! learning that is passed on.
//!
//! A population of two kinds of specialists would look as if it combined the senses. So single creatures
//! are tested: 100 copies of one live in a new world for a while, without mutation or learning. Its score
//! is how often it eats on good food, for the food where that is lower, less how often it eats on bad
//! food, for the food where that is higher. It combines the senses if the score is above 0.25.
//!
//! Decided beforehand, for the full time: a population has found the combination if at least half of its
//! tested creatures combine the senses. Hidden neurons help if clearly more of the populations alive with
//! 6 than with 0 have found it, or if creatures with 6 end with clearly more than half of the living in
//! shared worlds. Clearly means by more than 3 standard errors.

use alf_core::{Action, Config, FoodBConfig, Genome, LearningConfig, Sense, TradeConfig, World};
use alf_experiments::wiring::{Diet, Hold, wire};
use alf_experiments::{
    Contest, Output, SAMPLE, compete, evolve_all, gentle_rewiring, mean, share_by_population, small_meals,
    still,
};
use rayon::prelude::*;
use serde::Serialize;
use serde_json::json;

/// Many die out early on.
const POPULATIONS: u64 = 120;
const SAMPLE_AT: [u64; 3] = [10_000, 30_000, 100_000];
const TOXIN: f64 = -15.0;
/// Correlation lengths of the patches of ground. Borders are about 3 times this far apart.
const PATCHES: [f64; 2] = [4.0, 16.0];
const HIDDEN: [usize; 2] = [6, 0];
/// How many creatures of each population are tested, and for how long.
const TESTED: usize = 10;
const TEST_TICKS: u64 = 200;
const COMBINES_ABOVE: f64 = 0.25;
const CONTEST_TICKS: u64 = 3000;
/// How many populations of the other size each one meets.
const OPPONENTS: usize = 10;

fn world(correlation_length: f64) -> Config {
    let mut config = small_meals(15.0);
    let trade = Some(TradeConfig { correlation_length });
    config.world.food_b = Some(FoodBConfig { energy: TOXIN, growth: config.world.food_growth, trade });
    config
}

fn evolving(patch: f64, hidden: usize) -> Config {
    let mut config = world(patch);
    config.network.inputs.extend([Sense::FoodBHere, Sense::SmellB, Sense::GroundHere]);
    config.network.adapting = 0.5;
    config.network.hidden = hidden;
    config.mutation = gentle_rewiring();
    config.learning = Some(LearningConfig { rate: 1.0, pass_on: true, ..Default::default() });
    config
}

#[derive(Serialize)]
struct Tested {
    /// How often it ate on good A, good B, bad A, and bad B. `None` if it was never there.
    eats: [Option<f64>; 4],
    score: Option<f64>,
}

impl Tested {
    fn combines(&self) -> bool {
        self.score.is_some_and(|s| s > COMBINES_ABOVE)
    }
}

/// Counts what copies of this creature do on each food and ground.
fn test(arena: &Config, genome: &Genome, seed: u64) -> Tested {
    let copy = Genome { learning_rate: 0.0, ..genome.clone() };
    let at = |sense| copy.inputs.iter().position(|i| i.sense == sense).expect("a sense they have");
    let [a, b, ground] = [Sense::FoodHere, Sense::FoodBHere, Sense::GroundHere].map(at);
    let mut world = World::with_genomes(arena.clone(), seed, vec![copy.clone(); SAMPLE]);
    let mut counts = [[0u32; 2]; 4];
    while world.tick() < TEST_TICKS && !world.creatures().is_empty() {
        world.step();
        world.take_ended();
        for creature in world.creatures() {
            // What it sensed before it acted. Newborn creatures have sensed nothing yet.
            let sensed = creature.network.inputs();
            let kind = match (sensed[a] == 1.0, sensed[b] == 1.0, sensed[ground] == 1.0) {
                (true, _, false) => 0,
                (_, true, true) => 1,
                (true, _, true) => 2,
                (_, true, false) => 3,
                _ => continue,
            };
            let chose = creature.too_tired_for.unwrap_or(creature.last_action);
            counts[kind][0] += 1;
            counts[kind][1] += u32::from(chose == Action::Eat);
        }
    }
    let eats = counts.map(|[all, ate]| (all > 0).then(|| f64::from(ate) / f64::from(all)));
    let score = match eats {
        [Some(good_a), Some(good_b), Some(bad_a), Some(bad_b)] => Some(good_a.min(good_b) - bad_a.max(bad_b)),
        _ => None,
    };
    Tested { eats, score }
}

fn main() {
    let configs: Vec<_> = PATCHES.iter().flat_map(|&patch| HIDDEN.map(|h| evolving(patch, h))).collect();
    let mut output = Output::new(
        "finding-combinations",
        &json!({
            "populations": POPULATIONS, "sample_at": SAMPLE_AT, "toxin": TOXIN, "patches": PATCHES,
            "hidden": HIDDEN, "tested": TESTED, "test_ticks": TEST_TICKS, "combines_above": COMBINES_ABOVE,
            "contest_ticks": CONTEST_TICKS, "opponents": OPPONENTS, "creatures_per_side": SAMPLE,
            "evolving": configs,
        }),
    );
    let n = POPULATIONS as usize;
    let evolved = evolve_all(&configs, POPULATIONS, &SAMPLE_AT);
    for (&patch, sizes) in PATCHES.iter().zip(evolved.chunks(2)) {
        println!("patches with correlation length {patch}");
        let arena = Config { mutation: still(), ..world(patch) };
        // The test itself, on creatures known to combine the senses or not.
        for (name, diet) in [
            ("hidden, pausing", Diet::Good { hold: Hold::Pausing, stand_in: false }),
            ("stand-in, turning", Diet::Good { hold: Hold::Turning, stand_in: true }),
            ("good A only", Diet::GoodA),
            ("all but bad B", Diet::AllButBadB),
        ] {
            let tested = test(&arena, &wire(diet), 1);
            println!("    hand-wired, {name}: eats {:.2?}, score {:.2?}", tested.eats, tested.score);
            output.row(&json!({ "patch": patch, "hand_wired": name, "tested": tested }));
        }
        for (at, tick) in SAMPLE_AT.into_iter().enumerate() {
            let mut found = Vec::new();
            for (hidden, populations) in HIDDEN.into_iter().zip(sizes) {
                let tested: Vec<Option<Vec<Tested>>> = populations
                    .par_iter()
                    .map(|e| {
                        let genomes = e.samples.get(at)?.iter().step_by(SAMPLE / TESTED);
                        Some(genomes.zip(8_000_000..).map(|(g, seed)| test(&arena, g, seed)).collect())
                    })
                    .collect();
                output.row(&json!({ "patch": patch, "tick": tick, "hidden": hidden, "populations": tested }));
                let alive: Vec<_> = tested.iter().flatten().collect();
                let share =
                    |t: &Vec<Tested>| t.iter().filter(|t| t.combines()).count() as f64 / t.len() as f64;
                let successes = alive.iter().filter(|t| share(t) >= 0.5).count();
                let p = successes as f64 / alive.len() as f64;
                found.push((p, p * (1.0 - p) / alive.len() as f64));
                let eats =
                    [0, 1, 2, 3].map(|k| mean(alive.iter().copied().flatten().filter_map(|t| t.eats[k])));
                println!(
                    "    tick {tick}, {hidden} hidden: {successes} of {} alive found it; {:.2} of creatures \
                     combine, mean score {:.2}; eats on good A {:.2}, good B {:.2}, bad A {:.2}, bad B {:.2}",
                    alive.len(),
                    mean(alive.iter().map(|t| share(t))),
                    mean(alive.iter().copied().flatten().filter_map(|t| t.score)),
                    eats[0],
                    eats[1],
                    eats[2],
                    eats[3],
                );
            }
            let error = (found[0].1 + found[1].1).sqrt();
            println!("        difference {:.3} (standard error {error:.3})", found[0].0 - found[1].0);
        }
        // Contests at the end, without learning, so that only what creatures are born with counts.
        let born = |k: usize, i: usize| -> Option<Vec<Genome>> {
            let genomes = sizes[k][i].samples.get(SAMPLE_AT.len() - 1)?.iter();
            Some(genomes.map(|g| Genome { learning_rate: 0.0, ..g.clone() }).collect())
        };
        let contests: Vec<Contest> = (0..n * OPPONENTS)
            .into_par_iter()
            .with_max_len(1)
            .filter_map(|k| {
                // Never the same seed, because those started on the same ground.
                let (i, j) = (k / OPPONENTS, (k / OPPONENTS + 1 + 3 * (k % OPPONENTS)) % n);
                let (first, second) = (born(0, i)?, born(1, j)?);
                let world_seed = 6_000_000 + k as u64;
                let first_share = compete(&arena, world_seed, &first, &second, CONTEST_TICKS);
                Some(Contest { first_seed: i as u64 + 1, second_seed: j as u64 + 1, world_seed, first_share })
            })
            .collect();
        output.row(&json!({ "patch": patch, "contests": contests }));
        let (share, error) = share_by_population(&contests, POPULATIONS);
        println!(
            "    share with 6 hidden {share:.3} (standard error {error:.3}), {} contests",
            contests.len()
        );
    }
}
