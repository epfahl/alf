//! What helps evolution find how to follow a smell: more mutation, larger mutations, more
//! neurons, more time, senses connected to every hidden neuron, or neurons that adapt?

use alf_core::{Action, Config, Genome, LargeMutationConfig, Sense};
use alf_experiments::{
    Evolved, Output, compete, compete_all, evolve_all, mean, smell_worlds, still, summary,
};
use rayon::prelude::*;
use serde::Serialize;
use serde_json::json;

const SEEDS: u64 = 40;
const TICKS: u64 = 30_000;
/// For the settings that get more time.
const LONG: u64 = 150_000;
const CONTEST_TICKS: u64 = 5000;

fn settings(base: &Config) -> Vec<(&'static str, Config)> {
    let with = |change: &dyn Fn(&mut Config)| {
        let mut config = base.clone();
        change(&mut config);
        config
    };
    let adapting = |c: &mut Config| c.network.adapting = 0.5;
    let large = |c: &mut Config| c.mutation.large = Some(LargeMutationConfig::default());
    // Every input connects to every hidden neuron.
    let wired = |c: &mut Config| c.network.input_to_hidden = Some(1.0);
    vec![
        ("today's", base.clone()),
        ("5 times the redraws", with(&|c| c.mutation.connection_redraw *= 5.0)),
        ("large mutations", with(&large)),
        ("18 hidden neurons", with(&|c| c.network.hidden = 18)),
        ("senses wired in", with(&wired)),
        ("adapting", with(&adapting)),
        (
            "adapting, senses wired in",
            with(&|c| {
                adapting(c);
                wired(c);
            }),
        ),
        (
            "adapting, large mutations",
            with(&|c| {
                adapting(c);
                large(c);
            }),
        ),
    ]
}

/// How many creatures have each kind of wiring from smell to an action, among those with
/// one that follows smell and those with its mirror image, which would lead away from food.
/// Without selection the two are equally common.
#[derive(Clone, Copy, Default, Serialize)]
struct Wiring {
    /// An adapting neuron that moves on when smell rises, or turns when it falls.
    adapting: [f64; 2],
    /// A hidden neuron as a memory: smell to memory, and opposite weights from both to an action.
    memory: [f64; 2],
}

fn wiring(genomes: &[Genome]) -> Wiring {
    let mut found = Wiring::default();
    for g in genomes {
        let smell: Vec<_> = g.inputs.iter().filter(|i| i.sense == Sense::Smell).map(|i| i.id).collect();
        let weight = |from, to| {
            g.connections.iter().find(|c| c.0 == from && c.1 == to).map_or(0, |c| c.2.signum() as i8)
        };
        let mut has = [[false; 2]; 2];
        for n in &g.neurons {
            let toward = match n.action {
                Some(Action::MoveForward) => 1,
                Some(Action::TurnLeft | Action::TurnRight) => -1,
                _ => continue,
            };
            let direct = smell.iter().map(|&s| weight(s, n.id)).sum::<i8>() * toward;
            if direct == 0 {
                continue;
            }
            let side = usize::from(direct < 0);
            if n.rate > 0.0 {
                has[0][side] = true;
            }
            let remembers = |h: u32| smell.iter().map(|&s| weight(s, h)).sum::<i8>();
            let compares = g
                .neurons
                .iter()
                .filter(|h| h.action.is_none())
                .any(|h| remembers(h.id) * weight(h.id, n.id) * toward == -direct);
            if n.rate == 0.0 && compares {
                has[1][side] = true;
            }
        }
        for (total, has) in [&mut found.adapting, &mut found.memory].into_iter().zip(has) {
            for side in 0..2 {
                total[side] += f64::from(u8::from(has[side])) / genomes.len() as f64;
            }
        }
    }
    found
}

