//! Every tunable number. Defaults are the values in `SPEC.md`.

use crate::{Action, Sense};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub world: WorldConfig,
    pub network: NetworkConfig,
    pub energy: EnergyConfig,
    pub splitting: SplittingConfig,
    pub mutation: MutationConfig,
    /// On by default. In JSON, `"fatigue": null` turns it off.
    pub fatigue: Option<FatigueConfig>,
    /// Weights that change during life. Off by default.
    pub learning: Option<LearningConfig>,
    /// Death from old age. On by default. With `"lifespan": null` in JSON, creatures only
    /// die by starving.
    pub lifespan: Option<LifespanConfig>,
    /// Creatures that eat each other. Off by default.
    pub attack: Option<AttackConfig>,
}

/// Everything needed to repeat a run.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RunFile {
    pub seed: u64,
    pub ticks: u64,
    /// The code that ran it, if known.
    pub commit: Option<String>,
    /// True if the code differed from that commit, so the run may not be repeatable.
    pub uncommitted_changes: bool,
    pub config: Config,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct WorldConfig {
    pub width: usize,
    pub height: usize,
    pub starting_creatures: usize,
    /// Chance that a square has food at the start. If `None` (`null` in JSON), each square
    /// starts at the level its own growth and decay lead to when nobody eats, so fertile
    /// ground starts full and barren ground nearly empty.
    pub starting_food: Option<f64>,
    /// Chance per tick that a square without food gains some, averaged over the squares.
    pub food_growth: f64,
    /// Chance per tick that a piece of food disappears. At 0, food stays until it is eaten.
    pub food_decay: f64,
    /// A second kind of food. `None` leaves it out.
    pub food_b: Option<FoodBConfig>,
    /// Makes growth differ from place to place. In JSON, `"fertility": null` makes it the
    /// same everywhere.
    pub fertility: Option<FertilityConfig>,
    /// Makes ground less fertile where food is eaten. In JSON, `"wear": null` turns it off.
    pub wear: Option<WearConfig>,
    /// How the smell of food spreads. It matters only to creatures with the sense of smell.
    pub smell: SmellConfig,
}

/// A second kind of food, which creatures can tell from the first by sight and smell. It has
/// fertile ground of its own, drawn separately, but decays, smells, and wears the ground like the
/// first. A square holds one piece of either kind.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct FoodBConfig {
    /// Energy gained by eating a piece. Below 0 it is toxic.
    pub energy: f64,
    /// Chance per tick that a square without food gains some, averaged over the squares.
    pub growth: f64,
    /// Regions in which the two kinds trade energies: A gives what B gives elsewhere, and B what A
    /// gives. They cover half of the squares. `None` makes each kind worth the same everywhere.
    pub trade: Option<TradeConfig>,
}

/// The regions in which the two kinds of food trade energies: where a random field, drawn anew
/// for each world, is above its median.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct TradeConfig {
    /// As in `FertilityConfig`. Along a straight line, borders are about 3 times this far apart.
    pub correlation_length: f64,
}

/// Each piece of food adds `1 / (1 + r^2)` to the smell at distance `r`. Creatures smell in the
/// same way, separately from food.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SmellConfig {
    /// Food farther away than this, in squares, can't be smelled.
    pub range: f64,
    /// The smell of food that is sensed as 0.5.
    pub half: f64,
    /// The smell of other creatures that is sensed as 0.5.
    pub creature_half: f64,
}

impl SmellConfig {
    /// What a creature senses: 0 for no smell, leveling off towards 1.
    pub fn sensed(&self, smell: f64) -> f64 {
        smell / (smell + self.half)
    }

    /// The same for the smell of other creatures.
    pub fn sensed_creatures(&self, smell: f64) -> f64 {
        smell / (smell + self.creature_half)
    }
}

impl Default for SmellConfig {
    fn default() -> Self {
        Self { range: 10.0, half: 4.0, creature_half: 1.0 }
    }
}

/// Ground that wears out. Each square has a condition from 0 to 1, starting at 1, that
/// multiplies its growth rate.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct WearConfig {
    /// The share of its condition that a square loses each time food is eaten there.
    pub per_meal: f64,
    /// Ticks for a square left alone to regain 63% of what it has lost.
    pub recovery_ticks: f64,
}

