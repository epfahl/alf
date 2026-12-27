//! The alf simulation. The rules it follows are in `SPEC.md`.

mod action;
mod config;
mod fertility;
mod genome;
mod network;
mod sense;
mod smell;
mod stats;
mod world;

pub use action::{ACTION_COUNT, Action};
pub use config::*;
pub use genome::{Connection, Genome, InputGene, NeuronGene, NeuronKind, NodeId};
pub use network::Network;
pub use sense::Sense;
pub use stats::{ByAction, ByCause, Cause, SensedActions, TickStats};
pub use world::{Creature, CreatureId, CreatureRecord, Direction, End, Food, FoodKind, Square, World};

/// The generator behind every random choice in a run.
pub type Rng = rand_xoshiro::Xoshiro256PlusPlus;