/// The same creatures, unable to notice smell. Each neuron's bias is moved by what smell
/// brought on average, except in adapting neurons, which had got used to it.
fn without_smell(genomes: &[Genome], average: f64) -> Vec<Genome> {
    let cut = |g: &Genome| {
        let mut g = g.clone();
        let smells: Vec<_> = g.inputs.iter().filter(|i| i.sense == Sense::Smell).map(|i| i.id).collect();
        for c in g.connections.iter().filter(|c| smells.contains(&c.0)) {
            let neuron = g.neurons.iter_mut().find(|n| n.id == c.1).expect("a connection leads to a neuron");
            if neuron.rate == 0.0 {
                neuron.bias += c.2 * average;
            }
        }
        g.connections.retain(|c| !smells.contains(&c.0));
        g
    };
    genomes.iter().map(cut).collect()
}

fn main() {
    // Only the sparse world: more populations survive there, and smell is clearer.
    let [_, (_, base)] = smell_worlds();
    let settings = settings(&base);
    let longer: Vec<_> = settings
        .iter()
        .filter(|s| ["today's", "adapting", "large mutations", "senses wired in"].contains(&s.0))
        .cloned()
        .collect();
    // The average reading in this world, from `experiments/smell`.
    let average = 0.6;
    let setup = json!({
        "seeds": SEEDS, "ticks": TICKS, "long": LONG, "contest_ticks": CONTEST_TICKS, "average_smell": average,
        "settings": settings,
    });
    let mut output = Output::new("finding-smell", &setup);

    let configs = |s: &[(&str, Config)]| s.iter().map(|s| s.1.clone()).collect::<Vec<_>>();
    let mut groups: Vec<(String, Config, Vec<Evolved>)> = Vec::new();
    for (ticks, settings) in [(TICKS, &settings), (LONG, &longer)] {
        for ((name, config), evolved) in settings.iter().zip(evolve_all(&configs(settings), SEEDS, &[ticks]))
        {
            groups.push((format!("{name}, {ticks} ticks"), config.clone(), evolved));
        }
    }

    for (name, config, evolved) in &groups {
        let mut fixed = config.clone();
        fixed.mutation = still();
        let shares: Vec<_> = evolved
            .par_iter()
            .filter_map(|e| {
                let genomes = e.samples.first()?;
                let cut = without_smell(genomes, average);
                Some((e.seed, compete(&fixed, 7_000_000 + e.seed, genomes, &cut, CONTEST_TICKS)))
            })
            .collect();
        let wirings: Vec<_> =
            evolved.iter().filter_map(|e| Some((e.seed, wiring(e.samples.first()?)))).collect();
        for ((seed, share), (_, wiring)) in shares.iter().zip(&wirings) {
            output.row(&json!({
                "setting": name, "seed": seed, "share_against_cut": share, "wiring": wiring,
            }));
        }
        let average = |f: &dyn Fn(&Wiring) -> f64| 100.0 * mean(wirings.iter().map(|w| f(&w.1)));
        println!(
            "{name}: {} survived; against the same without smell: {}; adapting wiring toward {:.0}%, away {:.0}%; \
             memory wiring toward {:.0}%, away {:.0}%",
            wirings.len(),
            summary(shares.iter().map(|s| s.1)),
            average(&|w| w.adapting[0]),
            average(&|w| w.adapting[1]),
            average(&|w| w.memory[0]),
            average(&|w| w.memory[1]),
        );
        // Against today's creatures, evolved for just as long.
        let ticks = name.rsplit(", ").next().expect("the name ends in ticks");
        let todays = groups.iter().find(|g| g.0 == format!("today's, {ticks}")).expect("always included");
        if todays.0 == *name {
            continue;
        }
        let contests = compete_all(&fixed, evolved, &todays.2, 0, CONTEST_TICKS);
        for contest in &contests {
            output.row(&json!({ "setting": name, "against": todays.0, "contest": contest }));
        }
        println!("  against {}: {}", todays.0, summary(contests.iter().map(|c| c.first_share)));
    }
}
