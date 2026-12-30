//! Creatures wired by hand, and contests between them.

use crate::{SAMPLE, compete};
use alf_core::{Action, Config, Connection, Genome, InputGene, NeuronGene, Sense};
use rayon::prelude::*;

pub struct Builder {
    pub genome: Genome,
    next: u32,
}

impl Default for Builder {
    fn default() -> Self {
        Self {
            genome: Genome {
                inputs: vec![],
                neurons: vec![],
                connections: vec![],
                learning_rate: 0.0,
                graded: false,
            },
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
        self.genome.neurons.push(NeuronGene { id, action, bias, rate });
        id
    }

    pub fn connect(&mut self, from: u32, to: u32, weight: impl Into<f64>) {
        self.genome.connections.push(Connection(from, to, weight.into()));
    }
}

/// A simple creature: two neurons for eating, and one each for moving and turning, which adapt
/// at 0.2. Weights go from "food here" to eating, and from smell to "move forward". To "turn
/// left" it is the opposite. With no weight for smell, it has no sense of smell. The order of
/// connections is: eating, eating, moving, turning.
pub fn forager(food_to_eat: f64, smell: Option<f64>) -> Genome {
    let mut b = Builder::default();
    let here = b.input(Sense::FoodHere);
    for _ in 0..2 {
        // Tries to eat now and then, about 12% of the time, before it has learned anything.
        let eat = b.neuron(Some(Action::Eat), -0.5);
        b.connect(here, eat, food_to_eat);
    }
    let onward = b.adapting(Some(Action::MoveForward), 0.0, 0.2);
    let turn = b.adapting(Some(Action::TurnLeft), -0.3, 0.2);
    if let Some(weight) = smell {
        let smell = b.input(Sense::Smell);
        b.connect(smell, onward, weight);
        b.connect(smell, turn, -weight);
    }
    b.genome
}

/// The best hand-wired creature so far: the smell follower of `keeping-smell`, without its unused
/// neurons and inputs. It eats 98% of the time on food and 2% off it. `forager` eats 98% and 12%.
pub fn careful_follower() -> Genome {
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

/// Wanders by smell, eats on food, and attacks a creature ahead only above some energy: always if that
/// is 0, and never if it is infinite. Weights are large, so that these neurons hardly ever do the
/// unexpected. Only within a few units of energy of the threshold is it a matter of chance whether a
/// creature attacks.
pub fn attacker(above: f64) -> Genome {
    let mut b = Builder::default();
    let here = b.input(Sense::FoodHere);
    let smell = b.input(Sense::Smell);
    let onward = b.adapting(Some(Action::MoveForward), 0.0, 0.2);
    let turn = b.adapting(Some(Action::TurnLeft), -0.3, 0.2);
    b.connect(smell, onward, 1);
    b.connect(smell, turn, -1);
    // Two votes to eat, so that eating wins over moving or turning.
    for _ in 0..2 {
        let eat = b.neuron(Some(Action::Eat), -4.0);
        b.connect(here, eat, 8);
    }
    if above.is_finite() {
        let ahead = b.input(Sense::CreatureAhead);
        let energy = b.input(Sense::Energy);
        for _ in 0..2 {
            // Energy is sensed divided by 100. Without a creature ahead, the total stays far below 0
            // up to 1,000 energy.
            let (per_energy, enough) = (50.0, 500.0);
            let threshold = if above > 0.0 { per_energy * above / 100.0 } else { -4.0 };
            let eat = b.neuron(Some(Action::Eat), -enough - threshold);
            b.connect(ahead, eat, enough);
            b.connect(energy, eat, if above > 0.0 { per_energy } else { 0.0 });
        }
    }
    b.genome
}

/// The same creature, but it attacks a creature ahead only some of the time, whatever its energy.
/// With a creature ahead, `pull` is the total of each of the two neurons that attack: at 0 each fires
/// half of the time. How often that makes it attack also depends on its votes to move and turn.
pub fn sometimes_attacker(pull: f64) -> Genome {
    let mut genome = attacker(0.0);
    let ahead = 500.0;
    for neuron in genome.neurons.iter_mut().filter(|n| n.action == Some(Action::Eat) && n.bias < -100.0) {
        neuron.bias = pull - ahead;
    }
    genome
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
