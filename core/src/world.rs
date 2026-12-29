//! The world and the order of events in a tick.

use crate::smell::SmellMap;
use crate::{
    Action, AttackConfig, Cause, Config, Genome, LearningDirection, Network, Rng, Sense, TickStats, fertility,
};
use rand::{RngExt, SeedableRng, seq::SliceRandom};
use serde::Serialize;

pub type CreatureId = u64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Food {
    A,
    B,
}

#[derive(Clone, Debug, Default)]
pub struct Square {
    pub food: Option<Food>,
    /// Index into `World::creatures`.
    pub creature: Option<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    North,
    East,
    South,
    West,
}

impl Direction {
    pub const ALL: [Direction; 4] = [Self::North, Self::East, Self::South, Self::West];

    pub fn right(self) -> Self {
        Self::ALL[(self as usize + 1) % 4]
    }

    pub fn left(self) -> Self {
        Self::ALL[(self as usize + 3) % 4]
    }
}

pub struct Creature {
    pub id: CreatureId,
    pub parent: Option<CreatureId>,
    /// The starting creature it descends from.
    pub ancestor: CreatureId,
    /// Number of splits since that ancestor.
    pub generation: u32,
    pub birth_tick: u64,
    /// Index of its square. See `World::coordinates`.
    pub position: usize,
    pub facing: Direction,
    pub genome: Genome,
    pub network: Network,
    /// What it did in the latest tick.
    pub last_action: Action,
    /// What it chose instead, if it was too tired and had to wait.
    pub too_tired_for: Option<Action>,
    /// Changed only by `World::change_energy`.
    energy: f64,
    /// 0 when fresh. Always 0 if fatigue is off.
    fatigue: f64,
    /// Eaten in this tick. It keeps its square until the dead are removed.
    eaten: bool,
}

impl Creature {
    pub fn fatigue(&self) -> f64 {
        self.fatigue
    }

    pub fn energy(&self) -> f64 {
        self.energy
    }

    /// What it chose in the latest tick, even if it was too tired to do it.
    pub fn last_choice(&self) -> Action {
        self.too_tired_for.unwrap_or(self.last_action)
    }
}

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
    pub genome: Genome,
}

pub struct World {
    config: Config,
    rng: Rng,
    tick: u64,
    squares: Vec<Square>,
    /// Growth rate of each square relative to the average. Empty if all are the same.
    fertility: Vec<f64>,
    /// The same for the second kind of food. Also empty if there is none.
    fertility_b: Vec<f64>,
    /// Where the two kinds of food trade energies. Empty if they don't.
    traded: Vec<bool>,
    /// How worn each square is, from 0 (bare) to 1 (fresh). Empty if ground doesn't wear.
    condition: Vec<f64>,
    smell: SmellMap,
    smell_b: SmellMap,
    /// The smell of creatures. `None` if no creature has a sense for it.
    creature_smell: Option<SmellMap>,
    creatures: Vec<Creature>,
    next_id: CreatureId,
    stats: TickStats,
    ended: Vec<CreatureRecord>,
}

impl World {
    /// A world of creatures with random genomes. The configuration must be valid.
    pub fn new(config: Config, seed: u64) -> Self {
        let mut rng = Rng::seed_from_u64(seed);
        let learning_rate = config.learning.as_ref().map_or(0.0, |l| l.rate);
        let genomes = (0..config.world.starting_creatures)
            .map(|_| Genome { learning_rate, ..Genome::random(&config.network, &mut rng) })
            .collect();
        Self::start(config, rng, genomes)
    }

    /// A fresh world of creatures with the given genomes, at most one per square.
    pub fn with_genomes(config: Config, seed: u64, genomes: Vec<Genome>) -> Self {
        Self::start(config, Rng::seed_from_u64(seed), genomes)
    }

