//! Networks: how they start, mutate, and learn.

use super::{is_chance, require};
use crate::{Action, Sense};
use serde::{Deserialize, Serialize};

/// How a neuron's output follows from `x`, its total and bias, less what it is used to. How likely an
/// action is depends on `x` itself, so this changes only what neurons pass on to each other.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Activation {
    /// `1 / (1 + exp(-steepness * x))`, from 0 to 1. At `x` = 0 it is 0.5.
    #[default]
    Sigmoid,
    /// A rectified linear unit: `max(0, x)`, but at most `network.relu_cap`.
    Relu,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct NetworkConfig {
    /// Inputs of a starting genome. Repeats are allowed.
    pub inputs: Vec<Sense>,
    /// Actions of a starting genome's output neurons. Repeats are allowed.
    pub outputs: Vec<Action>,
    /// Neurons of a starting genome that have no action.
    pub hidden: usize,
    /// Average number of incoming connections per neuron in a random genome.
    pub mean_incoming: f64,
    /// Standard deviation of biases in a random genome.
    pub bias_sd: f64,
    /// Standard deviation of weights in a random genome. A connection that a mutation adds later is
    /// drawn with a standard deviation of 1.
    pub weight_sd: f64,
    /// The kind of output of every neuron in a random genome. Inherited, and never mutates.
    pub activation: Activation,
    /// The most that a ReLU can output, so that a loop of connections can't grow without end.
    pub relu_cap: f64,
    /// The 4 in a sigmoid neuron's output, `1 / (1 + exp(-4 * (total + b)))`, and in the chance of an action,
    /// which is in proportion to `exp(4 * (total + b))`.
    pub steepness: f64,
    /// Chance that a neuron adapts, whenever its rate is drawn. At 0 none do.
    pub adapting: f64,
    /// Rates of adapting neurons are drawn between this and 1, evenly on a log scale.
    pub slowest_rate: f64,
}

impl Default for NetworkConfig {
    fn default() -> Self {
        Self {
            inputs: vec![Sense::FoodHere, Sense::Energy, Sense::Fatigue, Sense::Smell],
            outputs: vec![Action::TurnLeft, Action::TurnRight, Action::MoveForward, Action::Eat],
            hidden: 6,
            mean_incoming: 3.0,
            bias_sd: 0.5,
            weight_sd: 0.5,
            activation: Activation::default(),
            relu_cap: 10.0,
            steepness: 4.0,
            adapting: 0.0,
            slowest_rate: 0.02,
        }
    }
}

impl NetworkConfig {
    /// Chance that a possible connection exists when it is drawn.
    pub fn connection_chance(&self, possible_senders: usize) -> f64 {
        (self.mean_incoming / possible_senders as f64).min(1.0)
    }

    pub(super) fn check(&self) -> Result<(), String> {
        require(self.mean_incoming >= 0.0, "network.mean_incoming must not be negative")?;
        require(self.bias_sd >= 0.0, "network.bias_sd must not be negative")?;
        require(self.weight_sd >= 0.0, "network.weight_sd must not be negative")?;
        require(self.relu_cap > 0.0, "network.relu_cap must be above 0")?;
        require(is_chance(self.adapting), "network.adapting must be 0 to 1")?;
        require(
            self.slowest_rate > 0.0 && self.slowest_rate <= 1.0,
            "network.slowest_rate must be above 0 and at most 1",
        )
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct MutationConfig {
    /// Chance that each possible connection is redrawn.
    pub connection_redraw: f64,
    /// Standard deviation of the noise added to each bias.
    pub bias_sd: f64,
    /// Standard deviation of the noise added to each weight.
    pub weight_sd: f64,
    /// Chance that each neuron's rate of adapting is redrawn. Has no effect unless
    /// `network.adapting` is above 0.
    pub rate_redraw: f64,
    /// Standard deviation of the noise added to the learning rate, which can't go below 0.
    pub learning_rate_sd: f64,
}

impl Default for MutationConfig {
    fn default() -> Self {
        Self {
            connection_redraw: 0.01,
            bias_sd: 0.1,
            weight_sd: 0.1,
            rate_redraw: 0.02,
            learning_rate_sd: 0.0,
        }
    }
}

impl MutationConfig {
    pub(super) fn check(&self) -> Result<(), String> {
        require(is_chance(self.connection_redraw), "mutation.connection_redraw must be 0 to 1")?;
        require(is_chance(self.rate_redraw), "mutation.rate_redraw must be 0 to 1")?;
        require(
            self.bias_sd >= 0.0 && self.weight_sd >= 0.0 && self.learning_rate_sd >= 0.0,
            "standard deviations of mutation must not be negative",
        )
    }
}

/// Learning from the creature's own energy. Each connection to an output neuron has a trace of whether
/// the neuron's action was recently picked more or less often than expected while the sender was
/// sending. After every tick:
///
/// - `trace = keep * trace + (picked - chance) * signal`
/// - `weight = weight + rate * energy change * trace`
///
/// `picked` is 1 or 0, and `chance` is the chance that the action had. Hidden neurons take no action, so
/// they don't learn.
///
/// The energy change is `ln(energy after / energy before)`, so that a meal means more to a hungry
/// creature.
///
/// The halving of energy at a split doesn't count.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct LearningConfig {
    /// The rate of the starting creatures. Offspring inherit it.
    pub rate: f64,
    /// The share of a trace that is left after a tick.
    pub keep: f64,
    /// Offspring start with the weights learned so far, instead of the ones their parent was
    /// born with.
    pub pass_on: bool,
    /// How fast biases learn, compared with weights, as if each were the weight of a connection that
    /// always carries 1. A bias takes part in every tick, so at the same rate it drifts until its
    /// action is always picked, or never. At 0 biases don't learn.
    pub bias_share: f64,
}

impl Default for LearningConfig {
    fn default() -> Self {
        Self { rate: 1.0, keep: 0.95, pass_on: false, bias_share: 0.01 }
    }
}

impl LearningConfig {
    pub(super) fn check(&self) -> Result<(), String> {
        require(self.rate >= 0.0, "learning.rate must not be negative")?;
        require(is_chance(self.keep), "learning.keep must be 0 to 1")?;
        require(self.bias_share >= 0.0, "learning.bias_share must not be negative")
    }
}
