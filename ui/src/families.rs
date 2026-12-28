//! Groups creatures by shared descent, for coloring.
//!
//! At first a family is everything descended from one starting creature. Sooner or
//! later a single family is left, which would make the whole map one color. When that
//! happens, each creature alive at that moment becomes the founder of a new family.

use crate::colors;
use alf_core::{CreatureId, World};
use eframe::egui::Color32;
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

pub struct Families {
    /// Living creature to the founder of its family.
    founders: BTreeMap<CreatureId, CreatureId>,
    /// When the current founders were alive.
    since: u64,
    /// Which family has each color.
    slots: [Option<CreatureId>; colors::FAMILY.len()],
}

impl Families {
    /// Every living creature founds a family.
    pub fn new(world: &World) -> Self {
        let founders = world.creatures().iter().map(|c| (c.id, c.id)).collect();
        let mut families = Self { founders, since: world.tick(), slots: Default::default() };
        families.assign_colors();
        families
    }

    /// Must be called after every tick, so that no parent is missed.
    pub fn update(&mut self, world: &World) {
        if world.stats().births == 0 && world.stats().deaths == 0 {
            return;
        }
        self.founders = world
            .creatures()
            .iter()
            .map(|c| {
                let known = self.founders.get(&c.id).or_else(|| self.founders.get(&c.parent?));
                (c.id, *known.expect("a creature or its parent was alive last tick"))
            })
            .collect();
        let remaining: BTreeSet<_> = self.founders.values().collect();
        if remaining.len() == 1 && self.founders.len() > 1 {
            *self = Self::new(world);
        } else {
            self.assign_colors();
        }
    }

    pub fn since(&self) -> u64 {
        self.since
    }

    pub fn founder(&self, creature: CreatureId) -> Option<CreatureId> {
        self.founders.get(&creature).copied()
    }

    pub fn color(&self, creature: CreatureId) -> Color32 {
        self.founder(creature).map_or(colors::OTHER_FAMILY, |id| self.family_color(id))
    }

    fn family_color(&self, founder: CreatureId) -> Color32 {
        let slot = self.slots.iter().position(|&s| s == Some(founder));
        slot.map_or(colors::OTHER_FAMILY, |i| colors::FAMILY[i])
    }

    /// Gives each of the largest families a color, which it keeps for as long as it
    /// stays among them.
    fn assign_colors(&mut self) {
        let mut top = self.by_size();
        top.truncate(self.slots.len());
        for slot in &mut self.slots {
            match top.iter().position(|&(id, _)| Some(id) == *slot) {
                Some(kept) => _ = top.remove(kept),
                None => *slot = None,
            }
        }
        for (slot, (id, _)) in self.slots.iter_mut().filter(|s| s.is_none()).zip(top) {
            *slot = Some(id);
        }
    }

    /// Founders and family sizes, largest first.
    fn by_size(&self) -> Vec<(CreatureId, usize)> {
        let mut sizes = BTreeMap::new();
        for &founder in self.founders.values() {
            *sizes.entry(founder).or_insert(0) += 1;
        }
        let mut sizes: Vec<_> = sizes.into_iter().collect();
        sizes.sort_by_key(|&(id, size)| (Reverse(size), id));
        sizes
    }

    /// Color and description of each family shown, largest first.
    pub fn legend(&self) -> Vec<(Color32, String)> {
        let sizes = self.by_size();
        let shown = sizes.len().min(self.slots.len());
        let mut rows: Vec<_> = sizes[..shown]
            .iter()
            .map(|&(id, size)| (self.family_color(id), format!("{id} ({size})")))
            .collect();
        let others: usize = sizes[shown..].iter().map(|s| s.1).sum();
        if others > 0 {
            rows.push((colors::OTHER_FAMILY, format!("{} others ({others})", sizes.len() - shown)));
        }
        rows
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alf_core::Config;

    #[test]
    fn families_follow_descent_and_restart_when_one_is_left() {
        // On even ground one family soon takes over.
        let mut config = Config::default();
        config.world.fertility = None;
        config.world.starting_food = Some(0.6);
        config.world.food_growth = 0.002;
        config.world.food_decay = 0.0;
        let mut world = World::new(config, 1);
        let mut families = Families::new(&world);
        let mut restarts = 0;
        for _ in 0..6000 {
            let (since, slots) = (families.since, families.slots);
            world.step();
            families.update(&world);
            if families.since == 0 {
                assert!(world.creatures().iter().all(|c| families.founder(c.id) == Some(c.ancestor)));
            }
            if families.since != since {
                restarts += 1;
                continue;
            }
            // Survivors keep their colors, and no color is wasted.
            for (i, id) in slots.iter().enumerate().filter(|(_, id)| id.is_some()) {
                assert!(families.slots.iter().position(|s| s == id).is_none_or(|now| now == i));
            }
            let count = families.by_size().len();
            assert!(count > 1);
            assert_eq!(families.slots.iter().flatten().count(), count.min(colors::FAMILY.len()));
        }
        assert!(restarts > 0);
    }
}