    fn start(config: Config, mut rng: Rng, genomes: Vec<Genome>) -> Self {
        let size = config.world.width * config.world.height;
        assert!(genomes.len() <= size, "more creatures than squares");
        let area = &config.world;
        let mut map = |f: &Option<_>| {
            f.as_ref().map_or(Vec::new(), |f| fertility::map(f, area.width, area.height, &mut rng))
        };
        let fertility = map(&area.fertility);
        let fertility_b = if area.food_b.is_some() { map(&area.fertility) } else { Vec::new() };
        let trade = area.food_b.as_ref().and_then(|b| b.trade.as_ref());
        let traded = trade.map_or(Vec::new(), |t| {
            fertility::regions(t.correlation_length, area.width, area.height, &mut rng)
        });
        let smell = || SmellMap::new(&area.smell, area.width, area.height);
        let (smell, smell_b) = (smell(), smell());
        let mut world = Self {
            rng,
            tick: 0,
            squares: vec![Square::default(); size],
            fertility,
            fertility_b,
            traded,
            condition: vec![1.0; if config.world.wear.is_some() { size } else { 0 }],
            smell,
            smell_b,
            creature_smell: None,
            creatures: Vec::with_capacity(genomes.len()),
            next_id: 0,
            stats: TickStats::default(),
            ended: Vec::new(),
            config,
        };
        match world.config.world.starting_food {
            Some(chance) => {
                for square in world.pick_squares(chance) {
                    world.place_food(square, Food::A);
                }
            }
            None => world.add_settled_food(Food::A),
        }
        if world.config.world.food_b.is_some() {
            world.add_settled_food(Food::B);
        }
        for genome in genomes {
            let position = loop {
                let position = world.rng.random_range(0..size);
                if world.squares[position].creature.is_none() {
                    break position;
                }
            };
            let id = world.next_id;
            let index = world.creatures.len();
            let creature = world.newborn(None, id, 0, position, genome);
            world.squares[position].creature = Some(index);
            world.creatures.push(creature);
            world.change_energy(index, Cause::Start, world.config.energy.start);
        }
        world.map_creature_smell();
        world.count();
        world
    }

    /// For experiments: gives every creature a genome chosen for it, and makes it the start of
    /// its own family. Its place, energy, fatigue, and age stay the same. From now on, splits
    /// use the given mutation.
    pub fn rewire(&mut self, mutation: crate::MutationConfig, mut choose: impl FnMut(&Creature) -> Genome) {
        self.config.mutation = mutation;
        for creature in &mut self.creatures {
            creature.genome = choose(creature);
            creature.network = build_network(&self.config, &creature.genome, &mut self.rng);
            creature.ancestor = creature.id;
            creature.generation = 0;
        }
        self.map_creature_smell();
    }

    /// Senses never change by mutation, so whether the map is needed is known from the start.
    fn map_creature_smell(&mut self) {
        let mut senses = self.creatures.iter().flat_map(|c| &c.genome.inputs);
        self.creature_smell = senses.any(|input| input.sense == Sense::CreatureSmell).then(|| {
            let area = &self.config.world;
            let mut map = SmellMap::new(&area.smell, area.width, area.height);
            self.creatures.iter().for_each(|c| map.change(c.position, true));
            map
        });
    }

    fn change_creature_smell(&mut self, position: usize, appeared: bool) {
        if let Some(map) = &mut self.creature_smell {
            map.change(position, appeared);
        }
    }

    pub fn config(&self) -> &Config {
        &self.config
    }

    pub fn tick(&self) -> u64 {
        self.tick
    }

    pub fn creatures(&self) -> &[Creature] {
        &self.creatures
    }

    pub fn squares(&self) -> &[Square] {
        &self.squares
    }

    /// Statistics for the latest tick.
    pub fn stats(&self) -> &TickStats {
        &self.stats
    }

    /// Records of creatures that ended since this was last called.
    pub fn take_ended(&mut self) -> Vec<CreatureRecord> {
        std::mem::take(&mut self.ended)
    }

