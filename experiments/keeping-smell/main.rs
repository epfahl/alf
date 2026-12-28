//! Why are evolved creatures worse than simple hand-wired ones? Does mutation wear good
//! networks down, or does evolution fail to reach them? And do evolved creatures do better
//! in the settled worlds they evolved in than in fresh ones?

use alf_core::{Action, Config, Genome, MutationConfig, Sense, World};
use alf_experiments::wiring::Builder;
use alf_experiments::{Output, SAMPLE, compete, sample, smell_worlds, still, summary};
use rayon::prelude::*;
use serde::Serialize;
use serde_json::json;
use std::collections::BTreeSet;

const SEEDS: u64 = 40;
/// When populations are sampled. The last is the end.
const SAMPLE_AT: [u64; 3] = [3_000, 10_000, 30_000];
const CONTEST_TICKS: u64 = 5000;
/// Rate of adapting of the hand-wired creature's moving and turning neurons.
const RATE: f64 = 0.2;

#[derive(Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Start {
    HandWired,
    Random,
}

/// The hand-wired creature from `smell-steps`. With `follows`, smell steers its moving and
/// turning, and those neurons adapt. It also has the other senses and 6 hidden neurons, not
/// connected to anything, so that mutation has as much to work on as in evolved creatures.
fn hand_wired(follows: bool) -> Genome {
    let mut b = Builder::default();
    let here = [b.input(Sense::FoodHere), b.input(Sense::FoodHere)];
    for _ in 0..2 {
        let eat = b.neuron(Some(Action::Eat), -1.0);
        here.iter().for_each(|&h| b.connect(h, eat, 1));
    }
    let rate = if follows { RATE } else { 0.0 };
    let onward = b.adapting(Some(Action::MoveForward), 0.0, rate);
    let turn = b.adapting(Some(Action::TurnLeft), -0.3, rate);
    let smell = b.input(Sense::Smell);
    if follows {
        b.connect(smell, onward, 1);
        b.connect(smell, turn, -1);
    }
    b.input(Sense::Energy);
    b.input(Sense::Fatigue);
    (0..6).for_each(|_| {
        b.neuron(None, 0.0);
    });
    b.genome
}

#[derive(Clone, Serialize)]
struct Setting {
    name: String,
    start: Start,
    mutation: MutationConfig,
}

fn settings() -> Vec<Setting> {
    let usual = MutationConfig::default();
    let times = |connections: f64, biases: f64| MutationConfig {
        connection_redraw: usual.connection_redraw * connections,
        bias_sd: usual.bias_sd * biases,
        ..usual.clone()
    };
    let mut settings = vec![];
    for (name, mutation) in [
        ("no mutation", still()),
        ("a tenth of the usual mutation", times(0.1, 0.1)),
        ("a third", times(1.0 / 3.0, 1.0 / 3.0)),
        ("usual", times(1.0, 1.0)),
        ("3 times", times(3.0, 3.0)),
        ("usual for connections, none for biases", times(1.0, 0.0)),
        ("usual for biases, none for connections", times(0.0, 1.0)),
    ] {
        settings.push(Setting { name: format!("hand-wired, {name}"), start: Start::HandWired, mutation });
    }
    for (name, mutation) in [
        ("a tenth of the usual mutation", times(0.1, 0.1)),
        ("a third", times(1.0 / 3.0, 1.0 / 3.0)),
        ("usual", times(1.0, 1.0)),
    ] {
        settings.push(Setting { name: format!("random, {name}"), start: Start::Random, mutation });
    }
    settings
}

/// What became of one population.
struct Line {
    seed: u64,
    samples: Vec<Vec<Genome>>,
    /// Average number of splits since the start, at the end.
    generations: f64,
    /// In its own world at the end, half the creatures were replaced and mutation stopped. The
    /// share descended from the replacements after `CONTEST_TICKS`, for each kind.
    at_home: Vec<Option<f64>>,
}

/// What replaces half of the creatures at home.
const REPLACEMENTS: [&str; 3] =
    ["themselves (control)", "hand-wired wanderers", "hand-wired smell followers"];

