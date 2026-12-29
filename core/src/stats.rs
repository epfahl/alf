//! What is recorded each tick.

use crate::{ACTION_COUNT, Action, Group};
use serde::{Serialize, Serializer};

/// Why a creature's energy changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cause {
    /// Energy given to the starting creatures.
    Start,
    /// The cost of being alive for a tick.
    Tick,
    Wait,
    Turn,
    Eat,
    Move,
    Signal,
    Food,
    FoodB,
    /// The cost of attacking, on top of the cost of trying to eat.
    Attack,
    /// Gained from an eaten creature.
    Prey,
    /// Everything an eaten creature had.
    Eaten,
    Split,
    /// Passing from a splitting creature to its two successors. Sums to zero.
    Inherit,
    /// Writes off what a creature had when it died: at or below 0 if it starved.
    Death,
}

const CAUSES: [(Cause, &str); 15] = [
    (Cause::Start, "start"),
    (Cause::Tick, "tick"),
    (Cause::Wait, "wait"),
    (Cause::Turn, "turn"),
    (Cause::Eat, "eat"),
    (Cause::Move, "move"),
    (Cause::Signal, "signal"),
    (Cause::Food, "food"),
    (Cause::FoodB, "food_b"),
    (Cause::Attack, "attack"),
    (Cause::Prey, "prey"),
    (Cause::Eaten, "eaten"),
    (Cause::Split, "split"),
    (Cause::Inherit, "inherit"),
    (Cause::Death, "death"),
];

/// Energy changes added up by cause.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ByCause([f64; CAUSES.len()]);

impl ByCause {
    pub fn get(&self, cause: Cause) -> f64 {
        self.0[cause as usize]
    }

    pub fn total(&self) -> f64 {
        self.0.iter().sum()
    }

    pub(crate) fn add(&mut self, cause: Cause, amount: f64) {
        self.0[cause as usize] += amount;
    }
}

impl Serialize for ByCause {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_map(CAUSES.iter().map(|&(cause, name)| (name, self.get(cause))))
    }
}

/// How many times each action was taken.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ByAction([u64; ACTION_COUNT]);

impl ByAction {
    pub fn get(&self, action: Action) -> u64 {
        self.0[action as usize]
    }

    /// How many times a creature acted. Signals are left out: they come on top of another action,
    /// and every creature takes exactly one of the others in each tick, even if only to wait.
    pub fn total(&self) -> u64 {
        Action::all().filter(|a| a.group() == Group::Body).map(|a| self.get(a)).sum()
    }

    /// How often this action was taken, as a share of `total`, or `None` if that is 0.
    pub fn share(&self, action: Action) -> Option<f64> {
        let total = self.total();
        (total > 0).then(|| self.get(action) as f64 / total as f64)
    }

    pub(crate) fn add(&mut self, action: Action) {
        self.0[action as usize] += 1;
    }

    fn merge(&mut self, other: &Self) {
        self.0.iter_mut().zip(other.0).for_each(|(a, b)| *a += b);
    }
}

impl Serialize for ByAction {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_map(Action::all().map(|a| (a.name(), self.get(a))))
    }
}

/// Action counts, split by whether there was food on or ahead of the creature
/// when it chose. Each action is counted once under "here" and once under "ahead". Only
/// "here" tells the second kind of food apart. "Ahead" ignores it.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct SensedActions {
    pub food_here: ByAction,
    pub food_b_here: ByAction,
    pub no_food_here: ByAction,
    /// On food of either kind that costs energy to eat. Also counted under its kind.
    pub toxic_here: ByAction,
    pub food_ahead: ByAction,
    pub no_food_ahead: ByAction,
    /// With no food here and a creature ahead, so that eating would be an attack if attacks are on.
    /// Also counted under `no_food_here`.
    pub creature_ahead: ByAction,
    /// The part of `creature_ahead` in which both came from the same split.
    pub sibling_ahead: ByAction,
}

impl SensedActions {
    pub fn merge(&mut self, other: &Self) {
        self.food_here.merge(&other.food_here);
        self.food_b_here.merge(&other.food_b_here);
        self.no_food_here.merge(&other.no_food_here);
        self.toxic_here.merge(&other.toxic_here);
        self.food_ahead.merge(&other.food_ahead);
        self.no_food_ahead.merge(&other.no_food_ahead);
        self.creature_ahead.merge(&other.creature_ahead);
        self.sibling_ahead.merge(&other.sibling_ahead);
    }
}

/// One tick. Counts of creatures and food are taken at the end of it.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct TickStats {
    pub tick: u64,
    pub creatures: usize,
    pub food: usize,
    /// Pieces of the second kind.
    pub food_b: usize,
    /// New creatures: two for every split.
    pub births: usize,
    pub splits: usize,
    /// Creatures that starved, died of age, or were eaten. A creature that splits is not counted.
    pub deaths: usize,
    /// The deaths that were from age.
    pub deaths_of_age: usize,
    pub attacks: usize,
    /// Creatures eaten, which is the number of attacks that succeeded.
    pub eaten: usize,
    /// Energy held by all creatures.
    pub energy: f64,
    pub energy_changes: ByCause,
    /// The actions creatures chose, including any they were too tired to carry out.
    pub actions: SensedActions,
    /// The chosen actions that failed because the creature was too tired.
    pub too_tired: ByAction,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_matches_variants() {
        for (i, row) in CAUSES.iter().enumerate() {
            assert_eq!(row.0 as usize, i);
        }
    }
}