    /// Records of the creatures alive now.
    pub fn living_records(&self) -> impl Iterator<Item = CreatureRecord> {
        self.creatures.iter().map(|c| record(c, None))
    }

    /// Column and row of a square. Row 0 is the north edge.
    pub fn coordinates(&self, position: usize) -> (usize, usize) {
        (position % self.config.world.width, position / self.config.world.width)
    }

    pub fn neighbor(&self, position: usize, direction: Direction) -> usize {
        let (width, height) = (self.config.world.width, self.config.world.height);
        let (x, y) = self.coordinates(position);
        let (x, y) = match direction {
            Direction::North => (x, (y + height - 1) % height),
            Direction::East => ((x + 1) % width, y),
            Direction::South => (x, (y + 1) % height),
            Direction::West => ((x + width - 1) % width, y),
        };
        y * width + x
    }

    /// How fast food grows on a square now, relative to the average fresh square.
    pub fn fertility_at(&self, position: usize) -> f64 {
        self.fertility.get(position).copied().unwrap_or(1.0) * self.condition_at(position)
    }

    /// The same for the second kind of food.
    pub fn fertility_b_at(&self, position: usize) -> f64 {
        self.fertility_b.get(position).copied().unwrap_or(1.0) * self.condition_at(position)
    }

    /// How much of its fertility a square has now: 1 if it is fresh, less if worn.
    pub fn condition_at(&self, position: usize) -> f64 {
        self.condition.get(position).copied().unwrap_or(1.0)
    }

    /// The average chance per tick that a square without food gains some of this kind.
    fn average_growth(&self, food: Food) -> f64 {
        let world = &self.config.world;
        match food {
            Food::A => world.food_growth,
            Food::B => world.food_b.as_ref().map_or(0.0, |b| b.growth),
        }
    }

    /// Chance per tick that this square gains food of this kind if it has none.
    fn growth_at(&self, position: usize, food: Food) -> f64 {
        let fertility = match food {
            Food::A => self.fertility_at(position),
            Food::B => self.fertility_b_at(position),
        };
        (self.average_growth(food) * fertility).min(1.0)
    }

    /// The share of time this square has food in the long run if nobody eats, and if this were the
    /// only kind of food.
    pub fn settled_food_at(&self, position: usize, food: Food) -> f64 {
        let growth = self.growth_at(position, food);
        let stays_empty = (1.0 - growth) * (1.0 - self.config.world.food_decay);
        if growth > 0.0 { growth / (1.0 - stays_empty) } else { 0.0 }
    }

    /// Whether the two kinds of food trade energies here.
    pub fn traded_at(&self, position: usize) -> bool {
        self.traded.get(position).copied().unwrap_or(false)
    }

    /// The energy gained by eating this kind of food here.
    pub fn food_energy(&self, position: usize, food: Food) -> f64 {
        if (food == Food::A) != self.traded_at(position) {
            self.config.energy.food
        } else {
            self.config.world.food_b.as_ref().map_or(0.0, |b| b.energy)
        }
    }

    /// How strongly food smells here, before a creature's sense levels it off.
    pub fn smell_at(&self, position: usize) -> f64 {
        self.smell.at(position)
    }

    /// The same for the second kind of food.
    pub fn smell_b_at(&self, position: usize) -> f64 {
        self.smell_b.at(position)
    }

    /// How strongly creatures smell here, including any on this square. 0 if no creature has a sense
    /// for it.
    pub fn creature_smell_at(&self, position: usize) -> f64 {
        self.creature_smell.as_ref().map_or(0.0, |map| map.at(position))
    }

    /// The index of the living creature on the square ahead of this one.
    pub(crate) fn creature_ahead(&self, creature: &Creature) -> Option<usize> {
        let ahead = self.neighbor(creature.position, creature.facing);
        self.squares[ahead].creature.filter(|&i| !self.creatures[i].eaten)
    }

