//! If eating wears out the ground, do creatures migrate?

use alf_core::{Action, Config, Direction, WearConfig, World};
use alf_experiments::{Evolved, Output, aging, compete_all, mean, sample, summary};
use rayon::prelude::*;
use serde::Serialize;
use serde_json::json;
use std::collections::BTreeMap;

const SEEDS: u64 = 40;
const TICKS: u64 = 20_000;
const CONTEST_TICKS: u64 = 5000;
/// (condition lost per meal, recovery ticks), after a world without wear. Old age allows
/// about 1,000 ticks.
const WEAR: [(f64, f64); 7] = [
    (0.05, 300.0),
    (0.05, 1000.0),
    (0.05, 3000.0),
    (0.05, 10_000.0),
    (0.2, 300.0),
    (0.2, 1000.0),
    (0.2, 3000.0),
];
/// Travel is measured over this many ticks, and the map is split into blocks this wide to
/// see whether the same places stay crowded.
const SPAN: u64 = 1000;
const BLOCK: usize = 10;

/// Averages over the last quarter of a run.
#[derive(Default, Serialize)]
struct Life {
    creatures: f64,
    /// Distance in squares between a living creature and its ancestor (or itself) `SPAN`
    /// ticks before.
    travel: f64,
    /// Correlation between the number of creatures in each block now and `SPAN` ticks before.
    /// 1 if the crowds stay where they are, 0 if the places are unrelated.
    same_places: f64,
    /// Share of creature-ticks spent trying to move.
    chose_move: f64,
    boxed_in: f64,
    energy: f64,
    /// Average condition of the ground under creatures, and of all squares.
    condition_here: f64,
    condition: f64,
    /// Per 1,000 creature-ticks.
    starved: f64,
}

/// Distance the short way around the edges.
fn distance(world: &World, a: usize, b: usize) -> f64 {
    let (a, b) = (world.coordinates(a), world.coordinates(b));
    let along = |p: usize, q: usize, size: usize| p.abs_diff(q).min(size - p.abs_diff(q)) as f64;
    along(a.0, b.0, world.config().world.width).hypot(along(a.1, b.1, world.config().world.height))
}

fn blocks(world: &World) -> Vec<f64> {
    let across = world.config().world.width / BLOCK;
    let mut counts = vec![0.0; across * world.config().world.height / BLOCK];
    for c in world.creatures() {
        let (x, y) = world.coordinates(c.position);
        counts[y / BLOCK * across + x / BLOCK] += 1.0;
    }
    counts
}

fn correlation(a: &[f64], b: &[f64]) -> f64 {
    let (ma, mb) = (mean(a.iter().copied()), mean(b.iter().copied()));
    let sum = |f: &dyn Fn(f64, f64) -> f64| a.iter().zip(b).map(|(x, y)| f(x - ma, y - mb)).sum::<f64>();
    sum(&|x, y| x * y) / (sum(&|x, _| x * x) * sum(&|_, y| y * y)).sqrt()
}

