//! Everything a creature inherits, stored as lists with stable ids.

use crate::{Action, MutationConfig, NetworkConfig, Rng, Sense};
use rand::RngExt;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Identifies an input or a neuron. Both share one set of ids within a genome.
pub type NodeId = u32;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NeuronKind {
    /// Outputs 1 with a probability set by its total and bias, otherwise 0.
    Random,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputGene {
    pub id: NodeId,
    pub sense: Sense,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NeuronGene {
    pub id: NodeId,
    pub kind: NeuronKind,
    /// The action an output neuron votes for. `None` for a hidden neuron.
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
}

impl Genome {
    pub fn random(config: &NetworkConfig, rng: &mut Rng) -> Self {
        let inputs: Vec<_> = (0..).zip(&config.inputs).map(|(id, &sense)| InputGene { id, sense }).collect();
        let actions =
            std::iter::repeat_n(None, config.hidden).chain(config.outputs.iter().copied().map(Some));
        let neurons = (inputs.len() as NodeId..)
            .zip(actions)
            .map(|(id, action)| NeuronGene {
                id,
                kind: NeuronKind::Random,
                action,
                bias: config.bias_sd * gaussian(rng),
                rate: 0.0,
            })
            .collect();
        let mut genome = Self { inputs, neurons, connections: Vec::new(), learning_rate: 0.0 };
        genome.redraw_connections(1.0, config, rng);
        genome.redraw_rates(1.0, config, rng);
        genome
    }

    /// A copy with random changes.
    pub fn mutated(&self, mutation: &MutationConfig, network: &NetworkConfig, rng: &mut Rng) -> Self {
        let mut child = self.clone();
        let large = mutation.large.as_ref().filter(|l| rng.random_bool(l.chance));
        let (connection_redraw, bias_sd, weight_sd) = large
            .map_or((mutation.connection_redraw, mutation.bias_sd, mutation.weight_sd), |l| {
                (l.connection_redraw, l.bias_sd, l.weight_sd)
            });
        child.redraw_connections(connection_redraw, network, rng);
        let weights = if network.real_weights { child.connections.len() } else { 0 };
        let values = child.neurons.len() + weights;
        let chance = mutation.values_changed.map(|n| (n / values as f64).min(1.0));
        // Draws nothing if all of them change.
        let picked = |rng: &mut Rng| chance.is_none_or(|chance| rng.random_bool(chance));
        for neuron in &mut child.neurons {
            if picked(rng) {
                neuron.bias += bias_sd * gaussian(rng);
            }
        }
        if network.real_weights {
            for connection in &mut child.connections {
                if picked(rng) {
                    connection.2 += weight_sd * gaussian(rng);
                }
            }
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
            for (i, &from) in senders.iter().enumerate() {
                let weight = if rng.random_bool(chance) {
                    let sensing = i < self.inputs.len() && neuron.action.is_none();
                    let special = config.input_to_hidden.filter(|_| sensing);
                    draw_weight(special.unwrap_or(exists), config.real_weights, rng)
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

fn draw_weight(exists: f64, real: bool, rng: &mut Rng) -> Option<f64> {
    rng.random_bool(exists).then(|| {
        if real {
            gaussian(rng)
        } else if rng.random_bool(0.5) {
            1.0
        } else {
            -1.0
        }
    })
}

/// Mean 0, standard deviation 1 (Box-Muller method).
pub(crate) fn gaussian(rng: &mut Rng) -> f64 {
    let radius = (-2.0 * (1.0 - rng.random::<f64>()).ln()).sqrt();
    radius * (std::f64::consts::TAU * rng.random::<f64>()).cos()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::LargeMutationConfig;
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
        assert!(mean.abs() < 0.03 && (sd - 1.0).abs() < 0.03, "{mean} {sd}");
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
    fn inputs_can_be_connected_to_every_hidden_neuron() {
        let mut rng = Rng::seed_from_u64(5);
        let network = NetworkConfig { input_to_hidden: Some(1.0), ..Default::default() };
        let mut g = Genome::random(&network, &mut rng);
        for _ in 0..200 {
            g = g.mutated(&MutationConfig::default(), &network, &mut rng);
        }
        for hidden in g.neurons.iter().filter(|n| n.action.is_none()) {
            for input in &g.inputs {
                assert!(g.connections.iter().any(|c| c.0 == input.id && c.1 == hidden.id));
            }
        }
    }

    #[test]
    fn weights_can_be_real_numbers() {
        let mut rng = Rng::seed_from_u64(6);
        let network = NetworkConfig { real_weights: true, ..Default::default() };
        let mutation = MutationConfig { connection_redraw: 0.0, ..Default::default() };
        let sd = |values: Vec<f64>| (values.iter().map(|v| v * v).sum::<f64>() / values.len() as f64).sqrt();
        let genomes: Vec<_> = (0..500).map(|_| Genome::random(&network, &mut rng)).collect();
        let drawn = sd(genomes.iter().flat_map(|g| g.connections.iter().map(|c| c.2)).collect());
        assert!((drawn - 1.0).abs() < 0.03, "{drawn}");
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
    fn a_few_values_change_if_asked() {
        let mut rng = Rng::seed_from_u64(8);
        let network = NetworkConfig::default();
        let mutation =
            MutationConfig { connection_redraw: 0.0, values_changed: Some(2.0), ..Default::default() };
        let g = Genome::random(&network, &mut rng);
        let changed: usize = (0..2000)
            .map(|_| {
                let child = g.mutated(&mutation, &network, &mut rng);
                let biases = g.neurons.iter().zip(&child.neurons).filter(|(a, b)| a.bias != b.bias).count();
                let weights =
                    g.connections.iter().zip(&child.connections).filter(|(a, b)| a.2 != b.2).count();
                biases + weights
            })
            .sum();
        let average = changed as f64 / 2000.0;
        assert!((average - 2.0).abs() < 0.15, "{average}");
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
    fn rates_and_large_mutations_follow_the_configuration() {
        let mut rng = Rng::seed_from_u64(4);
        let network = NetworkConfig { adapting: 0.5, ..Default::default() };
        let genomes: Vec<_> = (0..500).map(|_| Genome::random(&network, &mut rng)).collect();
        let rates: Vec<_> = genomes.iter().flat_map(|g| g.neurons.iter().map(|n| n.rate)).collect();
        let adapting = rates.iter().filter(|&&r| r > 0.0).count() as f64 / rates.len() as f64;
        assert!((adapting - 0.5).abs() < 0.03, "{adapting}");
        assert!(rates.iter().all(|&r| r == 0.0 || (network.slowest_rate..=1.0).contains(&r)));

        let large = LargeMutationConfig { chance: 0.3, connection_redraw: 1.0, bias_sd: 0.0, weight_sd: 0.0 };
        let mutation = MutationConfig {
            connection_redraw: 0.0,
            bias_sd: 0.0,
            weight_sd: 0.0,
            rate_redraw: 0.0,
            learning_rate_sd: 0.0,
            values_changed: None,
            large: Some(large),
        };
        let changed = genomes.iter().filter(|g| **g != g.mutated(&mutation, &network, &mut rng)).count();
        assert!((changed as f64 / 500.0 - 0.3).abs() < 0.07, "{changed}");
    }

    #[test]
    fn shortest_paths_count_connections() {
        let neuron = |id, action| NeuronGene { id, kind: NeuronKind::Random, action, bias: 0.0, rate: 0.0 };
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
        };
        assert_eq!(g.shortest_path(Sense::FoodHere, Action::Eat), Some(1));
        assert_eq!(g.shortest_path(Sense::FoodHere, Action::MoveForward), Some(2));
        assert_eq!(g.shortest_path(Sense::FoodHere, Action::TurnLeft), None);
        assert_eq!(g.shortest_path(Sense::Energy, Action::Eat), None);
    }
}