    /// 1 if the square has food of the first kind, otherwise 0.
    pub fn food_at(&self, position: usize) -> f64 {
        f64::from(u8::from(self.squares[position].food == Some(Food::A)))
    }

    /// 1 if the square has food of the second kind, otherwise 0.
    pub fn food_b_at(&self, position: usize) -> f64 {
        f64::from(u8::from(self.squares[position].food == Some(Food::B)))
    }

    /// Advances the world by one tick, in the order given in `SPEC.md`.
    pub fn step(&mut self) {
        self.tick += 1;
        self.stats = TickStats { tick: self.tick, ..TickStats::default() };
        let energy_before: Vec<f64> = if self.config.learning.is_some() {
            self.creatures.iter().map(|c| c.energy).collect()
        } else {
            Vec::new()
        };
        self.read_inputs();
        self.update_networks();
        self.carry_out_actions();
        self.charge_costs();
        self.learn(&energy_before);
        self.remove_dead();
        self.split();
        self.recover_ground();
        self.decay_food();
        self.grow_food();
        self.count();
    }

    /// Creatures about to starve are left out.
    fn learn(&mut self, energy_before: &[f64]) {
        let Some(learning) = &self.config.learning else { return };
        for (creature, &before) in self.creatures.iter_mut().zip(energy_before) {
            let rate = creature.genome.learning_rate;
            if creature.energy > 0.0 && rate > 0.0 {
                let change = learning.energy_change.measure(before, creature.energy, self.config.energy.food);
                creature.network.learn(rate, learning, change, &mut self.rng);
            }
        }
    }

    fn read_inputs(&mut self) {
        for i in 0..self.creatures.len() {
            for k in 0..self.creatures[i].genome.inputs.len() {
                let creature = &self.creatures[i];
                let value = creature.genome.inputs[k].sense.read(self, creature);
                self.creatures[i].network.inputs_mut()[k] = value;
            }
        }
    }

    fn update_networks(&mut self) {
        let keep = self.config.learning.as_ref().map(|l| l.keep);
        for creature in &mut self.creatures {
            let keep = keep.filter(|_| creature.genome.learning_rate > 0.0);
            creature.network.update(self.config.network.steepness, keep, &mut self.rng);
            creature.last_action = creature.network.choose_action(&mut self.rng);
            creature.too_tired_for = None;
        }
        for i in 0..self.creatures.len() {
            let creature = &self.creatures[i];
            let action = creature.last_action;
            let here = self.squares[creature.position].food;
            let toxic = here.is_some_and(|food| self.food_energy(creature.position, food) < 0.0);
            let ahead = Sense::FoodAhead.read(self, creature) > 0.0;
            let other = self.creature_ahead(creature).filter(|_| here.is_none());
            let sibling = other
                .is_some_and(|o| creature.parent.is_some() && self.creatures[o].parent == creature.parent);
            let actions = &mut self.stats.actions;
            if toxic {
                actions.toxic_here.add(action);
            }
            match here {
                Some(Food::A) => &mut actions.food_here,
                Some(Food::B) => &mut actions.food_b_here,
                None => &mut actions.no_food_here,
            }
            .add(action);
            (if ahead { &mut actions.food_ahead } else { &mut actions.no_food_ahead }).add(action);
            if other.is_some() {
                actions.creature_ahead.add(action);
            }
            if sibling {
                actions.sibling_ahead.add(action);
            }
        }
    }

    fn carry_out_actions(&mut self) {
        let mut order: Vec<usize> = (0..self.creatures.len()).collect();
        order.shuffle(&mut self.rng);
        for i in order {
            let creature = &mut self.creatures[i];
            if creature.eaten {
                continue;
            }
            let action = creature.last_action;
            let fatigue = creature.fatigue + action.cost(&self.config.energy);
            if self.config.fatigue.as_ref().is_some_and(|f| fatigue > f.max) {
                creature.last_action = Action::Wait;
                creature.too_tired_for = Some(action);
                self.stats.too_tired.add(action);
            } else {
                action.perform(self, i);
            }
        }
    }

