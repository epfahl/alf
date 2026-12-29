//! The ground: the food on it, how fast food grows, how worn it is, and how it smells. It knows
//! nothing about creatures.

use crate::smell::SmellMap;
use crate::{EnergyConfig, Grid, PatchConfig, Rng, WearConfig, WorldConfig, fertility};
use rand::RngExt;

/// The kinds of food. B exists only if `world.food_b` is set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Food {
    A,
    B,
}

/// What the ground keeps for one kind of food.
#[derive(Clone)]
struct Kind {
    /// Energy gained by eating a piece, where the kinds don't trade energies.
    energy: f64,
    /// The average chance per tick that a square without food gains some.
    growth: f64,
    /// Growth rate of each square relative to that average. Empty if all are the same.
    fertility: Vec<f64>,
    /// The highest of those rates.
    most_fertile: f64,
    smell: SmellMap,
    pieces: usize,
}

#[derive(Clone)]
pub struct Ground {
    grid: Grid,
    /// Chance per tick that a piece of food disappears.
    decay: f64,
    wear: Option<WearConfig>,
    patches: Option<PatchConfig>,
    food: Vec<Option<Food>>,
    /// In the order of the variants of `Food`. Only A if there is no second food.
    kinds: Vec<Kind>,
    /// Where the two kinds trade energies. Empty if they don't.
    traded: Vec<bool>,
    /// How worn each square is, from 0 (bare) to 1 (fresh). Empty if ground doesn't wear.
    condition: Vec<f64>,
}

impl Ground {
    /// Fresh ground with its food at the start.
    pub(crate) fn new(config: &WorldConfig, energy: &EnergyConfig, grid: Grid, rng: &mut Rng) -> Self {
        let kind = |energy, growth, rng: &mut Rng| {
            let fertility = config.fertility.as_ref().map_or(Vec::new(), |f| fertility::map(f, grid, rng));
            Kind {
                energy,
                growth,
                most_fertile: fertility.iter().copied().reduce(f64::max).unwrap_or(1.0),
                fertility,
                smell: SmellMap::new(&config.smell, grid),
                pieces: 0,
            }
        };
        let mut kinds = vec![kind(energy.food, config.food_growth, rng)];
        kinds.extend(config.food_b.as_ref().map(|b| kind(b.energy, b.growth, rng)));
        let trade = config.food_b.as_ref().and_then(|b| b.trade.as_ref());
        let mut ground = Self {
            grid,
            decay: config.food_decay,
            wear: config.wear.clone(),
            patches: config.patches.clone(),
            food: vec![None; grid.size()],
            kinds,
            traded: trade.map_or(Vec::new(), |t| fertility::regions(t.correlation_length, grid, rng)),
            condition: vec![1.0; if config.wear.is_some() { grid.size() } else { 0 }],
        };
        match config.starting_food {
            Some(chance) => {
                for position in pick_squares(chance, grid.size(), rng) {
                    ground.place(position, Food::A);
                }
            }
            None => ground.add_settled_food(Food::A, rng),
        }
        if config.food_b.is_some() {
            ground.add_settled_food(Food::B, rng);
        }
        ground
    }

    /// `None` for the second kind of food if there is none.
    fn kind(&self, food: Food) -> Option<&Kind> {
        self.kinds.get(food as usize)
    }

    /// The food on a square.
    pub fn food_at(&self, position: usize) -> Option<Food> {
        self.food[position]
    }

    /// How many pieces of this kind there are.
    pub fn pieces(&self, food: Food) -> usize {
        self.kind(food).map_or(0, |k| k.pieces)
    }

    /// How fast this kind of food grows on a square now, relative to the average fresh square.
    pub fn fertility_at(&self, position: usize, food: Food) -> f64 {
        let fresh = self.kind(food).and_then(|k| k.fertility.get(position)).copied().unwrap_or(1.0);
        fresh * self.condition_at(position)
    }

    /// How much of its fertility a square has now: 1 if it is fresh, less if worn.
    pub fn condition_at(&self, position: usize) -> f64 {
        self.condition.get(position).copied().unwrap_or(1.0)
    }

    /// Chance per tick that this square gains food of this kind if it has none.
    fn growth_at(&self, position: usize, food: Food) -> f64 {
        let average = self.kind(food).map_or(0.0, |k| k.growth);
        (average * self.fertility_at(position, food)).min(1.0)
    }

    /// The share of time this square has food in the long run if nobody eats, and if this were the
    /// only kind of food.
    pub fn settled_food_at(&self, position: usize, food: Food) -> f64 {
        let growth = self.growth_at(position, food);
        let stays_empty = (1.0 - growth) * (1.0 - self.decay);
        if growth > 0.0 { growth / (1.0 - stays_empty) } else { 0.0 }
    }

    /// Whether the two kinds of food trade energies here.
    pub fn traded_at(&self, position: usize) -> bool {
        self.traded.get(position).copied().unwrap_or(false)
    }

    /// The energy gained by eating this kind of food here.
    pub fn food_energy(&self, position: usize, food: Food) -> f64 {
        let worth = match (food, self.traded_at(position)) {
            (food, false) => food,
            (Food::A, true) => Food::B,
            (Food::B, true) => Food::A,
        };
        self.kind(worth).map_or(0.0, |k| k.energy)
    }

    /// How strongly this kind of food smells here, before a creature's sense levels it off.
    pub fn smell_at(&self, position: usize, food: Food) -> f64 {
        self.kind(food).map_or(0.0, |k| k.smell.at(position))
    }