impl Default for WearConfig {
    fn default() -> Self {
        Self { per_meal: 0.05, recovery_ticks: 3000.0 }
    }
}

/// Fertile and barren ground. The logarithm of the growth rate is a random Gaussian
/// field, drawn anew for each world.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct FertilityConfig {
    /// How quickly the field changes with distance, in squares. Two squares `r` apart have
    /// correlation `exp(-r^2 / (2 * correlation_length^2))`.
    pub correlation_length: f64,
    /// Standard deviation of the field. At 1, a square one standard deviation above the
    /// middle grows food 2.7 times as fast as the middle.
    pub log_sd: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct NetworkConfig {
    /// Inputs of a starting genome. Repeats are allowed.
    pub inputs: Vec<Sense>,
    /// Actions of a starting genome's output neurons. Repeats are allowed.
    pub outputs: Vec<Action>,
    pub hidden: usize,
    /// Weights are drawn from a normal distribution with standard deviation 1, instead of
    /// being -1 or 1.
    pub real_weights: bool,
    /// Average number of incoming connections per neuron in a random genome.
    pub mean_incoming: f64,
    /// Chance that a connection from an input to a hidden neuron exists when it is drawn, at
    /// the start or by mutation. `None` treats it like any other connection.
    pub input_to_hidden: Option<f64>,
    /// Standard deviation of biases in a random genome.
    pub bias_sd: f64,
    /// The 4 in `p = 1 / (1 + exp(-4 * (total + b)))`.
    pub steepness: f64,
    /// Chance that a neuron adapts, whenever its rate is drawn. At 0 none do.
    pub adapting: f64,
    /// Rates of adapting neurons are drawn between this and 1, evenly on a log scale.
    pub slowest_rate: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct EnergyConfig {
    pub start: f64,
    pub food: f64,
    /// Charged every tick, on top of the cost of the action.
    pub tick_cost: f64,
    pub wait_cost: f64,
    pub turn_cost: f64,
    pub eat_cost: f64,
    pub move_cost: f64,
    /// The energy input is energy divided by this.
    pub input_scale: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SplittingConfig {
    /// At or below this energy a creature never splits.
    pub never_at: f64,
    /// At or above this energy a creature with room always splits.
    pub always_at: f64,
    pub cost: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct MutationConfig {
    /// Chance that each possible connection is redrawn.
    pub connection_redraw: f64,
    /// Standard deviation of the noise added to each bias.
    pub bias_sd: f64,
    /// Standard deviation of the noise added to each weight. Has no effect unless
    /// `network.real_weights` is on.
    pub weight_sd: f64,
    /// Chance that each neuron's rate of adapting is redrawn. Has no effect unless
    /// `network.adapting` is above 0.
    pub rate_redraw: f64,
    /// Standard deviation of the noise added to the learning rate, which can't go below 0.
    pub learning_rate_sd: f64,
    /// Average number of weights and biases, together, that change at a split, picked at random.
    /// `None` changes all of them.
    pub values_changed: Option<f64>,
    /// Now and then, a much bigger change. `None` turns this off.
    pub large: Option<LargeMutationConfig>,
}

/// Learning from the creature's own energy. Each connection has a trace of whether its
/// receiver recently fired more or less than expected while the sender was sending. After
/// every tick:
///
/// - `trace = keep * trace + (fired - p) * signal`
/// - `weight = weight + rate * energy change * trace`
///
/// The halving of energy at a split doesn't count.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct LearningConfig {
    /// The rate of the starting creatures. Offspring inherit it.
    pub rate: f64,
    /// The share of a trace that is left after a tick.
    pub keep: f64,
    pub energy_change: EnergyChange,
    /// Learn from how the energy change differs from its running average over about this many
    /// ticks. `None` uses the energy change itself.
    pub average_ticks: Option<f64>,
    /// Offspring start with the weights learned so far, instead of the ones their parent was
    /// born with.
    pub pass_on: bool,
    /// Biases learn too, as if each were the weight of a connection that always carries 1.
    pub biases: bool,
    /// How fast biases learn, compared with weights. A bias takes part in every tick, so at the
    /// same rate it drifts until its neuron always fires, or never does.
    pub bias_share: f64,
    pub direction: LearningDirection,
}

/// Which way a weight change goes. The random ones are controls for experiments: each change is
/// as large as the learned one would be, but says nothing about what paid off.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LearningDirection {
    Learned,
    /// Each change to each connection is kept or reversed at random.
    RandomEachTick,
    /// At birth, half of the connections are picked at random. Their changes are reversed for life.
    RandomEachLife,
}

/// How the energy change is made a plain number.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EnergyChange {
    /// Divided by the energy in a piece of food.
    PerFood,
    /// `ln(energy after / energy before)`, so that a meal means more to a hungry creature.
    Relative,
}

