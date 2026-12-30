//! Shared parts of the experiments. Each experiment has a folder with its program,
//! its results for every seed, and notes on what they show.

pub mod wiring;

use alf_core::{
    Action, Cause, Config, Food, Genome, MutationConfig, NeuronGene, Sense, SensedActions, World,
};
use rayon::prelude::*;
use serde::Serialize;
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

/// How many genomes stand for a population.
pub const SAMPLE: usize = 100;

/// Writes an experiment's files to its folder.
pub struct Output {
    rows: BufWriter<File>,
}

impl Output {
    /// Writes `setup.json`: the code used, and everything the program varies.
    pub fn new(name: &str, setup: &impl Serialize) -> Self {
        #[derive(Serialize)]
        struct Setup<'a, T> {
            commit: Option<String>,
            /// True if the simulation or experiment code differed from that commit.
            uncommitted_changes: bool,
            #[serde(flatten)]
            setup: &'a T,
        }
        let code = [
            "core",
            "experiments/src",
            "experiments/Cargo.toml",
            "experiments/*/main.rs",
            "Cargo.toml",
            "Cargo.lock",
        ];
        let status = git(&[&["status", "--porcelain", "--"], code.as_slice()].concat());
        let setup = Setup {
            commit: git(&["rev-parse", "HEAD"]),
            uncommitted_changes: status.is_none_or(|s| !s.is_empty()),
            setup,
        };
        let folder: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join(name);
        let json = serde_json::to_string_pretty(&setup).expect("setup is valid JSON");
        fs::write(folder.join("setup.json"), json + "\n").expect("can write setup.json");
        let rows = File::create(folder.join("results.jsonl")).expect("can write results.jsonl");
        Self { rows: BufWriter::new(rows) }
    }

    /// Adds a line to `results.jsonl`.
    pub fn row(&mut self, row: &impl Serialize) {
        serde_json::to_writer(&mut self.rows, row).expect("can write results");
        self.rows.write_all(b"\n").expect("can write results");
    }
}

fn git(args: &[&str]) -> Option<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent()?;
    let output = Command::new("git").arg("-C").arg(root).args(args).output().ok()?;
    output.status.success().then(|| String::from_utf8_lossy(&output.stdout).trim().to_string())
}

/// The default world of 2026-12-27, read from a file so that later changes to the defaults don't alter
/// results. Food is sparse, because there are fewer pieces and each is worth more.
pub fn sparse_world() -> Config {
    let mut config: Config =
        serde_json::from_str(include_str!("../smell-config.json")).expect("smell-config.json is valid");
    config.energy.food = 30.0;
    config.world.food_growth = 0.002;
    config.world.smell.half = 1.0;
    config
}

/// The sparse world with pieces worth this much. Food grows more often to match, so that the ground
/// gives the same energy, and smells and wears as much per unit of energy.
pub fn small_meals(meal: f64) -> Config {
    let mut config = sparse_world();
    let more = config.energy.food / meal;
    config.energy.food = meal;
    config.world.food_growth *= more;
    config.world.smell.half *= more;
    config.world.wear.as_mut().expect("this world has wear").per_meal /= more;
    config
}

/// The usual mutation, but connections and rates of adapting are redrawn a third as often. Networks
/// that work last longer this way (F24).
pub fn gentle_rewiring() -> MutationConfig {
    let usual = MutationConfig::default();
    MutationConfig {
        connection_redraw: usual.connection_redraw / 3.0,
        rate_redraw: usual.rate_redraw / 3.0,
        ..usual
    }
}

/// No mutation at all.
pub fn still() -> MutationConfig {
    MutationConfig {
        connection_redraw: 0.0,
        bias_sd: 0.0,
        weight_sd: 0.0,
        rate_redraw: 0.0,
        learning_rate_sd: 0.0,
    }
}

