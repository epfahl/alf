//! The table of actions: what each one does and what it costs.

use crate::{Cause, Config, World};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    Wait,
    TurnLeft,
    TurnRight,
    MoveForward,
    Eat,
    /// Give off a smell for this tick. Has no effect unless `Config::signal` is set.
    Signal,
}

pub const ACTION_COUNT: usize = 6;

/// What a creature can't do at the same time. In each tick it takes at most one action from each
/// group, so it can move and signal, but not move and turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    /// Always one action. It waits if no neuron asks for anything else.
    Body,
    Voice,
}

struct Row {
    action: Action,
    name: &'static str,
    group: Group,
    cause: Cause,
    cost: fn(&Config) -> f64,
    /// Carries out the action for the creature at this index.
    perform: fn(&mut World, usize),
}

/// In the same order as the variants of `Action`.
const TABLE: [Row; ACTION_COUNT] = [
    Row {
        action: Action::Wait,
        name: "wait",
        group: Group::Body,
        cause: Cause::Wait,
        cost: |c| c.energy.wait_cost,
        perform: |_, _| {},
    },
    Row {
        action: Action::TurnLeft,
        name: "turn_left",
        group: Group::Body,
        cause: Cause::Turn,
        cost: |c| c.energy.turn_cost,
        perform: |w, i| w.turn(i, |d| d.left()),
    },
    Row {
        action: Action::TurnRight,
        name: "turn_right",
        group: Group::Body,
        cause: Cause::Turn,
        cost: |c| c.energy.turn_cost,
        perform: |w, i| w.turn(i, |d| d.right()),
    },
    Row {
        action: Action::MoveForward,
        name: "move_forward",
        group: Group::Body,
        cause: Cause::Move,
        cost: |c| c.energy.move_cost,
        perform: World::move_forward,
    },
    Row {
        action: Action::Eat,
        name: "eat",
        group: Group::Body,
        cause: Cause::Eat,
        cost: |c| c.energy.eat_cost,
        perform: World::eat,
    },
    Row {
        action: Action::Signal,
        name: "signal",
        group: Group::Voice,
        cause: Cause::Signal,
        cost: |c| c.signal.as_ref().map_or(0.0, |s| s.cost),
        perform: World::signal,
    },
];

impl Action {
    pub fn all() -> impl Iterator<Item = Action> {
        TABLE.iter().map(|row| row.action)
    }

    pub fn name(self) -> &'static str {
        TABLE[self as usize].name
    }

    pub fn group(self) -> Group {
        TABLE[self as usize].group
    }

    pub(crate) fn cause(self) -> Cause {
        TABLE[self as usize].cause
    }

    /// The energy it costs.
    pub fn cost(self, config: &Config) -> f64 {
        (TABLE[self as usize].cost)(config)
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