/// Some offspring change much more than the rest. For them, these values replace the usual ones.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct LargeMutationConfig {
    /// Chance that an offspring is one of them.
    pub chance: f64,
    pub connection_redraw: f64,
    pub bias_sd: f64,
    pub weight_sd: f64,
}

/// A limit on how long a creature can keep acting. An action adds as much fatigue as it
/// costs in energy, and fails if that would take fatigue above `max`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct FatigueConfig {
    pub max: f64,
    /// Fatigue lost on each tick that a creature chooses to wait.
    pub rest_recovery: f64,
    /// Fatigue lost on each tick that it has to wait because it was too tired to act.
    pub exhausted_recovery: f64,
}

/// A creature that tries to eat on a square without food attacks the creature ahead of it, if there
/// is one. If the attack succeeds, the victim dies. Creatures aren't told who is a relative, or how
/// much energy the other has.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct AttackConfig {
    /// Energy an attack costs, whether or not it succeeds, on top of the cost of trying to eat. It
    /// doesn't add fatigue.
    pub cost: f64,
    /// The share of the victim's energy that the attacker gains. The rest is lost.
    pub gain: f64,
    /// How much more energy than the victim an attacker needs to succeed half of the time.
    pub advantage: f64,
    /// How gradually the chance of success rises with how much more energy the attacker has. The odds grow
    /// by a factor of 2.7 for each step of this size.
    pub softness: f64,
}

impl AttackConfig {
    /// Chance that an attack succeeds, given the energy of both. This is the Elo formula for the
    /// chance to win a game, with energy as the rating and a handicap for the attacker.
    pub fn chance(&self, attacker: f64, victim: f64) -> f64 {
        1.0 / (1.0 + (-(attacker - victim - self.advantage) / self.softness).exp())
    }
}

impl Default for AttackConfig {
    fn default() -> Self {
        Self { cost: 5.0, gain: 2.0 / 3.0, advantage: 50.0, softness: 15.0 }
    }
}

/// Weibull lifetimes: a creature that never starves or splits lives to at least age `a`
/// with probability `exp(-(a / scale)^shape)`. Age counts from the split that made it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct LifespanConfig {
    /// The age, in ticks, that 37% live to.
    pub scale: f64,
    /// At 1, the chance of dying is the same at every age. Above 1, it rises with age.
    pub shape: f64,
}

impl LifespanConfig {
    /// Chance that a creature alive at the end of the last tick dies on the tick that
    /// brings it to this age.
    pub fn chance_of_death(&self, age: u64) -> f64 {
        let hazard = |age: u64| (age as f64 / self.scale).powf(self.shape);
        1.0 - (hazard(age.saturating_sub(1)) - hazard(age)).exp()
    }
}

impl Default for LifespanConfig {
    fn default() -> Self {
        Self { scale: 1000.0, shape: 3.0 }
    }
}

impl Default for FatigueConfig {
    fn default() -> Self {
        Self { max: 10.0, rest_recovery: 2.0, exhausted_recovery: 1.0 }
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            world: WorldConfig::default(),
            network: NetworkConfig::default(),
            energy: EnergyConfig::default(),
            splitting: SplittingConfig::default(),
            mutation: MutationConfig::default(),
            fatigue: Some(FatigueConfig::default()),
            learning: None,
            lifespan: Some(LifespanConfig::default()),
            attack: None,
        }
    }
}

