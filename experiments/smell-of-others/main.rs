//! Do evolved creatures use the smell of others, when everyone smells all the time?
//!
//! Signals disappeared because the sender pays for them (`first-signals`). Here every creature smells
//! at no cost, so there is something to sense in every world. Populations evolve with the sense for
//! it. Then copies that can't smell others compete with the unchanged creatures. If the copies lose,
//! knowing where others are is worth something, and signals would have something to build on.
//!
//! The worlds differ in how much others could tell about food: ordinary food, some of the food in
//! patches, and most of it in patches. In a fourth, attacks pay, so that others are dangerous and
//! also prey.
//!
//! Added after a first run, with the same populations: neurons that adapt need some time after birth to
//! get used to a steady smell, so without it they also lose a push early in life. Two more kinds of
//! copies tell that apart from the information. One loses the smell only in neurons that don't adapt,
//! which receive its average instead, so all they lose is the information. The other loses it only in
//! neurons that adapt.
//!
//! Added after a second run, because most of the loss came from neurons that adapt, where the two
//! remain mixed: copies that receive the average smell as a constant, in all neurons. They keep the
//! push early in life, so only the information is lost. They decide the question.
//!
//! Decided beforehand: the copies count as worse or better if their average share of the living
//! differs from half by more than 3 standard errors, taken over populations.

use alf_core::{Action, AttackConfig, Config, Genome, PatchConfig, Sense, World};
use alf_experiments::{
    Output, SAMPLE, compete, gentle_rewiring, mean, over_populations, sample, small_meals, still,
    with_constant_sense, without_sense, without_sense_where,
};
use rayon::prelude::*;
use serde::Serialize;
use serde_json::json;

const POPULATIONS: u64 = 40;
const MEAL: f64 = 15.0;
const EVOLVE_TICKS: u64 = 200_000;
const CONTEST_TICKS: u64 = 5000;
const CONTESTS: u64 = 10;
/// Worlds in which each kind lives alone, and the ticks over which it is watched.
const ALONE: u64 = 5;
const WATCH: std::ops::Range<u64> = 1000..5000;

/// Name, ticks between patches, and how fast ordinary food grows compared with a world without them.
const WORLDS: [(&str, Option<f64>, f64); 4] = [
    ("ordinary food", None, 1.0),
    ("some patches", Some(25.0), 0.8),
    ("mostly patches", Some(8.0), 0.25),
    ("attacks", None, 1.0),
];

fn evolving((name, interval, growth): (&str, Option<f64>, f64)) -> Config {
    let mut config = small_meals(MEAL);
    config.world.patches = interval.map(|interval| PatchConfig { size: 10, interval });
    config.world.food_growth *= growth;
    if name == "attacks" {
        config.attack = Some(AttackConfig { advantage: 0.0, ..Default::default() });
    }
    config.network.inputs.extend([Sense::CreatureAhead, Sense::CreatureSmell]);
    config.network.adapting = 0.5;
    config.network.hidden = 0;
    config.mutation = gentle_rewiring();
    config
}

const ACTIONS: [Action; 4] = [Action::TurnLeft, Action::TurnRight, Action::MoveForward, Action::Eat];

fn weight(genome: &Genome, action: Action, adapts: bool) -> f64 {
    let input = genome.inputs.iter().find(|i| i.sense == Sense::CreatureSmell).expect("a sense they have").id;
    let neurons = genome.neurons.iter().filter(|n| n.action == Some(action) && (n.rate > 0.0) == adapts);
    let connections = neurons.flat_map(|n| genome.connections.iter().filter(|c| (c.0, c.1) == (input, n.id)));
    connections.map(|c| c.2).sum()
}

/// What a population does in a world of its own, without mutation.
#[derive(Clone, Copy, Default, Serialize)]
struct Life {
    creatures: f64,
    /// The average smell of others that creatures sense, from 0 to 1.
    sensed: f64,
    /// Off food, the share of the time that they chose to wait, turn, move, and eat, by how much they
    /// sensed: up to a quarter, half, three quarters, and more. `None` if that never happened.
    chose: [Option<[f64; 4]>; 4],
}

fn live(config: &Config, seed: u64, genomes: Vec<Genome>) -> Life {
    let input = |sense| genomes[0].inputs.iter().position(|i| i.sense == sense).expect("a sense they have");
    let (others, food) = (input(Sense::CreatureSmell), input(Sense::FoodHere));
    let mut world = World::with_genomes(config.clone(), seed, genomes);
    let (mut creatures, mut sensed, mut living) = (0.0, 0.0, 0.0);
    let mut chose = [[0.0; 4]; 4];
    while world.tick() < WATCH.end {
        world.step();
        world.take_ended();
        if world.tick() <= WATCH.start {
            continue;
        }
        creatures += world.creatures().len() as f64;
        // Creatures born in this tick haven't sensed anything yet.
        for creature in world.creatures().iter().filter(|c| c.birth_tick < world.tick()) {
            let inputs = creature.network.inputs();
            sensed += inputs[others];
            living += 1.0;
            if inputs[food] == 0.0 {
                let action = match creature.last_choice() {
                    Action::TurnLeft | Action::TurnRight => 1,
                    Action::MoveForward => 2,
                    Action::Eat => 3,
                    _ => 0,
                };
                chose[((inputs[others] * 4.0) as usize).min(3)][action] += 1.0;
            }
        }
    }
    Life {
        creatures: creatures / (WATCH.end - WATCH.start) as f64,
        sensed: if living > 0.0 { sensed / living } else { 0.0 },
        chose: chose.map(|counts| {
            let all: f64 = counts.iter().sum();
            (all > 0.0).then(|| counts.map(|c| c / all))
        }),
    }
}

