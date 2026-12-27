//! Does evolution find pacing by itself when creatures can sense fatigue? This is the
//! slowest experiment.

use alf_core::Sense;
use alf_experiments::{
    ACTIONS, Output, compete_all, describe_habits, evolve_all, share_wired, summary, with_fatigue, with_input,
};
use serde_json::json;

const SEEDS: u64 = 60;
const SAMPLE_AT: [u64; 3] = [20_000, 50_000, 100_000];
const CONTEST_TICKS: u64 = 5000;

fn main() {
    let base = with_fatigue();
    let names = ["can't sense it", "senses it"];
    let configs = [base.clone(), with_input(&base, Sense::Fatigue)];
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
        for action in ACTIONS {
            let mut spread = [0, 0];
            let alive: Vec<_> = evolved[1].iter().filter(|e| e.samples.len() > i).collect();
            for e in &alive {
                let [plus, minus] = [1, -1].map(|w| share_wired(&e.samples[i], Sense::Fatigue, action, w));
                spread[0] += usize::from(plus > 0.5);
                spread[1] += usize::from(minus > 0.5);
                output.row(&json!({
                    "tick": tick, "seed": e.seed, "action": action,
                    "share_wired_plus": plus, "share_wired_minus": minus,
                }));
            }
            println!(
                "  fatigue to {}: +1 in most creatures of {} populations, -1 in {}, of {}",
                action.name(),
                spread[0],
                spread[1],
                alive.len()
            );
        }
        let contests = compete_all(&base, &evolved[1], &evolved[0], i, CONTEST_TICKS);
        for contest in &contests {
            output.row(&json!({ "tick": tick, "first": names[1], "second": names[0], "contest": contest }));
        }
        println!("  {} against {}: {}", names[1], names[0], summary(contests.iter().map(|c| c.first_share)));
    }
}
