//! Which search copes best when the toxic food depends on the place: small mutations, larger
//! ones, or learning that is passed on?
//!
//! Food A gives 15 energy and food B costs 5. (At 15, few random populations survived a pilot.) In half of the world it is the other way around.
//! Creatures can sense both kinds, but not which region they are in.

use alf_core::{Action, ByAction, Config, CreatureId, FoodBConfig, Genome, Sense, TradeConfig, World};
use alf_core::{LearningConfig, MutationConfig};
use alf_experiments::{Output, compete, mean, sample, smell_worlds, still, summary};
use rayon::prelude::*;
use serde::Serialize;
use serde_json::json;
use std::collections::BTreeMap;

const SEEDS: u64 = 60;
const MEAL: f64 = 15.0;
const TOXIN: f64 = -5.0;
/// Correlation lengths of the regions. Borders are about 3 times this far apart. With `None`, B is
/// toxic everywhere.
const REGIONS: [Option<f64>; 4] = [None, Some(16.0), Some(8.0), Some(4.0)];
const WAYS: [&str; 3] = ["mutation 0.1", "mutation 0.3", "learning, mutation 0.1"];
const SAMPLE_AT: [u64; 2] = [10_000, 30_000];
/// Habits and crossings are counted over this many ticks before each sample.
const WATCH_TICKS: u64 = 1000;
const CONTEST_TICKS: u64 = 5000;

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

/// Random networks, half of the neurons adapting, and a third of the usual chance that connections
/// and rates of adapting are redrawn, as in `two-foods`.
fn evolving(region: Option<f64>, way: usize) -> Config {
    let mut config = world(region);
    config.network.inputs.extend([Sense::FoodBHere, Sense::SmellB]);
    config.network.real_weights = true;
    config.network.adapting = 0.5;
    let usual = MutationConfig::default();
    let sd = if way == 1 { 0.3 } else { 0.1 };
    config.mutation = MutationConfig {
        connection_redraw: usual.connection_redraw / 3.0,
        rate_redraw: usual.rate_redraw / 3.0,
        bias_sd: sd,
        weight_sd: sd,
        ..usual
    };
    config.learning = (way == 2).then(|| LearningConfig { rate: 1.0, pass_on: true, ..Default::default() });
    config
}

#[derive(Default)]
struct Watch {
    /// On nourishing food, on toxic food, and on neither: how many choices, and how many to eat.
    chose: [(f64, f64); 3],
    /// For each living creature: the region it is in, and how often its line crossed a border.
    lines: BTreeMap<CreatureId, (bool, u32)>,
}

#[derive(Serialize)]
struct Habits {
    creatures: usize,
    /// How often creatures chose to eat on nourishing food, on toxic food, and on neither.
    eats: [Option<f64>; 3],
    /// Borders that the average living creature's line crossed while watched.
    crossings: f64,
}

impl Watch {
    fn step(&mut self, world: &mut World) {
        world.step();
        world.take_ended();
        let actions = &world.stats().actions;
        let count = |a: &ByAction| [a.total() as f64, a.get(Action::Eat) as f64];
        let toxic = count(&actions.toxic_here);
        let (a, b) = (count(&actions.food_here), count(&actions.food_b_here));
        let good = [0, 1].map(|k| a[k] + b[k] - toxic[k]);
        for (sum, new) in self.chose.iter_mut().zip([good, toxic, count(&actions.no_food_here)]) {
            sum.0 += new[0];
            sum.1 += new[1];
        }
        let lines = world.creatures().iter().map(|c| {
            let here = world.traded_at(c.position);
            let known = self.lines.get(&c.id).or_else(|| self.lines.get(&c.parent?));
            let (before, crossed) = known.copied().unwrap_or((here, 0));
            (c.id, (here, crossed + u32::from(before != here)))
        });
        self.lines = lines.collect();
    }

    fn habits(&self) -> Option<Habits> {
        (!self.lines.is_empty()).then(|| Habits {
            creatures: self.lines.len(),
            eats: self.chose.map(|(all, ate)| (all > 0.0).then_some(ate / all)),
            crossings: mean(self.lines.values().map(|l| f64::from(l.1))),
        })
    }
}

/// A sample and the habits before it, at each requested tick that the population lived to see.
fn evolve(config: &Config, seed: u64) -> Vec<(Vec<Genome>, Habits)> {
    let mut world = World::new(config.clone(), seed);
    let mut found = Vec::new();
    for tick in SAMPLE_AT {
        while world.tick() < tick - WATCH_TICKS && !world.creatures().is_empty() {
            world.step();
            world.take_ended();
        }
        let mut watch = Watch::default();
        while world.tick() < tick && !world.creatures().is_empty() {
            watch.step(&mut world);
        }
        let Some(habits) = watch.habits() else { break };
        found.push((sample(&world), habits));
    }
    found
}

