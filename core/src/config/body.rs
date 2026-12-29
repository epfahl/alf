//! What a creature spends and gains, and how it splits and dies.

use super::{Config, is_chance, require};
use crate::{Action, Group};
use serde::{Deserialize, Serialize};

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

impl EnergyConfig {
    pub(super) fn check(&self) -> Result<(), String> {
        require(self.start > 0.0, "energy.start must be above 0")?;
        require(self.input_scale > 0.0, "energy.input_scale must be above 0")
    }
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

impl Default for SplittingConfig {
    fn default() -> Self {
        Self { never_at: 80.0, always_at: 120.0, cost: 10.0 }
    }
}

impl SplittingConfig {
    /// Chance per tick that a creature with room splits.
    pub fn chance(&self, energy: f64) -> f64 {
        ((energy - self.never_at) / (self.always_at - self.never_at)).clamp(0.0, 1.0)
    }

    pub(super) fn check(&self) -> Result<(), String> {
        require(self.always_at > self.never_at, "splitting.always_at must be above splitting.never_at")?;
        require(self.never_at >= self.cost, "splitting.never_at must cover splitting.cost")
    }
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

impl Default for FatigueConfig {
    fn default() -> Self {
        Self { max: 10.0, rest_recovery: 2.0, exhausted_recovery: 1.0 }
    }
}

impl FatigueConfig {
    pub(super) fn check(&self, config: &Config) -> Result<(), String> {
        let costs = Action::all().filter(|a| a.group() == Group::Body).map(|a| a.cost(config));
        let dearest = costs.chain(config.signal.as_ref().map(|s| s.fatigue)).fold(0.0, f64::max);
        require(self.max >= dearest && self.max > 0.0, "fatigue.max must cover every action")?;
        require(
            self.rest_recovery > 0.0 && self.exhausted_recovery > 0.0,
            "both recoveries from fatigue must be above 0",
        )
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

impl Default for LifespanConfig {
    fn default() -> Self {
        Self { scale: 1000.0, shape: 3.0 }
    }
}

impl LifespanConfig {
    /// Chance that a creature alive at the end of the last tick dies on the tick that
    /// brings it to this age.
    pub fn chance_of_death(&self, age: u64) -> f64 {
        let hazard = |age: u64| (age as f64 / self.scale).powf(self.shape);
        1.0 - (hazard(age.saturating_sub(1)) - hazard(age)).exp()
    }

    pub(super) fn check(&self) -> Result<(), String> {
        require(self.scale > 0.0 && self.shape > 0.0, "lifespan.scale and lifespan.shape must be above 0")
    }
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

impl Default for AttackConfig {
    fn default() -> Self {
        Self { cost: 5.0, gain: 2.0 / 3.0, advantage: 50.0, softness: 15.0 }
    }
}

impl AttackConfig {
    /// Chance that an attack succeeds, given the energy of both. This is the Elo formula for the
    /// chance to win a game, with energy as the rating and a handicap for the attacker.
    pub fn chance(&self, attacker: f64, victim: f64) -> f64 {
        1.0 / (1.0 + (-(attacker - victim - self.advantage) / self.softness).exp())
    }

    pub(super) fn check(&self) -> Result<(), String> {
        require(self.cost >= 0.0, "attack.cost must not be negative")?;
        require(is_chance(self.gain), "attack.gain must be 0 to 1")?;
        require(self.softness > 0.0, "attack.softness must be above 0")
    }
}

/// Creatures choose when to smell. A creature with an output neuron for `Action::Signal` gives off its
/// smell on each tick in which that neuron fires, and has none on other ticks. Others sense it with
/// `Sense::CreatureSmell` on the next tick. Signaling doesn't keep a creature from acting.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SignalConfig {
    /// Energy per tick of signaling, on top of the cost of the other action.
    pub cost: f64,
    /// Fatigue per tick of signaling, on top of that of the other action.
    pub fatigue: f64,
}

impl Default for SignalConfig {
    fn default() -> Self {
        Self { cost: 0.1, fatigue: 0.0 }
    }
}

impl SignalConfig {
    pub(super) fn check(&self) -> Result<(), String> {
        require(
            self.cost >= 0.0 && self.fatigue >= 0.0,
            "signal.cost and signal.fatigue must not be negative",
        )
    }
}
