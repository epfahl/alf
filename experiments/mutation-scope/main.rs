//! Is it better to change a few weights and biases at each split, or all of them? And does the
//! best kind of mutation do as well as learning?
//!
//! A network starts with about 40 weights and biases. If 2 of them change instead of all, each
//! change must be sqrt(20) times larger for the same total variance. Sizes are matched that way.

use alf_core::{Config, Genome, LearningConfig, MutationConfig};
use alf_experiments::wiring::careful_follower;
use alf_experiments::{Output, SAMPLE, compete, describe_habits, evolve_all, smell_worlds, still, summary};
use rayon::prelude::*;
use serde_json::json;

const SEEDS: u64 = 40;
const SAMPLE_AT: [u64; 3] = [3_000, 10_000, 30_000];
const CONTEST_TICKS: u64 = 5000;
/// How many weights and biases change at a split, on average, if not all of them.
const FEW: f64 = 2.0;
/// Standard deviations of the change if all of them change.
const SIZES: [f64; 3] = [0.033, 0.1, 0.3];

/// The sparse world, with random networks, half of the neurons adapting, and a third of the usual
/// chance that connections and rates of adapting are redrawn.
fn config(few: bool, size: f64, learning: bool) -> Config {
    let [_, (_, mut config)] = smell_worlds();
    config.network.real_weights = true;
    config.network.adapting = 0.5;
    let usual = MutationConfig::default();
    let sd = if few { size * (40.0 / FEW).sqrt() } else { size };
    config.mutation = MutationConfig {
        connection_redraw: usual.connection_redraw / 3.0,
        rate_redraw: usual.rate_redraw / 3.0,
        bias_sd: sd,
        weight_sd: sd,
        values_changed: few.then_some(FEW),
        ..usual
    };
    // As in `same-opponents`.
    config.learning =
        learning.then(|| LearningConfig { rate: 1.0, pass_on: true, biases: false, ..Default::default() });
    config
}

fn main() {
    // The first is what the others are compared with.
    let mut settings = vec![("learning, all change by 0.033".to_string(), config(false, SIZES[0], true))];
    for few in [false, true] {
        for size in SIZES {
            let config = config(few, size, false);
            let which = if few { "2" } else { "all" };
            settings.push((format!("{which} change by {:.3}", config.mutation.weight_sd), config));
        }
    }
    settings.push(("learning, 2 change by 0.447".to_string(), config(true, SIZES[1], true)));
    let mut output = Output::new(
        "mutation-scope",
        &json!({
            "seeds": SEEDS, "sample_at": SAMPLE_AT, "contest_ticks": CONTEST_TICKS,
            "settings": settings.iter().map(|s| json!({ "name": s.0, "config": s.1 })).collect::<Vec<_>>(),
        }),
    );
    // No learning and no mutation, so only the inherited networks count.
    let [_, (_, mut arena)] = smell_worlds();
    arena.mutation = still();
    let configs: Vec<_> = settings.iter().map(|s| s.1.clone()).collect();
    let groups = evolve_all(&configs, SEEDS, &SAMPLE_AT);
    let frozen = |genomes: &[Genome]| -> Vec<Genome> {
        genomes.iter().map(|g| Genome { learning_rate: 0.0, ..g.clone() }).collect()
    };
    let careful = vec![careful_follower(); SAMPLE];
    for (k, ((name, _), group)) in settings.iter().zip(&groups).enumerate() {
        println!("{name}: {}", describe_habits(group));
        for e in group {
            output.row(&json!({ "setting": name, "seed": e.seed, "habits": e.habits }));
        }
        for (i, tick) in SAMPLE_AT.iter().enumerate() {
            let shares: Vec<_> = group
                .par_iter()
                .filter_map(|e| {
                    let ours = frozen(e.samples.get(i)?);
                    Some(compete(&arena, 5_000_000 + e.seed, &ours, &careful, CONTEST_TICKS))
                })
                .collect();
            output.row(&json!({
                "setting": name, "tick": tick, "against": "careful follower", "shares": shares,
            }));
            println!("  tick {tick}, against the careful follower: {}", summary(shares.into_iter()));
            if k == 0 {
                continue;
            }
            let shares: Vec<_> = (0..group.len())
                .into_par_iter()
                .filter_map(|n| {
                    let ours = frozen(group[n].samples.get(i)?);
                    let theirs = frozen(groups[0][(n + 7) % group.len()].samples.get(i)?);
                    Some(compete(&arena, 6_000_000 + n as u64, &ours, &theirs, CONTEST_TICKS))
                })
                .collect();
            output.row(&json!({
                "setting": name, "tick": tick, "against": settings[0].0, "shares": shares,
            }));
            println!("  tick {tick}, against \"{}\": {}", settings[0].0, summary(shares.into_iter()));
        }
    }
}