/// The habits of these creatures in a world with other regions, without learning or mutation.
fn transplanted(region: Option<f64>, seed: u64, genomes: &[Genome]) -> Option<Habits> {
    let config = Config { mutation: still(), ..world(region) };
    let mut world = World::with_genomes(config, seed, genomes.to_vec());
    let mut watch = Watch::default();
    // Only while most are still the creatures that were put there.
    while world.tick() < 50 && !world.creatures().is_empty() {
        watch.step(&mut world);
    }
    watch.habits()
}

fn main() {
    let kinds: Vec<_> = REGIONS.iter().flat_map(|&r| [0, 1, 2].map(|w| (r, w))).collect();
    let configs: Vec<_> = kinds.iter().map(|&(r, w)| evolving(r, w)).collect();
    let mut output = Output::new(
        "toxic-regions",
        &json!({
            "seeds": SEEDS, "meal": MEAL, "toxin": TOXIN, "regions": REGIONS, "ways": WAYS, "sample_at": SAMPLE_AT,
            "watch_ticks": WATCH_TICKS, "contest_ticks": CONTEST_TICKS, "evolving": configs,
        }),
    );
    let jobs: Vec<_> = configs.iter().flat_map(|c| (1..=SEEDS).map(move |seed| (c, seed))).collect();
    let runs: Vec<_> = jobs.into_par_iter().map(|(c, seed)| evolve(c, seed)).collect();
    let groups: Vec<_> = runs.chunks(SEEDS as usize).collect();
    let frozen = |genomes: &[Genome]| -> Vec<Genome> {
        genomes.iter().map(|g| Genome { learning_rate: 0.0, ..g.clone() }).collect()
    };

    let line = |habits: &[&Habits]| {
        let eats = [0, 1, 2].map(|k| mean(habits.iter().filter_map(|h| h.eats[k])));
        format!(
            "{} populations, {:.0} creatures; eats on nourishing {:.2}, toxic {:.2}, neither {:.2}; {:.1} crossings",
            habits.len(),
            mean(habits.iter().map(|h| h.creatures as f64)),
            eats[0],
            eats[1],
            eats[2],
            mean(habits.iter().map(|h| h.crossings)),
        )
    };
    for (&(region, way), group) in kinds.iter().zip(&groups) {
        println!("regions {region:?}, {}", WAYS[way]);
        for (i, tick) in SAMPLE_AT.iter().enumerate() {
            let at_home: Vec<_> = group.iter().map(|run| run.get(i).map(|r| &r.1)).collect();
            let moved: Vec<_> = group
                .par_iter()
                .enumerate()
                .map(|(n, run)| transplanted(region, 1_000_000 + n as u64, &frozen(&run.get(i)?.0)))
                .collect();
            output.row(&json!({
                "region": region, "way": WAYS[way], "tick": tick, "at_home": at_home, "moved": moved,
            }));
            println!("  tick {tick}, at home: {}", line(&at_home.into_iter().flatten().collect::<Vec<_>>()));
            println!("  tick {tick}, moved:   {}", line(&moved.iter().flatten().collect::<Vec<_>>()));
        }
    }

    println!("Contests in worlds with other regions. Mutation of 0.1 and learning go on");
    for (r, region) in REGIONS.iter().enumerate() {
        let mut arena = evolving(*region, 2);
        // Both sides mutate alike. Whether a creature learns depends on its own rate.
        arena.world.starting_creatures = 0;
        let [plain, large, learning] = [0, 1, 2].map(|w| groups[r * WAYS.len() + w]);
        for (i, tick) in SAMPLE_AT.iter().enumerate() {
            let pairs = [
                ("learning, against mutation 0.1", learning, plain, 7),
                ("learning, against mutation 0.3", learning, large, 7),
                ("mutation 0.3, against mutation 0.1", large, plain, 7),
                ("learning, against own copies that stop learning", learning, learning, 0),
            ];
            for (name, first, second, shift) in pairs {
                // Pairs survivors in order, from different seeds unless they meet their own copies.
                let samples = |group: &[Vec<(Vec<Genome>, Habits)>]| -> Vec<Vec<Genome>> {
                    group.iter().filter_map(|run| Some(run.get(i)?.0.clone())).collect()
                };
                let (first, second) = (samples(first), samples(second));
                let shares: Vec<_> = (0..first.len().min(second.len()))
                    .into_par_iter()
                    .map(|n| {
                        let theirs = frozen(&second[(n + shift) % second.len()]);
                        compete(&arena, 6_000_000 + n as u64, &first[n], &theirs, CONTEST_TICKS)
                    })
                    .collect();
                output.row(&json!({ "region": region, "tick": tick, "contest": name, "shares": shares }));
                println!("  regions {region:?}, tick {tick}, {name}: {}", summary(shares.into_iter()));
            }
        }
    }
}
