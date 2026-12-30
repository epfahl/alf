//! Can hidden neurons pay in a world where the ground decides which food is good?
//!
//! On one kind of ground food A gives 15 energy and food B costs 15, and on the other kind it is the
//! reverse. Creatures sense the food and the ground under them. An action neuron adds up its inputs, so
//! it can't by itself eat exactly the good food: for food A the ground would need a negative weight, and
//! for food B a positive one. Something has to combine the two senses first, which takes one more tick.
//!
//! All creatures here are wired by hand, walk in the same way, and differ in what they eat. Two use hidden
//! neurons to combine the senses. The others have only the four action neurons, but two of them use the
//! neuron for turning right as a stand-in for a hidden neuron, because action neurons send signals too.
//!
//! Decided beforehand: hidden neurons can pay in this world if, at one patch size or more, one of the
//! creatures with hidden neurons ends with more than half of the living against every creature without,
//! by more than 3 standard errors. Only then is it worth asking whether evolution finds such a creature.

use alf_core::{Action, ByAction, Config, FoodBConfig, Genome, Sense, TradeConfig, World};
use alf_experiments::wiring::Builder;
use alf_experiments::{Output, SAMPLE, compete, mean, over_populations, small_meals, still};
use rayon::prelude::*;
use serde::Serialize;
use serde_json::json;

const WORLDS: u64 = 40;
const MEAL: f64 = 15.0;
const TOXIN: f64 = -15.0;
/// Correlation lengths of the patches of ground. Borders are about 3 times this far apart.
const PATCHES: [f64; 4] = [1.0, 2.0, 4.0, 16.0];
const WATCH_TICKS: u64 = 2000;
/// Habits are counted over the last of those ticks.
const COUNT_TICKS: u64 = 1000;
const CONTEST_TICKS: u64 = 3000;

fn world(correlation_length: f64) -> Config {
    let mut config = small_meals(MEAL);
    let trade = Some(TradeConfig { correlation_length });
    config.world.food_b = Some(FoodBConfig { energy: TOXIN, growth: config.world.food_growth, trade });
    config.mutation = still();
    config
}

#[derive(Clone, Copy, PartialEq)]
enum Diet {
    /// Both foods on both grounds.
    Everything,
    /// Food A where it is good.
    GoodA,
    /// Food B where it is good.
    GoodB,
    /// Food A everywhere, and food B where it is good. No single neuron can do better.
    AllButBadB,
    /// Only good food. A neuron that responds to good B sends a signal, and the creature eats on the
    /// next tick. `stand_in`: "turn right" sends it. Otherwise a hidden neuron does.
    Good { hold: Hold, stand_in: bool },
}

/// How a creature stays on good B for the tick until the signal arrives.
#[derive(Clone, Copy, PartialEq)]
enum Hold {
    /// Its neuron for moving gets less from B and from the second ground. Together they stop it.
    Pausing,
    /// It turns right.
    Turning,
}

/// The ground is sensed as 0 where A is good, and as 1 where B is. Drives are 4 times the totals here, so
/// that at 1 or more above the others, an action is picked at least 98% of the time.
fn wire(diet: Diet) -> Genome {
    let mut b = Builder::default();
    let (food_a, food_b) = (b.input(Sense::FoodHere), b.input(Sense::FoodBHere));
    let ground = b.input(Sense::GroundHere);
    let smells = [b.input(Sense::Smell), b.input(Sense::SmellB)];
    // Goes straight on, and turns if the smell gets weaker.
    let onward = b.neuron(Some(Action::MoveForward), 3.0);
    let turn = b.adapting(Some(Action::TurnLeft), 0.0, 0.2);
    for smell in smells {
        b.connect(smell, turn, -20);
    }
    let from_both = |b: &mut Builder, neuron: u32, on_b: f64, on_ground: f64| {
        b.connect(food_b, neuron, on_b);
        b.connect(ground, neuron, on_ground);
    };
    let eat = |b: &mut Builder, bias: f64, on_a: f64, on_b: f64, on_ground: f64| {
        let neuron = b.neuron(Some(Action::Eat), bias);
        b.connect(food_a, neuron, on_a);
        from_both(b, neuron, on_b, on_ground);
        neuron
    };
    match diet {
        Diet::Everything => {
            eat(&mut b, -6.0, 12.0, 12.0, 0.0);
        }
        Diet::GoodA => {
            eat(&mut b, -6.0, 12.0, 0.0, -12.0);
        }
        Diet::GoodB => {
            eat(&mut b, -18.0, 0.0, 12.0, 12.0);
        }
        Diet::AllButBadB => {
            eat(&mut b, -24.0, 36.0, 18.0, 12.0);
        }
        Diet::Good { hold, stand_in } => {
            // Eats good A at once, and good B with the signal, but only while the food is still there.
            let eat = eat(&mut b, -12.0, 24.0, 8.0, -18.0);
            let right = Some(Action::TurnRight);
            if hold == Hold::Pausing {
                from_both(&mut b, onward, -2.0, -2.0);
            }
            if stand_in && hold == Hold::Pausing {
                // A total of -0.25 on good B: an output of 0.27, but too weak to turn often.
                let sender = b.neuron(right, -8.25);
                from_both(&mut b, sender, 4.0, 4.0);
                b.connect(sender, eat, 104);
            } else {
                let sender = b.neuron(if stand_in { right } else { None }, -18.0);
                from_both(&mut b, sender, 12.0, 12.0);
                b.connect(sender, eat, 28);
                if hold == Hold::Turning && !stand_in {
                    let turning = b.neuron(right, -18.0);
                    from_both(&mut b, turning, 12.0, 12.0);
                }
            }
        }
    }
    b.genome
}

