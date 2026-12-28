//! Creatures wired by hand, and contests between them.

use crate::{SAMPLE, compete, mean};
use alf_core::{Action, Config, Connection, Genome, InputGene, NeuronGene, NeuronKind, Sense};
use rayon::prelude::*;

/// The best wandering is chosen for each design first, in these worlds.
pub const TUNING_SEEDS: u64 = 6;
pub const TUNING_TICKS: u64 = 3000;
/// Biases of "move forward" and "turn left" to choose from.
pub const MOVE: [f64; 4] = [-0.5, 0.0, 0.5, 1.0];
pub const TURN: [f64; 3] = [-1.0, -0.6, -0.3];

pub struct Builder {
    pub genome: Genome,
    next: u32,
}

impl Default for Builder {
    fn default() -> Self {
        Self {
            genome: Genome { inputs: vec![], neurons: vec![], connections: vec![], learning_rate: 0.0 },
            next: 0,
        }
    }
}

impl Builder {
    pub fn input(&mut self, sense: Sense) -> u32 {
        let id = self.next;
        self.next += 1;
        self.genome.inputs.push(InputGene { id, sense });
        id
    }

    pub fn neuron(&mut self, action: Option<Action>, bias: f64) -> u32 {
        self.adapting(action, bias, 0.0)
    }

    pub fn adapting(&mut self, action: Option<Action>, bias: f64, rate: f64) -> u32 {
        let id = self.next;
        self.next += 1;
        self.genome.neurons.push(NeuronGene { id, kind: NeuronKind::Random, action, bias, rate });
        id
    }

    pub fn connect(&mut self, from: u32, to: u32, weight: impl Into<f64>) {
        self.genome.connections.push(Connection(from, to, weight.into()));
    }
}

/// The first creature's share of a shared world in each of several worlds.
pub fn contests(
    config: &Config,
    first: &Genome,
    second: &Genome,
    seeds: std::ops::Range<u64>,
    ticks: u64,
) -> Vec<Option<f64>> {
    let group = |g: &Genome| vec![g.clone(); SAMPLE];
    seeds.into_par_iter().map(|seed| compete(config, seed, &group(first), &group(second), ticks)).collect()
}

/// The wandering that does best against the given creature: its share, and the biases of
/// "move forward" and "turn left".
pub fn tune(config: &Config, wire: impl Fn(f64, f64) -> Genome + Sync, against: &Genome) -> (f64, f64, f64) {
    let options: Vec<_> = MOVE.iter().flat_map(|&m| TURN.map(|t| (m, t))).collect();
    let scored: Vec<_> = options
        .into_par_iter()
        .map(|(m, t)| {
            let seeds = 8_000_000..8_000_000 + TUNING_SEEDS;
            let shares = contests(config, &wire(m, t), against, seeds, TUNING_TICKS);
            (mean(shares.into_iter().map(|s| s.unwrap_or(0.0))), m, t)
        })
        .collect();
    scored.into_iter().max_by(|a, b| a.0.total_cmp(&b.0)).expect("some options")
}