impl Default for WorldConfig {
    fn default() -> Self {
        Self {
            width: 100,
            height: 100,
            starting_creatures: 200,
            starting_food: None,
            food_growth: 0.006,
            food_decay: 0.001,
            food_b: None,
            fertility: Some(FertilityConfig::default()),
            wear: Some(WearConfig::default()),
            smell: SmellConfig::default(),
        }
    }
}

impl Default for FoodBConfig {
    fn default() -> Self {
        Self { energy: -10.0, growth: 0.006, trade: None }
    }
}

impl Default for TradeConfig {
    fn default() -> Self {
        Self { correlation_length: 16.0 }
    }
}

impl Default for FertilityConfig {
    fn default() -> Self {
        Self { correlation_length: 12.0, log_sd: 2.0 }
    }
}

impl Default for NetworkConfig {
    fn default() -> Self {
        Self {
            inputs: vec![Sense::FoodHere, Sense::Energy, Sense::Fatigue, Sense::Smell],
            outputs: vec![Action::TurnLeft, Action::TurnRight, Action::MoveForward, Action::Eat],
            hidden: 6,
            real_weights: true,
            mean_incoming: 3.0,
            input_to_hidden: None,
            bias_sd: 1.0,
            steepness: 4.0,
            adapting: 0.0,
            slowest_rate: 0.02,
        }
    }
}

impl Default for EnergyConfig {
    fn default() -> Self {
        Self {
            start: 50.0,
            food: 10.0,
            tick_cost: 0.5,
            wait_cost: 0.0,
            turn_cost: 0.5,
            eat_cost: 0.5,
            move_cost: 1.0,
            input_scale: 100.0,
        }
    }
}

impl Default for SplittingConfig {
    fn default() -> Self {
        Self { never_at: 80.0, always_at: 120.0, cost: 10.0 }
    }
}

impl Default for MutationConfig {
    fn default() -> Self {
        Self {
            connection_redraw: 0.01,
            bias_sd: 0.1,
            weight_sd: 0.1,
            rate_redraw: 0.02,
            learning_rate_sd: 0.0,
            values_changed: None,
            large: None,
        }
    }
}

impl Default for LearningConfig {
    fn default() -> Self {
        Self {
            rate: 1.0,
            keep: 0.95,
            energy_change: EnergyChange::Relative,
            average_ticks: None,
            pass_on: false,
            biases: true,
            bias_share: 0.01,
            direction: LearningDirection::Learned,
        }
    }
}

impl EnergyChange {
    /// `after` must be above 0 for `Relative`.
    pub fn measure(self, before: f64, after: f64, food: f64) -> f64 {
        match self {
            Self::PerFood => (after - before) / food,
            Self::Relative => (after / before).ln(),
        }
    }
}

impl Default for LargeMutationConfig {
    fn default() -> Self {
        Self { chance: 0.05, connection_redraw: 0.2, bias_sd: 0.5, weight_sd: 0.5 }
    }
}

impl NetworkConfig {
    /// Chance that a possible connection exists when it is drawn.
    pub fn connection_chance(&self, possible_senders: usize) -> f64 {
        (self.mean_incoming / possible_senders as f64).min(1.0)
    }
}

impl SplittingConfig {
    /// Chance per tick that a creature with room splits.
    pub fn chance(&self, energy: f64) -> f64 {
        ((energy - self.never_at) / (self.always_at - self.never_at)).clamp(0.0, 1.0)
    }
}

