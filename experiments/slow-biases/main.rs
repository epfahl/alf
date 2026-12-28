//! Does it help if biases learn by the same rule as weights, but more slowly?
//!
//! `learning-biases` showed that learning at the same rate ruins creatures. First for one creature
//! alone, as there, but for longer, since slow harm takes longer to show. Then for populations that
//! start with random networks and pass on what they learn, with the usual size of mutation.

use alf_core::{
    Action, Cause, Config, EnergyChange, FertilityConfig, Genome, LearningConfig, MutationConfig, World,
};
use alf_experiments::wiring::{careful_follower, forager};
use alf_experiments::{
    Output, SAMPLE, compete, describe_habits, evolve_all, mean, smell_worlds, still, summary,
};
use rayon::prelude::*;
use serde::Serialize;
use serde_json::json;

const SEEDS: u64 = 40;
/// The last ticks of the stretches over which a creature alone is measured.
const LAB_AT: [u64; 2] = [20_000, 100_000];
const STRETCH: u64 = 4000;
/// How fast biases learn, compared with weights. At 0 they are fixed.
const LAB_SHARES: [f64; 6] = [0.0, 0.003, 0.01, 0.03, 0.1, 1.0];
const SHARES: [f64; 4] = [0.0, 0.01, 0.03, 0.1];
/// How far each bias is moved in creatures that start with bad biases.
const SHIFT: f64 = 1.0;
const SAMPLE_AT: [u64; 3] = [3_000, 10_000, 30_000];
const CONTEST_TICKS: u64 = 5000;

