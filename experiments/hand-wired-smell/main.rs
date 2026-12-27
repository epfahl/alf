//! Can today's neurons follow a smell if they are wired for it, and does that pay?
//!
//! Every creature here is wired by hand and never mutates. All eat when there is food under
//! them, and otherwise wander. They differ in what steers the wandering.

use alf_core::{
    Action, Config, Connection, Genome, InputGene, MutationConfig, NeuronGene, NeuronKind, Sense,
};
use alf_experiments::{Output, SAMPLE, compete, mean, smell_worlds, summary};
use rayon::prelude::*;
use serde::Serialize;
use serde_json::json;

/// The best wandering is chosen for each design first, in these worlds.
const TUNING_SEEDS: u64 = 6;
const TUNING_TICKS: u64 = 3000;
/// Then the designs are compared in others.
const SEEDS: u64 = 40;
const TICKS: u64 = 5000;
/// Biases of "move forward" and "turn left" when nothing steers.
const MOVE: [f64; 4] = [-0.5, 0.0, 0.5, 1.0];
const TURN: [f64; 3] = [-1.0, -0.6, -0.3];

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Design {
    /// Senses only the food under it.
    Neither,
    /// Moves towards food on the squares ahead, left, and right.
    Directional,
    /// Moves less where the smell is strong. The number is how many times smell counts.
    Level(u32),
    /// Compares the smell now with the smell a tick ago. Moves on if it got stronger, and turns
    /// if it got weaker. The number is how many hidden neurons remember the last smell.
    Climb(u32),
}

const DESIGNS: [Design; 7] = [
    Design::Neither,
    Design::Directional,
    Design::Level(1),
    Design::Level(4),
    Design::Climb(1),
    Design::Climb(4),
    Design::Climb(16),
];

#[derive(Default)]
struct Builder {
    genome: Option<Genome>,
    next: u32,
}

impl Builder {
    fn genome(&mut self) -> &mut Genome {
        self.genome.get_or_insert(Genome { inputs: vec![], neurons: vec![], connections: vec![] })
    }

    fn input(&mut self, sense: Sense) -> u32 {
        let id = self.next;
        self.next += 1;
        self.genome().inputs.push(InputGene { id, sense });
        id
    }

    fn neuron(&mut self, action: Option<Action>, bias: f64) -> u32 {
        let id = self.next;
        self.next += 1;
        self.genome().neurons.push(NeuronGene { id, kind: NeuronKind::Random, action, bias });
        id
    }

    fn connect(&mut self, from: u32, to: u32, weight: i8) {
        self.genome().connections.push(Connection(from, to, weight));
    }
}

fn wire(design: Design, move_bias: f64, turn_bias: f64) -> Genome {
    let mut b = Builder::default();
    // Two eating neurons, so that with food here eating outvotes everything else.
    let here = [b.input(Sense::FoodHere), b.input(Sense::FoodHere)];
    for _ in 0..2 {
        let eat = b.neuron(Some(Action::Eat), -1.0);
        here.iter().for_each(|&h| b.connect(h, eat, 1));
    }
    match design {
        Design::Neither => {
            b.neuron(Some(Action::MoveForward), move_bias);
            b.neuron(Some(Action::TurnLeft), turn_bias);
        }
        Design::Directional => {
            let steer = [
                (Sense::FoodAhead, Action::MoveForward, move_bias),
                (Sense::FoodLeft, Action::TurnLeft, turn_bias),
                (Sense::FoodRight, Action::TurnRight, turn_bias),
            ];
            for (sense, action, bias) in steer {
                let (sense, neuron) = (b.input(sense), b.neuron(Some(action), bias));
                b.connect(sense, neuron, 1);
            }
        }
        Design::Level(times) => {
            // Unchanged where the smell is sensed as 0.5.
            let onward = b.neuron(Some(Action::MoveForward), move_bias + 0.5 * f64::from(times));
            b.neuron(Some(Action::TurnLeft), turn_bias);
            for _ in 0..times {
                let smell = b.input(Sense::Smell);
                b.connect(smell, onward, -1);
            }
        }
        Design::Climb(times) => {
            let onward = b.neuron(Some(Action::MoveForward), move_bias);
            let turn = b.neuron(Some(Action::TurnLeft), turn_bias);
            for _ in 0..times {
                let smell = b.input(Sense::Smell);
                // Fires about as often as the smell is strong, and is heard one tick later.
                let memory = b.neuron(None, -0.5);
                b.connect(smell, memory, 1);
                b.connect(smell, onward, 1);
                b.connect(memory, onward, -1);
                b.connect(smell, turn, -1);
                b.connect(memory, turn, 1);
            }
        }
    }
    b.genome.expect("every design has neurons")
}

/// The first creature's share of a shared world in each of several worlds.
fn contests(
    config: &Config,
    first: &Genome,
    second: &Genome,
    seeds: std::ops::Range<u64>,
    ticks: u64,
) -> Vec<Option<f64>> {
    let group = |g: &Genome| vec![g.clone(); SAMPLE];
    seeds.into_par_iter().map(|seed| compete(config, seed, &group(first), &group(second), ticks)).collect()
}

/// The wandering that does best against the given creature.
fn tune(config: &Config, design: Design, against: &Genome) -> (f64, f64, f64) {
    let options: Vec<_> = MOVE.iter().flat_map(|&m| TURN.map(|t| (m, t))).collect();
    let scored: Vec<_> = options
        .into_par_iter()
        .map(|(m, t)| {
            let seeds = 8_000_000..8_000_000 + TUNING_SEEDS;
            let shares = contests(config, &wire(design, m, t), against, seeds, TUNING_TICKS);
            (mean(shares.into_iter().map(|s| s.unwrap_or(0.0))), m, t)
        })
        .collect();
    scored.into_iter().max_by(|a, b| a.0.total_cmp(&b.0)).expect("some options")
}

fn main() {
    let worlds = smell_worlds().map(|(name, mut config)| {
        config.mutation = MutationConfig { connection_redraw: 0.0, bias_sd: 0.0 };
        (name, config)
    });
    let setup = json!({
        "tuning_seeds": TUNING_SEEDS, "tuning_ticks": TUNING_TICKS, "seeds": SEEDS, "ticks": TICKS,
        "move": MOVE, "turn": TURN, "designs": DESIGNS,
        "worlds": worlds.iter().map(|w| json!({ "name": w.0, "config": w.1 })).collect::<Vec<_>>(),
    });
    let mut output = Output::new("hand-wired-smell", &setup);
    for (place, config) in &worlds {
        // Tuned twice, so that the second time it meets a good opponent.
        let mut wanderer = wire(Design::Neither, 0.5, -0.6);
        for _ in 0..2 {
            let (_, m, t) = tune(config, Design::Neither, &wanderer);
            wanderer = wire(Design::Neither, m, t);
        }
        for design in DESIGNS {
            let (tuning_share, m, t) = tune(config, design, &wanderer);
            let shares =
                contests(config, &wire(design, m, t), &wanderer, 9_000_000..9_000_000 + SEEDS, TICKS);
            output.row(&json!({
                "world": place, "design": design, "move": m, "turn": t, "tuning_share": tuning_share,
                "shares": shares,
            }));
            println!(
                "{place}, {design:?} (move {m}, turn {t}) against neither: {}",
                summary(shares.into_iter())
            );
        }
    }
}
