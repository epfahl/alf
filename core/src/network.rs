//! A creature's working network, built from its genome at birth.

use crate::{ACTION_COUNT, Action, Genome, Group, NodeId, Rng};
use rand::RngExt;

#[derive(Clone)]
struct Incoming {
    /// Position of the sender in `Network::values`.
    from: usize,
    /// The weight now. It equals the weight at birth unless creatures learn.
    weight: f64,
    /// Position in the genome's list of connections.
    gene: usize,
    /// Whether the receiver recently fired more or less than expected while this carried a
    /// signal. Stays 0 unless creatures learn.
    trace: f64,
    /// The signal that an adapting receiver is used to. Its firing depends on the difference.
    usual: f64,
    /// What it carried in the latest update, less `usual`. Kept only for graded neurons that learn, whose
    /// traces wait until the action is known.
    signal: f64,
}

#[derive(Clone)]
struct Neuron {
    action: Option<Action>,
    /// The bias now. It equals the bias at birth unless biases learn.
    bias: f64,
    /// Like the trace of a connection that always carries 1.
    bias_trace: f64,
    rate: f64,
    /// What the neuron is used to: a running average of its total, which starts at 0.
    average: f64,
    /// How strongly it was driven in the latest update: steepness times total and bias, less what it is
    /// used to.
    drive: f64,
    /// From 0 to 1, in the latest update.
    output: f64,
    incoming: Vec<Incoming>,
}

