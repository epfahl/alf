//! A creature's working network, built from its genome at birth.

use crate::{ACTION_COUNT, Action, Genome, NodeId, Rng};
use rand::RngExt;

struct Incoming {
    /// Position of the sender in `Network::values`.
    from: usize,
    /// The weight now. In version 1 it always equals the weight at birth.
    weight: f64,
}

struct Neuron {
    action: Option<Action>,
    bias: f64,
    rate: f64,
    /// What the neuron is used to: a running average of its total, which starts at 0.
    average: f64,
    incoming: Vec<Incoming>,
}

pub struct Network {
    neurons: Vec<Neuron>,
    /// This tick's inputs, then each neuron's output from the previous tick.
    values: Vec<f64>,
    input_count: usize,
    fired: Vec<bool>,
}

impl Network {
    pub fn new(genome: &Genome) -> Self {
        let ids: Vec<NodeId> =
            genome.inputs.iter().map(|i| i.id).chain(genome.neurons.iter().map(|n| n.id)).collect();
        let position = |id| ids.iter().position(|&other| other == id).expect("connection from unknown id");
        let neurons = genome
            .neurons
            .iter()
            .map(|n| Neuron {
                action: n.action,
                bias: n.bias,
                rate: n.rate,
                average: 0.0,
                incoming: genome
                    .connections
                    .iter()
                    .filter(|c| c.1 == n.id)
                    .map(|c| Incoming { from: position(c.0), weight: f64::from(c.2) })
                    .collect(),
            })
            .collect();
        Self {
            neurons,
            values: vec![0.0; ids.len()],
            input_count: genome.inputs.len(),
            fired: vec![false; genome.neurons.len()],
        }
    }

    /// The inputs used in the latest update, in genome order.
    pub fn inputs(&self) -> &[f64] {
        &self.values[..self.input_count]
    }

    pub(crate) fn inputs_mut(&mut self) -> &mut [f64] {
        &mut self.values[..self.input_count]
    }

    /// Which neurons output 1 in the latest update, in genome order.
    pub fn fired(&self) -> &[bool] {
        &self.fired
    }

    pub(crate) fn update(&mut self, steepness: f64, rng: &mut Rng) {
        for (neuron, fired) in self.neurons.iter_mut().zip(&mut self.fired) {
            let total: f64 = neuron.incoming.iter().map(|i| i.weight * self.values[i.from]).sum();
            let surprise = total - neuron.average;
            neuron.average += neuron.rate * surprise;
            let p = 1.0 / (1.0 + (-steepness * (surprise + neuron.bias)).exp());
            *fired = rng.random::<f64>() < p;
        }
        for (value, &fired) in self.values[self.input_count..].iter_mut().zip(&self.fired) {
            *value = f64::from(u8::from(fired));
        }
    }

    /// The action with the most votes. Ties are broken at random; no votes means wait.
    pub(crate) fn choose_action(&self, rng: &mut Rng) -> Action {
        let mut votes = [0u32; ACTION_COUNT];
        for (neuron, _) in self.neurons.iter().zip(&self.fired).filter(|(_, fired)| **fired) {
            if let Some(action) = neuron.action {
                votes[action as usize] += 1;
            }
        }
        let most = votes.into_iter().max().unwrap_or(0);
        if most == 0 {
            return Action::Wait;
        }
        let tied = votes.iter().filter(|&&v| v == most).count();
        let pick = if tied == 1 { 0 } else { rng.random_range(0..tied) };
        Action::all().filter(|&a| votes[a as usize] == most).nth(pick).expect("pick is below tied")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Connection, InputGene, NeuronGene, NeuronKind, Sense};
    use rand::SeedableRng;

    /// The example in backlog #13: a total of 0.5 for a long time, then 0.7.
    #[test]
    fn adapting_neurons_respond_to_change() {
        let genome = |rate| Genome {
            inputs: vec![InputGene { id: 0, sense: Sense::Smell }],
            neurons: vec![NeuronGene { id: 1, kind: NeuronKind::Random, action: None, bias: 0.0, rate }],
            connections: vec![Connection(0, 1, 1)],
        };
        let mut rng = Rng::seed_from_u64(1);
        // How often it fires at each tick after the jump.
        let mut fires = |rate, ticks: usize| {
            let mut counts = vec![0.0; ticks];
            for _ in 0..4000 {
                let mut network = Network::new(&genome(rate));
                network.inputs_mut()[0] = 0.5;
                (0..60).for_each(|_| network.update(4.0, &mut rng));
                network.inputs_mut()[0] = 0.7;
                for count in &mut counts {
                    network.update(4.0, &mut rng);
                    *count += f64::from(u8::from(network.fired()[0])) / 4000.0;
                }
            }
            counts
        };
        let near = |a: f64, b: f64| assert!((a - b).abs() < 0.03, "{a} is not near {b}");
        let adapting = fires(0.2, 40);
        near(adapting[0], 0.69);
        near(adapting[2], 0.625);
        near(adapting[39], 0.5);
        let fixed = fires(0.0, 40);
        near(fixed[0], 0.943);
        near(fixed[39], 0.943);
    }
}
