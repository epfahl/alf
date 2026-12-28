//! Shared parts of the experiments. Each experiment has a folder with its program,
//! its results for every seed, and notes on what they show.

pub mod wiring;

use alf_core::{Action, Cause, Config, FatigueConfig, Genome, MutationConfig, Sense, SensedActions, World};
use rayon::prelude::*;
use serde::Serialize;
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

/// How many genomes stand for a population.
pub const SAMPLE: usize = 100;

/// The four actions that output neurons vote for by default.
pub const ACTIONS: [Action; 4] = [Action::TurnLeft, Action::TurnRight, Action::MoveForward, Action::Eat];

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

/// The default world as it was for the first experiments, before fatigue became part of
/// it. Read from a file so that later changes to the defaults don't alter their results.
pub fn original() -> Config {
    serde_json::from_str(include_str!("../original-config.json")).expect("original-config.json is valid")
}

/// The default world once it had uneven ground and food that decays. Also read from a file.
pub fn uneven() -> Config {
    serde_json::from_str(include_str!("../uneven-config.json")).expect("uneven-config.json is valid")
}

/// The default world once it had old age as well. Also read from a file.
pub fn aging() -> Config {
    serde_json::from_str(include_str!("../aging-config.json")).expect("aging-config.json is valid")
}

/// The default world once it had worn ground and smell. Also read from a file.
pub fn smelling() -> Config {
    serde_json::from_str(include_str!("../smell-config.json")).expect("smell-config.json is valid")
}

/// No mutation at all.
pub fn still() -> MutationConfig {
    MutationConfig {
        connection_redraw: 0.0,
        bias_sd: 0.0,
        weight_sd: 0.0,
        rate_redraw: 0.0,
        learning_rate_sd: 0.0,
        values_changed: None,
        large: None,
    }
}

/// The default world, and one where food is sparse because each piece is worth more.
pub fn smell_worlds() -> [(&'static str, Config); 2] {
    let dense = smelling();
    let mut sparse = dense.clone();
    sparse.energy.food = 30.0;
    sparse.world.food_growth = 0.002;
    sparse.world.smell.half = 1.0;
    [("default", dense), ("sparse", sparse)]
}

/// The original world with fatigue on.
pub fn with_fatigue() -> Config {
    Config {
        fatigue: Some(FatigueConfig { max: 10.0, rest_recovery: 2.0, exhausted_recovery: 1.0 }),
        ..original()
    }
}

/// The original world with fatigue on and sensed.
pub fn sensing_fatigue() -> Config {
    with_input(&with_fatigue(), Sense::Fatigue)
}

/// The same configuration with one more input.
pub fn with_input(config: &Config, sense: Sense) -> Config {
    let mut config = config.clone();
    config.network.inputs.push(sense);
    config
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
            living.iter().map(|c| world.fertility_at(c.position)).sum::<f64>() / living.len().max(1) as f64;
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

/// Median ticks until these creatures starve in a fresh world where nobody splits, up
/// to `limit`.
fn lifetime(config: &Config, seed: u64, genomes: Vec<Genome>, limit: u64) -> u64 {
    let count = genomes.len();
    let mut config = config.clone();
    config.splitting.never_at = 1e300;
    config.splitting.always_at = 2e300;
    config.lifespan = None;
    let mut world = World::with_genomes(config, seed, genomes);
    while world.tick() < limit && world.creatures().len() > count / 2 {
        world.step();
        world.take_ended();
    }
    world.tick()
}

/// How a kind of world treats its populations.
#[derive(Clone, Debug, Serialize)]
pub struct WorldTrial {
    pub seeds: u64,
    pub ticks: u64,
    pub lifetime_limit: u64,
    pub contest_ticks: u64,
    /// Each population meets the one this many seeds later, for each of these.
    pub opponents: Vec<usize>,
}

impl WorldTrial {
    /// Evolves populations in this world and measures how many last, how much longer
    /// they live than random creatures, and how clearly they differ in strength. For the
    /// last, each pair of populations competes in two worlds. If one is truly stronger
    /// it should win both; if winning is luck, the two agree half the time.
    pub fn run(&self, output: &mut Output, name: &str, config: &Config) {
        let evolved = evolve_all(std::slice::from_ref(config), self.seeds, &[self.ticks]).remove(0);
        let lifetimes: Vec<_> = evolved
            .par_iter()
            .map(|e| {
                let genomes = e.samples.first()?.clone();
                let random = World::new(config.clone(), 2_000_000 + e.seed);
                let random = random.creatures().iter().take(SAMPLE).map(|c| c.genome.clone()).collect();
                let live = |genomes| lifetime(config, 1_000_000 + e.seed, genomes, self.lifetime_limit);
                Some((live(genomes), live(random)))
            })
            .collect();
        for (e, lifetimes) in evolved.iter().zip(&lifetimes) {
            output.row(&serde_json::json!({
                "world": name, "seed": e.seed, "habits": e.habits, "extinct_tick": e.extinct_tick,
                "evolved_lifetime": lifetimes.map(|l| l.0), "random_lifetime": lifetimes.map(|l| l.1),
            }));
        }

        let pairs: Vec<_> =
            self.opponents.iter().flat_map(|&k| (0..evolved.len()).map(move |i| (i, k))).collect();
        let contests: Vec<_> = pairs
            .into_par_iter()
            .filter_map(|(i, k)| {
                let (a, b) = (&evolved[i], &evolved[(i + k) % evolved.len()]);
                let (ours, theirs) = (a.samples.first()?, b.samples.first()?);
                let world_seed = 6_000_000 + 1000 * k as u64 + i as u64;
                let shares = [world_seed, world_seed + 500_000]
                    .map(|seed| compete(config, seed, ours, theirs, self.contest_ticks));
                Some((a.seed, b.seed, shares))
            })
            .collect();
        for (first, second, shares) in &contests {
            output.row(&serde_json::json!({
                "world": name, "first_seed": first, "second_seed": second, "first_shares": shares,
            }));
        }

        println!("{name}: {}", describe_habits(&evolved));
        let median = |mut values: Vec<u64>| {
            values.sort_unstable();
            values.get(values.len() / 2).copied()
        };
        let known: Vec<_> = lifetimes.iter().flatten().collect();
        println!(
            "  median lifetime: evolved {:?}, random {:?}; evolved longer in {} of {}",
            median(known.iter().map(|l| l.0).collect()),
            median(known.iter().map(|l| l.1).collect()),
            known.iter().filter(|l| l.0 > l.1).count(),
            known.len()
        );
        let decided: Vec<_> = contests.iter().filter_map(|c| Some((c.2[0]? > 0.5, c.2[1]? > 0.5))).collect();
        let same = decided.iter().filter(|(a, b)| a == b).count();
        println!("  same winner in both worlds for {same} of {} pairs", decided.len());
    }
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

/// The share of genomes with a connection of this weight from a sense to an action.
pub fn share_wired(genomes: &[Genome], sense: Sense, action: Action, weight: i8) -> f64 {
    let wired = |g: &&Genome| {
        g.connections.iter().any(|c| {
            c.2 == f64::from(weight)
                && g.inputs.iter().any(|i| i.id == c.0 && i.sense == sense)
                && g.neurons.iter().any(|n| n.id == c.1 && n.action == Some(action))
        })
    };
    genomes.iter().filter(wired).count() as f64 / genomes.len() as f64
}