fn live(config: &Config, seed: u64) -> (Evolved, Option<Life>) {
    let mut world = World::new(config.clone(), seed);
    let mut life = Life::default();
    let mut all = 0.0;
    let mut checks = 0.0;
    let start = TICKS - TICKS / 4;
    // Where each creature's line was at the last check, and how crowded each block was.
    let mut origins: BTreeMap<u64, usize> = BTreeMap::new();
    let mut crowds = Vec::new();
    while world.tick() < TICKS && !world.creatures().is_empty() {
        world.step();
        world.take_ended();
        let tick = world.tick();
        if tick > start {
            for c in world.creatures().iter().filter(|c| c.birth_tick == tick) {
                let origin = origins[&c.parent.expect("born from a split")];
                origins.insert(c.id, origin);
            }
            let stats = world.stats();
            life.starved += (stats.deaths - stats.deaths_of_age) as f64;
            life.chose_move += (stats.actions.food_here.get(Action::MoveForward)
                + stats.actions.no_food_here.get(Action::MoveForward)) as f64;
            for c in world.creatures() {
                all += 1.0;
                life.energy += c.energy();
                life.condition_here += world.condition_at(c.position);
                life.boxed_in += f64::from(u8::from(
                    Direction::ALL
                        .iter()
                        .all(|&d| world.squares()[world.neighbor(c.position, d)].creature.is_some()),
                ));
            }
        }
        if tick >= start && (tick - start).is_multiple_of(SPAN) && !world.creatures().is_empty() {
            let now = blocks(&world);
            if tick > start {
                checks += 1.0;
                life.travel +=
                    mean(world.creatures().iter().map(|c| distance(&world, c.position, origins[&c.id])));
                life.same_places += correlation(&crowds, &now);
                life.condition += mean((0..world.squares().len()).map(|p| world.condition_at(p)));
            }
            crowds = now;
            origins = world.creatures().iter().map(|c| (c.id, c.position)).collect();
        }
    }
    if world.creatures().is_empty() {
        return (Evolved { seed, samples: vec![], habits: None, extinct_tick: Some(world.tick()) }, None);
    }
    life.creatures = all / (TICKS / 4) as f64;
    for sum in [&mut life.chose_move, &mut life.boxed_in, &mut life.energy, &mut life.condition_here] {
        *sum /= all;
    }
    life.starved *= 1000.0 / all;
    for sum in [&mut life.travel, &mut life.same_places, &mut life.condition] {
        *sum /= checks;
    }
    (Evolved { seed, samples: vec![sample(&world)], habits: None, extinct_tick: None }, Some(life))
}

fn main() {
    let lasting = aging();
    let mut worlds = vec![("no wear".to_string(), lasting.clone())];
    for (per_meal, recovery_ticks) in WEAR {
        let mut config = lasting.clone();
        config.world.wear = Some(WearConfig { per_meal, recovery_ticks });
        worlds.push((format!("{per_meal} per meal, recovery {recovery_ticks}"), config));
    }
    let setup = json!({
        "seeds": SEEDS, "ticks": TICKS, "contest_ticks": CONTEST_TICKS, "wear": WEAR, "span": SPAN,
        "block": BLOCK, "config": lasting,
    });
    let mut output = Output::new("worn-ground", &setup);

    let jobs: Vec<_> = (0..worlds.len()).flat_map(|w| (1..=SEEDS).map(move |seed| (w, seed))).collect();
    let mut runs: Vec<_> = jobs.into_par_iter().map(|(w, seed)| live(&worlds[w].1, seed)).collect();
    let mut populations = Vec::new();
    for (name, _) in &worlds {
        let group: Vec<_> = runs.drain(..SEEDS as usize).collect();
        for (e, life) in &group {
            output
                .row(&json!({ "world": name, "seed": e.seed, "extinct_tick": e.extinct_tick, "life": life }));
        }
        let lives: Vec<&Life> = group.iter().filter_map(|g| g.1.as_ref()).collect();
        let average = |f: fn(&Life) -> f64| mean(lives.iter().map(|l| f(l)));
        println!(
            "{name}: {} of {SEEDS} survived; creatures {:.0}, travel {:.1}, same places {:.2}, chose move {:.2}, \
             boxed in {:.2}, energy {:.0}, starved {:.2}, condition here {:.2}, everywhere {:.2}",
            lives.len(),
            average(|l| l.creatures),
            average(|l| l.travel),
            average(|l| l.same_places),
            average(|l| l.chose_move),
            average(|l| l.boxed_in),
            average(|l| l.energy),
            average(|l| l.starved),
            average(|l| l.condition_here),
            average(|l| l.condition),
        );
        populations.push(group.into_iter().map(|g| g.0).collect::<Vec<_>>());
    }

    // Do populations from worn ground do better there, and worse on lasting ground?
    for w in 1..worlds.len() {
        for (place, config) in [("lasting ground", &lasting), ("worn ground", &worlds[w].1)] {
            let contests = compete_all(config, &populations[w], &populations[0], 0, CONTEST_TICKS);
            for contest in &contests {
                output.row(
                    &json!({ "first": worlds[w].0, "second": "no wear", "on": place, "contest": contest }),
                );
            }
            println!(
                "{} against no wear, on {place}: {}",
                worlds[w].0,
                summary(contests.iter().map(|c| c.first_share))
            );
        }
    }
}
