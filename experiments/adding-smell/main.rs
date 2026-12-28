//! Would following a smell help evolved creatures, if they were given the wiring?
//!
//! Evolved creatures compete with copies of themselves that differ only in wiring added by
//! hand. Each addition is also tried as its mirror image, which leads away from food: that
//! disturbs the network just as much, so the difference between the two is due to direction.
//! There is no mutation during the contests.

use alf_core::{Action, Config, Connection, Genome, InputGene, NeuronGene, NeuronKind, Sense};
use alf_experiments::wiring::Builder;
use alf_experiments::{Output, SAMPLE, compete, evolve_all, smell_worlds, still, summary};
use rayon::prelude::*;
use serde::Serialize;
use serde_json::json;

const SEEDS: u64 = 40;
const TICKS: u64 = 30_000;
const CONTEST_TICKS: u64 = 5000;
/// Rate of the adapting neurons that are added.
const RATE: f64 = 0.2;
/// Average reading of smell, from `experiments/smell`: (default world, sparse world).
const AVERAGE_SMELL: [f64; 2] = [0.53, 0.6];

/// A seed and the creatures it led to.
type Population = (u64, Vec<Genome>);

/// Which actions the added wiring steers.
#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
enum Steers {
    Nothing,
    Move,
    Turn,
    Both,
}

#[derive(Clone, Copy, Serialize)]
struct Addition {
    steers: Steers,
    /// How many hidden adapting neurons to add, each receiving smell and leading to the
    /// actions. At 0, smell is connected straight to the existing neurons for the actions.
    neurons: u32,
    /// 1 to follow smell, -1 for the mirror image.
    direction: i8,
}

fn add(addition: Addition, genome: &Genome, average_smell: f64) -> Genome {
    let mut g = genome.clone();
    let next = 1 + g.inputs.iter().map(|i| i.id).chain(g.neurons.iter().map(|n| n.id)).max().unwrap_or(0);
    g.inputs.push(InputGene { id: next, sense: Sense::Smell });
    // What each source brings on average, so that biases can make up for it.
    let mut sources = vec![(next, average_smell)];
    if addition.neurons > 0 {
        sources.clear();
        for id in next + 1..=next + addition.neurons {
            let neuron = NeuronGene { id, kind: NeuronKind::Random, action: None, bias: 0.0, rate: RATE };
            g.neurons.push(neuron);
            g.connections.push(Connection(next, id, 1.0));
            sources.push((id, 0.5));
        }
    }
    let Genome { neurons, connections, .. } = &mut g;
    for n in neurons {
        let weight = match (addition.steers, n.action) {
            (Steers::Move | Steers::Both, Some(Action::MoveForward)) => addition.direction,
            (Steers::Turn | Steers::Both, Some(Action::TurnLeft | Action::TurnRight)) => -addition.direction,
            _ => continue,
        };
        for &(source, average) in &sources {
            connections.push(Connection(source, n.id, f64::from(weight)));
            n.bias -= f64::from(weight) * average;
        }
    }
    g
}

/// The hand-wired creature that wanders without smelling, from `experiments/smell-steps`.
/// With `rate`, smell steers its moving and turning, and those neurons adapt.
fn simple(rate: Option<f64>) -> Genome {
    let mut b = Builder::default();
    let here = [b.input(Sense::FoodHere), b.input(Sense::FoodHere)];
    for _ in 0..2 {
        let eat = b.neuron(Some(Action::Eat), -1.0);
        here.iter().for_each(|&h| b.connect(h, eat, 1));
    }
    let onward = b.adapting(Some(Action::MoveForward), 0.0, rate.unwrap_or(0.0));
    let turn = b.adapting(Some(Action::TurnLeft), -0.3, rate.unwrap_or(0.0));
    if rate.is_some() {
        let smell = b.input(Sense::Smell);
        b.connect(smell, onward, 1);
        b.connect(smell, turn, -1);
    }
    b.genome
}

fn additions() -> Vec<Addition> {
    let mut additions = vec![Addition { steers: Steers::Nothing, neurons: 0, direction: 1 }];
    let shapes =
        [(Steers::Move, 0), (Steers::Move, 1), (Steers::Turn, 1), (Steers::Both, 1), (Steers::Both, 3)];
    for (steers, neurons) in shapes {
        additions.extend([1, -1].map(|direction| Addition { steers, neurons, direction }));
    }
    additions
}

fn main() {
    let [(_, default), (_, sparse)] = smell_worlds();
    let mut adapting = sparse.clone();
    adapting.network.adapting = 0.5;
    let kinds = [
        ("default world, evolved", default, AVERAGE_SMELL[0]),
        ("sparse world, evolved", sparse.clone(), AVERAGE_SMELL[1]),
        ("sparse world, evolved with adapting neurons", adapting, AVERAGE_SMELL[1]),
    ];
    let additions = additions();
    let configs: Vec<_> = kinds.iter().map(|k| k.1.clone()).collect();
    let mut output = Output::new(
        "adding-smell",
        &json!({
            "seeds": SEEDS, "ticks": TICKS, "contest_ticks": CONTEST_TICKS, "rate": RATE,
            "average_smell": AVERAGE_SMELL, "additions": additions,
            "kinds": kinds.iter().map(|k| json!({ "name": k.0, "config": k.1 })).collect::<Vec<_>>(),
        }),
    );
    let mut groups: Vec<(&str, Config, f64, Vec<Population>)> = Vec::new();
    for ((name, config, average), evolved) in kinds.into_iter().zip(evolve_all(&configs, SEEDS, &[TICKS])) {
        let living = evolved.into_iter().filter_map(|e| Some((e.seed, e.samples.into_iter().next()?)));
        groups.push((name, config, average, living.collect()));
    }
    // Checks that the additions work where smell is known to help.
    let wanderers = (1..=SEEDS).map(|seed| (seed, vec![simple(None); SAMPLE])).collect();
    groups.push(("sparse world, simple", sparse, AVERAGE_SMELL[1], wanderers));

    for (name, config, average, populations) in &mut groups {
        config.mutation = still();
        let mut contest = |label: String, change: &(dyn Fn(&[Genome]) -> Vec<Genome> + Sync)| {
            let shares: Vec<_> = populations
                .par_iter()
                .map(|(seed, genomes)| {
                    let world = 6_000_000 + seed;
                    (*seed, compete(config, world, &change(genomes), genomes, CONTEST_TICKS))
                })
                .collect();
            for (seed, share) in &shares {
                output.row(&json!({ "kind": name, "change": label, "seed": seed, "share": share }));
            }
            println!("{name}, {label}: {}", summary(shares.into_iter().map(|s| s.1)));
        };
        for &a in &additions {
            let way = if a.direction > 0 { "toward" } else { "away" };
            let label = format!("{:?}, {} neurons, {way}", a.steers, a.neurons);
            contest(label, &|genomes| genomes.iter().map(|g| add(a, g, *average)).collect());
        }
        // How good are the evolved creatures?
        contest("replaced by simple wanderers".into(), &|_| vec![simple(None); SAMPLE]);
        contest("replaced by simple smell followers".into(), &|_| vec![simple(Some(RATE)); SAMPLE]);
    }
}
