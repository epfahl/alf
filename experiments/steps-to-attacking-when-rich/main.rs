//! Do creatures evolve to attack only when rich, if each step on the way pays?
//!
//! The world of `eating-each-other`. In `attack-when-rich`, attacking whenever a creature is ahead was
//! harmful with an `advantage` of 25, and with 0 it paid but holding back when poor gained nothing.
//! First, contests between hand-wired creatures look for values in between where both steps pay.
//! Then random networks evolve in worlds with such values, and with 0 and 25.

use alf_core::{Action, AttackConfig, ByAction, Cause, Config, CreatureId, Genome, LearningConfig};
use alf_core::{MutationConfig, Sense, World};
use alf_experiments::wiring::{attacker, contests};
use alf_experiments::{Output, mean, sample, smell_worlds, still, summary};
use rayon::prelude::*;
use serde::Serialize;
use serde_json::json;
use std::collections::BTreeMap;

const SEEDS: u64 = 40;
const MEAL: f64 = 15.0;

/// How much more energy than its victim an attacker needs to succeed half of the time.
const WIRED_ADVANTAGES: [f64; 4] = [5.0, 10.0, 15.0, 20.0];
/// Hand-wired creatures attack only above this energy. The first never does, the second always.
const ABOVE: [f64; 6] = [f64::INFINITY, 0.0, 30.0, 45.0, 60.0, 75.0];
const CONTEST_TICKS: u64 = 5000;

const EVOLVED_ADVANTAGES: [f64; 5] = [0.0, 5.0, 10.0, 15.0, 25.0];
const WAYS: [&str; 2] = ["mutation", "learning"];
const SAMPLE_AT: [u64; 3] = [10_000, 30_000, 100_000];
/// Habits are counted over this many ticks before each sample.
const WATCH_TICKS: u64 = 1000;
/// Poor and rich creatures, by energy. Above 80 they may split, which ends them.
const BANDS: [(f64, f64); 2] = [(20.0, 40.0), (60.0, 80.0)];
/// A population attacks more when rich if its rich creatures attack at least this much more often than
/// its poor ones, as a share of the times that a creature is ahead, and at least twice as often.
const CLEARLY_MORE: f64 = 0.1;

fn world(advantage: f64) -> Config {
    let [_, (_, mut config)] = smell_worlds();
    let more = config.energy.food / MEAL;
    config.energy.food = MEAL;
    config.world.food_growth *= more;
    config.world.smell.half *= more;
    config.world.wear.as_mut().expect("this world has wear").per_meal /= more;
    config.attack = Some(AttackConfig { advantage, ..Default::default() });
    config
}

/// The same as in `eating-each-other`, without hidden neurons.
fn evolving(advantage: f64, way: usize) -> Config {
    let mut config = world(advantage);
    config.network.inputs.extend([Sense::CreatureAhead, Sense::CreatureSmell]);
    config.network.real_weights = true;
    config.network.adapting = 0.5;
    config.network.hidden = 0;
    let usual = MutationConfig::default();
    config.mutation = MutationConfig {
        connection_redraw: usual.connection_redraw / 3.0,
        rate_redraw: usual.rate_redraw / 3.0,
        ..usual
    };
    config.learning = (way == 1).then(|| LearningConfig { rate: 1.0, pass_on: true, ..Default::default() });
    config
}

/// Shares of genomes in which some neuron for eating has a positive connection from "creature ahead",
/// from energy, and from both.
fn wiring(genomes: &[Genome]) -> [f64; 3] {
    let mut found = [0.0; 3];
    for g in genomes {
        let excited = |neuron: u32, sense: Sense| {
            let from = |id: u32| g.inputs.iter().any(|i| i.id == id && i.sense == sense);
            g.connections.iter().any(|c| c.1 == neuron && c.2 > 0.0 && from(c.0))
        };
        let eat: Vec<[bool; 2]> = g
            .neurons
            .iter()
            .filter(|n| n.action == Some(Action::Eat))
            .map(|n| [excited(n.id, Sense::CreatureAhead), excited(n.id, Sense::Energy)])
            .collect();
        let has = [eat.iter().any(|e| e[0]), eat.iter().any(|e| e[1]), eat.iter().any(|e| e[0] && e[1])];
        for (sum, has) in found.iter_mut().zip(has) {
            *sum += f64::from(u8::from(has)) / genomes.len() as f64;
        }
    }
    found
}

