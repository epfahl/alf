//! The world: creatures on the ground, and the order of events in a tick.
//!
//! `World` handles everything between creatures: who is where, moving, attacking, dying, and
//! splitting. The ground takes care of itself in `ground.rs`.

use crate::smell::SmellMap;
use crate::{
    Action, AttackConfig, ByAction, Cause, Config, Creature, CreatureId, CreatureRecord, Direction, End,
    Food, Genome, Grid, Ground, Group, Rng, Sense, TickStats,
};
use rand::{RngExt, SeedableRng, seq::SliceRandom};

#[derive(Clone)]
pub struct World {
    config: Config,
    rng: Rng,
    tick: u64,
    grid: Grid,
    ground: Ground,
    creatures: Vec<Creature>,
    /// For each square, the index in `creatures` of the creature on it.
    occupants: Vec<Option<usize>>,
    /// The smell of creatures. `None` if no creature has a sense for it.
    creature_smell: Option<SmellMap>,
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
        let grid = Grid { width: config.world.width, height: config.world.height };
        assert!(genomes.len() <= grid.size(), "more creatures than squares");
        // Senses never change by mutation, so whether this map is needed is known from the start.
        let mut senses = genomes.iter().flat_map(|g| &g.inputs);
        let smelled = senses.any(|input| input.sense == Sense::CreatureSmell);
        let mut world = Self {
            tick: 0,
            grid,
            ground: Ground::new(&config.world, &config.energy, grid, &mut rng),
            creatures: Vec::with_capacity(genomes.len()),
            occupants: vec![None; grid.size()],
            creature_smell: smelled.then(|| SmellMap::new(&config.world.smell, grid)),
            next_id: 0,
            stats: TickStats::default(),
            ended: Vec::new(),
            rng,
            config,
        };
        for genome in genomes {
            let position = loop {
                let position = world.rng.random_range(0..grid.size());
                if world.occupants[position].is_none() {
                    break position;
                }
            };
            let id = world.new_id();
            let creature = Creature::first(id, position, world.random_direction(), genome);
            let i = world.add(creature);
            world.change_energy(i, Cause::Start, world.config.energy.start);
        }
        world.count();
        world
    }

    pub fn config(&self) -> &Config {
        &self.config
    }

    pub fn tick(&self) -> u64 {
        self.tick
    }

    pub fn grid(&self) -> Grid {
        self.grid
    }

    pub fn ground(&self) -> &Ground {
        &self.ground
    }

    /// The living, in no particular order.
    pub fn creatures(&self) -> &[Creature] {
        &self.creatures
    }

    /// The creature on a square.
    pub fn creature_at(&self, position: usize) -> Option<&Creature> {
        self.occupants[position].map(|i| &self.creatures[i])
    }

    /// The creature on the square ahead of this one.
    pub fn creature_ahead(&self, creature: &Creature) -> Option<&Creature> {
        self.index_ahead(creature).map(|i| &self.creatures[i])
    }

    /// How strongly creatures smell here, including any on this square. 0 if no creature has a sense
    /// for it.
    pub fn creature_smell_at(&self, position: usize) -> f64 {
        self.creature_smell.as_ref().map_or(0.0, |map| map.at(position))
    }

    /// Whether this creature gives off a smell now.
    pub fn smells(&self, creature: &Creature) -> bool {
        self.config.signal.is_none() || creature.signaling
    }

    /// Statistics for the latest tick.
    pub fn stats(&self) -> &TickStats {
        &self.stats
    }

    /// Records of creatures that ended since this was last called. Call it regularly in long runs,
    /// because they pile up.
    pub fn take_ended(&mut self) -> Vec<CreatureRecord> {
        std::mem::take(&mut self.ended)
    }

    /// Advances the world by one tick, in the order given in `SPEC.md`.
    pub fn step(&mut self) {
        self.tick += 1;
        self.stats = TickStats { tick: self.tick, ..TickStats::default() };
        let energy_before: Vec<f64> = if self.config.learning.is_some() {
            self.creatures.iter().map(Creature::energy).collect()
        } else {
            Vec::new()
        };
        self.read_inputs();
        self.choose_actions();
        self.record_choices();
        self.carry_out_actions();
        self.charge_costs();
        self.learn(&energy_before);
        self.remove_dead();
        self.split();
        self.ground.step(&mut self.rng);
        self.count();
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

    fn choose_actions(&mut self) {
        let keep = self.config.learning.as_ref().map(|l| l.keep);
        for creature in &mut self.creatures {
            let keep = keep.filter(|_| creature.genome.learning_rate > 0.0);
            creature.network.update(self.config.network.steepness, keep, &mut self.rng);
            creature.last_action =
                creature.network.choose(Group::Body, keep, &mut self.rng).unwrap_or(Action::Wait);
            creature.too_tired_for = None;
            creature.chose_signal = self.config.signal.is_some()
                && creature.network.choose(Group::Voice, keep, &mut self.rng) == Some(Action::Signal);
        }
    }

    /// Counts what creatures chose, by what was around them. See `SensedActions`.
    fn record_choices(&mut self) {
        for creature in &self.creatures {
            let add = |counts: &mut ByAction| {
                counts.add(creature.last_action);
                if creature.chose_signal {
                    counts.add(Action::Signal);
                }
            };
            let here = self.ground.food_at(creature.position);
            let ahead = self.grid.neighbor(creature.position, creature.facing);
            let actions = &mut self.stats.actions;
            match here {
                Some(Food::A) => add(&mut actions.food_here),
                Some(Food::B) => add(&mut actions.food_b_here),
                None => add(&mut actions.no_food_here),
            }
            if here.is_some_and(|food| self.ground.food_energy(creature.position, food) < 0.0) {
                add(&mut actions.toxic_here);
            }
            if self.ground.food_at(ahead) == Some(Food::A) {
                add(&mut actions.food_ahead);
            } else {
                add(&mut actions.no_food_ahead);
            }
            if here.is_none()
                && let Some(other) = self.occupants[ahead]
            {
                add(&mut actions.creature_ahead);
                if creature.is_sibling_of(&self.creatures[other]) {
                    add(&mut actions.sibling_ahead);
                }
            }
        }
    }

    fn carry_out_actions(&mut self) {
        // The signals of the last tick have been sensed by now.
        (0..self.creatures.len()).for_each(|i| self.silence(i));
        let mut order: Vec<usize> = (0..self.creatures.len()).collect();
        order.shuffle(&mut self.rng);
        for i in order {
            let creature = &mut self.creatures[i];
            if creature.eaten {
                continue;
            }
            let action = creature.last_action;
            let cost = action.cost(&self.config);
            if self.config.fatigue.as_ref().is_some_and(|f| creature.is_too_tired(cost, f)) {
                creature.last_action = Action::Wait;
                creature.too_tired_for = Some(action);
                self.stats.too_tired.add(action);
            } else {
                action.perform(self, i);
            }
            if self.creatures[i].chose_signal {
                if self.is_too_tired_to_signal(&self.creatures[i]) {
                    self.stats.too_tired.add(Action::Signal);
                } else {
                    Action::Signal.perform(self, i);
                }
            }
        }
    }

    /// Whether the fatigue of a signal, on top of its other action, would take it above the limit.
    fn is_too_tired_to_signal(&self, creature: &Creature) -> bool {
        let (Some(fatigue), Some(signal)) = (&self.config.fatigue, &self.config.signal) else { return false };
        let other = creature.last_action.cost(&self.config);
        signal.fatigue > 0.0 && creature.is_too_tired(other + signal.fatigue, fatigue)
    }

    pub(crate) fn signal(&mut self, i: usize) {
        self.creatures[i].signaling = true;
        self.add_smell(self.creatures[i].position);
    }

    /// Ends a creature's signal, if it is giving one off.
    fn silence(&mut self, i: usize) {
        if std::mem::take(&mut self.creatures[i].signaling) {
            self.remove_smell(self.creatures[i].position);
        }
    }

    pub(crate) fn turn(&mut self, i: usize, new: fn(Direction) -> Direction) {
        self.creatures[i].facing = new(self.creatures[i].facing);
    }

    pub(crate) fn move_forward(&mut self, i: usize) {
        let from = self.creatures[i].position;
        let to = self.grid.neighbor(from, self.creatures[i].facing);
        if self.occupants[to].is_none() {
            self.occupants[from] = None;
            self.occupants[to] = Some(i);
            self.creatures[i].position = to;
            if self.smells(&self.creatures[i]) {
                self.remove_smell(from);
                self.add_smell(to);
            }
        }
    }

    pub(crate) fn eat(&mut self, i: usize) {
        let position = self.creatures[i].position;
        if let Some(food) = self.ground.eat(position) {
            let cause = if food == Food::A { Cause::Food } else { Cause::FoodB };
            self.change_energy(i, cause, self.ground.food_energy(position, food));
        } else if let Some(attack) = self.config.attack.clone()
            && let Some(victim) = self.index_ahead(&self.creatures[i])
        {
            self.attack(&attack, i, victim);
        }
    }

    fn attack(&mut self, attack: &AttackConfig, i: usize, victim: usize) {
        let chance = attack.chance(self.creatures[i].energy(), self.creatures[victim].energy());
        self.change_energy(i, Cause::Attack, -attack.cost);
        self.stats.attacks += 1;
        if self.rng.random::<f64>() < chance {
            // Below 0 if it just lost an attack of its own.
            let energy = self.creatures[victim].energy();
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
            let cost = action.cost(&self.config);
            self.change_energy(i, Cause::Tick, -self.config.energy.tick_cost);
            self.change_energy(i, action.cause(), -cost);
            let mut tiring = cost;
            if let Some(signal) = self.config.signal.as_ref().filter(|_| self.creatures[i].signaling) {
                tiring += signal.fatigue;
                self.change_energy(i, Action::Signal.cause(), -signal.cost);
            }
            if let Some(fatigue) = &self.config.fatigue {
                self.creatures[i].tire(tiring, fatigue);
            }
        }
    }

    /// Creatures about to starve are left out.
    fn learn(&mut self, energy_before: &[f64]) {
        let Some(learning) = &self.config.learning else { return };
        for (creature, &before) in self.creatures.iter_mut().zip(energy_before) {
            let rate = creature.genome.learning_rate;
            if creature.energy() > 0.0 && rate > 0.0 {
                let change = (creature.energy() / before).ln();
                creature.network.learn(rate, learning.bias_share, change);
            }
        }
    }

    fn remove_dead(&mut self) {
        // Backwards, so that filling a gap from the end never skips a creature.
        for i in (0..self.creatures.len()).rev() {
            let age = self.tick - self.creatures[i].birth_tick;
            let end = if self.creatures[i].eaten {
                End::Eaten
            } else if self.creatures[i].energy() <= 0.0 {
                End::Starved
            } else if let Some(lifespan) = &self.config.lifespan
                && self.rng.random::<f64>() < lifespan.chance_of_death(age)
            {
                self.stats.deaths_of_age += 1;
                End::OldAge
            } else {
                continue;
            };
            self.change_energy(i, Cause::Death, -self.creatures[i].energy());
            let creature = self.creatures.swap_remove(i);
            self.occupants[creature.position] = None;
            if self.smells(&creature) {
                self.remove_smell(creature.position);
            }
            if let Some(moved) = self.creatures.get(i) {
                self.occupants[moved.position] = Some(i);
            }
            self.stats.deaths += 1;
            self.ended.push(creature.record(Some((self.tick, end))));
        }
    }

    fn split(&mut self) {
        let mut able: Vec<usize> = (0..self.creatures.len())
            .filter(|&i| self.config.splitting.chance(self.creatures[i].energy()) > 0.0)
            .collect();
        able.shuffle(&mut self.rng);
        for i in able {
            let position = self.creatures[i].position;
            let mut free = [0; 4];
            let mut count = 0;
            for direction in Direction::ALL {
                let square = self.grid.neighbor(position, direction);
                // In a world 2 squares wide, two directions lead to the same square.
                if self.occupants[square].is_none() && !free[..count].contains(&square) {
                    free[count] = square;
                    count += 1;
                }
            }
            let chance = self.config.splitting.chance(self.creatures[i].energy());
            if count > 0 && self.rng.random_bool(chance) {
                let other = free[self.rng.random_range(0..count)];
                self.split_into(i, other);
            }
        }
    }

    /// Replaces a creature with two offspring: one on its square, one on `other`.
    fn split_into(&mut self, i: usize, other: usize) {
        self.change_energy(i, Cause::Split, -self.config.splitting.cost);
        let share = self.creatures[i].energy() / 2.0;
        self.change_energy(i, Cause::Inherit, -2.0 * share);
        self.ended.push(self.creatures[i].record(Some((self.tick, End::Split))));

        let pass_on = self.config.learning.as_ref().is_some_and(|l| l.pass_on);
        let parent = &self.creatures[i];
        let genome = if pass_on { parent.network.learned(&parent.genome) } else { parent.genome.clone() };
        let first = self.offspring(i, self.creatures[i].position, &genome);
        let second = self.offspring(i, other, &genome);
        // Offspring start out silent.
        self.silence(i);
        self.creatures[i] = first;
        let j = self.add(second);
        self.change_energy(i, Cause::Inherit, share);
        self.change_energy(j, Cause::Inherit, share);
        self.stats.splits += 1;
        self.stats.births += 2;
    }

    /// A mutated successor of the creature at this index, not yet in the world.
    fn offspring(&mut self, i: usize, position: usize, genome: &Genome) -> Creature {
        let genome = genome.mutated(&self.config.mutation, &self.config.network, &mut self.rng);
        let (id, facing) = (self.new_id(), self.random_direction());
        self.creatures[i].offspring(id, self.tick, position, facing, genome)
    }

    fn new_id(&mut self) -> CreatureId {
        self.next_id += 1;
        self.next_id - 1
    }

    fn random_direction(&mut self) -> Direction {
        Direction::ALL[self.rng.random_range(0..4)]
    }

    /// Puts a creature on its square, and returns its index.
    fn add(&mut self, creature: Creature) -> usize {
        let i = self.creatures.len();
        self.occupants[creature.position] = Some(i);
        if self.smells(&creature) {
            self.add_smell(creature.position);
        }
        self.creatures.push(creature);
        i
    }

    fn add_smell(&mut self, position: usize) {
        if let Some(smell) = &mut self.creature_smell {
            smell.add(position);
        }
    }

    fn remove_smell(&mut self, position: usize) {
        if let Some(smell) = &mut self.creature_smell {
            smell.remove(position);
        }
    }

    /// The index of the living creature on the square ahead of this one.
    fn index_ahead(&self, creature: &Creature) -> Option<usize> {
        let ahead = self.grid.neighbor(creature.position, creature.facing);
        self.occupants[ahead].filter(|&i| !self.creatures[i].eaten)
    }

    fn change_energy(&mut self, i: usize, cause: Cause, amount: f64) {
        self.creatures[i].change_energy(cause, amount, &mut self.stats);
    }

    fn count(&mut self) {
        self.stats.creatures = self.creatures.len();
        self.stats.food = self.ground.pieces(Food::A);
        self.stats.food_b = self.ground.pieces(Food::B);
        self.stats.energy = self.creatures.iter().map(Creature::energy).sum();
    }
}
