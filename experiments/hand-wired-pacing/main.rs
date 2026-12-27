//! Would holding back when tired pay, if evolution found the wiring? And which of the
//! mutations leading to it help by themselves?
//!
//! Evolved creatures that can't sense stamina compete with copies of themselves that
//! differ only in a connection to "move forward" and that neuron's bias. There is no
//! mutation during the contests.

use alf_core::{Action, Connection, Genome, InputGene, MutationConfig, Sense};
use alf_experiments::{Output, compete, evolve_all, summary, with_stamina};
use rayon::prelude::*;
use serde::Serialize;
use serde_json::json;

const SEEDS: u64 = 80;
const TICKS: u64 = 20_000;
const CONTEST_TICKS: u64 = 5000;

#[derive(Clone, Copy, Serialize)]
struct Change {
    input: Option<(Sense, i8)>,
    bias: f64,
}

fn main() {
    let stamina = |bias| Change { input: Some((Sense::Stamina, 1)), bias };
    let fatigue = |bias| Change { input: Some((Sense::Fatigue, -1)), bias };
    let bias_only = |bias| Change { input: None, bias };
    let changes = [
        bias_only(0.0),
        stamina(0.0),
        stamina(-0.2),
        stamina(-0.5),
        stamina(-0.8),
        stamina(-1.0),
        fatigue(0.0),
        bias_only(-0.2),
        bias_only(-0.35),
        bias_only(0.35),
    ];
    let config = with_stamina();
    let mut still = config.clone();
    still.mutation = MutationConfig { connection_redraw: 0.0, bias_sd: 0.0 };
    let mut output = Output::new(
        "hand-wired-pacing",
        &json!({
            "seeds": SEEDS, "ticks": TICKS, "contest_ticks": CONTEST_TICKS, "changes": changes,
            "config": config, "contest_config": still,
        }),
    );
    let evolved = evolve_all(&[config], SEEDS, &[TICKS]).remove(0);
    for change in changes {
        let shares: Vec<_> = evolved
            .par_iter()
            .filter_map(|e| {
                let genomes = e.samples.first()?;
                let changed: Vec<_> = genomes.iter().map(|g| apply(change, g)).collect();
                Some((e.seed, compete(&still, 9_000_000 + e.seed, &changed, genomes, CONTEST_TICKS)))
            })
            .collect();
        for (seed, share) in &shares {
            output.row(&json!({ "change": change, "seed": seed, "changed_share": share }));
        }
        let input = change.input.map_or("no input".into(), |(sense, w)| format!("{} {w:+}", sense.name()));
        println!("{input}, bias {:+}: {}", change.bias, summary(shares.iter().map(|s| s.1)));
    }
}

fn apply(change: Change, genome: &Genome) -> Genome {
    let mut genome = genome.clone();
    let new =
        genome.inputs.iter().map(|i| i.id).chain(genome.neurons.iter().map(|n| n.id)).max().unwrap_or(0) + 1;
    if let Some((sense, _)) = change.input {
        genome.inputs.push(InputGene { id: new, sense });
    }
    for neuron in genome.neurons.iter_mut().filter(|n| n.action == Some(Action::MoveForward)) {
        neuron.bias += change.bias;
        genome.connections.extend(change.input.map(|(_, weight)| Connection(new, neuron.id, weight)));
    }
    genome
}
