//! How do the kinds of population tried so far compare when they all meet the same opponents?
//!
//! `keeping-smell` and `learning-spreads` used different hand-wired smell followers, so their
//! results can't be compared directly.

use alf_core::{Action, Config, Genome, LearningConfig, MutationConfig, Sense};
use alf_experiments::wiring::{Builder, forager};
use alf_experiments::{Output, SAMPLE, compete, evolve_all, smell_worlds, still, summary};
use rayon::prelude::*;
use serde_json::json;

const SEEDS: u64 = 40;
const SAMPLE_AT: [u64; 2] = [10_000, 30_000];
const CONTEST_TICKS: u64 = 5000;

/// The smell follower of `keeping-smell`, without its unused neurons and inputs. It eats 98% of
/// the time on food and 2% off it. `forager` eats 98% and 12%.
fn careful_follower() -> Genome {
    let mut b = Builder::default();
    let here = [b.input(Sense::FoodHere), b.input(Sense::FoodHere)];
    for _ in 0..2 {
        let eat = b.neuron(Some(Action::Eat), -1.0);
        here.iter().for_each(|&h| b.connect(h, eat, 1));
    }
    let onward = b.adapting(Some(Action::MoveForward), 0.0, 0.2);
    let turn = b.adapting(Some(Action::TurnLeft), -0.3, 0.2);
    let smell = b.input(Sense::Smell);
    b.connect(smell, onward, 1);
    b.connect(smell, turn, -1);
    b.genome
}

/// A third of the usual mutation, in the sparse world.
fn config(real_weights: bool, adapting: f64, full: bool, rate: Option<f64>) -> Config {
    let [_, (_, mut config)] = smell_worlds();
    config.network.real_weights = real_weights;
    config.network.adapting = adapting;
    if full {
        // Every neuron receives from every input and neuron.
        config.network.mean_incoming = 1000.0;
    }
    let usual = MutationConfig::default();
    config.mutation = MutationConfig {
        connection_redraw: usual.connection_redraw / 3.0,
        bias_sd: usual.bias_sd / 3.0,
        weight_sd: usual.weight_sd / 3.0,
        rate_redraw: usual.rate_redraw / 3.0,
        ..usual
    };
    config.learning =
        rate.map(|rate| LearningConfig { rate, pass_on: true, biases: false, ..Default::default() });
    config
}

fn main() {
    let settings = [
        ("weights of -1 and 1, none adapting", config(false, 0.0, false, None)),
        ("weights of -1 and 1, half adapting", config(false, 0.5, false, None)),
        ("real weights, none adapting", config(true, 0.0, false, None)),
        ("real weights, half adapting", config(true, 0.5, false, None)),
        ("real weights, half adapting, learning at 1", config(true, 0.5, false, Some(1.0))),
        ("real weights, half adapting, learning at 0.3, full wiring", config(true, 0.5, true, Some(0.3))),
    ];
    let opponents = [
        ("careful follower", careful_follower()),
        ("follower", forager(1.5, Some(1.0))),
        ("strong follower", forager(1.5, Some(4.0))),
    ];
    let mut output = Output::new(
        "same-opponents",
        &json!({
            "seeds": SEEDS, "sample_at": SAMPLE_AT, "contest_ticks": CONTEST_TICKS,
            "opponents": opponents,
            "settings": settings.iter().map(|s| json!({ "name": s.0, "config": s.1 })).collect::<Vec<_>>(),
        }),
    );
    // No learning and no mutation, so only the inherited networks count.
    let [_, (_, mut arena)] = smell_worlds();
    arena.mutation = still();

    println!("Hand-wired creatures against each other");
    for (name, creature) in &opponents {
        for (other_name, other) in &opponents {
            let shares: Vec<_> = (1..=SEEDS)
                .into_par_iter()
                .map(|seed| {
                    let (ours, theirs) = (vec![creature.clone(); SAMPLE], vec![other.clone(); SAMPLE]);
                    compete(&arena, 7_000_000 + seed, &ours, &theirs, CONTEST_TICKS)
                })
                .collect();
            output.row(&json!({ "hand_wired": name, "against": other_name, "shares": shares }));
            println!("  {name} against {other_name}: {}", summary(shares.into_iter()));
        }
    }

    let configs: Vec<_> = settings.iter().map(|s| s.1.clone()).collect();
    let groups = evolve_all(&configs, SEEDS, &SAMPLE_AT);
    for ((name, _), group) in settings.iter().zip(&groups) {
        println!("{name}");
        for (i, tick) in SAMPLE_AT.iter().enumerate() {
            for (other_name, other) in &opponents {
                let shares: Vec<_> = group
                    .par_iter()
                    .filter_map(|e| {
                        let ours: Vec<_> = e
                            .samples
                            .get(i)?
                            .iter()
                            .map(|g| Genome { learning_rate: 0.0, ..g.clone() })
                            .collect();
                        let theirs = vec![other.clone(); SAMPLE];
                        Some(compete(&arena, 5_000_000 + e.seed, &ours, &theirs, CONTEST_TICKS))
                    })
                    .collect();
                output.row(&json!({
                    "setting": name, "tick": tick, "against": other_name, "shares": shares,
                }));
                println!("  tick {tick}, against the {other_name}: {}", summary(shares.into_iter()));
            }
        }
    }
}