#[derive(Default, Serialize)]
struct Stretch {
    /// Per 1,000 ticks.
    meals: f64,
    /// Share of ticks with and without food in which it chose to eat.
    eats_food: Option<f64>,
    eats_nothing: Option<f64>,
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

fn learning(rate: f64, share: f64) -> LearningConfig {
    LearningConfig { rate, biases: share > 0.0, bias_share: share, ..Default::default() }
}

/// Moves each of the four biases up or down, in a pattern that depends on the seed.
fn shifted(mut genome: Genome, seed: u64) -> Genome {
    for (i, neuron) in genome.neurons.iter_mut().enumerate() {
        neuron.bias += if seed >> i & 1 == 1 { SHIFT } else { -SHIFT };
    }
    genome
}

fn live(config: &Config, genome: Genome, seed: u64) -> Vec<Stretch> {
    let mut world = World::with_genomes(config.clone(), seed, vec![genome]);
    let mut stretches = Vec::new();
    for end in LAB_AT {
        while world.tick() < end - STRETCH {
            world.step();
        }
        let mut meals = 0.0;
        // For ticks with and without food: how many, and in how many it chose to eat.
        let mut chose = [(0.0, 0.0); 2];
        while world.tick() < end {
            world.step();
            let stats = world.stats();
            meals += stats.energy_changes.get(Cause::Food) / config.energy.food;
            for (c, actions) in chose.iter_mut().zip([&stats.actions.food_here, &stats.actions.no_food_here])
            {
                c.0 += actions.total() as f64;
                c.1 += actions.get(Action::Eat) as f64;
            }
        }
        let [eats_food, eats_nothing] = chose.map(|(all, ate)| (all > 0.0).then_some(ate / all));
        let biases = world.creatures()[0].network.biases();
        stretches.push(Stretch { meals: meals * 1000.0 / STRETCH as f64, eats_food, eats_nothing, biases });
    }
    stretches
}

/// The sparse world of `mutation-scope`, with all weights and biases changing by 0.1 at a split.
fn evolving(share: f64) -> Config {
    let [_, (_, mut config)] = smell_worlds();
    config.network.real_weights = true;
    config.network.adapting = 0.5;
    let usual = MutationConfig::default();
    config.mutation = MutationConfig {
        connection_redraw: usual.connection_redraw / 3.0,
        rate_redraw: usual.rate_redraw / 3.0,
        ..usual
    };
    config.learning = Some(LearningConfig { pass_on: true, ..learning(1.0, share) });
    config
}

fn main() {
    let lab = lab();
    let configs = SHARES.map(evolving);
    let mut output = Output::new(
        "slow-biases",
        &json!({
            "seeds": SEEDS, "lab_at": LAB_AT, "stretch": STRETCH, "lab_shares": LAB_SHARES, "shift": SHIFT,
            "sample_at": SAMPLE_AT, "contest_ticks": CONTEST_TICKS, "lab": lab, "evolving": configs,
        }),
    );

    println!("One creature alone, at ticks {LAB_AT:?}");
    for (start, food_to_eat, smell, bad_biases) in [
        ("smell to learn", 1.5, 0.0, false),
        ("eating and smell to learn", 0.0, 0.0, false),
        ("good weights, bad biases", 1.5, 1.0, true),
    ] {
        for rate in [0.3, 1.0] {
            for share in LAB_SHARES {
                let mut config = lab.clone();
                // Energy is far above normal here, so relative changes would be tiny.
                config.learning =
                    Some(LearningConfig { energy_change: EnergyChange::PerFood, ..learning(rate, share) });
                let genome = Genome { learning_rate: rate, ..forager(food_to_eat, Some(smell)) };
                let lives: Vec<_> = (1..=SEEDS)
                    .into_par_iter()
                    .map(|seed| {
                        let genome = if bad_biases { shifted(genome.clone(), seed) } else { genome.clone() };
                        live(&config, genome, seed)
                    })
                    .collect();
                for (seed, life) in (1..).zip(&lives) {
                    output.row(
                        &json!({ "start": start, "rate": rate, "share": share, "seed": seed, "life": life }),
                    );
                }
                print!("  {start}, rate {rate}, share {share}:");
                for i in 0..LAB_AT.len() {
                    let average =
                        |f: &dyn Fn(&Stretch) -> Option<f64>| mean(lives.iter().filter_map(|l| f(&l[i])));
                    let size = |s: &Stretch| mean(s.biases.iter().map(|b| b.abs()));
                    print!(
                        " meals {:.1}, none in {}, eats food {:.2}, nothing {:.3}, average size of biases {:.2};",
                        average(&|s| Some(s.meals)),
                        lives.iter().filter(|l| l[i].meals == 0.0).count(),
                        average(&|s| s.eats_food),
                        average(&|s| s.eats_nothing),
                        average(&|s| Some(size(s))),
                    );
                }
                println!();
            }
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
    for (k, (share, group)) in SHARES.iter().zip(&groups).enumerate() {
        println!("share {share}: {}", describe_habits(group));
        for e in group {
            output.row(&json!({ "share": share, "seed": e.seed, "habits": e.habits }));
        }
        for (i, tick) in SAMPLE_AT.iter().enumerate() {
            let against_careful = group.par_iter().filter_map(|e| {
                let ours = frozen(e.samples.get(i)?);
                Some(compete(&arena, 5_000_000 + e.seed, &ours, &careful, CONTEST_TICKS))
            });
            let mut contests = vec![("the careful follower", against_careful.collect::<Vec<_>>())];
            if k > 0 {
                let against_fixed = (0..group.len()).into_par_iter().filter_map(|n| {
                    let ours = frozen(group[n].samples.get(i)?);
                    let theirs = frozen(groups[0][(n + 7) % group.len()].samples.get(i)?);
                    Some(compete(&arena, 6_000_000 + n as u64, &ours, &theirs, CONTEST_TICKS))
                });
                contests.push(("fixed biases", against_fixed.collect()));
            }
            for (name, shares) in contests {
                output.row(&json!({ "share": share, "tick": tick, "against": name, "shares": shares }));
                println!("  tick {tick}, against {name}: {}", summary(shares.into_iter()));
            }
        }
    }
}
