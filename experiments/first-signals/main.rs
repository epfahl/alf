//! Do evolved creatures make use of signals?
//!
//! Creatures smell only on ticks when their signal neuron fires. Populations evolve in three worlds:
//! with ordinary food, with some of the food in patches, and with attacks that pay. Then copies of
//! the evolved creatures that can't sense signals, and copies that never give one off, each compete
//! with the unchanged creatures. If the copies lose, sensing or signaling helps the creature that
//! does it. Each kind also lives alone, which shows whether signals help or harm the whole population.
//!
//! In a control, populations evolve in the same worlds without the sense for signals. Signals can't
//! matter to others there, but the neuron still costs energy and can still drive other neurons.
//!
//! Decided beforehand: a copy counts as worse or better if its average share of the living differs
//! from half by more than 3 standard errors, taken over populations.

use alf_core::{Action, AttackConfig, ByAction, Config, Genome, PatchConfig, Sense, SignalConfig, World};
use alf_experiments::{Output, SAMPLE, compete, gentle_rewiring, mean, sample, small_meals, still};
use rayon::prelude::*;
use serde::Serialize;
use serde_json::json;

const POPULATIONS: u64 = 40;
const MEAL: f64 = 15.0;
const EVOLVE_TICKS: u64 = 200_000;
/// Patches add food, so ordinary food grows this much slower with them.
const GROWTH_WITH_PATCHES: f64 = 0.8;
const CONTEST_TICKS: u64 = 5000;
const CONTESTS: u64 = 10;
/// Worlds in which each kind lives alone, and the ticks over which it is watched.
const ALONE: u64 = 5;
const WATCH: std::ops::Range<u64> = 1000..5000;
/// "Often" for a population: the share of its time that it signals.
const OFTEN: f64 = 0.1;

const WORLDS: [&str; 3] = ["ordinary food", "patches", "attacks"];

