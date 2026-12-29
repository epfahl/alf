//! Does it pay to attack only when rich?
//!
//! The world of `eating-each-other`. Creatures are wired by hand and don't mutate. They all wander
//! and eat in the same way, and differ only in when they attack a creature ahead of them: never,
//! always, or only above some energy.

use alf_core::{Action, AttackConfig, Cause, Config, End, Genome, Sense, World};
use alf_experiments::wiring::Builder;
use alf_experiments::{Output, SAMPLE, mean, smell_worlds, still, summary};
use rayon::prelude::*;
use serde::Serialize;
use serde_json::json;

const SEEDS: u64 = 40;
const MEAL: f64 = 15.0;
/// Lead in energy that an attacker needs to succeed half of the time.
const LEADS: [f64; 3] = [0.0, 25.0, 50.0];
/// Attack only above this energy. The first is never, the second always.
const ABOVE: [f64; 6] = [f64::INFINITY, 0.0, 30.0, 45.0, 60.0, 75.0];
const WATCH_TICKS: u64 = 3000;
/// Habits are counted over the last of those ticks.
const COUNT_TICKS: u64 = 1000;
const CONTEST_TICKS: u64 = 5000;

fn world(lead: f64) -> Config {
    let [_, (_, mut config)] = smell_worlds();
    let more = config.energy.food / MEAL;
    config.energy.food = MEAL;
    config.world.food_growth *= more;
    config.world.smell.half *= more;
    config.world.wear.as_mut().expect("this world has wear").per_meal /= more;
    config.attack = Some(AttackConfig { advantage: lead, ..Default::default() });
    config.mutation = still();
    config
}

/// Weights are large, so that these neurons hardly ever do the unexpected. Only within a few units
/// of energy of the threshold is it a matter of chance whether a creature attacks.
fn wire(above: f64) -> Genome {
    let mut b = Builder::default();
    let here = b.input(Sense::FoodHere);
    let smell = b.input(Sense::Smell);
    let onward = b.adapting(Some(Action::MoveForward), 0.0, 0.2);
    let turn = b.adapting(Some(Action::TurnLeft), -0.3, 0.2);
    b.connect(smell, onward, 1);
    b.connect(smell, turn, -1);
    // Two votes to eat, so that eating wins over moving or turning.
    for _ in 0..2 {
        let eat = b.neuron(Some(Action::Eat), -4.0);
        b.connect(here, eat, 8);
    }
    if above.is_finite() {
        let ahead = b.input(Sense::CreatureAhead);
        let energy = b.input(Sense::Energy);
        for _ in 0..2 {
            // Energy is sensed divided by 100. Without a creature ahead, the total stays far below 0
            // up to 1,000 energy.
            let (per_energy, enough) = (50.0, 500.0);
            let threshold = if above > 0.0 { per_energy * above / 100.0 } else { -4.0 };
            let eat = b.neuron(Some(Action::Eat), -enough - threshold);
            b.connect(ahead, eat, enough);
            b.connect(energy, eat, if above > 0.0 { per_energy } else { 0.0 });
        }
    }
    b.genome
}

#[derive(Default, Serialize)]
struct Habits {
    creatures: f64,
    energy: f64,
    /// Share of the times that a creature off food had another ahead, in which it chose to eat.
    attacks_when_ahead: Option<f64>,
    attacks: usize,
    eaten: usize,
    /// Energy gained from prey, minus what attacks and their tries to eat cost, per attack.
    profit: Option<f64>,
}

fn watch(config: &Config, seed: u64, genome: &Genome) -> Option<Habits> {
    let mut world = World::with_genomes(config.clone(), seed, vec![genome.clone(); SAMPLE]);
    let mut habits = Habits::default();
    let ([mut ahead, mut chose], mut gained) = ([0.0; 2], 0.0);
    while world.tick() < WATCH_TICKS && !world.creatures().is_empty() {
        world.step();
        world.take_ended();
        if world.tick() <= WATCH_TICKS - COUNT_TICKS {
            continue;
        }
        let stats = world.stats();
        habits.creatures += stats.creatures as f64 / COUNT_TICKS as f64;
        habits.energy += stats.energy;
        habits.attacks += stats.attacks;
        habits.eaten += stats.eaten;
        ahead += stats.actions.creature_ahead.total() as f64;
        chose += stats.actions.creature_ahead.get(Action::Eat) as f64;
        gained += stats.energy_changes.get(Cause::Prey) + stats.energy_changes.get(Cause::Attack);
    }
    habits.energy /= habits.creatures * COUNT_TICKS as f64;
    habits.attacks_when_ahead = (ahead > 0.0).then_some(chose / ahead);
    habits.profit = (habits.attacks > 0).then_some(gained / habits.attacks as f64 - config.energy.eat_cost);
    (!world.creatures().is_empty()).then_some(habits)
}