#[derive(Serialize)]
struct Habits {
    creatures: usize,
    /// How often creatures chose to eat on nourishing food, on toxic food, and on neither.
    eats: [Option<f64>; 3],
    /// Nourishing and toxic pieces that a creature ate in 100 ticks.
    meals: [f64; 2],
}

fn watch(config: &Config, seed: u64, genomes: &[Genome]) -> Option<Habits> {
    let mut world = World::with_genomes(config.clone(), seed, genomes.to_vec());
    // On nourishing food, on toxic food, and on neither: how many choices, and how many to eat.
    let mut chose = [[0.0; 2]; 3];
    while world.tick() < WATCH_TICKS && !world.creatures().is_empty() {
        world.step();
        world.take_ended();
        if world.tick() <= WATCH_TICKS - COUNT_TICKS {
            continue;
        }
        let actions = &world.stats().actions;
        let count = |a: &ByAction| [a.total() as f64, a.get(Action::Eat) as f64];
        let toxic = count(&actions.toxic_here);
        let (a, b) = (count(&actions.food_here), count(&actions.food_b_here));
        let good = [0, 1].map(|k| a[k] + b[k] - toxic[k]);
        for (sum, new) in chose.iter_mut().zip([good, toxic, count(&actions.no_food_here)]) {
            (0..2).for_each(|k| sum[k] += new[k]);
        }
    }
    let all = chose.iter().map(|c| c[0]).sum::<f64>();
    (!world.creatures().is_empty()).then(|| Habits {
        creatures: world.creatures().len(),
        eats: chose.map(|[all, ate]| (all > 0.0).then_some(ate / all)),
        meals: [0, 1].map(|k| 100.0 * chose[k][1] / all),
    })
}

fn main() {
    let all = |diet: Diet| vec![wire(diet); SAMPLE];
    let half = [vec![wire(Diet::GoodA); SAMPLE / 2], vec![wire(Diet::GoodB); SAMPLE / 2]].concat();
    let kinds = [
        ("hidden, pausing", all(Diet::Good { hold: Hold::Pausing, stand_in: false })),
        ("hidden, turning", all(Diet::Good { hold: Hold::Turning, stand_in: false })),
        ("stand-in, pausing", all(Diet::Good { hold: Hold::Pausing, stand_in: true })),
        ("stand-in, turning", all(Diet::Good { hold: Hold::Turning, stand_in: true })),
        ("all but bad B", all(Diet::AllButBadB)),
        ("half good A, half good B", half),
        ("everything", all(Diet::Everything)),
    ];
    let mut output = Output::new(
        "ground-and-food",
        &json!({
            "worlds": WORLDS, "meal": MEAL, "toxin": TOXIN, "patches": PATCHES, "watch_ticks": WATCH_TICKS,
            "count_ticks": COUNT_TICKS, "contest_ticks": CONTEST_TICKS, "creatures_per_side": SAMPLE,
            "creatures": kinds.iter().map(|k| json!({ "name": k.0, "genome": k.1.last() })).collect::<Vec<_>>(),
            "world": world(PATCHES[0]),
        }),
    );
    for patch in PATCHES {
        let config = world(patch);
        println!("patches with correlation length {patch}");
        for (name, genomes) in &kinds {
            let watched: Vec<_> =
                (1..=WORLDS).into_par_iter().map(|seed| watch(&config, 1_000_000 + seed, genomes)).collect();
            output.row(&json!({ "patch": patch, "creatures": name, "watched": watched }));
            let known: Vec<_> = watched.iter().flatten().collect();
            let eats = [0, 1, 2].map(|k| mean(known.iter().filter_map(|h| h.eats[k])));
            let meals = [0, 1].map(|k| mean(known.iter().map(|h| h.meals[k])));
            println!(
                "    {name}: {} of {WORLDS} survived, {:.0} creatures; eats on nourishing {:.2}, toxic {:.2}, \
                 neither {:.2}; {:.2} nourishing and {:.2} toxic meals in 100 ticks",
                known.len(),
                mean(known.iter().map(|h| h.creatures as f64)),
                eats[0],
                eats[1],
                eats[2],
                meals[0],
                meals[1],
            );
        }
        let (hidden, without) = kinds.split_at(2);
        for (name, ours) in hidden {
            let mut pays = true;
            for (other, theirs) in without {
                let shares: Vec<_> = (1..=WORLDS)
                    .into_par_iter()
                    .map(|seed| compete(&config, 5_000_000 + seed, ours, theirs, CONTEST_TICKS))
                    .collect();
                let (share, error, count) = over_populations(shares.iter().copied().flatten());
                output.row(&json!({ "patch": patch, "first": name, "second": other, "shares": shares }));
                pays &= share > 0.5 + 3.0 * error;
                println!(
                    "    \"{name}\" against \"{other}\": share {share:.3} (standard error {error:.3}), {count} worlds"
                );
            }
            println!("    \"{name}\" {}", if pays { "clearly PAYS" } else { "doesn't clearly pay" });
        }
    }
}