    pub(crate) fn turn(&mut self, i: usize, new: fn(Direction) -> Direction) {
        self.creatures[i].facing = new(self.creatures[i].facing);
    }

    pub(crate) fn move_forward(&mut self, i: usize) {
        let from = self.creatures[i].position;
        let to = self.neighbor(from, self.creatures[i].facing);
        if self.squares[to].creature.is_none() {
            self.squares[from].creature = None;
            self.squares[to].creature = Some(i);
            self.creatures[i].position = to;
            self.change_creature_smell(from, false);
            self.change_creature_smell(to, true);
        }
    }

    pub(crate) fn eat(&mut self, i: usize) {
        let position = self.creatures[i].position;
        if let Some(food) = self.remove_food(position) {
            if let Some(wear) = &self.config.world.wear {
                self.condition[position] *= 1.0 - wear.per_meal;
            }
            let cause = if food == Food::A { Cause::Food } else { Cause::FoodB };
            self.change_energy(i, cause, self.food_energy(position, food));
        } else if let Some(attack) = self.config.attack.clone()
            && let Some(victim) = self.creature_ahead(&self.creatures[i])
        {
            self.attack(&attack, i, victim);
        }
    }

    fn attack(&mut self, attack: &AttackConfig, i: usize, victim: usize) {
        let chance = attack.chance(self.creatures[i].energy, self.creatures[victim].energy);
        self.change_energy(i, Cause::Attack, -attack.cost);
        self.stats.attacks += 1;
        if self.rng.random::<f64>() < chance {
            // Below 0 if it just lost an attack of its own.
            let energy = self.creatures[victim].energy;
            self.change_energy(victim, Cause::Eaten, -energy);
            self.change_energy(i, Cause::Prey, attack.gain * energy.max(0.0));
            self.creatures[victim].eaten = true;
            self.stats.eaten += 1;
        }
    }

    fn charge_costs(&mut self) {
        for i in 0..self.creatures.len() {
            if self.creatures[i].eaten {
                continue;
            }
            let action = self.creatures[i].last_action;
            self.change_energy(i, Cause::Tick, -self.config.energy.tick_cost);
            let cost = action.cost(&self.config.energy);
            self.change_energy(i, action.cause(), -cost);
            if let Some(fatigue) = &self.config.fatigue {
                let creature = &mut self.creatures[i];
                let recovery = match action {
                    Action::Wait if creature.too_tired_for.is_some() => fatigue.exhausted_recovery,
                    Action::Wait => fatigue.rest_recovery,
                    _ => 0.0,
                };
                creature.fatigue = (creature.fatigue + cost - recovery).max(0.0);
            }
        }
    }

    fn remove_dead(&mut self) {
        // Backwards, so that filling a gap from the end never skips a creature.
        for i in (0..self.creatures.len()).rev() {
            let age = self.tick - self.creatures[i].birth_tick;
            let end = if self.creatures[i].eaten {
                End::Eaten
            } else if self.creatures[i].energy <= 0.0 {
                End::Starved
            } else if let Some(lifespan) = &self.config.lifespan
                && self.rng.random::<f64>() < lifespan.chance_of_death(age)
            {
                self.stats.deaths_of_age += 1;
                End::OldAge
            } else {
                continue;
            };
            self.change_energy(i, Cause::Death, -self.creatures[i].energy);
            let creature = self.creatures.swap_remove(i);
            self.squares[creature.position].creature = None;
            self.change_creature_smell(creature.position, false);
            if let Some(moved) = self.creatures.get(i) {
                self.squares[moved.position].creature = Some(i);
            }
            self.stats.deaths += 1;
            self.ended.push(record(&creature, Some((self.tick, end))));
        }
    }

