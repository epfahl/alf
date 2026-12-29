//! What changes when creatures can eat each other?
//!
//! The same world without attacks, and with attacks that need a large, medium, or no lead in energy
//! to succeed half of the time. One kind of food, and creatures that can sense each other in all. Networks start random, with 0 or 6 hidden neurons. If attacks reward more
//! complex behavior, creatures with hidden neurons should beat creatures without.

use alf_core::{Action, AttackConfig, ByAction, Cause, Config, Genome, LearningConfig, MutationConfig};
use alf_core::{CreatureId, Sense, World};
use alf_experiments::{Output, compete, mean, sample, smell_worlds, still, summary};
use rayon::prelude::*;
use serde::Serialize;
use serde_json::json;
use std::collections::BTreeMap;

const SEEDS: u64 = 40;
const MEAL: f64 = 15.0;
/// Lead in energy that an attacker needs to succeed half of the time. `None` turns attacks off.
const LEADS: [Option<f64>; 4] = [None, Some(50.0), Some(25.0), Some(0.0)];
const HIDDEN: [usize; 2] = [0, 6];
const WAYS: [&str; 2] = ["mutation", "learning"];
const SAMPLE_AT: [u64; 3] = [1_000, 10_000, 30_000];
/// Habits are counted over this many ticks before each sample.
const WATCH_TICKS: u64 = 1000;
const CONTEST_TICKS: u64 = 3000;
/// Poor and rich creatures, by energy. Above 80 they may split, which ends them.
const BANDS: [(f64, f64); 2] = [(20.0, 40.0), (60.0, 80.0)];

/// The world of `toxic-regions`, without the second food.
fn world(lead: Option<f64>) -> Config {
    let [_, (_, mut config)] = smell_worlds();
    let more = config.energy.food / MEAL;
    config.energy.food = MEAL;
    config.world.food_growth *= more;
    config.world.smell.half *= more;
    config.world.wear.as_mut().expect("this world has wear").per_meal /= more;
    config.attack = lead.map(|advantage| AttackConfig { advantage, ..Default::default() });
    config
}

fn evolving(lead: Option<f64>, hidden: usize, way: usize) -> Config {
    let mut config = world(lead);
    config.network.inputs.extend([Sense::CreatureAhead, Sense::CreatureSmell]);
    config.network.real_weights = true;
    config.network.adapting = 0.5;
    config.network.hidden = hidden;
    let usual = MutationConfig::default();
    config.mutation = MutationConfig {
        connection_redraw: usual.connection_redraw / 3.0,
        rate_redraw: usual.rate_redraw / 3.0,
        ..usual
    };
    config.learning = (way == 1).then(|| LearningConfig { rate: 1.0, pass_on: true, ..Default::default() });
    config
}

/// Over the ticks before a sample.
#[derive(Default, Serialize)]
struct Habits {
    creatures: f64,
    /// Average energy of a creature.
    energy: f64,
    /// How often creatures chose to eat on food, off food with nobody ahead, off food with a creature
    /// ahead, and off food with a creature ahead that came from the same split.
    eats: [Option<f64>; 4],
    /// Share of all choices that were made off food with a creature ahead.
    meets: f64,
    /// Share of those creatures ahead that came from the same split.
    siblings: Option<f64>,
    attacks: usize,
    eaten: usize,
    /// All deaths, including creatures eaten.
    deaths: usize,
    /// Share of all energy gained that came from eating creatures.
    from_prey: f64,
    /// How often poor and rich creatures chose to eat off food, with nobody ahead and then with a
    /// creature ahead. Leaves out creatures that split or died in the same tick.
    by_energy: [[Option<f64>; 2]; 2],
}

/// The band and whether a creature is ahead, for creatures off food that are poor or rich.
fn situations(world: &World) -> BTreeMap<CreatureId, (usize, usize)> {
    let off_food = world.creatures().iter().filter(|c| world.squares()[c.position].food.is_none());
    off_food
        .filter_map(|c| {
            let band = BANDS.iter().position(|b| (b.0..b.1).contains(&c.energy()))?;
            Some((c.id, (usize::from(Sense::CreatureAhead.read(world, c) > 0.0), band)))
        })
        .collect()
}

/// A sample and the habits before it, at each requested tick that the population lived to see.
fn evolve(config: &Config, seed: u64) -> Vec<(Vec<Genome>, Habits)> {
    let mut world = World::new(config.clone(), seed);
    let mut found = Vec::new();
    for tick in SAMPLE_AT {
        let mut habits = Habits::default();
        // How many choices, and how many to eat, in the order of `Habits::eats`.
        let mut chose = [[0.0; 2]; 4];
        let [mut food, mut prey] = [0.0; 2];
        let mut by_energy = [[[0.0; 2]; 2]; 2];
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
            let ahead = count(&stats.actions.creature_ahead);
            let nothing = count(&stats.actions.no_food_here);
            let nobody = [0, 1].map(|k| nothing[k] - ahead[k]);
            let now = [count(&stats.actions.food_here), nobody, ahead, count(&stats.actions.sibling_ahead)];
            for (sum, new) in chose.iter_mut().zip(now) {
                (0..2).for_each(|k| sum[k] += new[k]);
            }
            habits.creatures += stats.creatures as f64 / WATCH_TICKS as f64;
            habits.energy += stats.energy;
            habits.attacks += stats.attacks;
            habits.eaten += stats.eaten;
            habits.deaths += stats.deaths;
            food += stats.energy_changes.get(Cause::Food);
            prey += stats.energy_changes.get(Cause::Prey);
        }
        if world.creatures().is_empty() {
            break;
        }
        let share = |part: f64, all: f64| (all > 0.0).then_some(part / all);
        habits.energy /= habits.creatures * WATCH_TICKS as f64;
        habits.eats = chose.map(|[all, ate]| share(ate, all));
        habits.meets = chose[2][0] / (chose[0][0] + chose[1][0] + chose[2][0]);
        habits.siblings = share(chose[3][0], chose[2][0]);
        habits.from_prey = share(prey, food + prey).unwrap_or(0.0);
        habits.by_energy = by_energy.map(|bands| bands.map(|[all, ate]| share(ate, all)));
        found.push((sample(&world), habits));
    }
    found
}