/// The first kind's share of the living at the end, and of the creatures eaten.
fn contest(config: &Config, seed: u64, first: &Genome, second: &Genome) -> [Option<f64>; 2] {
    let genomes = [vec![first.clone(); SAMPLE], vec![second.clone(); SAMPLE]].concat();
    let mut world = World::with_genomes(config.clone(), seed, genomes);
    let first_kind = |ancestor: u64| (ancestor as usize) < SAMPLE;
    // Of the first kind, and all.
    let mut eaten = [0.0; 2];
    while world.tick() < CONTEST_TICKS && !world.creatures().is_empty() {
        world.step();
        for record in world.take_ended().iter().filter(|r| r.end == Some(End::Eaten)) {
            eaten[0] += f64::from(u8::from(first_kind(record.ancestor)));
            eaten[1] += 1.0;
        }
    }
    let ours = world.creatures().iter().filter(|c| first_kind(c.ancestor)).count() as f64;
    let share = |[part, all]: [f64; 2]| (all > 0.0).then_some(part / all);
    [share([ours, world.creatures().len() as f64]), share(eaten)]
}

fn name(above: f64) -> String {
    match above {
        f64::INFINITY => "never".into(),
        0.0 => "always".into(),
        _ => format!("above {above}"),
    }
}

fn main() {
    let kinds = ABOVE.map(|above| (name(above), wire(above)));
    let mut output = Output::new(
        "attack-when-rich",
        &json!({
            "seeds": SEEDS, "meal": MEAL, "leads": LEADS, "watch_ticks": WATCH_TICKS,
            "count_ticks": COUNT_TICKS, "contest_ticks": CONTEST_TICKS, "configs": LEADS.map(world),
            "creatures": kinds.iter().map(|k| json!({ "attacks": k.0, "genome": k.1 })).collect::<Vec<_>>(),
        }),
    );
    for lead in LEADS {
        let config = world(lead);
        println!("lead {lead}");
        for (name, genome) in &kinds {
            let watched: Vec<_> =
                (1..=SEEDS).into_par_iter().map(|seed| watch(&config, 1_000_000 + seed, genome)).collect();
            output.row(&json!({ "lead": lead, "attacks": name, "watched": watched }));
            let known: Vec<_> = watched.iter().flatten().collect();
            let average = |f: &dyn Fn(&Habits) -> f64| mean(known.iter().map(|h| f(h)));
            let total = |f: &dyn Fn(&Habits) -> usize| known.iter().map(|h| f(h)).sum::<usize>() as f64;
            println!(
                "  {name}: {} of {SEEDS} survived, {:.0} creatures with {:.0} energy; attack {:.2} of the time \
                 with a creature ahead; {:.0} attacks, {:.2} succeed, {:+.1} energy each",
                known.len(),
                average(&|h| h.creatures),
                average(&|h| h.energy),
                mean(known.iter().filter_map(|h| h.attacks_when_ahead)),
                average(&|h| h.attacks as f64),
                total(&|h| h.eaten) / total(&|h| h.attacks),
                mean(known.iter().filter_map(|h| h.profit)),
            );
        }
        for (second, firsts) in [(0, 1..kinds.len()), (1, 2..kinds.len())] {
            for first in firsts {
                let results: Vec<_> = (1..=SEEDS)
                    .into_par_iter()
                    .map(|seed| contest(&config, 5_000_000 + seed, &kinds[first].1, &kinds[second].1))
                    .collect();
                output.row(&json!({
                    "lead": lead, "first": kinds[first].0, "second": kinds[second].0,
                    "shares_of_living_and_eaten": results,
                }));
                println!(
                    "  {}, against {}: {}; {:.2} of creatures eaten were its own kind",
                    kinds[first].0,
                    kinds[second].0,
                    summary(results.iter().map(|r| r[0])),
                    mean(results.iter().filter_map(|r| r[1])),
                );
            }
        }
    }
}