impl Config {
    pub fn validate(&self) -> Result<(), String> {
        let dearest = Action::all().map(|a| a.cost(&self.energy)).fold(0.0, f64::max);
        let is_chance = |p: f64| (0.0..=1.0).contains(&p);
        let rules = [
            (self.world.width >= 2 && self.world.height >= 2, "the world must be at least 2 x 2"),
            (
                self.world.starting_creatures <= self.world.width * self.world.height,
                "more starting creatures than squares",
            ),
            (self.world.starting_food.is_none_or(is_chance), "world.starting_food must be 0 to 1"),
            (is_chance(self.world.food_growth), "world.food_growth must be 0 to 1"),
            (is_chance(self.world.food_decay), "world.food_decay must be 0 to 1"),
            (self.world.food_b.as_ref().is_none_or(|b| is_chance(b.growth)), "food_b.growth must be 0 to 1"),
            (
                self.world
                    .food_b
                    .as_ref()
                    .and_then(|b| b.trade.as_ref())
                    .is_none_or(|t| t.correlation_length > 0.0),
                "food_b.trade.correlation_length must be above 0",
            ),
            (
                self.world.fertility.as_ref().is_none_or(|f| f.correlation_length > 0.0 && f.log_sd >= 0.0),
                "fertility.correlation_length must be above 0, and fertility.log_sd must not be negative",
            ),
            (
                self.world.wear.as_ref().is_none_or(|w| is_chance(w.per_meal) && w.recovery_ticks > 0.0),
                "wear.per_meal must be 0 to 1, and wear.recovery_ticks must be above 0",
            ),
            (
                self.world.smell.range >= 0.0
                    && self.world.smell.half > 0.0
                    && self.world.smell.creature_half > 0.0,
                "smell.range must not be negative, and smell.half and smell.creature_half must be above 0",
            ),
            (is_chance(self.mutation.connection_redraw), "mutation.connection_redraw must be 0 to 1"),
            (self.network.input_to_hidden.is_none_or(is_chance), "network.input_to_hidden must be 0 to 1"),
            (is_chance(self.network.adapting), "network.adapting must be 0 to 1"),
            (
                self.network.slowest_rate > 0.0 && self.network.slowest_rate <= 1.0,
                "network.slowest_rate must be above 0 and at most 1",
            ),
            (is_chance(self.mutation.rate_redraw), "mutation.rate_redraw must be 0 to 1"),
            (
                self.mutation.large.as_ref().is_none_or(|l| {
                    is_chance(l.chance)
                        && is_chance(l.connection_redraw)
                        && l.bias_sd >= 0.0
                        && l.weight_sd >= 0.0
                }),
                "mutation.large needs chances from 0 to 1, and standard deviations that are not negative",
            ),
            (self.network.mean_incoming >= 0.0, "network.mean_incoming must not be negative"),
            (
                self.network.bias_sd >= 0.0
                    && self.mutation.bias_sd >= 0.0
                    && self.mutation.weight_sd >= 0.0
                    && self.mutation.learning_rate_sd >= 0.0
                    && self.mutation.values_changed.is_none_or(|n| n >= 0.0),
                "standard deviations must not be negative",
            ),
            (self.energy.start > 0.0, "energy.start must be above 0"),
            (self.energy.input_scale > 0.0, "energy.input_scale must be above 0"),
            (
                self.splitting.always_at > self.splitting.never_at,
                "splitting.always_at must be above splitting.never_at",
            ),
            (self.splitting.never_at >= self.splitting.cost, "splitting.never_at must cover splitting.cost"),
            (
                self.fatigue.as_ref().is_none_or(|f| {
                    f.max >= dearest && f.max > 0.0 && f.rest_recovery > 0.0 && f.exhausted_recovery > 0.0
                }),
                "fatigue.max must cover every action, and both recoveries must be above 0",
            ),
            (
                self.learning.as_ref().is_none_or(|l| {
                    l.rate >= 0.0 && is_chance(l.keep) && l.average_ticks.is_none_or(|t| t >= 1.0)
                }),
                "learning.rate must not be negative, learning.keep must be 0 to 1, and \
                 learning.average_ticks must be at least 1",
            ),
            (
                self.lifespan.as_ref().is_none_or(|l| l.scale > 0.0 && l.shape > 0.0),
                "lifespan.scale and lifespan.shape must be above 0",
            ),
            (
                self.attack.as_ref().is_none_or(|a| a.cost >= 0.0 && is_chance(a.gain) && a.softness > 0.0),
                "attack.cost must not be negative, attack.gain must be 0 to 1, and attack.softness must \
                 be above 0",
            ),
        ];
        match rules.iter().find(|(ok, _)| !ok) {
            Some((_, message)) => Err(message.to_string()),
            None => Ok(()),
        }
    }
}
