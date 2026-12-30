//! The table of inputs: each is a function from (world, creature) to a number.

use crate::{Creature, Food, World};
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
    CreatureAhead,
    CreatureSmell,
    GroundHere,
}

type Read = fn(&World, &Creature) -> f64;

/// In the same order as the variants of `Sense`.
const TABLE: [(Sense, &str, Read); 12] = [
    // 1 if there is food of the first kind on that square, otherwise 0.
    (Sense::FoodHere, "food_here", |w, c| has(w, c.position, Food::A)),
    (Sense::FoodAhead, "food_ahead", |w, c| has(w, w.grid().neighbor(c.position, c.facing), Food::A)),
    (Sense::FoodLeft, "food_left", |w, c| has(w, w.grid().neighbor(c.position, c.facing.left()), Food::A)),
    (Sense::FoodRight, "food_right", |w, c| has(w, w.grid().neighbor(c.position, c.facing.right()), Food::A)),
    (Sense::Energy, "energy", |w, c| c.energy() / w.config().energy.input_scale),
    // 0 when fresh, 1 when too tired to do anything. Always 0 if fatigue is off.
    (Sense::Fatigue, "fatigue", |w, c| w.config().fatigue.as_ref().map_or(0.0, |f| c.fatigue() / f.max)),
    // The strength of the food's smell here, from 0 to nearly 1. It says nothing about direction.
    (Sense::Smell, "smell", |w, c| w.config().world.smell.sensed(w.ground().smell_at(c.position, Food::A))),
    // The same for the second kind of food. Always 0 if there is none.
    (Sense::FoodBHere, "food_b_here", |w, c| has(w, c.position, Food::B)),
    (Sense::SmellB, "smell_b", |w, c| {
        w.config().world.smell.sensed(w.ground().smell_at(c.position, Food::B))
    }),
    (Sense::CreatureAhead, "creature_ahead", |w, c| f64::from(u8::from(w.creature_ahead(c).is_some()))),
    // The smell of other creatures, from 0 to nearly 1. A creature doesn't smell itself. If signals are
    // on, only creatures that signaled in the last tick smell.
    (Sense::CreatureSmell, "creature_smell", |w, c| {
        let own = if w.smells(c) { 1.0 } else { 0.0 };
        w.config().world.smell.sensed_creatures(w.creature_smell_at(c.position) - own)
    }),
    // Which kind of ground this square has: 1 where the two foods trade energies, otherwise 0.
    (Sense::GroundHere, "ground_here", |w, c| f64::from(u8::from(w.ground().traded_at(c.position)))),
];

fn has(world: &World, position: usize, food: Food) -> f64 {
    f64::from(u8::from(world.ground().food_at(position) == Some(food)))
}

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