#[derive(Clone)]
pub struct Network {
    neurons: Vec<Neuron>,
    /// This tick's inputs, then each neuron's output from the previous tick.
    values: Vec<f64>,
    input_count: usize,
    /// See `Genome::graded`.
    graded: bool,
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
                bias_trace: 0.0,
                rate: n.rate,
                average: 0.0,
                drive: 0.0,
                output: 0.0,
                incoming: genome
                    .connections
                    .iter()
                    .enumerate()
                    .filter(|(_, c)| c.1 == n.id)
                    .map(|(gene, c)| Incoming {
                        from: position(c.0),
                        weight: c.2,
                        gene,
                        trace: 0.0,
                        usual: 0.0,
                        signal: 0.0,
                    })
                    .collect(),
            })
            .collect();
        Self {
            neurons,
            values: vec![0.0; ids.len()],
            input_count: genome.inputs.len(),
            graded: genome.graded,
        }
    }

    /// The weights now, in the order of the genome's connections.
    pub fn weights(&self) -> Vec<f64> {
        let mut weights = vec![0.0; self.neurons.iter().map(|n| n.incoming.len()).sum()];
        for incoming in self.neurons.iter().flat_map(|n| &n.incoming) {
            weights[incoming.gene] = incoming.weight;
        }
        weights
    }

    /// The biases now, in the order of the genome's neurons.
    pub fn biases(&self) -> Vec<f64> {
        self.neurons.iter().map(|n| n.bias).collect()
    }

    /// The genome with the weights and biases of now, for offspring that inherit what was learned.
    pub(crate) fn learned(&self, genome: &Genome) -> Genome {
        let mut genome = genome.clone();
        for (connection, weight) in genome.connections.iter_mut().zip(self.weights()) {
            connection.2 = weight;
        }
        for (neuron, bias) in genome.neurons.iter_mut().zip(self.biases()) {
            neuron.bias = bias;
        }
        genome
    }

    /// Changes the weights and biases by what the creature's energy did this tick. Called after
    /// `update`. See `LearningConfig` for the rule.
    pub(crate) fn learn(&mut self, rate: f64, bias_share: f64, energy_change: f64) {
        for neuron in &mut self.neurons {
            for incoming in &mut neuron.incoming {
                incoming.weight += rate * energy_change * incoming.trace;
            }
            neuron.bias += rate * bias_share * energy_change * neuron.bias_trace;
        }
    }

    /// The inputs used in the latest update, in genome order.
    pub fn inputs(&self) -> &[f64] {
        &self.values[..self.input_count]
    }

    pub(crate) fn inputs_mut(&mut self) -> &mut [f64] {
        &mut self.values[..self.input_count]
    }

    /// What each neuron output in the latest update, from 0 to 1, in genome order.
    pub fn outputs(&self) -> &[f64] {
        &self.values[self.input_count..]
    }

    /// `keep` is the share of each trace that is left after a tick, if creatures learn. The traces of
    /// graded neurons change in `choose`.
    pub(crate) fn update(&mut self, steepness: f64, keep: Option<f64>, rng: &mut Rng) {
        for neuron in &mut self.neurons {
            let total: f64 = neuron.incoming.iter().map(|i| i.weight * self.values[i.from]).sum();
            let surprise = total - neuron.average;
            neuron.average += neuron.rate * surprise;
            neuron.drive = steepness * (surprise + neuron.bias);
            let p = 1.0 / (1.0 + (-neuron.drive).exp());
            if self.graded {
                neuron.output = p;
                if keep.is_some() {
                    for i in &mut neuron.incoming {
                        i.signal = self.values[i.from] - i.usual;
                        i.usual += neuron.rate * i.signal;
                    }
                }
                continue;
            }
            neuron.output = f64::from(u8::from(rng.random::<f64>() < p));
            if let Some(keep) = keep {
                let unexpected = neuron.output - p;
                neuron.bias_trace = keep * neuron.bias_trace + unexpected;
                for i in &mut neuron.incoming {
                    let signal = self.values[i.from] - i.usual;
                    i.usual += neuron.rate * signal;
                    i.trace = keep * i.trace + unexpected * signal;
                }
            }
        }
        // Only now, so that every neuron receives what the others put out in the previous tick.
        for (value, neuron) in self.values[self.input_count..].iter_mut().zip(&self.neurons) {
            *value = neuron.output;
        }
    }

    /// What the creature does from this group of actions. `None` if nothing. `keep` is as in `update`.
    pub(crate) fn choose(&mut self, group: Group, keep: Option<f64>, rng: &mut Rng) -> Option<Action> {
        if self.graded { self.draw(group, keep, rng) } else { self.count_votes(group, rng) }
    }

    /// Picks an action with a chance in proportion to `exp(drive)`, a softmax. Neurons for the same
    /// action add up. Doing nothing has a drive of 0, plus that of any neuron for waiting.
    ///
    /// With `keep`, the group's output neurons then update their traces by whether their action was
    /// picked, less the chance it had. Hidden neurons take no action, so theirs stay 0.
    fn draw(&mut self, group: Group, keep: Option<f64>, rng: &mut Rng) -> Option<Action> {
        let mut drives = [None; ACTION_COUNT];
        if group == Group::Body {
            drives[Action::Wait as usize] = Some(0.0);
        }
        for neuron in &self.neurons {
            if let Some(action) = neuron.action.filter(|a| a.group() == group) {
                *drives[action as usize].get_or_insert(0.0) += neuron.drive;
            }
        }
        // The voice does nothing by staying silent, which isn't an action.
        let silent = (group == Group::Voice).then_some(0.0);
        // Less the largest, so that `exp` can't overflow.
        let most = drives.iter().flatten().copied().chain(silent).fold(f64::NEG_INFINITY, f64::max);
        let weight = |drive: Option<f64>| drive.map_or(0.0, |d: f64| (d - most).exp());
        let sum = weight(silent) + drives.iter().map(|&d| weight(d)).sum::<f64>();
        let mut left = rng.random::<f64>() * sum;
        let picked = Action::all().find(|&action| {
            left -= weight(drives[action as usize]);
            left < 0.0
        });
        if let Some(keep) = keep {
            for neuron in &mut self.neurons {
                let Some(action) = neuron.action.filter(|a| a.group() == group) else { continue };
                let chance = weight(drives[action as usize]) / sum;
                let unexpected = f64::from(u8::from(picked == Some(action))) - chance;
                neuron.bias_trace = keep * neuron.bias_trace + unexpected;
                for i in &mut neuron.incoming {
                    i.trace = keep * i.trace + unexpected * i.signal;
                }
            }
        }
        picked
    }

    /// The action of this group with the most votes: one from each of its neurons that fired. Ties
    /// are broken at random. `None` if there are no votes.
    fn count_votes(&self, group: Group, rng: &mut Rng) -> Option<Action> {
        let mut votes = [0u32; ACTION_COUNT];
        for neuron in self.neurons.iter().filter(|n| n.output == 1.0) {
            if let Some(action) = neuron.action.filter(|a| a.group() == group) {
                votes[action as usize] += 1;
            }
        }
        let most = votes.into_iter().max().unwrap_or(0);
        if most == 0 {
            return None;
        }
        let tied = votes.iter().filter(|&&v| v == most).count();
        let pick = if tied == 1 { 0 } else { rng.random_range(0..tied) };
        Action::all().filter(|&a| votes[a as usize] == most).nth(pick)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Connection, InputGene, NeuronGene, Sense};
    use rand::SeedableRng;

    /// An input reaches a neuron in the same tick. Each further neuron on the way adds one tick.
    #[test]
    fn signals_take_one_tick_per_neuron() {
        // Biases of -5 keep a neuron silent unless a weight of 10 excites it.
        let neuron = |id| NeuronGene { id, action: None, bias: -5.0, rate: 0.0 };
        let genome = Genome {
            inputs: vec![InputGene { id: 0, sense: Sense::FoodHere }],
            neurons: vec![neuron(1), neuron(2), neuron(3)],
            connections: vec![Connection(0, 3, 10.0), Connection(3, 1, 10.0), Connection(1, 2, 10.0)],
            learning_rate: 0.0,
            graded: false,
        };
        let mut network = Network::new(&genome);
        let mut rng = Rng::seed_from_u64(1);
        let mut seen = Vec::new();
        for signal in [1.0, 0.0, 0.0, 0.0] {
            network.inputs_mut()[0] = signal;
            network.update(4.0, None, &mut rng);
            seen.push(network.outputs().iter().map(|&o| o == 1.0).collect::<Vec<_>>());
        }
        let expected = [[false, false, true], [true, false, false], [false, true, false], [false; 3]];
        assert_eq!(seen, expected);
    }

    #[test]
    fn the_action_with_the_most_votes_is_taken() {
        // Neurons with a large bias always fire, and hidden ones have no vote.
        let choices = |actions: &[Option<Action>]| {
            let neurons = (0..).zip(actions);
            let genome = Genome {
                inputs: vec![],
                neurons: neurons
                    .map(|(id, &action)| NeuronGene { id, action, bias: 100.0, rate: 0.0 })
                    .collect(),
                connections: vec![],
                learning_rate: 0.0,
                graded: false,
            };
            let mut network = Network::new(&genome);
            let mut rng = Rng::seed_from_u64(1);
            network.update(4.0, None, &mut rng);
            let mut counts = [0; ACTION_COUNT];
            (0..1000).for_each(|_| {
                counts[network.choose(Group::Body, None, &mut rng).map_or(0, |a| a as usize)] += 1
            });
            counts
        };
        let (eat, left, right) = (Some(Action::Eat), Some(Action::TurnLeft), Some(Action::TurnRight));
        assert_eq!(choices(&[None, None])[Action::Wait as usize], 1000);
        assert_eq!(choices(&[left, eat, None, eat, right])[Action::Eat as usize], 1000);
        let tied = choices(&[left, eat, None]);
        assert_eq!(tied[Action::Eat as usize] + tied[Action::TurnLeft as usize], 1000);
        assert!((400..600).contains(&tied[Action::Eat as usize]), "{tied:?}");
        // A signal doesn't compete with the actions of the body.
        let signal = Some(Action::Signal);
        assert_eq!(choices(&[signal, signal, eat])[Action::Eat as usize], 1000);
    }

    /// The example in backlog #13: a total of 0.5 for a long time, then 0.7.
    #[test]
    fn adapting_neurons_respond_to_change() {
        let genome = |rate| Genome {
            inputs: vec![InputGene { id: 0, sense: Sense::Smell }],
            neurons: vec![NeuronGene { id: 1, action: None, bias: 0.0, rate }],
            connections: vec![Connection(0, 1, 1.0)],
            learning_rate: 0.0,
            graded: false,
        };
        let mut rng = Rng::seed_from_u64(1);
        // How often it fires at each tick after the jump.
        let mut fires = |rate, ticks: usize| {
            let mut counts = vec![0.0; ticks];
            for _ in 0..4000 {
                let mut network = Network::new(&genome(rate));
                network.inputs_mut()[0] = 0.5;
                (0..60).for_each(|_| network.update(4.0, None, &mut rng));
                network.inputs_mut()[0] = 0.7;
                for count in &mut counts {
                    network.update(4.0, None, &mut rng);
                    *count += network.outputs()[0] / 4000.0;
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

    /// The example in `SPEC.md`, but with the chance of firing that the neuron has. Biases don't learn.
    #[test]
    fn learning_follows_the_rule() {
        let genome = Genome {
            inputs: vec![InputGene { id: 0, sense: Sense::FoodHere }],
            neurons: vec![NeuronGene { id: 1, action: None, bias: 0.1, rate: 0.0 }],
            connections: vec![Connection(0, 1, 0.0)],
            learning_rate: 0.1,
            graded: false,
        };
        let mut network = Network::new(&genome);
        network.inputs_mut()[0] = 1.0;
        let mut rng = Rng::seed_from_u64(1);
        network.update(4.0, Some(0.95), &mut rng);
        let p = 1.0 / (1.0 + (-0.4f64).exp());
        let mut trace = network.outputs()[0] - p;
        let mut weight = 0.0;
        for change in [-0.05, -0.05, -0.05, 0.97] {
            network.learn(0.1, 0.0, change);
            weight += 0.1 * change * trace;
            assert!((network.weights()[0] - weight).abs() < 1e-12);
            // No more signal, so the trace only fades.
            network.inputs_mut()[0] = 0.0;
            network.update(4.0, Some(0.95), &mut rng);
            trace *= 0.95;
        }
        assert!(weight != 0.0);
    }

    /// A bias learns exactly as the weight of a connection from an input that is always 1, or by
    /// the given share of that.
    #[test]
    fn a_bias_learns_like_a_weight_from_a_constant() {
        let genome = Genome {
            inputs: vec![InputGene { id: 0, sense: Sense::FoodHere }],
            neurons: vec![NeuronGene { id: 1, action: None, bias: 0.0, rate: 0.0 }],
            connections: vec![Connection(0, 1, 0.0)],
            learning_rate: 0.1,
            graded: false,
        };
        for bias_share in [1.0, 0.1] {
            let mut network = Network::new(&genome);
            network.inputs_mut()[0] = 1.0;
            let mut rng = Rng::seed_from_u64(1);
            for change in [-0.05, 0.97, -0.05, 0.3, -0.2] {
                network.update(4.0, Some(0.95), &mut rng);
                network.learn(0.1, bias_share, change);
                assert!((network.biases()[0] - bias_share * network.weights()[0]).abs() < 1e-12);
            }
            assert!(network.biases()[0] != 0.0);
        }
    }

    /// Neurons with only a bias, after one update.
    fn graded(neurons: &[(Option<Action>, f64)]) -> Network {
        let neurons = (0..).zip(neurons);
        let genome = Genome {
            inputs: vec![],
            neurons: neurons
                .map(|(id, &(action, bias))| NeuronGene { id, action, bias, rate: 0.0 })
                .collect(),
            connections: vec![],
            learning_rate: 0.0,
            graded: true,
        };
        let mut network = Network::new(&genome);
        network.update(4.0, None, &mut Rng::seed_from_u64(1));
        network
    }

    #[test]
    fn graded_neurons_pass_on_their_chance_of_firing() {
        let genome = Genome {
            inputs: vec![InputGene { id: 0, sense: Sense::Smell }],
            neurons: [1, 2].map(|id| NeuronGene { id, action: None, bias: 0.0, rate: 0.0 }).to_vec(),
            connections: vec![Connection(0, 1, 1.0), Connection(1, 2, 0.5)],
            learning_rate: 0.0,
            graded: true,
        };
        let mut network = Network::new(&genome);
        let mut rng = Rng::seed_from_u64(1);
        let sigmoid = |x: f64| 1.0 / (1.0 + (-4.0 * x).exp());
        network.inputs_mut()[0] = 0.3;
        network.update(4.0, None, &mut rng);
        assert_eq!(network.outputs(), [sigmoid(0.3), 0.5]);
        network.update(4.0, None, &mut rng);
        assert_eq!(network.outputs(), [sigmoid(0.3), sigmoid(0.5 * sigmoid(0.3))]);
    }

    /// The example in `SPEC.md`, then neurons that add up, a neuron for waiting, and huge drives.
    #[test]
    fn graded_actions_are_drawn_by_softmax() {
        let (eat, go, wait) = (Some(Action::Eat), Some(Action::MoveForward), Some(Action::Wait));
        let check = |neurons: &[(Option<Action>, f64)], group, action, expected: f64| {
            let mut network = graded(neurons);
            let mut rng = Rng::seed_from_u64(2);
            let count = (0..20_000).filter(|_| network.choose(group, None, &mut rng) == action).count();
            let share = count as f64 / 20_000.0;
            assert!((share - expected).abs() < 0.015, "{neurons:?}: {share}, not {expected}");
        };
        let example = [(eat, 0.5), (go, 0.25), (None, 3.0)];
        check(&example, Group::Body, eat, 0.665);
        check(&example, Group::Body, go, 0.245);
        check(&example, Group::Body, wait, 0.090);
        check(&[(eat, 0.25), (eat, 0.25), (go, 0.25)], Group::Body, eat, 0.665);
        check(&[(eat, 0.25), (wait, 0.5)], Group::Body, wait, 0.731);
        check(&[(eat, 1e6), (go, -1e6)], Group::Body, eat, 1.0);
        check(&[(eat, -1e6)], Group::Body, wait, 1.0);
        // Signaling is alone in its group, so its chance is the sigmoid.
        let signal = Some(Action::Signal);
        check(&[(eat, 5.0), (signal, 0.25)], Group::Voice, signal, 0.731);
        check(&[(eat, 5.0), (signal, 0.25)], Group::Voice, None, 0.269);
    }

    /// The example in `SPEC.md`: a creature on food eats, and moving had the other chance. Hidden neurons
    /// don't learn.
    #[test]
    fn graded_neurons_learn_from_the_action_taken() {
        let neuron = |id, action, bias| NeuronGene { id, action, bias, rate: 0.0 };
        let genome = Genome {
            inputs: vec![InputGene { id: 0, sense: Sense::FoodHere }],
            neurons: vec![
                neuron(1, Some(Action::Eat), 0.5),
                neuron(2, Some(Action::MoveForward), 0.25),
                neuron(3, None, 0.0),
            ],
            connections: vec![Connection(0, 1, 0.0), Connection(0, 2, 0.0), Connection(0, 3, 0.0)],
            learning_rate: 1.0,
            graded: true,
        };
        let near = |a: f64, b: f64| assert!((a - b).abs() < 1e-3, "{a} is not near {b}");
        let mut seen = 0;
        for seed in 0..20 {
            let mut network = Network::new(&genome);
            let mut rng = Rng::seed_from_u64(seed);
            network.inputs_mut()[0] = 1.0;
            network.update(4.0, Some(0.95), &mut rng);
            let picked = network.choose(Group::Body, Some(0.95), &mut rng);
            network.learn(1.0, 0.01, 0.247);
            let took = |action| f64::from(u8::from(picked == Some(action)));
            let weights = network.weights();
            near(weights[0], 0.247 * (took(Action::Eat) - 0.665));
            near(weights[1], 0.247 * (took(Action::MoveForward) - 0.245));
            assert_eq!(weights[2], 0.0);
            near(network.biases()[0] - 0.5, 0.01 * weights[0]);
            seen += usize::from(picked == Some(Action::Eat));

            // A tick without a signal only fades the trace.
            network.inputs_mut()[0] = 0.0;
            network.update(4.0, Some(0.95), &mut rng);
            network.choose(Group::Body, Some(0.95), &mut rng);
            network.learn(1.0, 0.01, 0.247);
            near(network.weights()[0], 1.95 * weights[0]);
        }
        assert!((1..20).contains(&seen));
    }
}
