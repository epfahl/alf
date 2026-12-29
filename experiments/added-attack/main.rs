//! Does attacking pay among evolved creatures, if they are given the connection for it?
//!
//! In worlds with an `advantage` of 15, evolved creatures hardly attack
//! (`steps-to-attacking-when-rich`), although even weak tendencies to attack pay for rare hand-wired
//! creatures (`weak-attackers`). Here populations evolve in such a world. Then 10 of their creatures
//! get a connection from "creature ahead" to their neuron for eating, and start among 190 unchanged
//! ones. If they gain, evolution makes or keeps such connections too rarely. If not, attacking pays
//! less among evolved creatures than among hand-wired ones.

use alf_core::{Action, AttackConfig, Config, Connection, Genome, Sense, World};
use alf_experiments::{Output, compete, gentle_rewiring, mean, sample, small_meals, still};
use rayon::prelude::*;
use serde::Serialize;
use serde_json::json;

const POPULATIONS: u64 = 40;
const MEAL: f64 = 15.0;
/// How much more energy than its victim an attacker needs to succeed half of the time, while the
/// populations evolve.
const EVOLVED_AT: f64 = 15.0;
/// The same in the contests. With 0, attacking pays most, which shows what the change can do.
const CONTESTS_AT: [f64; 2] = [15.0, 0.0];
const EVOLVE_TICKS: u64 = 100_000;
/// What is added to the weights from "creature ahead": to neurons for eating, and to those for
/// moving and turning. Random connections have weights with a standard deviation of 1.
const CHANGES: [(f64, f64); 5] = [(0.0, 0.0), (1.0, 0.0), (2.0, 0.0), (4.0, 0.0), (4.0, -4.0)];
/// Changed creatures, and the unchanged ones that they start among.
const RARE: [usize; 2] = [10, 190];
const CONTEST_TICKS: u64 = 5000;
const CONTESTS: u64 = 20;
/// How often changed creatures attack is measured in a world of their own, over these ticks.
const RATE_TICKS: std::ops::Range<u64> = 500..1500;
/// Populations that already attack at least this often are left out of the averages.
const ATTACKS_ALREADY: f64 = 0.1;

fn world(advantage: f64) -> Config {
    let mut config = small_meals(MEAL);
    config.attack = Some(AttackConfig { advantage, ..Default::default() });
    config
}

/// The same as in `steps-to-attacking-when-rich`, with mutation alone.
fn evolving() -> Config {
    let mut config = world(EVOLVED_AT);
    config.network.inputs.extend([Sense::CreatureAhead, Sense::CreatureSmell]);
    config.network.adapting = 0.5;
    config.network.hidden = 0;
    config.mutation = gentle_rewiring();
    config
}

/// Adds to the weights from "creature ahead", making connections where there are none.
fn change(genome: &Genome, (to_eating, to_others): (f64, f64)) -> Genome {
    let mut genome = genome.clone();
    let ahead = genome.inputs.iter().find(|i| i.sense == Sense::CreatureAhead).expect("a sense they have").id;
    for neuron in &genome.neurons {
        let more = if neuron.action == Some(Action::Eat) { to_eating } else { to_others };
        if more == 0.0 {
            continue;
        }
        match genome.connections.iter_mut().find(|c| c.0 == ahead && c.1 == neuron.id) {
            Some(connection) => connection.2 += more,
            None => genome.connections.push(Connection(ahead, neuron.id, more)),
        }
    }
    genome
}

/// How often creatures off food chose to eat: with a creature ahead, and with nobody ahead.
fn eating_rates(config: &Config, seed: u64, genomes: Vec<Genome>) -> Option<[f64; 2]> {
    let mut world = World::with_genomes(config.clone(), seed, genomes);
    let mut chose = [[0.0; 2]; 2];
    while world.tick() < RATE_TICKS.end {
        world.step();
        world.take_ended();
        if world.tick() > RATE_TICKS.start {
            let actions = &world.stats().actions;
            let [ahead, off] = [&actions.creature_ahead, &actions.no_food_here]
                .map(|a| [a.get(Action::Eat) as f64, a.total() as f64]);
            for k in 0..2 {
                chose[0][k] += ahead[k];
                chose[1][k] += off[k] - ahead[k];
            }
        }
    }
    chose.iter().all(|c| c[1] > 0.0).then(|| chose.map(|[ate, all]| ate / all))
}