/// What creatures did over the last tenth of a run. Shares are of creature-ticks.
#[derive(Clone, Debug, Serialize)]
pub struct Habits {
    pub creatures: f64,
    /// Squares with food.
    pub food: f64,
    pub chose_rest: f64,
    /// Share of creature-ticks spent trying to move, whether or not they were too tired.
    pub chose_move: f64,
    /// Average growth rate under a creature, relative to the whole world's average.
    pub fertility_here: f64,
    pub too_tired: f64,
    /// Energy spent per creature per tick.
    pub energy: f64,
    pub eat_on_food: Option<f64>,
    pub eat_off_food: Option<f64>,
    /// Share that chose rest with fatigue up to 2, up to 7, and above 7.
    pub rest_by_fatigue: Option<[Option<f64>; 3]>,
}

pub struct Evolved {
    pub seed: u64,
    /// Genomes at each requested tick that the population lived to see.
    pub samples: Vec<Vec<Genome>>,
    /// `None` if it died out.
    pub habits: Option<Habits>,
    pub extinct_tick: Option<u64>,
}

/// Evolves a random population and samples it at the given ticks. Ends at the last one.
pub fn evolve(config: &Config, seed: u64, sample_at: &[u64]) -> Evolved {
    let ticks = *sample_at.last().expect("at least one tick to sample");
    let mut world = World::new(config.clone(), seed);
    let mut samples = Vec::new();
    let mut watch = Watch::default();
    while world.tick() < ticks && !world.creatures().is_empty() {
        if world.tick() >= ticks - ticks / 10 {
            watch.step(&mut world);
        } else {
            world.step();
        }
        world.take_ended();
        if sample_at.contains(&world.tick()) && !world.creatures().is_empty() {
            samples.push(sample(&world));
        }
    }
    let habits = (!world.creatures().is_empty()).then(|| watch.habits(ticks / 10));
    let extinct_tick = world.creatures().is_empty().then(|| world.tick());
    Evolved { seed, samples, habits, extinct_tick }
}

/// Evenly spaced living creatures, repeating some if there are too few.
pub fn sample(world: &World) -> Vec<Genome> {
    let living = world.creatures();
    (0..SAMPLE).map(|i| living[i * living.len() / SAMPLE].genome.clone()).collect()
}

/// Evolves every configuration with every seed from 1.
pub fn evolve_all(configs: &[Config], seeds: u64, sample_at: &[u64]) -> Vec<Vec<Evolved>> {
    let jobs: Vec<_> = configs.iter().flat_map(|c| (1..=seeds).map(move |seed| (c, seed))).collect();
    let mut results = jobs.into_par_iter().map(|(c, seed)| evolve(c, seed, sample_at)).collect::<Vec<_>>();
    let mut groups = Vec::new();
    while !results.is_empty() {
        let rest = results.split_off(seeds as usize);
        groups.push(results);
        results = rest;
    }
    groups
}

#[derive(Default)]
struct Watch {
    actions: SensedActions,
    creature_ticks: f64,
    food: f64,
    fertility: f64,
    too_tired: f64,
    spent: f64,
    /// (creature-ticks, chosen rests) by fatigue.
    by_fatigue: [(f64, f64); 3],
    fatigue_on: bool,
}

impl Watch {
    fn step(&mut self, world: &mut World) {
        self.fatigue_on = world.config().fatigue.is_some();
        let before: BTreeMap<_, _> = if self.fatigue_on {
            world.creatures().iter().map(|c| (c.id, c.fatigue())).collect()
        } else {
            BTreeMap::new()
        };
        world.step();
        let stats = world.stats();
        self.actions.merge(&stats.actions);
        self.creature_ticks += (stats.actions.food_here.total() + stats.actions.no_food_here.total()) as f64;
        self.food += stats.food as f64;
        let living = world.creatures();
        self.fertility +=
            living.iter().map(|c| world.ground().fertility_at(c.position, Food::A)).sum::<f64>()
                / living.len().max(1) as f64;
        self.too_tired += stats.too_tired.total() as f64;
        for cause in [Cause::Tick, Cause::Wait, Cause::Turn, Cause::Eat, Cause::Move] {
            self.spent -= stats.energy_changes.get(cause);
        }
        for creature in world.creatures() {
            let Some(&fatigue) = before.get(&creature.id) else { continue };
            let group = &mut self.by_fatigue[usize::from(fatigue > 2.0) + usize::from(fatigue > 7.0)];
            group.0 += 1.0;
            if creature.last_action == Action::Wait && creature.too_tired_for.is_none() {
                group.1 += 1.0;
            }
        }
    }