/// Over the ticks before a sample.
#[derive(Default, Serialize)]
struct Habits {
    creatures: f64,
    energy: f64,
    /// How often creatures off food chose to eat, with nobody ahead and with a creature ahead.
    eats: [Option<f64>; 2],
    /// The same for poor and rich creatures: nobody ahead, then a creature ahead. Leaves out creatures
    /// that split or died in the same tick.
    by_energy: [[Option<f64>; 2]; 2],
    /// How many choices of poor and rich creatures with a creature ahead that rests on.
    choices: [f64; 2],
    attacks: usize,
    eaten: usize,
    /// Share of all energy gained that came from eating creatures.
    from_prey: f64,
    /// See `wiring`, for the sample.
    wiring: [f64; 3],
}

impl Habits {
    fn attacks_more_when_rich(&self) -> bool {
        let [poor, rich] = self.by_energy[1].map(|r| r.unwrap_or(0.0));
        rich >= poor + CLEARLY_MORE && rich >= 2.0 * poor
    }
}

/// Whether a creature is ahead, and the band, for creatures off food that are poor or rich.
fn situations(world: &World) -> BTreeMap<CreatureId, (usize, usize)> {
    let off_food = world.creatures().iter().filter(|c| world.squares()[c.position].food.is_none());
    off_food
        .filter_map(|c| {
            let band = BANDS.iter().position(|b| (b.0..b.1).contains(&c.energy()))?;
            Some((c.id, (usize::from(Sense::CreatureAhead.read(world, c) > 0.0), band)))
        })
        .collect()
}

/// Habits before each requested tick that the population lived to see.
fn evolve(config: &Config, seed: u64) -> Vec<Habits> {
    let mut world = World::new(config.clone(), seed);
    let mut found = Vec::new();
    for tick in SAMPLE_AT {
        let mut habits = Habits::default();
        // How many choices, and how many to eat.
        let mut chose = [[0.0; 2]; 2];
        let mut by_energy = [[[0.0; 2]; 2]; 2];
        let [mut food, mut prey] = [0.0; 2];
        while world.tick() < tick && !world.creatures().is_empty() {
            let watching = world.tick() >= tick - WATCH_TICKS;
            let before = if watching { situations(&world) } else { BTreeMap::new() };
            world.step();
            world.take_ended();
            if !watching {
                continue;
            }
            for creature in world.creatures() {
                if let Some(&(ahead, band)) = before.get(&creature.id) {
                    let action = creature.too_tired_for.unwrap_or(creature.last_action);
                    by_energy[ahead][band][0] += 1.0;
                    by_energy[ahead][band][1] += f64::from(u8::from(action == Action::Eat));
                }
            }
            let stats = world.stats();
            let count = |a: &ByAction| [a.total() as f64, a.get(Action::Eat) as f64];
            let (ahead, off) = (count(&stats.actions.creature_ahead), count(&stats.actions.no_food_here));
            for k in 0..2 {
                chose[0][k] += off[k] - ahead[k];
                chose[1][k] += ahead[k];
            }
            habits.creatures += stats.creatures as f64 / WATCH_TICKS as f64;
            habits.energy += stats.energy;
            habits.attacks += stats.attacks;
            habits.eaten += stats.eaten;
            food += stats.energy_changes.get(Cause::Food);
            prey += stats.energy_changes.get(Cause::Prey);
        }
        if world.creatures().is_empty() {
            break;
        }
        let share = |part: f64, all: f64| (all > 0.0).then_some(part / all);
        habits.energy /= habits.creatures * WATCH_TICKS as f64;
        habits.eats = chose.map(|[all, ate]| share(ate, all));
        habits.by_energy = by_energy.map(|bands| bands.map(|[all, ate]| share(ate, all)));
        habits.choices = by_energy[1].map(|b| b[0]);
        habits.from_prey = share(prey, food + prey).unwrap_or(0.0);
        habits.wiring = wiring(&sample(&world));
        found.push(habits);
    }
    found
}

fn name(above: f64) -> String {
    match above {
        f64::INFINITY => "never".into(),
        0.0 => "always".into(),
        _ => format!("above {above}"),
    }
}