#[derive(Serialize)]
struct Tested {
    world: &'static str,
    population: u64,
    /// One entry for each world in which they live alone.
    unchanged: Vec<Life>,
    /// The same worlds with copies that can't smell others.
    without: Vec<Life>,
    /// The copies' share of the living at the end of each contest with 100 unchanged creatures.
    shares: Vec<Option<f64>>,
    /// The same for copies that receive a constant in place of the smell.
    constant: Vec<Option<f64>>,
    /// The same for copies that lose the smell only in neurons that don't adapt.
    steady: Vec<Option<f64>>,
    /// The same for copies that lose the smell only in neurons that adapt.
    adapting: Vec<Option<f64>>,
    /// The weight from the smell to the neurons for each of `ACTIONS`, averaged over creatures. First
    /// for neurons that don't adapt, then for those that do.
    weights: [[f64; 4]; 2],
    /// The same as `shares` if the copies are unchanged too, which shows what chance does.
    chance: Vec<Option<f64>>,
}

fn test(world: (&'static str, Option<f64>, f64), population: u64) -> Option<Tested> {
    let mut config = evolving(world);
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
    let contests = |copies: &[Genome]| -> Vec<Option<f64>> {
        seeds(CONTESTS).map(|seed| compete(&config, seed, copies, &genomes, CONTEST_TICKS)).collect()
    };
    let unchanged = lives(&genomes);
    let usual = mean(unchanged.iter().map(|l| l.sensed));
    let copies: Vec<_> = genomes.iter().map(|g| without_sense(g, Sense::CreatureSmell, usual)).collect();
    let partly = |adapts: bool| -> Vec<_> {
        let cut = |g| without_sense_where(g, Sense::CreatureSmell, usual, |rate| (rate > 0.0) == adapts);
        contests(&genomes.iter().map(cut).collect::<Vec<_>>())
    };
    Some(Tested {
        world: world.0,
        population,
        without: lives(&copies),
        shares: contests(&copies),
        constant: contests(
            &genomes.iter().map(|g| with_constant_sense(g, Sense::CreatureSmell, usual)).collect::<Vec<_>>(),
        ),
        steady: partly(false),
        adapting: partly(true),
        weights: [false, true]
            .map(|adapts| ACTIONS.map(|action| mean(genomes.iter().map(|g| weight(g, action, adapts))))),
        chance: contests(&genomes),
        unchanged,
    })
}

fn main() {
    let mut output = Output::new(
        "smell-of-others",
        &json!({
            "populations": POPULATIONS, "meal": MEAL, "evolve_ticks": EVOLVE_TICKS, "worlds": WORLDS,
            "evolving": WORLDS.map(evolving), "creatures_per_side": SAMPLE, "contest_ticks": CONTEST_TICKS,
            "contests": CONTESTS, "worlds_alone": ALONE, "watched_ticks": [WATCH.start, WATCH.end],
        }),
    );
    let populations: Vec<u64> = (1..=POPULATIONS).collect();
    for world in WORLDS {
        let tested: Vec<_> = populations
            .par_iter()
            .with_max_len(1)
            .filter_map(|&population| test(world, population))
            .collect();
        tested.iter().for_each(|t| output.row(t));
        let alive = |lives: &[Life]| mean(lives.iter().map(|l| l.creatures));
        println!(
            "{}: {} of {POPULATIONS} survived, {:.0} creatures, smell of others sensed {:.2}",
            world.0,
            tested.len(),
            over_populations(tested.iter().map(|t| alive(&t.unchanged))).0,
            over_populations(tested.iter().map(|t| mean(t.unchanged.iter().map(|l| l.sensed)))).0,
        );
        let share = |shares: &dyn Fn(&Tested) -> f64| over_populations(tested.iter().map(shares));
        type Shares = fn(&Tested) -> &[Option<f64>];
        let kinds: [(&str, Shares); 5] = [
            ("can't smell others", |t| &t.shares),
            ("constant in place of the smell", |t| &t.constant),
            ("can't in neurons that don't adapt", |t| &t.steady),
            ("can't in neurons that adapt", |t| &t.adapting),
            ("unchanged copies", |t| &t.chance),
        ];
        for (kind, shares) in kinds {
            let (share, error, _) = share(&|t| mean(shares(t).iter().flatten().copied()));
            let verdict = match (share - 0.5) / error {
                z if z > 3.0 => "BETTER",
                z if z < -3.0 => "WORSE",
                _ => "no clear difference",
            };
            println!("    {kind}: share {share:.3} (standard error {error:.3}): {verdict}");
        }
        for (k, neurons) in ["don't adapt", "adapt"].iter().enumerate() {
            let [left, right, ahead, eat] = [0, 1, 2, 3].map(|a| {
                let (weight, error, _) = share(&|t| t.weights[k][a]);
                format!("{weight:+.2} ({error:.2})")
            });
            println!(
                "    weight from the smell to neurons that {neurons}: left {left}, right {right}, move {ahead}, eat {eat}"
            );
        }
        let (more, more_error, _) = share(&|t| alive(&t.without) / alive(&t.unchanged) - 1.0);
        println!(
            "    alone, can't smell others: {:+.1}% creatures (standard error {:.1})",
            100.0 * more,
            100.0 * more_error,
        );
        for (k, range) in ["0-0.25", "0.25-0.5", "0.5-0.75", "0.75-1"].iter().enumerate() {
            let rates = [0, 1, 2, 3].map(|a| {
                let lives = tested.iter().flat_map(|t| &t.unchanged);
                mean(lives.filter_map(|l| l.chose[k]).map(|c| c[a]))
            });
            println!(
                "    off food, sensing {range}: wait {:.2}, turn {:.2}, move {:.2}, eat {:.2}",
                rates[0], rates[1], rates[2], rates[3],
            );
        }
    }
}
