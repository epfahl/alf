//! The table of inputs: each is a function from (world, creature) to a number.

use crate::{Creature, World};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Sense {
    FoodHere,
    FoodAhead,
    FoodLeft,
    FoodRight,
    Energy,
    Fatigue,
    Smell,
    FoodBHere,
    SmellB,
}

type Read = fn(&World, &Creature) -> f64;

/// In the same order as the variants of `Sense`.
const TABLE: [(Sense, &str, Read); 9] = [
    (Sense::FoodHere, "food_here", |w, c| w.food_at(c.position)),
    (Sense::FoodAhead, "food_ahead", |w, c| w.food_at(w.neighbor(c.position, c.facing))),
    (Sense::FoodLeft, "food_left", |w, c| w.food_at(w.neighbor(c.position, c.facing.left()))),
    (Sense::FoodRight, "food_right", |w, c| w.food_at(w.neighbor(c.position, c.facing.right()))),
    (Sense::Energy, "energy", |w, c| c.energy() / w.config().energy.input_scale),
    // 0 when fresh, 1 when too tired to do anything. Always 0 if fatigue is off.
    (Sense::Fatigue, "fatigue", |w, c| w.config().fatigue.as_ref().map_or(0.0, |f| c.fatigue() / f.max)),
    // The strength of the food's smell here, from 0 to nearly 1. It says nothing about direction.
    (Sense::Smell, "smell", |w, c| w.config().world.smell.sensed(w.smell_at(c.position))),
    // The same for the second kind of food. Always 0 if there is none.
    (Sense::FoodBHere, "food_b_here", |w, c| w.food_b_at(c.position)),
    (Sense::SmellB, "smell_b", |w, c| w.config().world.smell.sensed(w.smell_b_at(c.position))),
];

impl Sense {
    pub fn all() -> impl Iterator<Item = Sense> {
        TABLE.iter().map(|row| row.0)
    }

    pub fn name(self) -> &'static str {
        TABLE[self as usize].1
    }

    pub fn read(self, world: &World, creature: &Creature) -> f64 {
        TABLE[self as usize].2(world, creature)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_matches_variants() {
        for (i, row) in TABLE.iter().enumerate() {
            assert_eq!(row.0 as usize, i);
        }
    }
}