    fn split(&mut self) {
        let mut able: Vec<usize> = (0..self.creatures.len())
            .filter(|&i| self.config.splitting.chance(self.creatures[i].energy) > 0.0)
            .collect();
        able.shuffle(&mut self.rng);
        for i in able {
            let position = self.creatures[i].position;
            let mut free = [0; 4];
            let mut count = 0;
            for direction in Direction::ALL {
                let square = self.neighbor(position, direction);
                // In a world 2 squares wide, two directions lead to the same square.
                if self.squares[square].creature.is_none() && !free[..count].contains(&square) {
                    free[count] = square;
                    count += 1;
                }
            }
            let chance = self.config.splitting.chance(self.creatures[i].energy);
            if count > 0 && self.rng.random_bool(chance) {
                let other = free[self.rng.random_range(0..count)];
                self.split_into(i, other);
            }
        }
    }

    /// Replaces a creature with two successors: one on its square, one on `other`.
    fn split_into(&mut self, i: usize, other: usize) {
        self.change_energy(i, Cause::Split, -self.config.splitting.cost);
        let share = self.creatures[i].energy / 2.0;
        self.change_energy(i, Cause::Inherit, -2.0 * share);

        let parent = &self.creatures[i];
        let (id, ancestor, generation, position) =
            (parent.id, parent.ancestor, parent.generation + 1, parent.position);
        let mut genome = parent.genome.clone();
        if self.config.learning.as_ref().is_some_and(|l| l.pass_on) {
            for (connection, weight) in genome.connections.iter_mut().zip(parent.network.weights()) {
                connection.2 = weight;
            }
            for (neuron, bias) in genome.neurons.iter_mut().zip(parent.network.biases()) {
                neuron.bias = bias;
            }
        }
        let fatigue = parent.fatigue;
        self.ended.push(record(parent, Some((self.tick, End::Split))));

        let successor = |world: &mut Self, position| {
            let genome = genome.mutated(&world.config.mutation, &world.config.network, &mut world.rng);
            world.newborn(Some(id), ancestor, generation, position, genome)
        };
        self.creatures[i] = successor(self, position);
        let second = successor(self, other);
        let j = self.creatures.len();
        self.squares[other].creature = Some(j);
        self.change_creature_smell(other, true);
        self.creatures.push(second);
        // Not reset, so that splitting is no substitute for rest.
        self.creatures[i].fatigue = fatigue;
        self.creatures[j].fatigue = fatigue;
        self.change_energy(i, Cause::Inherit, share);
        self.change_energy(j, Cause::Inherit, share);
        self.stats.splits += 1;
        self.stats.births += 2;
    }

    /// A creature with no energy yet, no fatigue, and a random facing.
    fn newborn(
        &mut self,
        parent: Option<CreatureId>,
        ancestor: CreatureId,
        generation: u32,
        position: usize,
        genome: Genome,
    ) -> Creature {
        let id = self.next_id;
        self.next_id += 1;
        let network = build_network(&self.config, &genome, &mut self.rng);
        Creature {
            id,
            parent,
            ancestor,
            generation,
            birth_tick: self.tick,
            position,
            facing: Direction::ALL[self.rng.random_range(0..4)],
            network,
            genome,
            last_action: Action::Wait,
            too_tired_for: None,
            energy: 0.0,
            fatigue: 0.0,
            eaten: false,
        }
    }

    /// The only place a creature's energy changes, so that every change has a recorded cause.
    fn change_energy(&mut self, i: usize, cause: Cause, amount: f64) {
        self.creatures[i].energy += amount;
        self.stats.energy_changes.add(cause, amount);
    }

    fn add_settled_food(&mut self, food: Food) {
        for square in 0..self.squares.len() {
            if self.rng.random::<f64>() < self.settled_food_at(square, food) {
                self.place_food(square, food);
            }
        }
    }

