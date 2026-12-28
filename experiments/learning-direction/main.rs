//! Do learned weights help because of the direction in which learning moves them, or only
//! because they add variation for selection to work on?
//!
//! In the controls, weight changes are as large as learned ones but reversed at random.

use alf_core::{Config, Genome, LearningConfig, LearningDirection, MutationConfig, World};
use alf_experiments::wiring::forager;
use alf_experiments::{Output, SAMPLE, compete, mean, sample, smell_worlds, still, summary};
use rayon::prelude::*;
use serde_json::json;

const SEEDS: u64 = 40;
const SAMPLE_AT: [u64; 3] = [3_000, 10_000, 30_000];
const CONTEST_TICKS: u64 = 5000;
const DIRECTIONS: [(&str, LearningDirection); 3] = [
    ("learned", LearningDirection::Learned),
    ("random each tick", LearningDirection::RandomEachTick),
    ("random each life", LearningDirection::RandomEachLife),
];

struct Setting {
    name: String,
    config: Config,
    /// The settings that its samples meet.
    meets: Vec<String>,
}

fn learning(rate: f64, direction: LearningDirection) -> Option<LearningConfig> {
    Some(LearningConfig { rate, pass_on: true, biases: false, direction, ..Default::default() })
}

/// The settings of `learning-spreads`: a third of the usual mutation, half of the neurons adapting.
fn base(real_weights: bool, full: bool) -> Config {
    let [_, (_, mut config)] = smell_worlds();
    config.network.real_weights = real_weights;
    config.network.adapting = 0.5;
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
    config
}

fn settings() -> Vec<Setting> {
    let none = "no learning".to_string();
    let mut settings = vec![
        Setting { name: "weights of -1 and 1".into(), config: base(false, false), meets: vec![none.clone()] },
        Setting { name: none.clone(), config: base(true, false), meets: vec![] },
        Setting { name: "full wiring, no learning".into(), config: base(true, true), meets: vec![] },
    ];
    for (full, rate) in [(false, 0.3), (false, 1.0), (true, 0.3)] {
        let prefix = if full { "full wiring, " } else { "" };
        let name = |direction| format!("{prefix}rate {rate}, {direction}");
        for (i, (direction_name, direction)) in DIRECTIONS.into_iter().enumerate() {
            let mut config = base(true, full);
            config.learning = learning(rate, direction);
            let mut meets = vec![format!("{prefix}{none}")];
            if i == 0 {
                meets.extend(DIRECTIONS[1..].iter().map(|d| name(d.0)));
            }
            settings.push(Setting { name: name(direction_name), config, meets });
        }
    }
    settings
}

/// Genomes that don't learn, and how far weights had moved since birth (root mean square over
/// the connections of all living creatures).
struct Sampled {
    genomes: Vec<Genome>,
    moved: f64,
}

fn evolve(config: &Config, seed: u64) -> Vec<Sampled> {
    let mut world = World::new(config.clone(), seed);
    let mut samples = Vec::new();
    while world.tick() < SAMPLE_AT[SAMPLE_AT.len() - 1] && !world.creatures().is_empty() {
        world.step();
        world.take_ended();
        if SAMPLE_AT.contains(&world.tick()) && !world.creatures().is_empty() {
            let genomes = sample(&world).into_iter().map(|g| Genome { learning_rate: 0.0, ..g }).collect();
            let moves = world.creatures().iter().flat_map(|c| {
                let now = c.network.weights();
                now.into_iter().zip(&c.genome.connections).map(|(w, birth)| (w - birth.2).powi(2))
            });
            samples.push(Sampled { genomes, moved: mean(moves).sqrt() });
        }
    }
    samples
}

fn main() {
    let settings = settings();
    let mut output = Output::new(
        "learning-direction",
        &json!({
            "seeds": SEEDS, "sample_at": SAMPLE_AT, "contest_ticks": CONTEST_TICKS,
            "settings": settings.iter().map(|s| json!({ "name": s.name, "config": s.config })).collect::<Vec<_>>(),
        }),
    );
    // Contests have neither learning nor mutation, so only the inherited weights count.
    let [_, (_, mut arena)] = smell_worlds();
    arena.mutation = still();

    println!("Simple creatures with smell to learn, against the same creatures without learning");
    for rate in [1.0, 3.0] {
        for (name, direction) in DIRECTIONS {
            let mut config = arena.clone();
            config.learning = learning(rate, direction);
            let creature = |learning_rate| Genome { learning_rate, ..forager(1.5, Some(0.0)) };
            let (learners, others) = (vec![creature(rate); SAMPLE], vec![creature(0.0); SAMPLE]);
            let shares: Vec<_> = (1..=SEEDS)
                .into_par_iter()
                .map(|seed| compete(&config, 3_000_000 + seed, &learners, &others, CONTEST_TICKS))
                .collect();
            output.row(&json!({ "simple": name, "rate": rate, "shares": shares }));
            println!("  rate {rate}, {name}: {}", summary(shares.into_iter()));
        }
    }

    println!("Random networks");
    let jobs: Vec<_> = settings.iter().flat_map(|s| (1..=SEEDS).map(move |seed| (s, seed))).collect();
    let mut populations: Vec<_> =
        jobs.into_par_iter().map(|(setting, seed)| evolve(&setting.config, seed)).collect();
    let groups: Vec<Vec<_>> =
        settings.iter().map(|_| populations.drain(..SEEDS as usize).collect()).collect();
    let follower = vec![forager(1.5, Some(1.0)); SAMPLE];
    for (setting, group) in settings.iter().zip(&groups) {
        println!("{}", setting.name);
        for (i, tick) in SAMPLE_AT.iter().enumerate() {
            let meet = |opponents: &(dyn Fn(usize) -> Option<Vec<Genome>> + Sync)| -> Vec<Option<f64>> {
                (0..group.len())
                    .into_par_iter()
                    .filter_map(|k| {
                        let ours = &group[k].get(i)?.genomes;
                        Some(compete(&arena, 5_000_000 + k as u64, ours, &opponents(k)?, CONTEST_TICKS))
                    })
                    .collect()
            };
            let moved: Vec<_> = group.iter().filter_map(|p| Some(p.get(i)?.moved)).collect();
            output.row(&json!({ "setting": setting.name, "tick": tick, "moved": moved }));
            println!(
                "  tick {tick}: {} survived, weights moved {:.3}",
                moved.len(),
                mean(moved.iter().copied())
            );
            let shares = meet(&|_| Some(follower.clone()));
            output.row(&json!({
                "setting": setting.name, "tick": tick, "against": "smell follower", "shares": shares,
            }));
            println!("    against the smell follower: {}", summary(shares.into_iter()));
            for name in &setting.meets {
                let others = &groups[settings.iter().position(|s| &s.name == name).expect("it is a setting")];
                let shares = meet(&|k| Some(others[(k + 7) % others.len()].get(i)?.genomes.clone()));
                output.row(&json!({
                    "setting": setting.name, "tick": tick, "against": name, "shares": shares,
                }));
                println!("    against \"{name}\": {}", summary(shares.into_iter()));
            }
        }
    }
}