    fn habits(&self, ticks: u64) -> Habits {
        let moves = self.actions.food_here.get(Action::MoveForward)
            + self.actions.no_food_here.get(Action::MoveForward);
        let rests = self.actions.food_here.get(Action::Wait) + self.actions.no_food_here.get(Action::Wait);
        Habits {
            creatures: self.creature_ticks / ticks as f64,
            food: self.food / ticks as f64,
            chose_rest: rests as f64 / self.creature_ticks,
            chose_move: moves as f64 / self.creature_ticks,
            fertility_here: self.fertility / ticks as f64,
            too_tired: self.too_tired / self.creature_ticks,
            energy: self.spent / self.creature_ticks,
            eat_on_food: self.actions.food_here.share(Action::Eat),
            eat_off_food: self.actions.no_food_here.share(Action::Eat),
            rest_by_fatigue: self
                .fatigue_on
                .then(|| self.by_fatigue.map(|(all, rests)| (all > 0.0).then_some(rests / all))),
        }
    }
}

/// Puts two groups in one fresh world and returns the first group's share of the
/// living at the end, or `None` if everything died.
pub fn compete(config: &Config, seed: u64, first: &[Genome], second: &[Genome], ticks: u64) -> Option<f64> {
    let genomes = first.iter().chain(second).cloned().collect();
    let mut world = World::with_genomes(config.clone(), seed, genomes);
    while world.tick() < ticks && !world.creatures().is_empty() {
        world.step();
        world.take_ended();
    }
    let living = world.creatures();
    let ours = living.iter().filter(|c| (c.ancestor as usize) < first.len()).count();
    (!living.is_empty()).then_some(ours as f64 / living.len() as f64)
}

/// One shared world.
#[derive(Serialize)]
pub struct Contest {
    pub first_seed: u64,
    pub second_seed: u64,
    pub world_seed: u64,
    pub first_share: Option<f64>,
}

/// Pairs each population of one kind with one of the other kind from a different seed,
/// using the sample at this index. Skips pairs in which either had died out.
pub fn compete_all(
    config: &Config,
    first: &[Evolved],
    second: &[Evolved],
    sample: usize,
    ticks: u64,
) -> Vec<Contest> {
    (0..first.len())
        .into_par_iter()
        .filter_map(|i| {
            let (a, b) = (&first[i], &second[(i + 7) % second.len()]);
            let world_seed = 5_000_000 + i as u64;
            let first_share =
                compete(config, world_seed, a.samples.get(sample)?, b.samples.get(sample)?, ticks);
            Some(Contest { first_seed: a.seed, second_seed: b.seed, world_seed, first_share })
        })
        .collect()
}

/// "ahead in 20 of 40, mean share 0.51"
pub fn summary(shares: impl Iterator<Item = Option<f64>>) -> String {
    let shares: Vec<f64> = shares.flatten().collect();
    let ahead = shares.iter().filter(|&&s| s > 0.5).count();
    format!("ahead in {ahead} of {}, mean share {:.2}", shares.len(), mean(shares.iter().copied()))
}

pub fn mean(values: impl Iterator<Item = f64>) -> f64 {
    let (sum, count) = values.fold((0.0, 0), |(sum, count), v| (sum + v, count + 1));
    sum / f64::from(count)
}

/// An average over populations, its standard error, and the number of populations.
pub fn over_populations(values: impl Iterator<Item = f64>) -> (f64, f64, usize) {
    let values: Vec<f64> = values.filter(|v| v.is_finite()).collect();
    let average = mean(values.iter().copied());
    let variance = mean(values.iter().map(|v| (v - average).powi(2)));
    (average, (variance / (values.len() as f64 - 1.0)).sqrt(), values.len())
}