#[derive(Serialize)]
struct Tried {
    /// Creatures changed in this way, in a world of their own.
    rates: Option<[f64; 2]>,
    /// Their share of the living at the end of each contest.
    shares: Vec<Option<f64>>,
}

fn try_out(config: &Config, seed: u64, genomes: &[Genome], how: (f64, f64)) -> Tried {
    let pick = |from: usize, count: usize| genomes.iter().cycle().skip(from).take(count);
    let own: Vec<_> = genomes.iter().map(|g| change(g, how)).collect();
    let shares = (0..CONTESTS).map(|k| {
        // Each contest changes the next 10 creatures of the sample.
        let from = k as usize * RARE[0];
        let few: Vec<_> = pick(from, RARE[0]).map(|g| change(g, how)).collect();
        let many: Vec<_> = pick(from + RARE[0], RARE[1]).cloned().collect();
        compete(config, 1_000 * seed + k, &few, &many, CONTEST_TICKS)
    });
    Tried { shares: shares.collect(), rates: eating_rates(config, 1_000 * seed + 999, own) }
}

fn main() {
    let configs = CONTESTS_AT.map(|a| Config { mutation: still(), ..world(a) });
    let mut output = Output::new(
        "added-attack",
        &json!({
            "populations": POPULATIONS, "meal": MEAL, "evolve_ticks": EVOLVE_TICKS, "evolving": evolving(),
            "contests_at": CONTESTS_AT, "configs": configs, "changes": CHANGES, "rare": RARE,
            "contest_ticks": CONTEST_TICKS, "contests": CONTESTS,
            "rate_ticks": [RATE_TICKS.start, RATE_TICKS.end], "attacks_already": ATTACKS_ALREADY,
        }),
    );

    let evolved: Vec<(u64, Vec<Genome>)> = (1..=POPULATIONS)
        .into_par_iter()
        .filter_map(|seed| {
            let mut world = World::new(evolving(), seed);
            while world.tick() < EVOLVE_TICKS && !world.creatures().is_empty() {
                world.step();
                world.take_ended();
            }
            (!world.creatures().is_empty()).then(|| (seed, sample(&world)))
        })
        .collect();
    println!("{} of {POPULATIONS} populations survived", evolved.len());

    let mut quiet = Vec::new();
    for (advantage, config) in CONTESTS_AT.iter().zip(&configs) {
        println!("contests with an advantage of {advantage}");
        for how in CHANGES {
            let tried: Vec<_> = evolved
                .par_iter()
                .with_max_len(1)
                .map(|(seed, genomes)| try_out(config, *seed, genomes, how))
                .collect();
            for ((seed, _), tried) in evolved.iter().zip(&tried) {
                output.row(
                    &json!({ "advantage": advantage, "change": how, "population": seed, "tried": tried }),
                );
            }
            // The first round changes nothing, so it shows who attacks already.
            if quiet.is_empty() {
                quiet = tried.iter().map(|t| t.rates.is_some_and(|r| r[0] < ATTACKS_ALREADY)).collect();
                println!("{} populations hardly attack", quiet.iter().filter(|&&q| q).count());
            }
            let known: Vec<_> = tried.iter().zip(&quiet).filter(|(_, q)| **q).map(|(t, _)| t).collect();
            // One average per population, since contests of the same population are alike.
            let averages: Vec<f64> = known
                .iter()
                .map(|t| mean(t.shares.iter().flatten().copied()))
                .filter(|m| !m.is_nan())
                .collect();
            let average = mean(averages.iter().copied());
            let variance = mean(averages.iter().map(|m| (m - average).powi(2)));
            let rate = |k: usize| mean(known.iter().filter_map(|t| t.rates).map(|r| r[k]));
            let shares = || known.iter().flat_map(|t| t.shares.iter().flatten());
            println!(
                "  {how:?}: eat {:.3} with a creature ahead, {:.3} with nobody ahead; mean share {average:.3} \
                 (standard error {:.3}); above the start in {} of {} populations; gone in {} of {} contests",
                rate(0),
                rate(1),
                (variance / averages.len() as f64).sqrt(),
                averages.iter().filter(|&&m| m > RARE[0] as f64 / (RARE[0] + RARE[1]) as f64).count(),
                averages.len(),
                shares().filter(|&&s| s == 0.0).count(),
                shares().count(),
            );
        }
    }
}
