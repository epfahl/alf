//! Every tunable number, grouped by topic. Defaults are the values in `SPEC.md`.
//!
//! Each struct has its default and its own checks beside it. `Config::validate` runs all of them.

mod body;
mod network;
mod world;

pub use body::{AttackConfig, EnergyConfig, FatigueConfig, LifespanConfig, SignalConfig, SplittingConfig};
pub use network::{LearningConfig, MutationConfig, NetworkConfig};
pub use world::{
    FertilityConfig, FoodBConfig, PatchConfig, SmellConfig, TradeConfig, WearConfig, WorldConfig,
};

use crate::Action;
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
    /// Creatures that smell only when they choose to. Off by default, so that they always smell.
    pub signal: Option<SignalConfig>,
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
            signal: None,
        }
    }
}

impl Config {
    /// The first rule that a value breaks, if any.
    pub fn validate(&self) -> Result<(), String> {
        self.world.check()?;
        self.network.check()?;
        self.mutation.check()?;
        self.energy.check()?;
        self.splitting.check()?;
        self.fatigue.as_ref().map_or(Ok(()), |f| f.check(self))?;
        self.learning.as_ref().map_or(Ok(()), LearningConfig::check)?;
        self.lifespan.as_ref().map_or(Ok(()), LifespanConfig::check)?;
        self.attack.as_ref().map_or(Ok(()), AttackConfig::check)?;
        self.signal.as_ref().map_or(Ok(()), SignalConfig::check)?;
        require(
            self.learning.is_none() || !self.network.graded,
            "learning doesn't work with network.graded yet, so turn one of them off",
        )?;
        require(
            self.signal.is_some() || !self.network.outputs.contains(&Action::Signal),
            "network.outputs has a signal, which needs signal to be on",
        )
    }
}

fn require(holds: bool, rule: &str) -> Result<(), String> {
    if holds { Ok(()) } else { Err(rule.to_string()) }
}

fn is_chance(p: f64) -> bool {
    (0.0..=1.0).contains(&p)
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

#[cfg(test)]
mod tests {
    use super::*;

    /// One broken value from each part, and a word from the rule it breaks.
    #[test]
    fn broken_values_are_refused() {
        let broken = [
            (r#"{"world": {"width": 1}}"#, "2 x 2"),
            (r#"{"world": {"food_b": {"growth": 2}}}"#, "food_b.growth"),
            (r#"{"world": {"fertility": {"log_sd": -1}}}"#, "log_sd"),
            (r#"{"world": {"wear": {"recovery_ticks": 0}}}"#, "recovery_ticks"),
            (r#"{"world": {"smell": {"half": 0}}}"#, "smell.half"),
            (r#"{"network": {"slowest_rate": 0}}"#, "slowest_rate"),
            (r#"{"mutation": {"weight_sd": -0.1}}"#, "mutation"),
            (r#"{"energy": {"start": 0}}"#, "energy.start"),
            (r#"{"splitting": {"never_at": 200}}"#, "splitting.always_at"),
            (r#"{"fatigue": {"max": 0.5}}"#, "fatigue.max"),
            (r#"{"learning": {"keep": 1.5}}"#, "learning.keep"),
            (r#"{"learning": {}, "network": {"graded": true}}"#, "network.graded"),
            (r#"{"lifespan": {"shape": 0}}"#, "lifespan"),
            (r#"{"attack": {"softness": 0}}"#, "attack.softness"),
        ];
        for (json, word) in broken {
            let config: Config = serde_json::from_str(json).unwrap();
            let rule = config.validate().expect_err(json);
            assert!(rule.contains(word), "{json}: {rule}");
        }
        Config::default().validate().unwrap();
    }
}
