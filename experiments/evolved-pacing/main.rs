//! Does evolution find pacing by itself, and does it matter whether creatures sense
//! stamina or its complement, fatigue? This is the slowest experiment.

use alf_core::Sense;
use alf_experiments::{
    ACTIONS, Output, compete_all, describe_habits, evolve_all, share_wired, summary, with_input, with_stamina,
};
use serde_json::json;

const SEEDS: u64 = 60;
const SAMPLE_AT: [u64; 3] = [20_000, 50_000, 100_000];
const CONTEST_TICKS: u64 = 5000;

fn main() {
    let base = with_stamina();
    let names = ["neither", "stamina", "fatigue"];
    let configs = [base.clone(), with_input(&base, Sense::Stamina), with_input(&base, Sense::Fatigue)];
    let mut output = Output::new(
        "evolved-pacing",
        &json!({
            "seeds": SEEDS, "sample_at": SAMPLE_AT, "contest_ticks": CONTEST_TICKS, "kinds": names,
            "configs": configs, "contest_config": base,
        }),
    );
    let evolved = evolve_all(&configs, SEEDS, &SAMPLE_AT);
    for (name, group) in names.iter().zip(&evolved) {
        for e in group {
            output.row(&json!({ "kind": name, "seed": e.seed, "habits": e.habits }));
        }
        println!("{name}: {}", describe_habits(group));
    }
    for (i, tick) in SAMPLE_AT.iter().enumerate() {
        println!("tick {tick}");
        for (kind, sense) in [(1, Sense::Stamina), (2, Sense::Fatigue)] {
            for action in ACTIONS {
                let mut spread = [0, 0];
                let alive: Vec<_> = evolved[kind].iter().filter(|e| e.samples.len() > i).collect();
                for e in &alive {
                    let [plus, minus] = [1, -1].map(|w| share_wired(&e.samples[i], sense, action, w));
                    spread[0] += usize::from(plus > 0.5);
                    spread[1] += usize::from(minus > 0.5);
                    output.row(&json!({
                        "tick": tick, "kind": names[kind], "seed": e.seed, "action": action,
                        "share_wired_plus": plus, "share_wired_minus": minus,
                    }));
                }
                println!(
                    "  {} to {}: +1 in most creatures of {} populations, -1 in {}, of {}",
                    names[kind],
                    action.name(),
                    spread[0],
                    spread[1],
                    alive.len()
                );
            }
        }
        for (a, b) in [(1, 0), (2, 0), (2, 1)] {
            let contests = compete_all(&base, &evolved[a], &evolved[b], i, CONTEST_TICKS);
            for contest in &contests {
                output
                    .row(&json!({ "tick": tick, "first": names[a], "second": names[b], "contest": contest }));
            }
            println!(
                "  {} against {}: {}",
                names[a],
                names[b],
                summary(contests.iter().map(|c| c.first_share))
            );
        }
    }
}
