//! Does learning help creatures that start with random networks? And does it spread when the
//! learning rate starts at 0 and evolves?

use alf_core::{Config, Genome, LearningConfig, MutationConfig};
use alf_experiments::wiring::forager;
use alf_experiments::{Evolved, Output, SAMPLE, compete, evolve_all, mean, smell_worlds, summary};
use rayon::prelude::*;
use serde::Serialize;
use serde_json::json;

const SEEDS: u64 = 40;
const SAMPLE_AT: [u64; 3] = [3_000, 10_000, 30_000];
const CONTEST_TICKS: u64 = 5000;
/// Standard deviation of the noise in learning rates at a split, where they evolve.
const RATE_SD: f64 = 0.1;

struct Setting {
    name: &'static str,
    config: Config,
    /// The setting without learning that it is compared with.
    without: &'static str,
}

/// Random networks with weights that are any number, half of the neurons adapting, and a third
/// of the usual mutation, at which good networks last (F24).
fn base() -> Config {
    let [_, (_, mut config)] = smell_worlds();
    config.network.real_weights = true;
    config.network.adapting = 0.5;
    let usual = MutationConfig::default();
    config.mutation = MutationConfig {
        connection_redraw: usual.connection_redraw / 3.0,
        bias_sd: usual.bias_sd / 3.0,
        weight_sd: usual.weight_sd / 3.0,
        rate_redraw: usual.rate_redraw / 3.0,
        ..usual
    };
    config
}

fn settings() -> Vec<Setting> {
    let learning =
        |rate, pass_on| Some(LearningConfig { rate, pass_on, biases: false, ..Default::default() });
    let mut settings = Vec::new();
    let mut add = |name, without, full: bool, learning: Option<LearningConfig>, evolves: bool| {
        let mut config = base();
        if full {
            // Every neuron receives from every input and neuron.
            config.network.mean_incoming = 1000.0;
        }
        config.learning = learning;
        config.mutation.learning_rate_sd = if evolves { RATE_SD } else { 0.0 };
        settings.push(Setting { name, config, without });
    };
    let (sparse, full) = ("no learning", "full wiring, no learning");
    add(sparse, sparse, false, None, false);
    add("rate 0.3", sparse, false, learning(0.3, true), false);
    add("rate 1", sparse, false, learning(1.0, true), false);
    add("rate 3", sparse, false, learning(3.0, true), false);
    add("rate 1, birth weights", sparse, false, learning(1.0, false), false);
    add(full, full, true, None, false);
    add("full wiring, rate 0.3", full, true, learning(0.3, true), false);
    add("full wiring, rate 1", full, true, learning(1.0, true), false);
    // The rate starts at 0. In the controls it mutates too, but does nothing.
    add("evolving rate", sparse, false, learning(0.0, true), true);
    add("evolving rate, control", sparse, false, None, true);
    add("full wiring, evolving rate", full, true, learning(0.0, true), true);
    add("full wiring, evolving rate, control", full, true, None, true);
    settings
}

/// Averages over a population.
#[derive(Serialize)]
struct Traits {
    learning_rate: f64,
    /// Of the absolute values of the weights: the middle one, and the one that 5% are above.
    weight_median: f64,
    weight_95: f64,
}

fn traits(genomes: &[Genome]) -> Traits {
    let mut weights: Vec<f64> =
        genomes.iter().flat_map(|g| g.connections.iter().map(|c| c.2.abs())).collect();
    weights.sort_by(f64::total_cmp);
    let at = |share: f64| weights.get((weights.len() as f64 * share) as usize).copied().unwrap_or(0.0);
    Traits {
        learning_rate: mean(genomes.iter().map(|g| g.learning_rate)),
        weight_median: at(0.5),
        weight_95: at(0.95),
    }
}

