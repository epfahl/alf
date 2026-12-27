//! What does death from old age change, above all where creatures are packed on rich
//! ground?

use alf_core::{Config, Direction, LifespanConfig, World};
use alf_experiments::{Evolved, Output, compete_all, mean, sample, summary, uneven};
use rayon::prelude::*;
use serde::Serialize;
use serde_json::json;

const SEEDS: u64 = 40;
const TICKS: u64 = 30_000;
const CONTEST_TICKS: u64 = 5000;
/// (scale, shape), after a world without old age.
const LIFESPANS: [(f64, f64); 6] =
    [(2000.0, 1.0), (500.0, 3.0), (1000.0, 3.0), (2000.0, 3.0), (4000.0, 3.0), (8000.0, 3.0)];
/// Ground is rich if an empty square regains food with at least this chance per tick. A
/// creature that stays put and only eats needs about this much to break even.
const RICH: f64 = 0.1;

/// Averages over the last tenth of a run. Rates are per 1,000 creature-ticks.
#[derive(Default, Serialize)]
struct Life {
    creatures: f64,
    births: f64,
    starved: f64,
    died_of_age: f64,
    /// Share of creatures with no free neighboring square.
    boxed_in: f64,
    /// Share of creatures that are on rich ground.
    on_rich: f64,
    births_on_rich: f64,
    boxed_in_on_rich: f64,
    /// Average energy of a creature on rich ground.
    energy_on_rich: f64,
    /// Age of the oldest creature on the last tick.
    oldest: f64,
    /// Average number of splits since the start, on the last tick.
    generation: f64,
}

fn live(config: &Config, seed: u64) -> (Evolved, Option<Life>) {
    let mut world = World::new(config.clone(), seed);
    let (mut all, mut rich) = (0.0, 0.0);
    let mut life = Life::default();
    while world.tick() < TICKS && !world.creatures().is_empty() {
        world.step();
        world.take_ended();
        if world.tick() <= TICKS - TICKS / 10 {
            continue;
        }
        life.births += world.stats().births as f64;
        life.died_of_age += world.stats().deaths_of_age as f64;
        life.starved += (world.stats().deaths - world.stats().deaths_of_age) as f64;
        for c in world.creatures() {
            let boxed_in = Direction::ALL
                .iter()
                .all(|&d| world.squares()[world.neighbor(c.position, d)].creature.is_some());
            let boxed_in = f64::from(u8::from(boxed_in));
            all += 1.0;
            life.boxed_in += boxed_in;
            if config.world.food_growth * world.fertility_at(c.position) >= RICH {
                rich += 1.0;
                life.boxed_in_on_rich += boxed_in;
                life.energy_on_rich += c.energy();
                life.births_on_rich += f64::from(u8::from(c.birth_tick == world.tick()));
            }
        }
    }
    let living = world.creatures();
    if living.is_empty() {
        let extinct_tick = Some(world.tick());
        return (Evolved { seed, samples: vec![], habits: None, extinct_tick }, None);
    }
    life.creatures = all / (TICKS / 10) as f64;
    life.births *= 1000.0 / all;
    life.starved *= 1000.0 / all;
    life.died_of_age *= 1000.0 / all;
    life.boxed_in /= all;
    life.on_rich = rich / all;
    if rich > 0.0 {
        life.births_on_rich *= 1000.0 / rich;
        life.boxed_in_on_rich /= rich;
        life.energy_on_rich /= rich;
    }
    life.oldest = living.iter().map(|c| world.tick() - c.birth_tick).max().unwrap_or(0) as f64;
    life.generation = mean(living.iter().map(|c| f64::from(c.generation)));
    (Evolved { seed, samples: vec![sample(&world)], habits: None, extinct_tick: None }, Some(life))
}

fn main() {
    let ageless = uneven();
    let mut worlds = vec![("ageless".to_string(), ageless.clone())];
    for (scale, shape) in LIFESPANS {
        let mut config = ageless.clone();
        config.lifespan = Some(LifespanConfig { scale, shape });
        worlds.push((format!("scale {scale}, shape {shape}"), config));
    }
    let setup = json!({
        "seeds": SEEDS, "ticks": TICKS, "contest_ticks": CONTEST_TICKS, "lifespans": LIFESPANS,
        "rich": RICH, "config": ageless,
    });
    let mut output = Output::new("old-age", &setup);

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
            "{name}: {} of {SEEDS} survived; creatures {:.0}; per 1,000 creature-ticks: births {:.2}, starved {:.2}, \
             died of age {:.2}; boxed in {:.2}; oldest {:.0}; generation {:.0}\n  rich ground: share there {:.2}, \
             births {:.2}, boxed in {:.2}, energy {:.0}",
            lives.len(),
            average(|l| l.creatures),
            average(|l| l.births),
            average(|l| l.starved),
            average(|l| l.died_of_age),
            average(|l| l.boxed_in),
            average(|l| l.oldest),
            average(|l| l.generation),
            average(|l| l.on_rich),
            average(|l| l.births_on_rich),
            average(|l| l.boxed_in_on_rich),
            average(|l| l.energy_on_rich),
        );
        populations.push(group.into_iter().map(|g| g.0).collect::<Vec<_>>());
    }

    // Populations that evolved with old age against those that didn't, in both worlds.
    for w in 1..worlds.len() {
        for (place, config) in [("ageless", &ageless), ("its own", &worlds[w].1)] {
            let contests = compete_all(config, &populations[w], &populations[0], 0, CONTEST_TICKS);
            for contest in &contests {
                output.row(
                    &json!({ "first": worlds[w].0, "second": "ageless", "in": place, "contest": contest }),
                );
            }
            println!(
                "{} against ageless, in {place} world: {}",
                worlds[w].0,
                summary(contests.iter().map(|c| c.first_share))
            );
        }
    }
}