    /// Takes the food from a square, if there is any, and wears the ground there.
    pub(crate) fn eat(&mut self, position: usize) -> Option<Food> {
        let eaten = self.remove(position)?;
        if let Some(wear) = &self.wear {
            self.condition[position] *= 1.0 - wear.per_meal;
        }
        Some(eaten)
    }

    /// What happens to the ground in every tick: it recovers, food decays, food grows, and a
    /// patch may appear.
    pub(crate) fn step(&mut self, rng: &mut Rng) {
        self.recover();
        for position in pick_squares(self.decay, self.grid.size(), rng) {
            self.remove(position);
        }
        self.grow(Food::A, rng);
        if self.kinds.len() > 1 {
            self.grow(Food::B, rng);
        }
        self.fill_patch(rng);
    }

    /// Now and then, fills a block of squares with food.
    fn fill_patch(&mut self, rng: &mut Rng) {
        let Some(PatchConfig { size, interval }) = self.patches else { return };
        if rng.random::<f64>() * interval >= 1.0 {
            return;
        }
        let Grid { width, height } = self.grid;
        let (left, top) = self.grid.coordinates(rng.random_range(0..self.grid.size()));
        for (down, across) in (0..size).flat_map(|down| (0..size).map(move |across| (down, across))) {
            self.place((top + down) % height * width + (left + across) % width, Food::A);
        }
    }

    fn recover(&mut self) {
        if let Some(wear) = &self.wear {
            let share = 1.0 - (-1.0 / wear.recovery_ticks).exp();
            for condition in &mut self.condition {
                *condition += (1.0 - *condition) * share;
            }
        }
    }

    fn grow(&mut self, food: Food, rng: &mut Rng) {
        let kind = &self.kinds[food as usize];
        if kind.fertility.is_empty() && self.condition.is_empty() {
            for position in pick_squares(kind.growth, self.grid.size(), rng) {
                self.place(position, food);
            }
            return;
        }
        // Try every square at the rate of the most fertile when fresh, and reject to match
        // its own.
        let highest = (kind.growth * kind.most_fertile).min(1.0);
        for position in pick_squares(highest, self.grid.size(), rng) {
            let chance = self.growth_at(position, food) / highest;
            if rng.random::<f64>() < chance {
                self.place(position, food);
            }
        }
    }

    fn add_settled_food(&mut self, food: Food, rng: &mut Rng) {
        for position in 0..self.grid.size() {
            if rng.random::<f64>() < self.settled_food_at(position, food) {
                self.place(position, food);
            }
        }
    }

    /// Does nothing if the square has food already.
    fn place(&mut self, position: usize, food: Food) {
        if self.food[position].is_none() {
            self.food[position] = Some(food);
            let kind = &mut self.kinds[food as usize];
            kind.pieces += 1;
            kind.smell.add(position);
        }
    }

    /// Returns what was there.
    fn remove(&mut self, position: usize) -> Option<Food> {
        let found = self.food[position].take()?;
        let kind = &mut self.kinds[found as usize];
        kind.pieces -= 1;
        kind.smell.remove(position);
        Some(found)
    }
}

/// Picks each square independently with this chance. Draws the gaps between picked
/// squares, which is faster than drawing for every square when the chance is small.
fn pick_squares(chance: f64, size: usize, rng: &mut Rng) -> Vec<usize> {
    let mut picked = Vec::new();
    if chance <= 0.0 {
        return picked;
    }
    let log_miss = (1.0 - chance).ln();
    let mut next = 0;
    loop {
        // In (0, 1], so the logarithm is finite. A gap too large saturates.
        let u = 1.0 - rng.random::<f64>();
        next = usize::saturating_add(next, (u.ln() / log_miss) as usize);
        if next >= size {
            return picked;
        }
        picked.push(next);
        next += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::SeedableRng;

    #[test]
    fn squares_are_picked_evenly_and_at_the_right_rate() {
        let mut rng = Rng::seed_from_u64(1);
        assert!(pick_squares(0.0, 50, &mut rng).is_empty());
        assert_eq!(pick_squares(1.0, 50, &mut rng), (0..50).collect::<Vec<_>>());
        for chance in [0.02, 0.5] {
            let mut counts = [0; 50];
            for _ in 0..20_000 {
                pick_squares(chance, 50, &mut rng).into_iter().for_each(|p| counts[p] += 1);
            }
            let expected = 20_000.0 * chance;
            let spread = 5.0 * (expected * (1.0 - chance)).sqrt();
            assert!(counts.iter().all(|&c| (f64::from(c) - expected).abs() < spread), "{counts:?}");
        }
    }

    /// The number of pieces is kept up to date instead of counted.
    #[test]
    fn pieces_match_the_food_on_the_ground() {
        let mut rng = Rng::seed_from_u64(2);
        let config = WorldConfig { food_b: Some(crate::FoodBConfig::default()), ..Default::default() };
        let grid = Grid { width: 30, height: 20 };
        let mut ground = Ground::new(&config, &EnergyConfig::default(), grid, &mut rng);
        for _ in 0..300 {
            ground.step(&mut rng);
            ground.eat(rng.random_range(0..grid.size()));
            for food in [Food::A, Food::B] {
                let counted = (0..grid.size()).filter(|&p| ground.food_at(p) == Some(food)).count();
                assert_eq!(ground.pieces(food), counted);
            }
        }
    }
}
