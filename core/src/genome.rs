//! Everything a creature inherits, stored as lists with stable ids.

use crate::{Action, Activation, MutationConfig, NetworkConfig, Rng, Sense, random::gaussian};
use rand::RngExt;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Identifies an input or a neuron. Both share one set of ids within a genome.
pub type NodeId = u32;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputGene {
    pub id: NodeId,
    pub sense: Sense,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NeuronGene {
    pub id: NodeId,
    /// The action of an output neuron. `None` for a hidden neuron.
    pub action: Option<Action>,
    pub bias: f64,
    /// How quickly the neuron gets used to what it receives, from 0 (never) to 1 (at once).
    #[serde(default)]
    pub rate: f64,
}

/// `(from, to, weight at birth)`. The weight now is kept in `Network`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Connection(pub NodeId, pub NodeId, pub f64);

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Genome {
    pub inputs: Vec<InputGene>,
    pub neurons: Vec<NeuronGene>,
    pub connections: Vec<Connection>,
    /// How fast its weights change, if `learning` is on. At 0 it doesn't learn.
    #[serde(default)]
    pub learning_rate: f64,
    /// What its neurons output. Never mutates.
    #[serde(default, skip_serializing_if = "is_default")]
    pub activation: Activation,
}

fn is_default(activation: &Activation) -> bool {
    *activation == Activation::default()
}

impl Genome {
    pub fn random(config: &NetworkConfig, rng: &mut Rng) -> Self {
        let inputs: Vec<_> = (0..).zip(&config.inputs).map(|(id, &sense)| InputGene { id, sense }).collect();
        let actions =
            std::iter::repeat_n(None, config.hidden).chain(config.outputs.iter().copied().map(Some));
        let neurons = (inputs.len() as NodeId..)
            .zip(actions)
            .map(|(id, action)| NeuronGene { id, action, bias: config.bias_sd * gaussian(rng), rate: 0.0 })
            .collect();
        let activation = config.activation;
        let mut genome = Self { inputs, neurons, connections: Vec::new(), learning_rate: 0.0, activation };
        genome.redraw_connections(1.0, config, rng);
        for connection in &mut genome.connections {
            connection.2 *= config.weight_sd;
        }
        genome.redraw_rates(1.0, config, rng);
        genome
    }

    /// A copy with random changes.
    pub fn mutated(&self, mutation: &MutationConfig, network: &NetworkConfig, rng: &mut Rng) -> Self {
        let mut child = self.clone();
        child.redraw_connections(mutation.connection_redraw, network, rng);
        for neuron in &mut child.neurons {
            neuron.bias += mutation.bias_sd * gaussian(rng);
        }
        for connection in &mut child.connections {
            connection.2 += mutation.weight_sd * gaussian(rng);
        }
        child.redraw_rates(mutation.rate_redraw, network, rng);
        if mutation.learning_rate_sd > 0.0 {
            child.learning_rate = (child.learning_rate + mutation.learning_rate_sd * gaussian(rng)).max(0.0);
        }
        child
    }

    /// Gives each possible connection this chance of being drawn afresh.
    fn redraw_connections(&mut self, chance: f64, config: &NetworkConfig, rng: &mut Rng) {
        let old: BTreeMap<_, _> = self.connections.iter().map(|c| ((c.1, c.0), c.2)).collect();
        let senders: Vec<_> = self.senders().collect();
        let exists = config.connection_chance(senders.len());
        self.connections.clear();
        for neuron in &self.neurons {
            for &from in &senders {
                let weight = if rng.random_bool(chance) {
                    rng.random_bool(exists).then(|| gaussian(rng))
                } else {
                    old.get(&(neuron.id, from)).copied()
                };
                if let Some(weight) = weight {
                    self.connections.push(Connection(from, neuron.id, weight));
                }
            }
        }
    }

    /// Gives each neuron this chance of having its rate of adapting drawn afresh. Draws no
    /// random numbers if neurons can't adapt.
    fn redraw_rates(&mut self, chance: f64, config: &NetworkConfig, rng: &mut Rng) {
        if config.adapting == 0.0 {
            return;
        }
        for neuron in &mut self.neurons {
            if rng.random_bool(chance) {
                neuron.rate = if rng.random_bool(config.adapting) {
                    config.slowest_rate.powf(rng.random::<f64>())
                } else {
                    0.0
                };
            }
        }
    }

    /// Everything a neuron can receive from.
    fn senders(&self) -> impl Iterator<Item = NodeId> {
        self.inputs.iter().map(|i| i.id).chain(self.neurons.iter().map(|n| n.id))
    }

    /// The fewest connections leading from an input to any neuron for this action.
    /// 1 means the creature can react in the same tick; each further one adds a tick.
    pub fn shortest_path(&self, sense: Sense, action: Action) -> Option<u32> {
        let mut reached: Vec<NodeId> =
            self.inputs.iter().filter(|i| i.sense == sense).map(|i| i.id).collect();
        let mut start = 0;
        let mut length = 0;
        while start < reached.len() {
            length += 1;
            let end = reached.len();
            for c in &self.connections {
                if reached[start..end].contains(&c.0) && !reached.contains(&c.1) {
                    reached.push(c.1);
                }
            }
            let arrived =
                self.neurons.iter().any(|n| n.action == Some(action) && reached[end..].contains(&n.id));
            if arrived {
                return Some(length);
            }
            start = end;
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::SeedableRng;

    #[test]
    fn random_genomes_follow_the_configuration() {
        let mut rng = Rng::seed_from_u64(1);
        let config = NetworkConfig::default();
        let genomes: Vec<_> = (0..2000).map(|_| Genome::random(&config, &mut rng)).collect();
        let n = genomes.len() as f64;
        let connections = genomes.iter().map(|g| g.connections.len()).sum::<usize>() as f64 / n;
        assert!((connections - 30.0).abs() < 0.5, "{connections}");
        let biases: Vec<_> = genomes.iter().flat_map(|g| g.neurons.iter().map(|n| n.bias)).collect();
        let mean = biases.iter().sum::<f64>() / biases.len() as f64;
        let sd = (biases.iter().map(|b| (b - mean).powi(2)).sum::<f64>() / biases.len() as f64).sqrt();
        assert!(mean.abs() < 0.03 && (sd - config.bias_sd).abs() < 0.03, "{mean} {sd}");
    }

    #[test]
    fn mutation_keeps_networks_sparse() {
        let mut rng = Rng::seed_from_u64(2);
        let (network, mutation) = (NetworkConfig::default(), MutationConfig::default());
        let mean: f64 = (0..50)
            .map(|_| {
                let mut g = Genome::random(&network, &mut rng);
                for _ in 0..500 {
                    g = g.mutated(&mutation, &network, &mut rng);
                }
                g.connections.len() as f64 / 50.0
            })
            .sum();
        assert!((mean - 30.0).abs() < 3.0, "{mean}");
    }

    #[test]
    fn weights_start_and_change_as_configured() {
        let mut rng = Rng::seed_from_u64(6);
        let network = NetworkConfig::default();
        let mutation = MutationConfig { connection_redraw: 0.0, ..Default::default() };
        let sd = |values: Vec<f64>| (values.iter().map(|v| v * v).sum::<f64>() / values.len() as f64).sqrt();
        let genomes: Vec<_> = (0..500).map(|_| Genome::random(&network, &mut rng)).collect();
        let drawn = sd(genomes.iter().flat_map(|g| g.connections.iter().map(|c| c.2)).collect());
        assert!((drawn - network.weight_sd).abs() < 0.03, "{drawn}");
        let mut changes = vec![];
        for g in &genomes {
            let child = g.mutated(&mutation, &network, &mut rng);
            changes.extend(g.connections.iter().zip(&child.connections).map(|(a, b)| b.2 - a.2));
        }
        let changed = sd(changes);
        assert!((changed - 0.1).abs() < 0.005, "{changed}");
    }

    #[test]
    fn learning_rates_mutate_but_stay_at_or_above_0() {
        let mut rng = Rng::seed_from_u64(7);
        let network = NetworkConfig::default();
        let mutation = MutationConfig { learning_rate_sd: 0.1, ..Default::default() };
        let mut g = Genome::random(&network, &mut rng);
        let mut above = 0;
        for _ in 0..300 {
            g = g.mutated(&mutation, &network, &mut rng);
            assert!(g.learning_rate >= 0.0);
            above += usize::from(g.learning_rate > 0.0);
        }
        assert!(above > 200, "{above}");
    }

    #[test]
    fn no_mutation_means_an_exact_copy() {
        let mut rng = Rng::seed_from_u64(3);
        let network = NetworkConfig::default();
        let mutation =
            MutationConfig { connection_redraw: 0.0, bias_sd: 0.0, weight_sd: 0.0, ..Default::default() };
        let g = Genome::random(&network, &mut rng);
        assert_eq!(g, g.mutated(&mutation, &network, &mut rng));
    }

    #[test]
    fn rates_follow_the_configuration() {
        let mut rng = Rng::seed_from_u64(4);
        let network = NetworkConfig { adapting: 0.5, ..Default::default() };
        let genomes: Vec<_> = (0..500).map(|_| Genome::random(&network, &mut rng)).collect();
        let rates: Vec<_> = genomes.iter().flat_map(|g| g.neurons.iter().map(|n| n.rate)).collect();
        let adapting = rates.iter().filter(|&&r| r > 0.0).count() as f64 / rates.len() as f64;
        assert!((adapting - 0.5).abs() < 0.03, "{adapting}");
        assert!(rates.iter().all(|&r| r == 0.0 || (network.slowest_rate..=1.0).contains(&r)));
    }

    #[test]
    fn shortest_paths_count_connections() {
        let neuron = |id, action| NeuronGene { id, action, bias: 0.0, rate: 0.0 };
        let g = Genome {
            inputs: vec![InputGene { id: 0, sense: Sense::FoodHere }],
            neurons: vec![
                neuron(1, None),
                neuron(2, Some(Action::Eat)),
                neuron(3, Some(Action::MoveForward)),
            ],
            connections: vec![
                Connection(0, 2, 1.0),
                Connection(0, 1, 1.0),
                Connection(1, 1, 1.0),
                Connection(1, 3, -1.0),
            ],
            learning_rate: 0.0,
            activation: Activation::Sigmoid,
        };
        assert_eq!(g.shortest_path(Sense::FoodHere, Action::Eat), Some(1));
        assert_eq!(g.shortest_path(Sense::FoodHere, Action::MoveForward), Some(2));
        assert_eq!(g.shortest_path(Sense::FoodHere, Action::TurnLeft), None);
        assert_eq!(g.shortest_path(Sense::Energy, Action::Eat), None);
    }
}
