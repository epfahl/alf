//! The table of actions: what each one does and what it costs.

use crate::{Cause, EnergyConfig, World};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    Wait,
    TurnLeft,
    TurnRight,
    MoveForward,
    Eat,
}

pub const ACTION_COUNT: usize = 5;

struct Row {
    action: Action,
    name: &'static str,
    cause: Cause,
    cost: fn(&EnergyConfig) -> f64,
    /// Carries out the action for the creature at this index.
    perform: fn(&mut World, usize),
}

/// In the same order as the variants of `Action`.
const TABLE: [Row; ACTION_COUNT] = [
    Row { action: Action::Wait, name: "wait", cause: Cause::Wait, cost: |e| e.wait_cost, perform: |_, _| {} },
    Row {
        action: Action::TurnLeft,
        name: "turn_left",
        cause: Cause::Turn,
        cost: |e| e.turn_cost,
        perform: |w, i| w.turn(i, |d| d.left()),
    },
    Row {
        action: Action::TurnRight,
        name: "turn_right",
        cause: Cause::Turn,
        cost: |e| e.turn_cost,
        perform: |w, i| w.turn(i, |d| d.right()),
    },
    Row {
        action: Action::MoveForward,
        name: "move_forward",
        cause: Cause::Move,
        cost: |e| e.move_cost,
        perform: World::move_forward,
    },
    Row { action: Action::Eat, name: "eat", cause: Cause::Eat, cost: |e| e.eat_cost, perform: World::eat },
];

impl Action {
    pub fn all() -> impl Iterator<Item = Action> {
        TABLE.iter().map(|row| row.action)
    }

    pub fn name(self) -> &'static str {
        TABLE[self as usize].name
    }

    pub(crate) fn cause(self) -> Cause {
        TABLE[self as usize].cause
    }

    pub fn cost(self, energy: &EnergyConfig) -> f64 {
        (TABLE[self as usize].cost)(energy)
    }

    pub(crate) fn perform(self, world: &mut World, creature: usize) {
        (TABLE[self as usize].perform)(world, creature)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_matches_variants() {
        for (i, row) in TABLE.iter().enumerate() {
            assert_eq!(row.action as usize, i);
        }
    }
}