fn evolving(world: &str, can_sense: bool) -> Config {
    let mut config = small_meals(MEAL);
    match world {
        "patches" => {
            config.world.patches = Some(PatchConfig { size: 10, interval: 25.0 });
            config.world.food_growth *= GROWTH_WITH_PATCHES;
        }
        "attacks" => config.attack = Some(AttackConfig { advantage: 0.0, ..Default::default() }),
        _ => {}
    }
    config.signal = Some(SignalConfig { cost: 0.1, fatigue: 0.0 });
    config.network.outputs.push(Action::Signal);
    config.network.inputs.push(Sense::CreatureAhead);
    if can_sense {
        config.network.inputs.push(Sense::CreatureSmell);
    }
    config.network.adapting = 0.5;
    config.network.hidden = 0;
    config.mutation = gentle_rewiring();
    config
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Kind {
    Unchanged,
    /// Can't sense signals.
    Deaf,
    /// Never gives off a signal, and doesn't pay for any.
    Silent,
}

const KINDS: [Kind; 3] = [Kind::Unchanged, Kind::Deaf, Kind::Silent];

/// `usual` is the strength of signals that the population senses on average.
fn copy(genome: &Genome, kind: Kind, usual: f64) -> Genome {
    let mut genome = genome.clone();
    match kind {
        Kind::Unchanged => {}
        Kind::Deaf => {
            let sense = genome.inputs.iter().find(|i| i.sense == Sense::CreatureSmell).expect("has it").id;
            for neuron in &mut genome.neurons {
                // Each neuron still receives what it usually would, so that only the information is
                // lost. A neuron that adapts is used to that amount anyway.
                if neuron.rate == 0.0 {
                    let weights = genome.connections.iter().filter(|c| (c.0, c.1) == (sense, neuron.id));
                    neuron.bias += usual * weights.map(|c| c.2).sum::<f64>();
                }
            }
            genome.connections.retain(|c| c.0 != sense);
        }
        // The neuron still fires as before, and drives the same neurons.
        Kind::Silent => {
            for neuron in genome.neurons.iter_mut().filter(|n| n.action == Some(Action::Signal)) {
                neuron.action = None;
            }
        }
    }
    genome
}

/// What a population does in a world of its own, without mutation.
#[derive(Clone, Copy, Default, Serialize)]
struct Life {
    creatures: f64,
    /// The average strength of signals that creatures sense, from 0 to 1.
    sensed: f64,
    /// The share of the time that they signal: on food, off food with a creature ahead, and off food
    /// with nobody ahead.
    signals: [f64; 3],
    /// The same for all of their time.
    signals_overall: f64,
}

fn live(config: &Config, seed: u64, genomes: Vec<Genome>) -> Life {
    let sense = genomes[0].inputs.iter().position(|i| i.sense == Sense::CreatureSmell);
    let mut world = World::with_genomes(config.clone(), seed, genomes);
    let (mut creatures, mut sensed, mut living) = (0.0, 0.0, 0.0);
    let mut counts = [[0.0; 2]; 3];
    while world.tick() < WATCH.end {
        world.step();
        world.take_ended();
        if world.tick() <= WATCH.start {
            continue;
        }
        creatures += world.creatures().len() as f64;
        if let Some(k) = sense {
            // Creatures born in this tick haven't sensed anything yet.
            let old = world.creatures().iter().filter(|c| c.birth_tick < world.tick());
            for creature in old {
                sensed += creature.network.inputs()[k];
                living += 1.0;
            }
        }
        let actions = &world.stats().actions;
        let count = |a: &ByAction| [a.get(Action::Signal) as f64, a.total() as f64];
        let [here, off, ahead] =
            [&actions.food_here, &actions.no_food_here, &actions.creature_ahead].map(count);
        for k in 0..2 {
            counts[0][k] += here[k];
            counts[1][k] += ahead[k];
            counts[2][k] += off[k] - ahead[k];
        }
    }
    let share = |[some, all]: [f64; 2]| if all > 0.0 { some / all } else { 0.0 };
    Life {
        creatures: creatures / (WATCH.end - WATCH.start) as f64,
        sensed: share([sensed, living]),
        signals: counts.map(share),
        signals_overall: share([0, 1].map(|k| counts.iter().map(|c| c[k]).sum())),
    }
}

/// One population, and what became of its copies. The lists are in the order of `KINDS`.
#[derive(Serialize)]
struct Tested {
    world: &'static str,
    can_sense: bool,
    population: u64,
    /// Averages over its worlds alone.
    unchanged: Life,
    /// Creatures alive in worlds of each kind alone.
    alone: Vec<f64>,
    /// Each kind's share of the living at the end of each contest with 100 unchanged creatures. The
    /// first kind is unchanged too, and shows what chance does.
    shares: Vec<Vec<Option<f64>>>,
}

fn test(world: &'static str, can_sense: bool, population: u64) -> Option<Tested> {
    let mut config = evolving(world, can_sense);
    let mut evolved = World::new(config.clone(), population);
    while evolved.tick() < EVOLVE_TICKS && !evolved.creatures().is_empty() {
        evolved.step();
        evolved.take_ended();
    }
    if evolved.creatures().is_empty() {
        return None;
    }
    let genomes = sample(&evolved);
    config.mutation = still();
    let seeds = |count: u64| (0..count).map(move |k| 1_000 * population + k);
    let lives = |genomes: &[Genome]| -> Vec<Life> {
        seeds(ALONE).map(|seed| live(&config, seed, genomes.to_vec())).collect()
    };
    let average = |lives: &[Life], f: &dyn Fn(&Life) -> f64| mean(lives.iter().map(f));
    let own = lives(&genomes);
    let unchanged = Life {
        creatures: average(&own, &|l| l.creatures),
        sensed: average(&own, &|l| l.sensed),
        signals: [0, 1, 2].map(|i| average(&own, &|l| l.signals[i])),
        signals_overall: average(&own, &|l| l.signals_overall),
    };
    let (mut alone, mut shares) = (vec![unchanged.creatures], Vec::new());
    for kind in KINDS {
        if kind == Kind::Deaf && !can_sense {
            continue;
        }
        let copies: Vec<_> = genomes.iter().map(|g| copy(g, kind, unchanged.sensed)).collect();
        if kind != Kind::Unchanged {
            alone.push(average(&lives(&copies), &|l| l.creatures));
        }
        let contests = seeds(CONTESTS).map(|seed| compete(&config, seed, &copies, &genomes, CONTEST_TICKS));
        shares.push(contests.collect());
    }
    Some(Tested { world, can_sense, population, unchanged, alone, shares })
}

/// An average over populations, with its standard error.
fn over_populations(values: impl Iterator<Item = f64>) -> (f64, f64, usize) {
    let values: Vec<f64> = values.filter(|v| v.is_finite()).collect();
    let average = mean(values.iter().copied());
    let variance = mean(values.iter().map(|v| (v - average).powi(2)));
    (average, (variance / (values.len() as f64 - 1.0)).sqrt(), values.len())
}

fn report(tested: &[&Tested], kinds: &[Kind]) {
    for (k, kind) in kinds.iter().enumerate() {
        let shares = tested.iter().map(|t| mean(t.shares[k].iter().flatten().copied()));
        let (share, error, count) = over_populations(shares);
        let verdict = match (share - 0.5) / error {
            z if z > 3.0 => "BETTER",
            z if z < -3.0 => "WORSE",
            _ => "no clear difference",
        };
        let (more, more_error, _) = over_populations(tested.iter().map(|t| t.alone[k] / t.alone[0] - 1.0));
        println!(
            "    {kind:?}: share {share:.3} (standard error {error:.3}, {count} populations): {verdict}. Alone: \
             {:+.1}% creatures (standard error {:.1})",
            100.0 * more,
            100.0 * more_error,
        );
    }
}

fn main() {
    let configs: Vec<_> = WORLDS.iter().map(|w| evolving(w, true)).collect();
    let mut output = Output::new(
        "first-signals",
        &json!({
            "populations": POPULATIONS, "meal": MEAL, "evolve_ticks": EVOLVE_TICKS,
            "growth_with_patches": GROWTH_WITH_PATCHES, "worlds": WORLDS, "evolving": configs,
            "creatures_per_side": SAMPLE, "contest_ticks": CONTEST_TICKS, "contests": CONTESTS,
            "worlds_alone": ALONE, "watched_ticks": [WATCH.start, WATCH.end], "often": OFTEN, "kinds": KINDS,
        }),
    );
    let populations: Vec<u64> = (1..=POPULATIONS).collect();
    for can_sense in [true, false] {
        let kinds: Vec<_> = KINDS.into_iter().filter(|&k| can_sense || k != Kind::Deaf).collect();
        for world in WORLDS {
            let tested: Vec<_> = populations
                .par_iter()
                .with_max_len(1)
                .filter_map(|&population| test(world, can_sense, population))
                .collect();
            tested.iter().for_each(|t| output.row(t));
            let rates: Vec<f64> = tested.iter().map(|t| t.unchanged.signals_overall).collect();
            let often: Vec<_> = tested.iter().filter(|t| t.unchanged.signals_overall >= OFTEN).collect();
            let rate = |f: &dyn Fn(&Life) -> f64| over_populations(tested.iter().map(|t| f(&t.unchanged)));
            let (overall, error, _) = rate(&|l| l.signals_overall);
            println!(
                "{world}, {}: {} of {POPULATIONS} survived, {:.0} creatures",
                if can_sense { "signals can be sensed" } else { "signals can't be sensed" },
                tested.len(),
                rate(&|l| l.creatures).0,
            );
            println!(
                "    signal {overall:.3} of the time (standard error {error:.3}); on food {:.3}, off food with a \
                 creature ahead {:.3}, off food with nobody ahead {:.3}; {} signal at least {OFTEN} of the time; most \
                 {:.2}; sensed {:.3}",
                rate(&|l| l.signals[0]).0,
                rate(&|l| l.signals[1]).0,
                rate(&|l| l.signals[2]).0,
                often.len(),
                rates.iter().copied().fold(0.0, f64::max),
                rate(&|l| l.sensed).0,
            );
            report(&tested.iter().collect::<Vec<_>>(), &kinds);
            if often.len() > 2 {
                println!("  Only those that signal often:");
                report(&often, &kinds);
            }
        }
    }
}
