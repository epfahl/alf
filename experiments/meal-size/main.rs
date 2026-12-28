//! Does learning do more when meals are smaller and more frequent, so that a life has more of
//! them to learn from?
//!
//! Each piece of food is worth less and grows proportionally more often, so the same energy grows
//! per tick. More pieces smell stronger, so the sense of smell is made less sensitive to match. Each
//! meal wears the ground less, so that the same energy eaten wears it equally.

use alf_core::{Cause, Config, Genome, LearningConfig, MutationConfig, World};
use alf_experiments::{Output, compete, describe_habits, evolve_all, mean, smell_worlds, still, summary};
use rayon::prelude::*;
use serde_json::json;

const SEEDS: u64 = 40;
/// Energy in a piece of food. The first is the sparse world of the earlier experiments.
const MEALS: [f64; 3] = [30.0, 15.0, 10.0];
/// The learning rate, and whether offspring start with what was learned. A small meal changes
/// energy less, so a higher rate is tried too.
const WAYS: [Option<(f64, bool)>; 4] = [None, Some((1.0, false)), Some((4.0, false)), Some((1.0, true))];
const SAMPLE_AT: [u64; 2] = [3_000, 10_000];
const CONTEST_TICKS: u64 = 5000;
/// For counting meals per life.
const COUNT_TICKS: u64 = 1000;

fn world(meal: f64) -> Config {
    let [_, (_, mut config)] = smell_worlds();
    let more = config.energy.food / meal;
    config.energy.food = meal;
    config.world.food_growth *= more;
    config.world.smell.half *= more;
    config.world.wear.as_mut().expect("this world has wear").per_meal /= more;
    config
}

/// Random networks, half of the neurons adapting, and a third of the usual chance that connections
/// and rates of adapting are redrawn, as in `mutation-scope`.
fn evolving(meal: f64, way: Option<(f64, bool)>) -> Config {
    let mut config = world(meal);
    config.network.real_weights = true;
    config.network.adapting = 0.5;
    let usual = MutationConfig::default();
    config.mutation = MutationConfig {
        connection_redraw: usual.connection_redraw / 3.0,
        rate_redraw: usual.rate_redraw / 3.0,
        ..usual
    };
    config.learning = way.map(|(rate, pass_on)| LearningConfig { rate, pass_on, ..Default::default() });
    config
}

/// Meals per creature that died or split.
fn meals_per_life(config: &Config, seed: u64, genomes: &[Genome]) -> f64 {
    let mut world = World::with_genomes(config.clone(), seed, genomes.to_vec());
    let (mut meals, mut lives) = (0.0, 0.0);
    while world.tick() < COUNT_TICKS {
        world.step();
        meals += world.stats().energy_changes.get(Cause::Food) / config.energy.food;
        lives += world.take_ended().len() as f64;
    }
    meals / lives
}

fn main() {
    let configs: Vec<_> = MEALS.iter().flat_map(|&m| WAYS.map(|w| evolving(m, w))).collect();
    let mut output = Output::new(
        "meal-size",
        &json!({
            "seeds": SEEDS, "meals": MEALS, "ways": WAYS, "sample_at": SAMPLE_AT,
            "contest_ticks": CONTEST_TICKS, "count_ticks": COUNT_TICKS, "evolving": configs,
        }),
    );
    let groups = evolve_all(&configs, SEEDS, &SAMPLE_AT);
    let last = SAMPLE_AT.len() - 1;
    for (m, &meal) in MEALS.iter().enumerate() {
        let ours = &groups[m * WAYS.len()..][..WAYS.len()];
        for (w, (way, group)) in WAYS.iter().zip(ours).enumerate() {
            let config = &configs[m * WAYS.len() + w];
            let per_life: Vec<_> = group
                .par_iter()
                .map(|e| Some(meals_per_life(config, 4_000_000 + e.seed, e.samples.get(last)?)))
                .collect();
            for (e, per_life) in group.iter().zip(&per_life) {
                output.row(&json!({
                    "meal": meal, "way": way, "seed": e.seed, "habits": e.habits, "meals_per_life": per_life,
                }));
            }
            println!(
                "meal {meal}, learning {way:?}: meals per life {:.1}; {}",
                mean(per_life.into_iter().flatten()),
                describe_habits(group),
            );
            let Some((rate, pass_on)) = *way else { continue };
            // Creatures live in contests as they do at home, except that nothing mutates. Whether they
            // learn depends on each creature's own rate.
            let mut arena = world(meal);
            arena.mutation = still();
            arena.learning = Some(LearningConfig { rate, pass_on, ..Default::default() });
            let without = |genomes: &[Genome]| -> Vec<Genome> {
                genomes.iter().map(|g| Genome { learning_rate: 0.0, ..g.clone() }).collect()
            };
            for (i, tick) in SAMPLE_AT.iter().enumerate() {
                let plain = &ours[0];
                // Creatures that evolved without learning, then copies of the learners that don't learn.
                let kinds = ["learners against others", "learners against own copies"];
                for (k, kind) in kinds.iter().enumerate() {
                    let shares: Vec<_> = (0..group.len())
                        .into_par_iter()
                        .filter_map(|n| {
                            let a = group[n].samples.get(i)?;
                            let b = plain[(n + 7) % plain.len()].samples.get(i)?;
                            let second = without(if k == 0 { b } else { a });
                            Some(compete(&arena, 6_000_000 + n as u64, a, &second, CONTEST_TICKS))
                        })
                        .collect();
                    output.row(&json!({
                        "meal": meal, "way": way, "tick": tick, "contest": kind, "shares": shares,
                    }));
                    println!("  tick {tick}, {kind}: {}", summary(shares.into_iter()));
                }
            }
        }
    }
}