/// How samples do against opponents made from each of them, in the setting's own world but
/// without mutation. Creatures keep learning at their own rates.
fn contests(
    setting: &Setting,
    evolved: &[Evolved],
    sample: usize,
    opponents: impl Fn(usize, &[Genome]) -> Option<Vec<Genome>> + Sync,
) -> Vec<Option<f64>> {
    let mut config = setting.config.clone();
    config.mutation = alf_experiments::still();
    // For contests between a learner and a creature that evolved without learning.
    config.learning.get_or_insert_default();
    (0..evolved.len())
        .into_par_iter()
        .filter_map(|i| {
            let ours = evolved[i].samples.get(sample)?;
            // In settings without learning, rates that drifted must still do nothing.
            let learns = setting.config.learning.is_some();
            let ours: Vec<_> = if learns { ours.clone() } else { still_rate(ours) };
            Some(compete(&config, 5_000_000 + i as u64, &ours, &opponents(i, &ours)?, CONTEST_TICKS))
        })
        .collect()
}

fn still_rate(genomes: &[Genome]) -> Vec<Genome> {
    genomes.iter().map(|g| Genome { learning_rate: 0.0, ..g.clone() }).collect()
}

fn main() {
    let settings = settings();
    let mut output = Output::new(
        "learning-spreads",
        &json!({
            "seeds": SEEDS, "sample_at": SAMPLE_AT, "contest_ticks": CONTEST_TICKS, "rate_sd": RATE_SD,
            "settings": settings.iter().map(|s| json!({ "name": s.name, "config": s.config })).collect::<Vec<_>>(),
        }),
    );
    let configs: Vec<_> = settings.iter().map(|s| s.config.clone()).collect();
    let groups = evolve_all(&configs, SEEDS, &SAMPLE_AT);
    let last = SAMPLE_AT.len() - 1;
    let (wanderer, follower) = (forager(1.5, None), forager(1.5, Some(1.0)));
    for (setting, evolved) in settings.iter().zip(&groups) {
        println!("{}", setting.name);
        for (i, tick) in SAMPLE_AT.iter().enumerate() {
            let found: Vec<_> =
                evolved.iter().filter_map(|e| Some((e.seed, traits(e.samples.get(i)?)))).collect();
            for (seed, traits) in &found {
                output.row(&json!({ "setting": setting.name, "tick": tick, "seed": seed, "traits": traits }));
            }
            let mut rates: Vec<_> = found.iter().map(|f| f.1.learning_rate).collect();
            rates.sort_by(f64::total_cmp);
            println!(
                "  tick {tick}: {} survived; learning rate {:.2} (quartiles {:.2} {:.2} {:.2}); size of weights: \
                 median {:.2}, 5% above {:.2}",
                found.len(),
                mean(rates.iter().copied()),
                rates[rates.len() / 4],
                rates[rates.len() / 2],
                rates[rates.len() * 3 / 4],
                mean(found.iter().map(|f| f.1.weight_median)),
                mean(found.iter().map(|f| f.1.weight_95)),
            );
            for (name, opponent) in [("wanderer", &wanderer), ("smell follower", &follower)] {
                let shares = contests(setting, evolved, i, |_, _| Some(vec![opponent.clone(); SAMPLE]));
                output.row(
                    &json!({ "setting": setting.name, "tick": tick, "against": name, "shares": shares }),
                );
                println!("    against the {name}: {}", summary(shares.into_iter()));
            }
        }
        if setting.config.learning.is_some() {
            let shares = contests(setting, evolved, last, |_, ours| Some(still_rate(ours)));
            output
                .row(&json!({ "setting": setting.name, "against": "learning turned off", "shares": shares }));
            println!("  against copies with learning turned off: {}", summary(shares.into_iter()));
        }
        if setting.name != setting.without {
            let other = settings.iter().position(|s| s.name == setting.without).expect("it is a setting");
            let others = &groups[other];
            let shares = contests(setting, evolved, last, |i, _| {
                Some(still_rate(others[(i + 7) % others.len()].samples.get(last)?))
            });
            output.row(&json!({ "setting": setting.name, "against": setting.without, "shares": shares }));
            println!("  against \"{}\": {}", setting.without, summary(shares.into_iter()));
        }
    }
}
