//! Do creatures use the smell of food, and how?

use alf_core::{Action, Config, Genome, Sense, World};
use alf_experiments::{Evolved, Output, compete, compete_all, mean, sample, smelling, summary};
use rayon::prelude::*;
use serde::Serialize;
use serde_json::json;
use std::collections::BTreeMap;

const SEEDS: u64 = 40;
const TICKS: u64 = 30_000;
const CONTEST_TICKS: u64 = 5000;
/// Travel is measured over this many ticks.
const SPAN: u64 = 1000;
const BINS: usize = 20;

const FOOD_SENSES: [(&str, &[Sense]); 4] = [
    ("smell", &[Sense::Smell]),
    ("directional", &[Sense::FoodAhead, Sense::FoodLeft, Sense::FoodRight]),
    ("both", &[Sense::Smell, Sense::FoodAhead, Sense::FoodLeft, Sense::FoodRight]),
    ("neither", &[]),
];
/// Pairs from `FOOD_SENSES` that compete.
const CONTESTS: [(usize, usize); 4] = [(0, 3), (1, 3), (0, 1), (2, 1)];

/// The default world, and one where food is sparse because each piece is worth more.
fn worlds() -> [(&'static str, Config); 2] {
    let dense = smelling();
    let mut sparse = dense.clone();
    sparse.energy.food = 30.0;
    sparse.world.food_growth = 0.002;
    sparse.world.smell.half = 1.0;
    [("default", dense), ("sparse", sparse)]
}

/// Averages over the last sixth of a run.
#[derive(Default, Serialize)]
struct Life {
    creatures: f64,
    food: f64,
    /// Smell where creatures are, divided by the average over the map. Above 1, they gather
    /// where food is.
    gathering: f64,
    /// Squares between a creature and its ancestor (or itself) `SPAN` ticks before.
    travel: f64,
    /// The average input from smell, whether or not they have the sense.
    sensed: f64,
    /// Share that choose to move on squares without food, where smell is in the lowest,
    /// middle, and highest third of what creatures meet.
    move_by_level: [f64; 3],
    /// Share that choose to move on after a step that made the smell weaker, and stronger.
    /// Both squares have no food, and the two are compared at the same strength of smell.
    keep_going: [f64; 2],
}

fn distance(world: &World, a: usize, b: usize) -> f64 {
    let (a, b) = (world.coordinates(a), world.coordinates(b));
    let along = |p: usize, q: usize, size: usize| p.abs_diff(q).min(size - p.abs_diff(q)) as f64;
    along(a.0, b.0, world.config().world.width).hypot(along(a.1, b.1, world.config().world.height))
}

/// (times, times it chose to move)
type Count = (f64, f64);

fn live(config: &Config, seed: u64) -> (Evolved, Option<Life>) {
    let mut world = World::new(config.clone(), seed);
    let mut life = Life::default();
    let start = TICKS - TICKS / 6;
    let (mut all, mut checks) = (0.0, 0.0);
    let mut origins: BTreeMap<u64, usize> = BTreeMap::new();
    let mut by_level: [Count; BINS] = [(0.0, 0.0); BINS];
    let mut by_change: [[Count; BINS]; 2] = [[(0.0, 0.0); BINS]; 2];
    // Before the last tick: position, and smell if there was no food there.
    let mut previous: BTreeMap<u64, (usize, Option<f64>)> = BTreeMap::new();
    while world.tick() < TICKS && !world.creatures().is_empty() {
        if world.tick() <= start {
            world.step();
            world.take_ended();
        } else {
            let sensed = |p: usize| config.world.smell.sensed(world.smell_at(p));
            let bin = |level: f64| ((level * BINS as f64) as usize).min(BINS - 1);
            // What each creature is about to act on.
            let seen: BTreeMap<u64, (usize, Option<f64>, Option<bool>)> = world
                .creatures()
                .iter()
                .map(|c| {
                    let level = (world.food_at(c.position) == 0.0).then(|| sensed(c.position));
                    let rose = previous.get(&c.id).and_then(|&(from, before)| {
                        let (now, before) = (level?, before?);
                        (from != c.position && now != before).then_some(now > before)
                    });
                    (c.id, (c.position, level, rose))
                })
                .collect();
            for c in world.creatures() {
                life.sensed += sensed(c.position);
            }
            all += world.creatures().len() as f64;
            let map = mean((0..world.squares().len()).step_by(7).map(|p| world.smell_at(p)));
            life.gathering += mean(world.creatures().iter().map(|c| world.smell_at(c.position))) / map;
            life.food += world.stats().food as f64;
            world.step();
            world.take_ended();
            for c in world.creatures() {
                let Some(&(_, Some(level), rose)) = seen.get(&c.id) else { continue };
                let moving =
                    c.last_action == Action::MoveForward || c.too_tired_for == Some(Action::MoveForward);
                let moving = f64::from(u8::from(moving));
                let add = |count: &mut Count| *count = (count.0 + 1.0, count.1 + moving);
                add(&mut by_level[bin(level)]);
                if let Some(rose) = rose {
                    add(&mut by_change[usize::from(rose)][bin(level)]);
                }
            }
            previous = seen.into_iter().map(|(id, (position, level, _))| (id, (position, level))).collect();
            for c in world.creatures().iter().filter(|c| c.birth_tick == world.tick()) {
                if let Some(&origin) = c.parent.and_then(|p| origins.get(&p)) {
                    origins.insert(c.id, origin);
                }
            }
        }
        if world.tick() > start
            && (world.tick() - start).is_multiple_of(SPAN)
            && !world.creatures().is_empty()
        {
            let travelled: Vec<f64> = world
                .creatures()
                .iter()
                .filter_map(|c| Some(distance(&world, c.position, *origins.get(&c.id)?)))
                .collect();
            if !travelled.is_empty() {
                checks += 1.0;
                life.travel += mean(travelled.into_iter());
            }
            origins = world.creatures().iter().map(|c| (c.id, c.position)).collect();
        }
    }
    if world.creatures().is_empty() {
        return (Evolved { seed, samples: vec![], habits: None, extinct_tick: Some(world.tick()) }, None);
    }
    let ticks = (TICKS - start - 1) as f64;
    life.creatures = all / ticks;
    life.food /= ticks;
    life.gathering /= ticks;
    life.sensed /= all;
    life.travel /= checks;
    life.move_by_level = thirds(&by_level);
    life.keep_going = matched(&by_change);
    (Evolved { seed, samples: vec![sample(&world)], habits: None, extinct_tick: None }, Some(life))
}

/// Shares that moved in the lowest, middle, and highest third of the times counted.
fn thirds(bins: &[Count; BINS]) -> [f64; 3] {
    let total: f64 = bins.iter().map(|b| b.0).sum();
    let mut groups = [(0.0, 0.0); 3];
    let mut passed = 0.0;
    for b in bins {
        let group = &mut groups[((passed + b.0 / 2.0) / total * 3.0).min(2.0) as usize];
        *group = (group.0 + b.0, group.1 + b.1);
        passed += b.0;
    }
    groups.map(|g| g.1 / f64::max(g.0, 1.0))
}

/// Shares that moved in each group, weighting levels of smell the same way in both.
fn matched(groups: &[[Count; BINS]; 2]) -> [f64; 2] {
    let mut sums = [0.0; 2];
    let mut weights = 0.0;
    for (a, b) in groups[0].iter().zip(&groups[1]) {
        let weight = a.0.min(b.0);
        if weight >= 20.0 {
            weights += weight;
            sums[0] += weight * a.1 / a.0;
            sums[1] += weight * b.1 / b.0;
        }
    }
    sums.map(|s| s / weights)
}

/// The same creatures, but unable to notice smell: its connections are cut, and each
/// neuron's bias is moved by what they brought on average.
fn without_smell(genomes: &[Genome], average: f64) -> Vec<Genome> {
    let cut = |g: &Genome| {
        let mut g = g.clone();
        let smells: Vec<_> = g.inputs.iter().filter(|i| i.sense == Sense::Smell).map(|i| i.id).collect();
        for c in g.connections.iter().filter(|c| smells.contains(&c.0)) {
            let neuron = g.neurons.iter_mut().find(|n| n.id == c.1).expect("a connection leads to a neuron");
            neuron.bias += f64::from(c.2) * average;
        }
        g.connections.retain(|c| !smells.contains(&c.0));
        g
    };
    genomes.iter().map(cut).collect()
}

fn main() {
    let worlds = worlds();
    let names: Vec<_> = FOOD_SENSES.iter().map(|k| k.0).collect();
    let setup = json!({
        "seeds": SEEDS, "ticks": TICKS, "contest_ticks": CONTEST_TICKS, "span": SPAN, "kinds": names,
        "worlds": worlds.iter().map(|w| json!({ "name": w.0, "config": w.1 })).collect::<Vec<_>>(),
    });
    let mut output = Output::new("smell", &setup);
    for (place, base) in &worlds {
        let configs = FOOD_SENSES.map(|(_, senses)| {
            let mut config = base.clone();
            config.network.inputs = [&[Sense::FoodHere, Sense::Energy, Sense::Fatigue], senses].concat();
            config
        });
        let jobs: Vec<_> = configs.iter().flat_map(|c| (1..=SEEDS).map(move |seed| (c, seed))).collect();
        let mut runs: Vec<_> = jobs.into_par_iter().map(|(c, seed)| live(c, seed)).collect();
        let mut kinds = Vec::new();
        for name in &names {
            let group: Vec<_> = runs.drain(..SEEDS as usize).collect();
            for (e, life) in &group {
                output.row(&json!({
                    "world": place, "kind": name, "seed": e.seed, "extinct_tick": e.extinct_tick, "life": life,
                }));
            }
            let lives: Vec<&Life> = group.iter().filter_map(|g| g.1.as_ref()).collect();
            let average =
                |f: &dyn Fn(&Life) -> f64| mean(lives.iter().map(|l| f(l)).filter(|v| v.is_finite()));
            println!(
                "{place}, {name}: {} of {SEEDS} survived; creatures {:.0}, food {:.0}, gathering {:.2}, travel {:.1}, \
                 sensed {:.2}; move at low, middle, high smell {:.2} {:.2} {:.2}; keep going after weaker {:.3}, \
                 stronger {:.3}",
                lives.len(),
                average(&|l| l.creatures),
                average(&|l| l.food),
                average(&|l| l.gathering),
                average(&|l| l.travel),
                average(&|l| l.sensed),
                average(&|l| l.move_by_level[0]),
                average(&|l| l.move_by_level[1]),
                average(&|l| l.move_by_level[2]),
                average(&|l| l.keep_going[0]),
                average(&|l| l.keep_going[1]),
            );
            kinds.push(group);
        }

        // Intact creatures against the same ones unable to notice smell.
        for k in [0, 2] {
            let shares: Vec<_> = kinds[k]
                .par_iter()
                .filter_map(|(e, life)| {
                    let genomes = e.samples.first()?;
                    let cut = without_smell(genomes, life.as_ref()?.sensed);
                    Some((e.seed, compete(base, 7_000_000 + e.seed, genomes, &cut, CONTEST_TICKS)))
                })
                .collect();
            for (seed, share) in &shares {
                output.row(
                    &json!({ "world": place, "intact": names[k], "seed": seed, "share_against_cut": share }),
                );
            }
            println!(
                "{place}, {} against the same without smell: {}",
                names[k],
                summary(shares.iter().map(|s| s.1))
            );
        }
        let populations: Vec<Vec<Evolved>> =
            kinds.into_iter().map(|k| k.into_iter().map(|g| g.0).collect()).collect();
        for (a, b) in CONTESTS {
            let contests = compete_all(base, &populations[a], &populations[b], 0, CONTEST_TICKS);
            for contest in &contests {
                output.row(
                    &json!({ "world": place, "first": names[a], "second": names[b], "contest": contest }),
                );
            }
            println!(
                "{place}, {} against {}: {}",
                names[a],
                names[b],
                summary(contests.iter().map(|c| c.first_share))
            );
        }
    }
}