    fn recover_ground(&mut self) {
        if let Some(wear) = &self.config.world.wear {
            let share = 1.0 - (-1.0 / wear.recovery_ticks).exp();
            for condition in &mut self.condition {
                *condition += (1.0 - *condition) * share;
            }
        }
    }

    fn decay_food(&mut self) {
        for square in self.pick_squares(self.config.world.food_decay) {
            self.remove_food(square);
        }
    }

    fn grow_food(&mut self) {
        self.grow(Food::A);
        if self.config.world.food_b.is_some() {
            self.grow(Food::B);
        }
    }

    fn grow(&mut self, food: Food) {
        let average = self.average_growth(food);
        if self.fertility.is_empty() && self.condition.is_empty() {
            for square in self.pick_squares(average) {
                self.place_food(square, food);
            }
            return;
        }
        // Try every square at the rate of the most fertile when fresh, and reject to match
        // its own.
        let fertility = if food == Food::A { &self.fertility } else { &self.fertility_b };
        let most = fertility.iter().copied().reduce(f64::max).unwrap_or(1.0);
        let highest = (average * most).min(1.0);
        for square in self.pick_squares(highest) {
            let chance = self.growth_at(square, food) / highest;
            if self.rng.random::<f64>() < chance {
                self.place_food(square, food);
            }
        }
    }

    fn place_food(&mut self, square: usize, food: Food) {
        if self.squares[square].food.is_none() {
            self.squares[square].food = Some(food);
            self.smell_of(food).change(square, true);
        }
    }

    /// Returns what was there.
    fn remove_food(&mut self, square: usize) -> Option<Food> {
        let found = self.squares[square].food.take();
        if let Some(food) = found {
            self.smell_of(food).change(square, false);
        }
        found
    }

    fn smell_of(&mut self, food: Food) -> &mut SmellMap {
        match food {
            Food::A => &mut self.smell,
            Food::B => &mut self.smell_b,
        }
    }

    /// Picks each square independently with this chance. Draws the gaps between picked
    /// squares, which is faster than drawing for every square when the chance is small.
    fn pick_squares(&mut self, chance: f64) -> Vec<usize> {
        let mut picked = Vec::new();
        if chance <= 0.0 {
            return picked;
        }
        let log_miss = (1.0 - chance).ln();
        let mut next = 0;
        loop {
            // In (0, 1], so the logarithm is finite. A gap too large saturates.
            let u = 1.0 - self.rng.random::<f64>();
            next = usize::saturating_add(next, (u.ln() / log_miss) as usize);
            if next >= self.squares.len() {
                return picked;
            }
            picked.push(next);
            next += 1;
        }
    }

    fn count(&mut self) {
        self.stats.creatures = self.creatures.len();
        let count = |food| self.squares.iter().filter(|s| s.food == Some(food)).count();
        (self.stats.food, self.stats.food_b) = (count(Food::A), count(Food::B));
        self.stats.energy = self.creatures.iter().map(|c| c.energy).sum();
    }
}

fn record(creature: &Creature, end: Option<(u64, End)>) -> CreatureRecord {
    CreatureRecord {
        id: creature.id,
        parent: creature.parent,
        ancestor: creature.ancestor,
        generation: creature.generation,
        birth_tick: creature.birth_tick,
        end_tick: end.map(|e| e.0),
        end: end.map(|e| e.1),
        last_choice: creature.last_choice(),
        genome: creature.genome.clone(),
    }
}

/// The network of a new creature. Draws random numbers only if learning has random directions.
fn build_network(config: &Config, genome: &Genome, rng: &mut Rng) -> Network {
    let mut network = Network::new(genome);
    if let Some(learning) = &config.learning
        && learning.direction == LearningDirection::RandomEachLife
        && genome.learning_rate > 0.0
    {
        network.reverse_some(learning.biases, rng);
    }
    network
}
