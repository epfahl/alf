//! A creature, and what is kept about it once it is gone.

use crate::{Action, Cause, Direction, FatigueConfig, Genome, Network, TickStats};
use serde::Serialize;

pub type CreatureId = u64;

#[derive(Clone)]
pub struct Creature {
    pub id: CreatureId,
    pub parent: Option<CreatureId>,
    /// The starting creature it descends from.
    pub ancestor: CreatureId,
    /// Number of splits since that ancestor.
    pub generation: u32,
    pub birth_tick: u64,
    /// Where it is on the `Grid`.
    pub position: usize,
    pub facing: Direction,
    pub genome: Genome,
    pub network: Network,
    /// What it did in the latest tick.
    pub last_action: Action,
    /// What it chose instead, if it was too tired and had to wait.
    pub too_tired_for: Option<Action>,
    /// Whether it gave off a signal in the latest tick.
    pub signaling: bool,
    /// Whether it chose to signal in this tick. It may be too tired.
    pub(crate) chose_signal: bool,
    /// Changed only by `change_energy`.
    energy: f64,
    /// 0 when fresh. Always 0 if fatigue is off.
    fatigue: f64,
    /// Eaten in this tick. It keeps its square until the dead are removed.
    pub(crate) eaten: bool,
}

impl Creature {
    /// A starting creature. It has no energy until it is given some.
    pub(crate) fn first(id: CreatureId, position: usize, facing: Direction, genome: Genome) -> Self {
        Self {
            id,
            parent: None,
            ancestor: id,
            generation: 0,
            birth_tick: 0,
            position,
            facing,
            network: Network::new(&genome),
            genome,
            last_action: Action::Wait,
            too_tired_for: None,
            signaling: false,
            chose_signal: false,
            energy: 0.0,
            fatigue: 0.0,
            eaten: false,
        }
    }

    /// One of the two creatures that this one splits into. It has no energy until it inherits some.
    /// It is as tired as its parent, so that splitting is no substitute for rest.
    pub(crate) fn offspring(
        &self,
        id: CreatureId,
        tick: u64,
        position: usize,
        facing: Direction,
        genome: Genome,
    ) -> Self {
        Self {
            parent: Some(self.id),
            ancestor: self.ancestor,
            generation: self.generation + 1,
            birth_tick: tick,
            fatigue: self.fatigue,
            ..Self::first(id, position, facing, genome)
        }
    }

    pub fn energy(&self) -> f64 {
        self.energy
    }

    pub fn fatigue(&self) -> f64 {
        self.fatigue
    }

    /// What it chose in the latest tick, even if it was too tired to do it.
    pub fn last_choice(&self) -> Action {
        self.too_tired_for.unwrap_or(self.last_action)
    }

    /// Whether both came from the same split.
    pub fn is_sibling_of(&self, other: &Self) -> bool {
        self.parent.is_some() && self.parent == other.parent
    }

    /// The only place a creature's energy changes, so that every change has a recorded cause.
    pub(crate) fn change_energy(&mut self, cause: Cause, amount: f64, stats: &mut TickStats) {
        self.energy += amount;
        stats.energy_changes.add(cause, amount);
    }

    /// Whether this much more fatigue would take it above the limit.
    pub(crate) fn is_too_tired(&self, more: f64, fatigue: &FatigueConfig) -> bool {
        self.fatigue + more > fatigue.max
    }

    /// Adds the fatigue of its latest actions, and takes away what it recovered by waiting.
    pub(crate) fn tire(&mut self, more: f64, fatigue: &FatigueConfig) {
        let recovery = match self.last_action {
            Action::Wait if self.too_tired_for.is_some() => fatigue.exhausted_recovery,
            Action::Wait => fatigue.rest_recovery,
            _ => 0.0,
        };
        self.fatigue = (self.fatigue + more - recovery).max(0.0);
    }

    /// What to keep about it. `end` is the tick it ended and how, or `None` if it is alive.
    pub fn record(&self, end: Option<(u64, End)>) -> CreatureRecord {
        CreatureRecord {
            id: self.id,
            parent: self.parent,
            ancestor: self.ancestor,
            generation: self.generation,
            birth_tick: self.birth_tick,
            end_tick: end.map(|e| e.0),
            end: end.map(|e| e.1),
            last_choice: self.last_choice(),
            genome: self.genome.clone(),
        }
    }
}

/// How a creature ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum End {
    Starved,
    OldAge,
    Eaten,
    Split,
}

/// What is kept about a creature after it is gone.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CreatureRecord {
    pub id: CreatureId,
    pub parent: Option<CreatureId>,
    pub ancestor: CreatureId,
    pub generation: u32,
    pub birth_tick: u64,
    /// `None` if it was still alive when the record was made.
    pub end_tick: Option<u64>,
    pub end: Option<End>,
    /// What it last chose to do, even if it was too tired to do it.
    pub last_choice: Action,
    /// The genome it was born with, without anything it learned.
    pub genome: Genome,
}
