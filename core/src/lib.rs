//! The alf simulation. The rules it follows are in `SPEC.md`.
//!
//! - `World` holds the creatures and the `Ground`, and advances both, one tick at a time.
//! - A `Creature` has a `Genome`, which it inherits, and a `Network` built from it, which decides
//!   what it does.
//! - `Sense` and `Action` are tables of what a network can read and do.
//! - Each part takes its numbers from its own part of the `Config`.
//!
//! The same configuration and seed always give the same run. This crate has no graphics or file code.

mod action;
mod config;
mod creature;
mod fertility;
mod genome;
mod grid;
mod ground;
mod network;
mod random;
mod sense;
mod smell;
mod stats;
mod world;

pub use action::{ACTION_COUNT, Action, Group};
pub use config::*;
pub use creature::{Creature, CreatureId, CreatureRecord, End};
pub use genome::{Connection, Genome, InputGene, NeuronGene, NodeId};
pub use grid::{Direction, Grid};
pub use ground::{Food, Ground};
pub use network::Network;
pub use sense::Sense;
pub use stats::{ByAction, ByCause, Cause, SensedActions, TickStats};
pub use world::World;

/// The generator behind every random choice in a run.
pub type Rng = rand_xoshiro::Xoshiro256PlusPlus;