fn main() {
    let kinds: Vec<(Option<f64>, usize, usize)> = LEADS
        .into_iter()
        .flat_map(|a| HIDDEN.into_iter().flat_map(move |h| [0, 1].map(|w| (a, h, w))))
        .collect();
    let configs: Vec<_> = kinds.iter().map(|&(a, h, w)| evolving(a, h, w)).collect();
    let mut output = Output::new(
        "eating-each-other",
        &json!({
            "seeds": SEEDS, "meal": MEAL, "leads": LEADS, "bands": BANDS, "hidden": HIDDEN, "ways": WAYS, "sample_at": SAMPLE_AT,
            "watch_ticks": WATCH_TICKS, "contest_ticks": CONTEST_TICKS, "evolving": configs,
        }),
    );
    let jobs: Vec<_> = (1..=SEEDS).flat_map(|seed| configs.iter().map(move |c| (c, seed))).collect();
    let runs: Vec<_> = jobs.into_par_iter().with_max_len(1).map(|(c, seed)| evolve(c, seed)).collect();
    let group = |kind: usize| runs.iter().skip(kind).step_by(configs.len()).collect::<Vec<_>>();

    for (k, &(lead, hidden, way)) in kinds.iter().enumerate() {
        println!("lead {lead:?}, {hidden} hidden, {}", WAYS[way]);
        for (i, tick) in SAMPLE_AT.iter().enumerate() {
            let habits: Vec<_> = group(k).iter().map(|run| run.get(i).map(|r| &r.1)).collect();
            output.row(&json!({
                "lead": lead, "hidden": hidden, "way": WAYS[way], "tick": tick, "habits": habits,
            }));
            let known: Vec<_> = habits.into_iter().flatten().collect();
            let average = |f: &dyn Fn(&Habits) -> f64| mean(known.iter().map(|h| f(h)));
            let rate = |a: usize, b: usize| mean(known.iter().filter_map(|h| h.by_energy[a][b]));
            let eats = [0, 1, 2, 3].map(|e| mean(known.iter().filter_map(|h| h.eats[e])));
            println!(
                "  tick {tick}: {} populations, {:.0} creatures with {:.0} energy; eats on food {:.2}, off food \
                 {:.3}, with a creature ahead {:.3}, a sibling {:.3}; meets {:.3}, siblings {:.2}; {:.1} attacks, \
                 {:.1} eaten, {:.0} deaths; {:.3} of energy from prey; poor and rich \
                 eat with nobody ahead {:.3} {:.3}, with a creature ahead {:.3} {:.3}",
                known.len(),
                average(&|h| h.creatures),
                average(&|h| h.energy),
                eats[0],
                eats[1],
                eats[2],
                eats[3],
                average(&|h| h.meets),
                mean(known.iter().filter_map(|h| h.siblings)),
                average(&|h| h.attacks as f64),
                average(&|h| h.eaten as f64),
                average(&|h| h.deaths as f64),
                average(&|h| h.from_prey),
                rate(0, 0),
                rate(0, 1),
                rate(1, 0),
                rate(1, 1),
            );
        }
    }

    println!("Contests in new worlds, without learning or mutation");
    let name = |(lead, hidden, way): (Option<f64>, usize, usize)| {
        format!("raised with lead {lead:?}, {hidden} hidden, {}", WAYS[way])
    };
    for arena_lead in LEADS {
        let arena = Config { mutation: still(), ..world(arena_lead) };
        let mut pairs = Vec::new();
        for way in [0, 1] {
            // Do hidden neurons pay? And are creatures raised with attacks better or worse here?
            pairs.push(((arena_lead, 6, way), (arena_lead, 0, way)));
            let raised =
                LEADS.into_iter().filter(|l| l.is_some() && arena_lead.is_none_or(|a| *l == Some(a)));
            pairs.extend(raised.flat_map(|l| HIDDEN.map(|h| ((l, h, way), (None, h, way)))));
        }
        for (i, tick) in SAMPLE_AT.iter().enumerate() {
            for &(first, second) in &pairs {
                // Pairs survivors in order, from different seeds.
                let samples = |kind: (Option<f64>, usize, usize)| -> Vec<Vec<Genome>> {
                    let frozen = |g: &Genome| Genome { learning_rate: 0.0, ..g.clone() };
                    let runs = group(kinds.iter().position(|&k| k == kind).expect("one of the kinds"));
                    runs.iter().filter_map(|run| Some(run.get(i)?.0.iter().map(frozen).collect())).collect()
                };
                let (ours, theirs) = (samples(first), samples(second));
                let shares: Vec<_> = (0..ours.len().min(theirs.len()))
                    .into_par_iter()
                    .map(|n| {
                        let other = &theirs[(n + 7) % theirs.len()];
                        compete(&arena, 6_000_000 + n as u64, &ours[n], other, CONTEST_TICKS)
                    })
                    .collect();
                output.row(&json!({
                    "arena_lead": arena_lead, "tick": tick, "first": name(first), "second": name(second),
                    "shares": shares,
                }));
                println!(
                    "  arena lead {arena_lead:?}, tick {tick}: {}, against {}: {}",
                    name(first),
                    name(second),
                    summary(shares.into_iter())
                );
            }
        }
    }
}