/// The average share of the first kind, and its standard error. Seeds go from 1 to `seeds`. Each
/// population takes part in several contests, so the error combines the variation among populations of
/// either kind.
pub fn share_by_population(contests: &[Contest], seeds: u64) -> (f64, f64) {
    let by = |seed: fn(&Contest) -> u64| {
        over_populations(
            (1..=seeds).map(|s| mean(contests.iter().filter(|c| seed(c) == s).filter_map(|c| c.first_share))),
        )
    };
    let (first, second) = (by(|c| c.first_seed), by(|c| c.second_seed));
    (first.0, first.1.hypot(second.1))
}

/// A copy without its connections from a sense. `usual` is what the sense reads on average, and
/// neurons that don't adapt still receive that much, so that they lose only the information.
///
/// Neurons that adapt get nothing instead. They would get used to a steady amount, but only some time
/// after birth, so they also lose a push early in life.
pub fn without_sense(genome: &Genome, sense: Sense, usual: f64) -> Genome {
    without_sense_where(genome, sense, usual, |_| true)
}

/// The same, but only for neurons whose rate of adapting is one of `cut`.
pub fn without_sense_where(genome: &Genome, sense: Sense, usual: f64, cut: impl Fn(f64) -> bool) -> Genome {
    let mut genome = genome.clone();
    let input = genome.inputs.iter().find(|i| i.sense == sense).expect("a sense they have").id;
    let cut: Vec<_> = genome.neurons.iter().filter(|n| cut(n.rate)).map(|n| n.id).collect();
    for neuron in genome.neurons.iter_mut().filter(|n| n.rate == 0.0 && cut.contains(&n.id)) {
        let weights = genome.connections.iter().filter(|c| (c.0, c.1) == (input, neuron.id));
        neuron.bias += usual * weights.map(|c| c.2).sum::<f64>();
    }
    genome.connections.retain(|c| c.0 != input || !cut.contains(&c.1));
    genome
}

/// A copy that receives a constant amount in place of a sense, so that it loses only the information.
/// A hidden neuron whose output is always 1 takes the place of the input. It arrives a tick late, so
/// a newborn creature gets nothing in its first tick. Only for creatures with sigmoid neurons.
pub fn with_constant_sense(genome: &Genome, sense: Sense, constant: f64) -> Genome {
    let mut genome = genome.clone();
    let input = genome.inputs.iter().find(|i| i.sense == sense).expect("a sense they have").id;
    let ids = genome.inputs.iter().map(|i| i.id).chain(genome.neurons.iter().map(|n| n.id));
    let id = ids.max().expect("has inputs") + 1;
    genome.neurons.push(NeuronGene { id, action: None, bias: 1e6, rate: 0.0 });
    for connection in genome.connections.iter_mut().filter(|c| c.0 == input) {
        connection.0 = id;
        connection.2 *= constant;
    }
    genome
}

/// One line of averages over the populations that survived.
pub fn describe_habits(group: &[Evolved]) -> String {
    let alive: Vec<_> = group.iter().filter_map(|e| e.habits.as_ref()).collect();
    let average = |f: &dyn Fn(&Habits) -> Option<f64>| mean(alive.iter().filter_map(|h| f(h)));
    let mut line = format!(
        "{} of {} survived; creatures {:.0}, food {:.0}, chose rest {:.3}, chose move {:.3}, fertility underfoot {:.2}, too tired {:.3}, energy {:.3}, eat on/off food {:.3}/{:.3}",
        alive.len(),
        group.len(),
        average(&|h| Some(h.creatures)),
        average(&|h| Some(h.food)),
        average(&|h| Some(h.chose_rest)),
        average(&|h| Some(h.chose_move)),
        average(&|h| Some(h.fertility_here)),
        average(&|h| Some(h.too_tired)),
        average(&|h| Some(h.energy)),
        average(&|h| h.eat_on_food),
        average(&|h| h.eat_off_food),
    );
    if alive.iter().any(|h| h.rest_by_fatigue.is_some()) {
        let rest = [0, 1, 2].map(|i| average(&|h| h.rest_by_fatigue?[i]));
        line +=
            &format!(", chose rest at fatigue 0-2, 2-7, 7+: {:.3} {:.3} {:.3}", rest[0], rest[1], rest[2]);
    }
    line
}