fn live(config: &Config, setting: &Setting, seed: u64) -> Line {
    let mut config = config.clone();
    config.mutation = setting.mutation.clone();
    let settled = || {
        let mut world = match setting.start {
            Start::Random => World::new(config.clone(), seed),
            Start::HandWired => {
                let genomes = vec![hand_wired(true); config.world.starting_creatures];
                World::with_genomes(config.clone(), seed, genomes)
            }
        };
        let mut samples = Vec::new();
        while world.tick() < SAMPLE_AT[SAMPLE_AT.len() - 1] && !world.creatures().is_empty() {
            world.step();
            world.take_ended();
            if SAMPLE_AT.contains(&world.tick()) && !world.creatures().is_empty() {
                samples.push(sample(&world));
            }
        }
        (world, samples)
    };
    let (world, samples) = settled();
    let living = world.creatures();
    let generations =
        living.iter().map(|c| f64::from(c.generation)).sum::<f64>() / living.len().max(1) as f64;
    let mut at_home = Vec::new();
    // Only for today's evolved creatures. The world can't be copied, so it is run again.
    if setting.name == "random, usual" && samples.len() == SAMPLE_AT.len() {
        for kind in 0..REPLACEMENTS.len() {
            at_home.push(contest_at_home(settled().0, kind));
        }
    }
    Line { seed, samples, generations, at_home }
}

fn contest_at_home(mut world: World, kind: usize) -> Option<f64> {
    // Every other one, so that both halves are spread over the map in the same way.
    let mut ids: Vec<_> = world.creatures().iter().map(|c| (c.position, c.id)).collect();
    ids.sort_unstable();
    let replaced: BTreeSet<_> = ids.iter().step_by(2).map(|c| c.1).collect();
    world.rewire(still(), |c| {
        if kind == 0 || !replaced.contains(&c.id) { c.genome.clone() } else { hand_wired(kind == 2) }
    });
    let end = world.tick() + CONTEST_TICKS;
    while world.tick() < end && !world.creatures().is_empty() {
        world.step();
        world.take_ended();
    }
    let living = world.creatures();
    let theirs = living.iter().filter(|c| replaced.contains(&c.ancestor)).count();
    (!living.is_empty()).then_some(theirs as f64 / living.len() as f64)
}

fn main() {
    let [_, (_, config)] = smell_worlds();
    let settings = settings();
    let mut output = Output::new(
        "keeping-smell",
        &json!({
            "seeds": SEEDS, "sample_at": SAMPLE_AT, "contest_ticks": CONTEST_TICKS, "rate": RATE,
            "config": config, "settings": settings, "hand_wired": hand_wired(true),
        }),
    );
    let mut fixed = config.clone();
    fixed.mutation = still();
    let jobs: Vec<_> = settings.iter().flat_map(|s| (1..=SEEDS).map(move |seed| (s, seed))).collect();
    let mut lines: Vec<_> = jobs.into_par_iter().map(|(s, seed)| live(&config, s, seed)).collect();
    for setting in &settings {
        let group: Vec<_> = lines.drain(..SEEDS as usize).collect();
        let lived = group.iter().filter(|l| l.samples.len() == SAMPLE_AT.len()).count();
        let generations = group.iter().map(|l| l.generations).sum::<f64>() / lived.max(1) as f64;
        println!("{}: {lived} of {SEEDS} survived, {generations:.0} generations", setting.name);
        for (i, tick) in SAMPLE_AT.iter().enumerate() {
            for (opponent, follows) in [("wanderer", false), ("smell follower", true)] {
                let shares: Vec<_> = group
                    .par_iter()
                    .filter_map(|l| {
                        let world = 6_000_000 + l.seed;
                        let opponents = vec![hand_wired(follows); SAMPLE];
                        Some((l.seed, compete(&fixed, world, l.samples.get(i)?, &opponents, CONTEST_TICKS)))
                    })
                    .collect();
                for (seed, share) in &shares {
                    output.row(&json!({
                        "setting": setting.name, "tick": tick, "against": opponent, "seed": seed, "share": share,
                    }));
                }
                println!("  tick {tick}, against the {opponent}: {}", summary(shares.iter().map(|s| s.1)));
            }
        }
        for (kind, name) in REPLACEMENTS.iter().enumerate() {
            let shares: Vec<_> = group.iter().filter_map(|l| Some((l.seed, *l.at_home.get(kind)?))).collect();
            if shares.is_empty() {
                continue;
            }
            for (seed, share) in &shares {
                output.row(&json!({
                    "setting": setting.name, "at_home_replaced_by": name, "seed": seed, "share": share,
                }));
            }
            println!("  at home, half replaced by {name}: {}", summary(shares.iter().map(|s| s.1)));
        }
    }
}
