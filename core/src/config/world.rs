//! The ground, its food, and smell.

use super::{is_chance, require};
use serde::{Deserialize, Serialize};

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
    /// Spots that fill with food now and then. `None` leaves them out.
    pub patches: Option<PatchConfig>,
    /// How the smell of food spreads. It matters only to creatures with the sense of smell.
    pub smell: SmellConfig,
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
            patches: None,
            smell: SmellConfig::default(),
        }
    }
}

impl WorldConfig {
    pub(super) fn check(&self) -> Result<(), String> {
        require(self.width >= 2 && self.height >= 2, "the world must be at least 2 x 2")?;
        require(self.starting_creatures <= self.width * self.height, "more starting creatures than squares")?;
        require(self.starting_food.is_none_or(is_chance), "world.starting_food must be 0 to 1")?;
        require(is_chance(self.food_growth), "world.food_growth must be 0 to 1")?;
        require(is_chance(self.food_decay), "world.food_decay must be 0 to 1")?;
        if let Some(b) = &self.food_b {
            require(is_chance(b.growth), "food_b.growth must be 0 to 1")?;
            require(
                b.trade.as_ref().is_none_or(|t| t.correlation_length > 0.0),
                "food_b.trade.correlation_length must be above 0",
            )?;
        }
        if let Some(f) = &self.fertility {
            require(f.correlation_length > 0.0, "fertility.correlation_length must be above 0")?;
            require(f.log_sd >= 0.0, "fertility.log_sd must not be negative")?;
        }
        if let Some(w) = &self.wear {
            require(is_chance(w.per_meal), "wear.per_meal must be 0 to 1")?;
            require(w.recovery_ticks > 0.0, "wear.recovery_ticks must be above 0")?;
        }
        if let Some(p) = &self.patches {
            require(
                (1..=self.width.min(self.height)).contains(&p.size),
                "patches.size must be at least 1 and fit in the world",
            )?;
            require(p.interval >= 1.0, "patches.interval must be at least 1")?;
        }
        require(self.smell.range >= 0.0, "smell.range must not be negative")?;
        require(
            self.smell.half > 0.0 && self.smell.creature_half > 0.0,
            "smell.half and smell.creature_half must be above 0",
        )
    }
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

impl Default for FoodBConfig {
    fn default() -> Self {
        Self { energy: -10.0, growth: 0.006, trade: None }
    }
}

/// The regions in which the two kinds of food trade energies: where a random field, drawn anew
/// for each world, is above its median.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct TradeConfig {
    /// As in `FertilityConfig`. Along a straight line, borders are about 3 times this far apart.
    pub correlation_length: f64,
}

impl Default for TradeConfig {
    fn default() -> Self {
        Self { correlation_length: 16.0 }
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

impl Default for FertilityConfig {
    fn default() -> Self {
        Self { correlation_length: 12.0, log_sd: 2.0 }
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

/// Now and then, every free square in a block at a random place gains a piece of food of the first
/// kind. This comes on top of ordinary growth, and doesn't depend on how fertile or worn the ground
/// is.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PatchConfig {
    /// Squares along each side of the block.
    pub size: usize,
    /// Average number of ticks from one patch to the next. The chance is the same on every tick.
    pub interval: f64,
}

impl Default for PatchConfig {
    fn default() -> Self {
        Self { size: 10, interval: 25.0 }
    }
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

impl Default for SmellConfig {
    fn default() -> Self {
        Self { range: 10.0, half: 4.0, creature_half: 1.0 }
    }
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
