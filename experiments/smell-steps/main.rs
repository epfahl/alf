//! Which parts of the wiring that follows a smell help by themselves? Evolution can only
//! find it gradually if some of the steps on the way pay.
//!
//! As in `hand-wired-smell`, creatures are wired by hand, never mutate, and meet ones that
//! wander without smelling. Here they have only some of the connections, or use neurons
//! that adapt instead of a memory.

use alf_core::{Action, Genome, Sense};
use alf_experiments::wiring::{Builder, MOVE, TUNING_SEEDS, TUNING_TICKS, TURN, contests, tune};
use alf_experiments::{Output, smell_worlds, still, summary};
use serde::Serialize;
use serde_json::json;

const SEEDS: u64 = 40;
const TICKS: u64 = 5000;

#[derive(Clone, Default, Serialize)]
struct Parts {
    /// Weights, or 0 for no connection. "Memory" is a hidden neuron with bias -0.5.
    smell_to_memory: i8,
    smell_to_move: i8,
    smell_to_turn: i8,
    memory_to_move: i8,
    memory_to_turn: i8,
    /// Rate of adapting of the "move forward" and "turn left" neurons.
    rate: f64,
}

fn wire(parts: &Parts, move_bias: f64, turn_bias: f64) -> Genome {
    let mut b = Builder::default();
    let here = [b.input(Sense::FoodHere), b.input(Sense::FoodHere)];
    for _ in 0..2 {
        let eat = b.neuron(Some(Action::Eat), -1.0);
        here.iter().for_each(|&h| b.connect(h, eat, 1));
    }
    // The wandering biases are for a neuron that receives nothing, so allow for the average
    // of what each receives. Smell is sensed as about 0.5, and the memory then fires half
    // the time, or 12% of the time if it receives nothing. An adapting neuron does this itself.
    let memory_level = if parts.smell_to_memory == 0 { 0.12 } else { 0.5 };
    let usual = |smell: i8, memory: i8| {
        if parts.rate > 0.0 { 0.0 } else { 0.5 * f64::from(smell) + memory_level * f64::from(memory) }
    };
    let move_bias = move_bias - usual(parts.smell_to_move, parts.memory_to_move);
    let turn_bias = turn_bias - usual(parts.smell_to_turn, parts.memory_to_turn);
    let onward = b.adapting(Some(Action::MoveForward), move_bias, parts.rate);
    let turn = b.adapting(Some(Action::TurnLeft), turn_bias, parts.rate);
    let smell = b.input(Sense::Smell);
    let memory = b.neuron(None, -0.5);
    let connections = [
        (smell, memory, parts.smell_to_memory),
        (smell, onward, parts.smell_to_move),
        (smell, turn, parts.smell_to_turn),
        (memory, onward, parts.memory_to_move),
        (memory, turn, parts.memory_to_turn),
    ];
    for (from, to, weight) in connections.into_iter().filter(|c| c.2 != 0) {
        b.connect(from, to, weight);
    }
    b.genome
}

fn designs() -> Vec<(String, Parts)> {
    let memory = |sm, so, st, mo, mt| Parts {
        smell_to_memory: sm,
        smell_to_move: so,
        smell_to_turn: st,
        memory_to_move: mo,
        memory_to_turn: mt,
        rate: 0.0,
    };
    let mut designs: Vec<_> = [
        ("nothing (control)", memory(0, 0, 0, 0, 0)),
        ("1: smell to move", memory(0, 1, 0, 0, 0)),
        ("1: smell to turn", memory(0, 0, -1, 0, 0)),
        ("1: memory to move", memory(0, 0, 0, -1, 0)),
        ("1: memory to turn", memory(0, 0, 0, 0, 1)),
        ("2: smell to memory to move", memory(1, 0, 0, -1, 0)),
        ("2: smell to memory to turn", memory(1, 0, 0, 0, 1)),
        ("2: smell to move and turn", memory(0, 1, -1, 0, 0)),
        ("3: compares, to move", memory(1, 1, 0, -1, 0)),
        ("3: compares, to turn", memory(1, 0, -1, 0, 1)),
        ("4: without smell to move", memory(1, 0, -1, -1, 1)),
        ("4: without smell to turn", memory(1, 1, 0, -1, 1)),
        ("4: without memory to move", memory(1, 1, -1, 0, 1)),
        ("4: without memory to turn", memory(1, 1, -1, -1, 0)),
        ("5: all", memory(1, 1, -1, -1, 1)),
    ]
    .map(|(name, parts)| (name.to_string(), parts))
    .into();
    for rate in [1.0, 0.5, 0.2, 0.05] {
        let shapes = [("smell to move", 1, 0), ("smell to turn", 0, -1), ("smell to move and turn", 1, -1)];
        for (name, smell_to_move, smell_to_turn) in shapes {
            let parts = Parts { smell_to_move, smell_to_turn, rate, ..Default::default() };
            designs.push((format!("adapting at {rate}: {name}"), parts));
        }
    }
    designs
}

fn main() {
    let worlds = smell_worlds().map(|(name, mut config)| {
        config.mutation = still();
        (name, config)
    });
    let designs = designs();
    let setup = json!({
        "tuning_seeds": TUNING_SEEDS, "tuning_ticks": TUNING_TICKS, "seeds": SEEDS, "ticks": TICKS,
        "move": MOVE, "turn": TURN, "designs": designs,
        "worlds": worlds.iter().map(|w| json!({ "name": w.0, "config": w.1 })).collect::<Vec<_>>(),
    });
    let mut output = Output::new("smell-steps", &setup);
    for (place, config) in &worlds {
        let nothing = Parts::default();
        let mut wanderer = wire(&nothing, 0.5, -0.6);
        for _ in 0..2 {
            let (_, m, t) = tune(config, |m, t| wire(&nothing, m, t), &wanderer);
            wanderer = wire(&nothing, m, t);
        }
        for (name, parts) in &designs {
            let (_, m, t) = tune(config, |m, t| wire(parts, m, t), &wanderer);
            let shares = contests(config, &wire(parts, m, t), &wanderer, 9_000_000..9_000_000 + SEEDS, TICKS);
            output.row(&json!({ "world": place, "design": name, "move": m, "turn": t, "shares": shares }));
            println!("{place}, {name} (move {m}, turn {t}): {}", summary(shares.into_iter()));
        }
    }
}