fn main() {
    let creatures = ABOVE.map(|above| (name(above), attacker(above)));
    let kinds: Vec<(f64, usize)> = EVOLVED_ADVANTAGES.iter().flat_map(|&a| [0, 1].map(|w| (a, w))).collect();
    let configs: Vec<_> = kinds.iter().map(|&(a, w)| evolving(a, w)).collect();
    let mut output = Output::new(
        "steps-to-attacking-when-rich",
        &json!({
            "seeds": SEEDS, "meal": MEAL, "wired_advantages": WIRED_ADVANTAGES, "contest_ticks": CONTEST_TICKS,
            "evolved_advantages": EVOLVED_ADVANTAGES, "ways": WAYS, "sample_at": SAMPLE_AT,
            "watch_ticks": WATCH_TICKS, "bands": BANDS, "clearly_more": CLEARLY_MORE,
            "wired_configs": WIRED_ADVANTAGES.map(|a| Config { mutation: still(), ..world(a) }),
            "creatures": creatures.iter().map(|k| json!({ "attacks": k.0, "genome": k.1 })).collect::<Vec<_>>(),
            "evolving": configs,
        }),
    );

    println!("Hand-wired creatures");
    for advantage in WIRED_ADVANTAGES {
        let config = Config { mutation: still(), ..world(advantage) };
        println!("advantage {advantage}");
        for (second, firsts) in [(0, 1..creatures.len()), (1, 2..creatures.len())] {
            for first in firsts {
                let seeds = 5_000_001..5_000_001 + SEEDS;
                let shares =
                    contests(&config, &creatures[first].1, &creatures[second].1, seeds, CONTEST_TICKS);
                output.row(&json!({
                    "advantage": advantage, "first": creatures[first].0, "second": creatures[second].0,
                    "shares": shares,
                }));
                let result = summary(shares.into_iter());
                println!("  {}, against {}: {result}", creatures[first].0, creatures[second].0);
            }
        }
    }

    println!("Evolved from random networks");
    let jobs: Vec<_> = (1..=SEEDS).flat_map(|seed| configs.iter().map(move |c| (c, seed))).collect();
    let runs: Vec<_> = jobs.into_par_iter().with_max_len(1).map(|(c, seed)| evolve(c, seed)).collect();
    for (k, &(advantage, way)) in kinds.iter().enumerate() {
        println!("advantage {advantage}, {}", WAYS[way]);
        let start: Vec<_> =
            (1..=SEEDS).map(|seed| wiring(&sample(&World::new(configs[k].clone(), seed)))).collect();
        output.row(&json!({ "advantage": advantage, "way": WAYS[way], "tick": 0, "wiring": start }));
        let at_start = [0, 1, 2].map(|i| mean(start.iter().map(|w| w[i])));
        println!("  tick 0: wired to eat by creature ahead, energy, both {at_start:.2?}");
        for (i, tick) in SAMPLE_AT.iter().enumerate() {
            let habits: Vec<_> = runs.iter().skip(k).step_by(kinds.len()).map(|run| run.get(i)).collect();
            output.row(&json!({ "advantage": advantage, "way": WAYS[way], "tick": tick, "habits": habits }));
            let known: Vec<_> = habits.into_iter().flatten().collect();
            let average = |f: &dyn Fn(&Habits) -> f64| mean(known.iter().map(|h| f(h)));
            let rate = |a: usize, b: usize| mean(known.iter().filter_map(|h| h.by_energy[a][b]));
            println!(
                "  tick {tick}: {} populations, {:.0} creatures with {:.0} energy; off food eat {:.3} with nobody \
                 ahead, {:.3} with a creature ahead; poor and rich {:.3} {:.3} with nobody ahead, {:.3} {:.3} with \
                 a creature ahead; clearly more when rich in {}; {:.0} attacks, {:.2} succeed; {:.3} of energy \
                 from prey; wired {:.2?}",
                known.len(),
                average(&|h| h.creatures),
                average(&|h| h.energy),
                mean(known.iter().filter_map(|h| h.eats[0])),
                mean(known.iter().filter_map(|h| h.eats[1])),
                rate(0, 0),
                rate(0, 1),
                rate(1, 0),
                rate(1, 1),
                known.iter().filter(|h| h.attacks_more_when_rich()).count(),
                average(&|h| h.attacks as f64),
                average(&|h| h.eaten as f64) / average(&|h| h.attacks as f64),
                average(&|h| h.from_prey),
                [0, 1, 2].map(|w| average(&|h| h.wiring[w])),
            );
        }
    }
}
